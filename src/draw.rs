// Turning a 3D body into characters: the camera, what a body has to provide, and the drawing itself.

use crate::geom::*;

// ---------- camera ----------
// It looks straight into the tank. x is right, y is up, z is depth.

pub const FOC: f32 = 1.8;
pub const EYE: f32 = 0.68; // the eye line sits low on the screen: mostly water, over a strip of sand
pub const FLOOR: f32 = -2.2;

#[derive(Clone, Copy)]
pub struct Cam { pub pos: V, pub w: f32, pub h: f32, pub asp: f32 }

impl Cam {
    // a character cell is about twice as tall as it is wide
    pub fn new(pos: V, w: usize, h: usize) -> Cam { Cam { pos, w: w as f32, h: h as f32, asp: w as f32 / (2.0 * h as f32) } }
    pub fn ray(&self, col: f32, row: f32) -> V { norm(V((col / self.w * 2.0 - 1.0) * self.asp, (EYE - row / self.h) * 2.0, FOC)) }
    pub fn project(&self, p: V) -> Option<(f32, f32, f32)> {
        let r = p - self.pos;
        if r.2 < 0.5 { return None; }
        Some(((r.0 / r.2 * FOC / self.asp * 0.5 + 0.5) * self.w, (EYE - r.1 / r.2 * FOC * 0.5) * self.h, r.2))
    }
}

// ---------- 3D bodies ----------
// A body is a distance field in its own coordinates. It is drawn the way ASCII art is drawn by hand:
// an outline whose characters follow the edge, a soft shaded fill, and a few marks (eye, gill, fin rays).

pub trait Shape: Sync {
    fn sdf(&self, p: V) -> (f32, u8); // distance, and which part (0 is the main body)
    fn bounds(&self) -> (V, V);
    fn paint(&self, part: u8, p: V) -> Rgb;
    fn rays(&self, _part: u8, _p: V) -> Option<V> { None } // fins: the direction their rays run
    fn marks(&self) -> &[(V, u8, Rgb)] { &[] } // points on the body stamped with a character
    fn straight(&self) -> bool { false } // buildings: upright edges, and lines where one part stands in front of another
    fn exact(&self, _from: V, _dir: V) -> Option<Option<(V, u8)>> { None } // for shapes that can say outright where a ray lands
    fn lit(&self) -> Option<f32> { None } // a fixed brightness, for flat things
}

#[derive(Clone, Copy)]
pub struct Pose { pub pos: V, pub f: V, pub u: V, pub r: V, pub size: f32 }

#[derive(Clone, Copy)]
pub struct BCell { pub ch: u8, pub mask: u8, pub fg: Rgb, pub fill: Option<Rgb> } // mask: which sixths of the cell are covered, for edge cells
pub struct Blit { pub x0: i32, pub y0: i32, pub w: i32, pub z: f32, pub cells: Vec<BCell>, pub glow: bool } // glow: it gives off its own light, so night does not dim it

pub fn ell(x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32) -> f32 {
    let k0 = ((x / rx).powi(2) + (y / ry).powi(2) + (z / rz).powi(2)).sqrt();
    let k1 = ((x / (rx * rx)).powi(2) + (y / (ry * ry)).powi(2) + (z / (rz * rz)).powi(2)).sqrt();
    k0 * (k0 - 1.0) / k1.max(1e-6)
}

// Distance to a rod with rounded ends.
pub fn capsule(p: V, a: V, b: V, r: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let d = pa - ba * (dot(pa, ba) / dot(ba, ba)).clamp(0.0, 1.0);
    dot(d, d).sqrt() - r
}

pub fn march<S: Shape>(shape: &S, o: V, d: V, lo: V, hi: V, eps: f32) -> Option<(V, u8)> {
    let (mut t0, mut t1) = (0.0f32, f32::MAX);
    for (o, d, lo, hi) in [(o.0, d.0, lo.0, hi.0), (o.1, d.1, lo.1, hi.1), (o.2, d.2, lo.2, hi.2)] {
        if d.abs() < 1e-6 { if o < lo || o > hi { return None; } continue; }
        let (a, b) = ((lo - o) / d, (hi - o) / d);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
    }
    let mut t = t0;
    while t <= t1 {
        let (dist, part) = shape.sdf(o + d * t);
        if dist < eps { return Some((o + d * t, part)); }
        t += dist.max(eps * 0.5) * 0.8;
    }
    None
}

// The stroke that best follows a direction on screen.
pub fn hatch(dx: f32, dy: f32) -> u8 {
    let a = dy.atan2(dx).to_degrees().rem_euclid(180.0);
    if !(20.0..160.0).contains(&a) { b'-' } else if a < 75.0 { b'/' } else if a < 105.0 { b'|' } else { b'\\' }
}

// The same cell with the older quarter-cell blocks, which nearly every terminal font has.
pub fn quadrant(p: u8) -> char {
    let bit = |k: u8| p >> k & 1 == 1;
    // the middle row joins whichever half is already covered, or both if neither is
    let half = |top: bool, mid: bool, bottom: bool| (top || (mid && !bottom), bottom || (mid && !top));
    let ((tl, bl), (tr, br)) = (half(bit(0), bit(2), bit(4)), half(bit(1), bit(3), bit(5)));
    [' ', '\u{2598}', '\u{259D}', '\u{2580}', '\u{2596}', '\u{258C}', '\u{259E}', '\u{259B}', '\u{2597}', '\u{259A}', '\u{2590}', '\u{259C}', '\u{2584}', '\u{2599}', '\u{259F}', '\u{2588}'][tl as usize | (tr as usize) << 1 | (bl as usize) << 2 | (br as usize) << 3]
}

pub fn mosaic(p: u8, compat: bool) -> char { if compat && p < 64 { quadrant(p) } else { sextant(p) } }

// The mosaic character for a partly covered cell. Bits: 1 2 top row, 4 8 middle, 16 32 bottom (left, right).
// These are Unicode's "sextants"; Ghostty draws them itself, so they join up exactly.
pub fn sextant(p: u8) -> char {
    match p { 21 => '\u{258C}', 42 => '\u{2590}', 63 => '\u{2588}', 64 => '\u{2580}', 128 => '\u{2584}', // 64, 128: upper and lower half, used for the sand
        _ => char::from_u32(0x1FB00 + p as u32 - 1 - (p > 21) as u32 - (p > 42) as u32).unwrap_or(' ') }
}

pub fn draw<S: Shape>(cam: &Cam, pose: &Pose, shape: &S) -> Option<Blit> {
    let (lo, hi) = shape.bounds();
    let world = |p: V| pose.pos + (pose.f * p.0 + pose.u * p.1 + pose.r * p.2) * pose.size;
    let local = |v: V| V(dot(v, pose.f), dot(v, pose.u), dot(v, pose.r));
    // the screen rectangle that holds the whole body
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for k in 0..8 {
        let c = V(if k & 1 == 0 { lo.0 } else { hi.0 }, if k & 2 == 0 { lo.1 } else { hi.1 }, if k & 4 == 0 { lo.2 } else { hi.2 });
        let (sx, sy, _) = cam.project(world(c))?;
        (x0, x1, y0, y1) = (x0.min(sx), x1.max(sx), y0.min(sy), y1.max(sy));
    }
    let (x0, y0) = ((x0.floor() as i32 - 1).max(0), (y0.floor() as i32 - 1).max(0));
    let (w, h) = ((x1.ceil() as i32 + 1).min(cam.w as i32) - x0, (y1.ceil() as i32 + 1).min(cam.h as i32) - y0);
    if w <= 0 || h <= 0 { return None; }
    let z = (pose.pos - cam.pos).2;
    let o = local(cam.pos - pose.pos) * (1.0 / pose.size);
    let cell = z / FOC * 2.0 / cam.h / pose.size; // how much of the body one character row covers
    let eps = (0.25 * cell).max(0.006); // far away, thin fins are thickened so they are not lost between cells
    let cast = |col: f32, row: f32| { let d = local(cam.ray(col, row)); shape.exact(o, d).unwrap_or_else(|| march(shape, o, d, lo, hi, eps)) };

    // 1: one ray through the middle of each cell
    let hits: Vec<Option<(V, u8)>> = (0..w * h).map(|k| cast((x0 + k % w) as f32 + 0.5, (y0 + k / w) as f32 + 0.5)).collect();
    let hit = |i: i32, j: i32| i >= 0 && j >= 0 && i < w && j < h && hits[(j * w + i) as usize].is_some();
    // 2: along the outline, six more (2 across, 3 down) to see which parts of the cell are covered
    let mut pat = vec![0u8; (w * h) as usize];
    let mut seen = hits.clone();
    for j in 0..h {
        for i in 0..w {
            let k = (j * w + i) as usize;
            let around = (0..9).filter(|n| hit(i + n % 3 - 1, j + n / 3 - 1)).count();
            if around == 9 { pat[k] = 63; continue; }
            if around == 0 { continue; }
            for s in 0..6 {
                if let Some(found) = cast((x0 + i) as f32 + 0.25 + 0.5 * (s % 2) as f32, (y0 + j) as f32 + (1 + 2 * (s / 2)) as f32 / 6.0) {
                    pat[k] |= 1 << s;
                    seen[k] = seen[k].or(Some(found));
                }
            }
        }
    }
    // 3: shade each cell. Cells the body only partly covers become mosaic characters (2 across, 3 down),
    //    which is what makes the outline crisp. Fully covered cells are filled, with a mark on top.
    let light = norm(V(-0.3, 0.85, -0.45));
    let far = |n: usize| hits[n].map(|(q, part)| (part, dot(q - o, q - o).sqrt()));
    let mut cells = vec![BCell { ch: b' ', mask: 0, fg: [0.0; 3], fill: None }; (w * h) as usize];
    for j in 0..h {
        for i in 0..w {
            let k = (j * w + i) as usize;
            let (p, Some((q, part))) = (pat[k], seen[k]) else { continue };
            if p == 0 { continue; }
            // light from above, in three flat tones
            let lit = shape.lit().unwrap_or_else(|| {
                let g = |o: V| o * shape.sdf(q + o * 0.01).0;
                let n = norm(g(V(1.0, -1.0, -1.0)) + g(V(-1.0, -1.0, 1.0)) + g(V(-1.0, 1.0, -1.0)) + g(V(1.0, 1.0, 1.0)));
                let l = dot(pose.f * n.0 + pose.u * n.1 + pose.r * n.2, light);
                if part == 0 || shape.straight() { l.max(0.0) } else { l.abs() } // thin fins are lit from both sides
            });
            let col = scale(shape.paint(part, q), [0.5, 0.75, 1.0][((lit * 3.0) as usize).min(2)]);
            if p != 63 { cells[k] = BCell { ch: b' ', mask: p, fg: col, fill: None }; continue; }
            let mut ch = b' ';
            if shape.straight() && i + 1 < w && j + 1 < h {
                // a line wherever one part stands in front of another
                if let (Some(here), Some(right), Some(below)) = (far(k), far(k + 1), far(k + w as usize)) {
                    if right.0 != here.0 || (right.1 - here.1).abs() > 0.18 { ch = b'|'; } else if below.0 != here.0 || (below.1 - here.1).abs() > 0.18 { ch = b'_'; }
                }
            }
            if ch == b' ' {
                if let Some(dir) = shape.rays(part, q) {
                    // fins, stripes and roofs are hatched along their own direction
                    let d = pose.f * dir.0 + pose.u * dir.1 + pose.r * dir.2;
                    ch = hatch(d.0, d.1);
                }
            }
            cells[k] = BCell { ch, mask: 0, fg: scale(col, 0.65), fill: Some(col) };
        }
    }
    // 4: marks such as eyes, where that spot on the body is the part facing us
    if cell < 0.22 {
        for &(at, ch, col) in shape.marks() {
            let Some((sx, sy, _)) = cam.project(world(at)) else { continue };
            let (i, j) = (sx.floor() as i32 - x0, sy.floor() as i32 - y0);
            if i < 0 || j < 0 || i >= w || j >= h { continue; }
            let k = (j * w + i) as usize;
            if let (Some((q, _)), Some(_)) = (hits[k], cells[k].fill) {
                if q.2 * at.2 > 0.0 && (q.0 - at.0).hypot(q.1 - at.1) < 0.3 { cells[k].ch = ch; cells[k].fg = col; }
            }
        }
    }
    Some(Blit { x0, y0, w, z, cells, glow: false })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mosaic_characters() {
        // spot checks against the Unicode chart: the two half blocks are skipped in the sextant run
        assert_eq!(sextant(1), '\u{1FB00}');
        assert_eq!(sextant(20), '\u{1FB13}');
        assert_eq!(sextant(21), '\u{258C}');
        assert_eq!(sextant(22), '\u{1FB14}');
        assert_eq!(sextant(42), '\u{2590}');
        assert_eq!(sextant(43), '\u{1FB28}');
        assert_eq!(sextant(62), '\u{1FB3B}');
        // the fallback keeps the same side covered
        assert_eq!(quadrant(0b010101), '\u{258C}'); // left column
        assert_eq!(quadrant(0b110000), '\u{2584}'); // bottom row
        assert_eq!(quadrant(0b000011), '\u{2580}'); // top row
        assert_eq!(quadrant(0b111111), '\u{2588}');
    }
}
