// Everything that stays put: seaweed, the treasure chest, rocks and corals, the castle.

use crate::draw::*;
use crate::geom::*;

// ---------- seaweed ----------
// A clump of flat blades that sway. x is across, y is up from the sand.

pub struct Blade { pub dx: f32, pub dz: f32, pub len: f32, pub width: f32, pub seed: f32 }
pub struct Kelp { pub at: V, pub blades: Vec<Blade> }
pub struct KelpShape<'a> { pub blades: &'a [Blade], pub t: f32 }

impl KelpShape<'_> {
    // how far a blade is pushed sideways at a given height: a ripple running up it, plus a slow lean
    pub fn sway(&self, b: &Blade, y: f32) -> f32 {
        let u = (y / b.len).clamp(0.0, 1.0);
        0.35 * u * u.sqrt() * (self.t * 0.9 + y * 1.7 + b.seed).sin() + 0.2 * u * (self.t * 0.23 + b.seed * 2.0).sin()
    }
}

impl Shape for KelpShape<'_> {
    fn sdf(&self, p: V) -> (f32, u8) {
        let mut best = f32::MAX;
        for b in self.blades {
            let u = (p.1 / b.len).clamp(0.0, 1.0);
            let half = b.width * (1.0 - 0.75 * u * u); // tapers to the tip
            best = best.min(((p.0 - b.dx - self.sway(b, p.1)).abs() - half).max((p.2 - b.dz).abs() - 0.02).max(-p.1).max(p.1 - b.len));
        }
        (best * 0.6, 1) // the sway bends space, so step short
    }
    fn bounds(&self) -> (V, V) {
        let (mut lo, mut hi, mut top) = (f32::MAX, f32::MIN, 0.0f32);
        for b in self.blades { (lo, hi, top) = (lo.min(b.dx), hi.max(b.dx), top.max(b.len)); }
        (V(lo - 0.75, 0.0, -0.45), V(hi + 0.75, top + 0.05, 0.45))
    }
    fn paint(&self, _part: u8, p: V) -> Rgb { mix3([28.0, 118.0, 66.0], [150.0, 225.0, 100.0], (p.1 / 2.8).clamp(0.0, 1.0)) }
    // Blades are flat sheets facing us, so a ray either crosses one or misses it: there is no need to
    // feel the way in step by step. This is what keeps a tank full of seaweed cheap to draw.
    fn exact(&self, from: V, dir: V) -> Option<Option<(V, u8)>> {
        let mut best: Option<(f32, V)> = None;
        for b in self.blades {
            let t = (b.dz - from.2) / dir.2;
            let p = from + dir * t;
            if t <= 0.0 || p.1 < 0.0 || p.1 > b.len { continue; }
            let u = p.1 / b.len;
            if (p.0 - b.dx - self.sway(b, p.1)).abs() < b.width * (1.0 - 0.75 * u * u) && best.is_none_or(|(nearest, _)| t < nearest) { best = Some((t, p)); }
        }
        Some(best.map(|(_, p)| (p, 1)))
    }
    fn lit(&self) -> Option<f32> { Some(0.5) }
}

// ---------- treasure chest ----------
// A box with a rounded lid hinged along the back; `open` runs from 0 (shut) to 1. Its base sits at y = 0.

pub struct ChestShape { pub open: f32 }
pub const GOLD: u8 = 2;
pub const CHEST_MARKS: &[(V, u8, Rgb)] = &[(V(0.0, 0.3, -0.32), b'#', [255.0, 215.0, 90.0])]; // the lock

impl Shape for ChestShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let (qx, qy, qz) = (p.0.abs() - 0.5, (p.1 - 0.2).abs() - 0.2, p.2.abs() - 0.32);
        let mut best = (qx.max(0.0).hypot(qy.max(0.0)).hypot(qz.max(0.0)) + qx.max(qy).max(qz).min(0.0), 0u8);
        // the lid, swung up about its hinge
        let (sa, ca) = (self.open * 1.25).sin_cos();
        let (dy, dz) = (p.1 - 0.4, p.2 - 0.32);
        let (ly, lz) = (dy * ca + dz * sa, dz * ca - dy * sa);
        let lid = (ly.hypot(lz + 0.32) - 0.32).max(-ly).max(qx);
        if lid < best.0 { best = (lid, 1); }
        let gold = ell(p.0, p.1 - 0.42, p.2, 0.42, 0.2, 0.26); // heaped inside, hidden while the lid is down
        if gold < best.0 { best = (gold, GOLD); }
        best
    }
    fn bounds(&self) -> (V, V) { (V(-0.55, 0.0, -0.4), V(0.55, 1.1, 0.75)) }
    fn paint(&self, part: u8, p: V) -> Rgb {
        if part == GOLD { return [255.0, 205.0, 60.0]; }
        // brass straps on wood
        if (p.0.abs() - 0.34).abs() < 0.05 { [205.0, 170.0, 80.0] } else if part == 1 { [140.0, 88.0, 46.0] } else { [118.0, 72.0, 38.0] }
    }
    fn rays(&self, part: u8, _p: V) -> Option<V> { (part == GOLD).then_some(V(1.0, 0.0, 0.0)) } // coins, edge on
    fn marks(&self) -> &[(V, u8, Rgb)] { CHEST_MARKS }
    fn straight(&self) -> bool { true }
}

// ---------- rocks and corals ----------
// Things that sit on the sand. Each has its base at y = 0.

pub const ROCK: u8 = 0;
pub const BRANCH: u8 = 1; // branching coral
pub const BRAIN: u8 = 2; // a grooved dome
pub const TUBES: u8 = 3; // a cluster of tube sponges
pub const FAN: u8 = 4; // a flat sea fan
pub const CASTLE: u8 = 5; // the castle and chest are placed the same way, but have their own shapes
pub const CHEST: u8 = 6;

pub struct DecorShape { pub kind: u8, pub col: Rgb, pub seed: f32 }

// trunk, boughs, then twigs: each a rod from one point to another, with its thickness
pub const BRANCHES: &[(V, V, f32)] = &[
    (V(0.0, 0.0, 0.0), V(0.0, 0.5, 0.0), 0.09),
    (V(0.0, 0.3, 0.0), V(0.35, 0.75, 0.05), 0.07), (V(0.0, 0.35, 0.0), V(-0.3, 0.8, -0.05), 0.07), (V(0.0, 0.5, 0.0), V(0.05, 1.0, 0.1), 0.065),
    (V(0.35, 0.75, 0.05), V(0.55, 1.05, 0.0), 0.05), (V(0.35, 0.75, 0.05), V(0.25, 1.1, 0.1), 0.05),
    (V(-0.3, 0.8, -0.05), V(-0.5, 1.1, 0.0), 0.05), (V(-0.3, 0.8, -0.05), V(-0.2, 1.15, -0.1), 0.05), (V(0.05, 1.0, 0.1), V(0.15, 1.3, 0.05), 0.045),
];
pub const TUBE_AT: &[(f32, f32, f32)] = &[(-0.2, 0.0, 0.9), (0.05, 0.1, 1.2), (0.25, -0.05, 0.7), (-0.02, -0.15, 0.55)]; // x, z, height

impl Shape for DecorShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let d = match self.kind {
            ROCK => {
                // three lumps run together, different for each rock
                let lump = |x: f32, y: f32, z: f32, rx: f32, ry: f32, rz: f32| ell(p.0 - x, p.1 - y, p.2 - z, rx, ry, rz);
                lump(0.0, 0.22, 0.0, 0.6, 0.36, 0.45).min(lump(0.35 * self.seed.sin(), 0.18, 0.12, 0.36, 0.28, 0.3)).min(lump(-0.3 * self.seed.cos(), 0.14, -0.1, 0.32, 0.22, 0.3)).max(-p.1)
            }
            BRANCH => BRANCHES.iter().map(|&(a, b, r)| capsule(p, a, b, r)).fold(f32::MAX, f32::min),
            BRAIN => ell(p.0, p.1, p.2, 0.55, 0.42, 0.5).max(-p.1),
            TUBES => TUBE_AT.iter().map(|&(x, z, h)| capsule(p, V(x, 0.0, z), V(x, h, z), 0.11)).fold(f32::MAX, f32::min),
            _ => (p.2.abs() - 0.02).max(p.0.hypot(p.1 - 0.12) - 1.05), // the fan is found exactly, below; this is only its outline
        };
        (d, 0)
    }
    fn bounds(&self) -> (V, V) {
        match self.kind {
            ROCK => (V(-0.75, 0.0, -0.6), V(0.85, 0.65, 0.6)),
            BRANCH => (V(-0.65, 0.0, -0.25), V(0.7, 1.4, 0.25)),
            BRAIN => (V(-0.6, 0.0, -0.55), V(0.6, 0.47, 0.55)),
            TUBES => (V(-0.4, 0.0, -0.35), V(0.45, 1.35, 0.3)),
            _ => (V(-0.95, 0.0, -0.1), V(0.95, 1.2, 0.1)),
        }
    }
    fn paint(&self, _part: u8, p: V) -> Rgb {
        match self.kind {
            ROCK => {
                let mottle = (p.0 * 9.0 + self.seed).sin() * (p.1 * 11.0).sin() * (p.2 * 8.0).sin();
                let stone = mix3([104.0, 108.0, 118.0], [142.0, 144.0, 152.0], smooth(-0.3, 0.3, mottle));
                mix3(stone, [84.0, 126.0, 86.0], 0.6 * smooth(0.22, 0.4, p.1)) // weed growing on top
            }
            BRANCH => mix3(self.col, [255.0; 3], 0.5 * smooth(0.8, 1.3, p.1)), // pale tips
            BRAIN => {
                let groove = (p.0 * 9.0 + 2.0 * (p.2 * 7.0).sin()).sin() * (p.2 * 9.0 + 2.0 * (p.0 * 6.0).sin()).sin();
                if groove.abs() < 0.22 { scale(self.col, 0.55) } else { self.col }
            }
            TUBES => {
                // the nearest tube: dark at its open mouth, lighter up its length
                let &(_, _, h) = TUBE_AT.iter().min_by(|a, b| (p.0 - a.0).hypot(p.2 - a.1).total_cmp(&(p.0 - b.0).hypot(p.2 - b.1))).unwrap_or(&TUBE_AT[0]);
                if p.1 > h + 0.04 { [40.0, 30.0, 50.0] } else { scale(self.col, 0.7 + 0.3 * (p.1 / h).clamp(0.0, 1.0)) }
            }
            _ => self.col,
        }
    }
    // The fan is a flat sheet, so a ray either passes through its web or through a gap.
    fn exact(&self, from: V, dir: V) -> Option<Option<(V, u8)>> {
        if self.kind != FAN { return None; }
        let p = from + dir * (-from.2 / dir.2);
        let (r, a) = (p.0.hypot(p.1 - 0.12), p.0.atan2(p.1 - 0.12)); // out from the foot, and round from straight up
        let stem = p.0.abs() < 0.04 && (0.0..0.2).contains(&p.1);
        let web = (0.1..1.05).contains(&r) && a.abs() < 1.05 && p.1 > 0.0 && ((r * 26.0).sin() > 0.35 || (a * 22.0).sin() > 0.25); // rings and ribs
        Some((stem || web).then_some((p, 0)))
    }
    fn lit(&self) -> Option<f32> { (self.kind == FAN).then_some(0.6) }
}

// ---------- castle ----------

// The castle is a 3D model like the fish: a wall with battlements, four corner towers and a keep,
// each tower with a pointed roof, and a flag on top. Its base sits at y = 0.

pub const ROOF: u8 = 1;
pub const DOOR: u8 = 2;
pub const FLAG: u8 = 3;
pub const TOWER: u8 = 4;
pub const CASTLE_MARKS: &[(V, u8, Rgb)] = &[
    (V(-0.55, 0.55, -0.6), b'#', [255.0, 220.0, 110.0]),
    (V(0.55, 0.55, -0.6), b'#', [255.0, 220.0, 110.0]),
    (V(-1.0, 0.95, -0.87), b'o', [255.0, 220.0, 110.0]),
    (V(1.0, 0.95, -0.87), b'o', [255.0, 220.0, 110.0]),
    (V(0.0, 1.4, -0.31), b'o', [255.0, 220.0, 110.0]),
];

pub struct CastleShape { pub t: f32, pub marks: Vec<(V, u8, Rgb)> }

impl CastleShape {
    // lights: a string of coloured lamps along the front wall, each changing colour in turn
    pub fn new(t: f32, lights: bool) -> CastleShape {
        const LAMP: [Rgb; 4] = [[255.0, 80.0, 80.0], [255.0, 215.0, 80.0], [110.0, 235.0, 120.0], [110.0, 190.0, 255.0]];
        let mut marks = CASTLE_MARKS.to_vec();
        if lights { marks.extend((0..7).filter(|&n| n != 3).map(|n| (V(-0.66 + 0.22 * n as f32, 0.78, -0.6), b'*', LAMP[(n + (t * 1.5) as usize) % 4]))); }
        CastleShape { t, marks }
    }
}

pub fn tower(p: V, cx: f32, cz: f32, r: f32, top: f32, roof: f32, best: &mut (f32, u8)) {
    let rho = (p.0 - cx).hypot(p.2 - cz);
    let wall = (rho - r).max(p.1 - top).max(-p.1);
    if wall < best.0 { *best = (wall, TOWER); }
    let rr = r + 0.1; // the roof overhangs the tower
    let cone = ((rho - rr * (top + roof - p.1) / roof) * roof / roof.hypot(rr)).max(top - p.1);
    if cone < best.0 { *best = (cone, ROOF); }
}

impl Shape for CastleShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let (qx, qy, qz) = (p.0.abs() - 1.0, (p.1 - 0.45).abs() - 0.45, p.2.abs() - 0.6);
        let wall = qx.max(0.0).hypot(qy.max(0.0)).hypot(qz.max(0.0)) + qx.max(qy).max(qz).min(0.0);
        let door = p.0.abs() < 0.2 && p.2 < -0.5 && (p.1 < 0.35 || p.0.hypot(p.1 - 0.35) < 0.2);
        let mut best = (wall, if door { DOOR } else { 0 });
        // battlements: square teeth around the rim of the wall
        let tooth = |v: f32| ((v + 0.25).rem_euclid(0.5) - 0.25).abs() - 0.14;
        let rim = qx.max(qz).max(-(p.0.abs() - 0.88).max(p.2.abs() - 0.48));
        let teeth = if p.2.abs() - 0.48 > p.0.abs() - 0.88 { tooth(p.0) } else { tooth(p.2) };
        let merlon = rim.max(teeth).max((p.1 - 1.02).abs() - 0.12);
        if merlon < best.0 { best = (merlon, 0); }
        for (cx, cz) in [(-1.0, -0.6), (1.0, -0.6), (-1.0, 0.6), (1.0, 0.6)] { tower(p, cx, cz, 0.27, 1.3, 0.55, &mut best); }
        tower(p, 0.0, 0.05, 0.36, 1.75, 0.7, &mut best); // the keep
        let pole = (p.0.hypot(p.2 - 0.05) - 0.02).max(p.1 - 2.85).max(2.3 - p.1);
        if pole < best.0 { best = (pole, 0); }
        let wave = 0.3 * (p.0 - 0.02).max(0.0) * (p.0 * 14.0 - self.t * 5.0).sin(); // more at the free end
        let flag = (((p.0 - 0.16).abs() - 0.14).max((p.1 - 2.72).abs() - 0.1).max((p.2 - 0.05 - wave).abs() - 0.015)) * 0.7;
        if flag < best.0 { best = (flag, FLAG); }
        best
    }
    fn bounds(&self) -> (V, V) { (V(-1.45, 0.0, -1.05), V(1.45, 2.9, 1.05)) }
    fn paint(&self, part: u8, _p: V) -> Rgb {
        match part { ROOF => [205.0, 85.0, 70.0], DOOR => [255.0, 205.0, 95.0], FLAG => [235.0, 60.0, 60.0], TOWER => [196.0, 200.0, 214.0], _ => [165.0, 171.0, 190.0] }
    }
    fn rays(&self, part: u8, p: V) -> Option<V> {
        // roofs are hatched up toward their point, the doorway like a portcullis
        match part { ROOF => Some(V(p.0.round().clamp(-1.0, 1.0) - p.0, 0.5, 0.0)), DOOR => Some(V(0.0, 1.0, 0.0)), _ => None }
    }
    fn marks(&self) -> &[(V, u8, Rgb)] { &self.marks }
    fn straight(&self) -> bool { true }
}

// ---------- pumpkin ----------
// Carved, with a light inside. It only turns up at the end of October.

pub struct PumpkinShape;
pub const GLOW: Rgb = [255.0, 225.0, 90.0];
pub const PUMPKIN_MARKS: &[(V, u8, Rgb)] = &[
    (V(-0.15, 0.4, -0.3), b'^', GLOW), (V(0.15, 0.4, -0.3), b'^', GLOW),
    (V(-0.16, 0.2, -0.3), b'v', GLOW), (V(-0.08, 0.2, -0.3), b'v', GLOW), (V(0.0, 0.2, -0.3), b'v', GLOW), (V(0.08, 0.2, -0.3), b'v', GLOW), (V(0.16, 0.2, -0.3), b'v', GLOW),
];

impl Shape for PumpkinShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let (gourd, stalk) = (ell(p.0, p.1 - 0.3, p.2, 0.45, 0.31, 0.42), capsule(p, V(0.0, 0.58, 0.0), V(0.06, 0.74, 0.0), 0.05));
        if stalk < gourd { (stalk, 1) } else { (gourd, 0) }
    }
    fn bounds(&self) -> (V, V) { (V(-0.5, 0.0, -0.47), V(0.5, 0.82, 0.47)) }
    fn paint(&self, part: u8, p: V) -> Rgb {
        if part == 1 { [90.0, 130.0, 60.0] } else if (p.0.atan2(-p.2) * 7.0).cos() > 0.9 { [205.0, 95.0, 20.0] } else { [245.0, 135.0, 30.0] } // ribbed
    }
    fn marks(&self) -> &[(V, u8, Rgb)] { PUMPKIN_MARKS }
}
