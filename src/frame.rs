// One screenful of cells, and sending it to the terminal.

use crate::draw::*;
use crate::geom::*;
use std::fmt::Write as _;
use std::io::Write;

#[derive(Clone, Copy)]
pub struct Cell { pub ch: u8, pub mask: u8, pub fg: Rgb, pub bg: Rgb, pub fill: bool } // mask: a mosaic piece instead of ch. fill: the background is painted here

// paint: also colour the water. Off by default, so a semi-transparent terminal window stays see-through
// above the sand: then only the sand and the bodies are filled in, which is what makes them easy to see.
// compat: draw edges with the older quarter-cell blocks, for terminals that lack the finer ones.
// shown: what the terminal is already displaying, so only cells that changed are sent.
// tint: what the light does to colours; at night it dims them and leaves them bluer.
pub struct Frame { pub w: usize, pub h: usize, pub paint: bool, pub compat: bool, pub cells: Vec<Cell>, pub shown: Vec<Shown>, pub tint: Rgb }
pub type Shown = (u8, u8, [u8; 3], Option<[u8; 3]>); // character, mosaic mask, colour, background

pub fn rgb8(c: Rgb) -> [u8; 3] { [c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8] }

impl Frame {
    pub fn new(w: usize, h: usize, paint: bool, compat: bool) -> Frame { Frame { w, h, paint, compat, cells: vec![Cell { ch: b' ', mask: 0, fg: [0.0; 3], bg: [0.0; 3], fill: false }; w * h], shown: vec![], tint: [1.0; 3] } }

    pub fn cell(&mut self, x: i32, y: i32) -> Option<&mut Cell> {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { return None; }
        self.cells.get_mut(y as usize * self.w + x as usize)
    }
    // A character, faded toward the water behind it by `fog`.
    pub fn glyph(&mut self, x: i32, y: i32, ch: u8, col: Rgb, fog: f32) {
        let paint = self.paint;
        if let Some(c) = self.cell(x, y) { c.ch = ch; c.mask = 0; c.fg = mix3(col, if paint || c.fill { c.bg } else { HAZE }, fog); }
    }
    // A rendered 3D body. Filled cells hide what is behind them. Edge cells are mosaic characters in the
    // body's colour, drawn over whatever is behind, so the water around a body stays see-through.
    pub fn blit(&mut self, b: &Blit, fog: f32) {
        let tint = if b.glow { [1.0; 3] } else { self.tint };
        for (k, c) in b.cells.iter().enumerate() {
            let (x, y) = (b.x0 + k as i32 % b.w, b.y0 + k as i32 / b.w);
            if c.mask == 0 && c.fill.is_none() { continue; }
            let Some(cell) = self.cell(x, y) else { continue };
            let lit = |col: Rgb, t: Rgb| { let c = mix3(col, HAZE, fog); [c[0] * t[0], c[1] * t[1], c[2] * t[2]] };
            if let Some(fill) = c.fill { cell.bg = lit(fill, tint); cell.fill = true; }
            // marks (eyes, portholes, the castle's windows) keep their brightness, so they glint in the dark
            (cell.ch, cell.mask, cell.fg) = (c.ch, c.mask, lit(c.fg, if c.ch != b' ' { [1.0; 3] } else { tint }));
        }
    }
    // A bubble: a small disc of mosaic pieces, or a ring once it is big enough to have a middle.
    // Distances are in cell heights; a cell is half as wide as it is tall.
    pub fn bubble(&mut self, sx: f32, sy: f32, r: f32, col: Rgb, fog: f32) {
        let (r, paint) = (r.max(0.21), self.paint); // never so small that it falls between the pieces
        for y in (sy - r).floor() as i32..=(sy + r).floor() as i32 {
            for x in (sx - 2.0 * r).floor() as i32..=(sx + 2.0 * r).floor() as i32 {
                let mask = (0..6).filter(|s| {
                    let d = ((x as f32 + 0.25 + 0.5 * (s % 2) as f32 - sx) * 0.5).hypot(y as f32 + (2 * (s / 2) + 1) as f32 / 6.0 - sy);
                    d <= r && (r < 0.6 || d >= r - 0.34)
                }).fold(0u8, |m, s| m | 1 << s);
                if mask == 0 { continue; }
                if let Some(c) = self.cell(x, y) { (c.ch, c.mask, c.fg) = (b' ', mask, mix3(col, if paint || c.fill { c.bg } else { HAZE }, fog)); }
            }
        }
    }
    pub fn label(&mut self, text: &str) {
        for (i, ch) in text.bytes().enumerate().take(self.w) {
            (self.cells[i].ch, self.cells[i].mask) = (ch, 0);
            self.cells[i].fg = [80.0, 92.0, 120.0];
        }
    }

    pub fn ansi(&mut self, out: &mut Vec<u8>) {
        out.clear();
        out.extend_from_slice(b"\x1b[?2026h\x1b[1m"); // hold the frame until it is complete: no tearing. Bold: thicker strokes
        if self.shown.len() != self.cells.len() { self.shown = vec![(0, 0, [0; 3], None); self.cells.len()]; } // nothing known: send it all
        let (mut fg, mut bg, mut at) = (None, None, usize::MAX); // at: where the terminal's cursor is
        for (idx, c) in self.cells.iter().enumerate() {
            let ink = c.ch != b' ' || c.mask != 0;
            let cell: Shown = (c.ch, c.mask, if ink { rgb8(c.fg) } else { [0; 3] }, (self.paint || c.fill).then_some(rgb8(c.bg)));
            if self.shown[idx] == cell { continue; }
            self.shown[idx] = cell;
            if at != idx { let _ = write!(out, "\x1b[{};{}H", idx / self.w + 1, idx % self.w + 1); }
            if bg != cell.3 {
                match cell.3 { Some(b) => { let _ = write!(out, "\x1b[48;2;{};{};{}m", b[0], b[1], b[2]); } None => out.extend_from_slice(b"\x1b[49m") }
                bg = cell.3;
            }
            if ink && fg != Some(cell.2) { let _ = write!(out, "\x1b[38;2;{};{};{}m", cell.2[0], cell.2[1], cell.2[2]); fg = Some(cell.2); }
            if c.mask != 0 { out.extend_from_slice(mosaic(c.mask, self.compat).encode_utf8(&mut [0u8; 4]).as_bytes()); } else { out.push(c.ch); }
            at = if (idx + 1) % self.w == 0 { usize::MAX } else { idx + 1 }; // never rely on wrapping at the right edge
        }
        out.extend_from_slice(b"\x1b[0m\x1b[?2026l");
    }

    pub fn html(&self) -> String {
        let mut s = String::from("<style>span{display:inline-block;width:1ch;height:1.2em;vertical-align:top}</style><body style=\"background:#000;margin:0\"><pre style=\"font:bold 12px/1.2 Menlo,monospace;margin:0\">");
        for (idx, c) in self.cells.iter().enumerate() {
            if idx > 0 && idx % self.w == 0 { s.push('\n'); }
            let (f, b) = (rgb8(c.fg), if self.paint || c.fill { rgb8(c.bg) } else { [30, 44, 32] }); // unpainted: a mossy stand-in for a wallpaper
            if c.mask != 0 {
                // a mosaic cell, drawn as its covered sixths
                let ink: String = if c.mask >= 64 {
                    format!("linear-gradient(rgb({0},{1},{2}),rgb({0},{1},{2})) 0 {3}/100% 50% no-repeat,", f[0], f[1], f[2], if c.mask == 64 { "0" } else { "100%" })
                } else { (0..6usize).filter(|k| c.mask >> k & 1 == 1).map(|k| format!("linear-gradient(rgb({0},{1},{2}),rgb({0},{1},{2})) {3} {4}/50% 34% no-repeat,", f[0], f[1], f[2], ["0", "100%"][k % 2], ["0", "50%", "100%"][k / 2])).collect() };
                let _ = write!(s, "<span style=\"background:{}rgb({},{},{})\"></span>", ink, b[0], b[1], b[2]);
                continue;
            }
            let ch = match c.ch { b'<' => "&lt;".into(), b'>' => "&gt;".into(), b'&' => "&amp;".into(), x => (x as char).to_string() };
            let _ = write!(s, "<span style=\"color:rgb({},{},{});background:rgb({},{},{})\">{}</span>", f[0], f[1], f[2], b[0], b[1], b[2], ch);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn only_changes_are_sent() {
        let (mut world, mut frame, mut out) = (World::new(80, 30, 7), Frame::new(80, 30, false, false), Vec::new());
        world.render(&mut frame);
        frame.ansi(&mut out);
        let first = out.len();
        frame.ansi(&mut out); // the same picture again: nothing but the frame markers
        assert!(first > 1000 && out.len() < 40, "first {first}, repeat {}", out.len());
    }
}
