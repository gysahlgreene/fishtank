// Everything that swims or walks: its shape, and where it has its own state, that too.

use crate::draw::*;
use crate::geom::*;

// ---------- fish ----------
// One distance field, shaped by a handful of numbers per species. x runs tail (-) to head (+).

pub const TAIL: u8 = 1;
pub const DORSAL: u8 = 2;
pub const ANAL: u8 = 3;

pub struct Species {
    pub size: (f32, f32), pub ry: f32, pub rz: f32,
    pub dorsal: (f32, f32, f32), // where along the back, half-length, height
    pub anal: f32, pub tail: f32, pub fork: f32, pub tail_len: f32,
    pub top: Rgb, pub belly: Rgb, pub fin: Rgb, pub tailc: Rgb, pub band: Rgb,
    pub bands: &'static [(f32, f32)], // bars across the body: where along it, half-width
    pub lateral: f32, // a stripe along the body in the band colour: its half-height, 0 for none
    pub spots: bool,
}

// A plain fish. Each species below says only how it differs.
pub const PLAIN: Species = Species { size: (0.55, 0.8), ry: 0.5, rz: 0.2, dorsal: (0.0, 0.4, 0.25), anal: 0.15, tail: 0.6, fork: 0.5, tail_len: 0.8, top: [200.0; 3], belly: [240.0; 3], fin: [220.0; 3], tailc: [220.0; 3], band: [0.0; 3], bands: &[], lateral: 0.0, spots: false };

pub const SPECIES: &[Species] = &[
    // ---- these swim alone ----
    // reef fish: orange with white bands
    Species { ry: 0.55, rz: 0.22, dorsal: (-0.1, 0.45, 0.30), anal: 0.2, fork: 0.48, top: [235.0, 90.0, 25.0], belly: [255.0, 170.0, 60.0], fin: [255.0, 140.0, 50.0], tailc: [255.0, 140.0, 50.0], band: [245.0, 240.0, 230.0], bands: &[(0.38, 0.09), (-0.35, 0.10)], ..PLAIN },
    // angelfish: tall, thin, dark bars
    Species { size: (0.6, 0.85), ry: 0.78, rz: 0.13, dorsal: (0.0, 0.4, 0.6), anal: 0.55, tail: 0.5, fork: 0.2, top: [240.0, 215.0, 80.0], belly: [250.0, 245.0, 200.0], fin: [250.0, 230.0, 120.0], tailc: [250.0, 230.0, 120.0], band: [50.0, 60.0, 110.0], bands: &[(0.3, 0.06), (-0.2, 0.07), (-0.6, 0.05)], ..PLAIN },
    // dart: slim and blue, a yellow stripe, deeply forked tail
    Species { size: (0.5, 0.75), ry: 0.3, rz: 0.17, dorsal: (0.0, 0.3, 0.14), anal: 0.1, tail: 0.7, fork: 0.9, top: [40.0, 130.0, 230.0], belly: [150.0, 220.0, 255.0], fin: [90.0, 190.0, 255.0], tailc: [90.0, 190.0, 255.0], band: [255.0, 225.0, 90.0], lateral: 0.05, ..PLAIN },
    // tang: royal blue with a yellow tail
    Species { ry: 0.6, rz: 0.15, dorsal: (0.0, 0.6, 0.16), tail: 0.55, fork: 0.3, top: [50.0, 80.0, 225.0], belly: [80.0, 120.0, 245.0], fin: [40.0, 60.0, 175.0], tailc: [255.0, 215.0, 50.0], band: [25.0, 30.0, 85.0], bands: &[(-0.05, 0.22)], ..PLAIN },
    // puffer: round, green and spotted
    Species { size: (0.5, 0.65), ry: 0.58, rz: 0.5, dorsal: (-0.3, 0.2, 0.12), anal: 0.1, tail: 0.35, fork: 0.1, top: [150.0, 200.0, 70.0], belly: [245.0, 245.0, 210.0], fin: [210.0, 230.0, 120.0], tailc: [210.0, 230.0, 120.0], spots: true, ..PLAIN },
    // butterflyfish: yellow, with a dark bar through the eye
    Species { ry: 0.62, rz: 0.14, dorsal: (0.0, 0.55, 0.2), anal: 0.2, tail: 0.45, fork: 0.1, top: [250.0, 210.0, 50.0], belly: [255.0, 245.0, 200.0], fin: [250.0, 220.0, 80.0], tailc: [250.0, 220.0, 80.0], band: [30.0, 30.0, 40.0], bands: &[(0.62, 0.05), (-0.78, 0.05)], ..PLAIN },
    // moorish idol: a tall streamer of a dorsal fin and bold black bands
    Species { size: (0.55, 0.75), ry: 0.7, rz: 0.12, dorsal: (0.1, 0.2, 0.95), anal: 0.35, tail: 0.45, fork: 0.2, top: [245.0, 240.0, 225.0], belly: [250.0, 225.0, 100.0], fin: [245.0, 240.0, 225.0], tailc: [40.0, 40.0, 50.0], band: [35.0, 35.0, 45.0], bands: &[(0.3, 0.14), (-0.45, 0.13)], ..PLAIN },
    // goldfish: plump, with a long fan of a tail
    Species { rz: 0.3, dorsal: (0.0, 0.4, 0.28), anal: 0.2, tail: 0.85, fork: 0.9, tail_len: 1.2, top: [255.0, 125.0, 25.0], belly: [255.0, 205.0, 120.0], fin: [255.0, 170.0, 70.0], tailc: [255.0, 175.0, 80.0], ..PLAIN },
    // betta: a small body trailing huge fins
    Species { size: (0.5, 0.65), ry: 0.36, rz: 0.16, dorsal: (-0.25, 0.5, 0.5), anal: 0.55, tail: 0.95, fork: 0.0, tail_len: 1.3, top: [190.0, 35.0, 75.0], belly: [110.0, 45.0, 160.0], fin: [225.0, 55.0, 120.0], tailc: [95.0, 70.0, 225.0], ..PLAIN },
    // discus: a disc with fine upright bars
    Species { size: (0.6, 0.8), ry: 0.85, rz: 0.12, dorsal: (0.0, 0.7, 0.12), anal: 0.12, tail: 0.4, fork: 0.1, top: [50.0, 185.0, 200.0], belly: [120.0, 215.0, 210.0], fin: [60.0, 160.0, 190.0], tailc: [60.0, 160.0, 190.0], band: [235.0, 115.0, 55.0], bands: &[(0.45, 0.04), (0.2, 0.04), (-0.05, 0.04), (-0.3, 0.04), (-0.55, 0.04)], ..PLAIN },
    // koi: plump and white with orange patches and a long tail
    Species { size: (0.65, 0.9), rz: 0.28, dorsal: (0.0, 0.45, 0.2), anal: 0.15, tail: 0.7, fork: 0.7, tail_len: 1.0, top: [250.0, 248.0, 240.0], belly: [255.0, 255.0, 250.0], fin: [250.0, 240.0, 225.0], tailc: [255.0, 150.0, 60.0], band: [250.0, 105.0, 30.0], bands: &[(0.42, 0.13), (-0.25, 0.2)], ..PLAIN },
    // parrotfish: chunky, teal over pink, yellow fins
    Species { size: (0.65, 0.85), ry: 0.52, rz: 0.26, dorsal: (-0.05, 0.6, 0.14), anal: 0.12, tail: 0.5, fork: 0.35, tail_len: 0.6, top: [40.0, 200.0, 190.0], belly: [255.0, 140.0, 170.0], fin: [250.0, 220.0, 90.0], tailc: [60.0, 190.0, 220.0], ..PLAIN },
    // sergeant major: silver and yellow with thin dark bars
    Species { size: (0.45, 0.6), ry: 0.6, rz: 0.16, dorsal: (0.0, 0.5, 0.2), anal: 0.2, tail: 0.55, fork: 0.7, top: [240.0, 225.0, 90.0], belly: [225.0, 235.0, 245.0], fin: [215.0, 225.0, 235.0], tailc: [215.0, 225.0, 235.0], band: [35.0, 40.0, 60.0], bands: &[(0.4, 0.035), (0.15, 0.035), (-0.1, 0.035), (-0.35, 0.035), (-0.6, 0.035)], ..PLAIN },
    // gourami: lavender, with long orange fins underneath
    Species { size: (0.5, 0.7), ry: 0.55, rz: 0.15, dorsal: (-0.2, 0.3, 0.22), anal: 0.42, tail: 0.5, fork: 0.15, top: [165.0, 150.0, 235.0], belly: [215.0, 205.0, 250.0], fin: [255.0, 150.0, 70.0], tailc: [255.0, 170.0, 90.0], ..PLAIN },
    // ---- the shark ----
    Species { size: (1.4, 1.7), ry: 0.32, rz: 0.27, dorsal: (0.0, 0.25, 0.45), anal: 0.1, tail: 0.75, fork: 0.25, top: [120.0, 140.0, 165.0], belly: [222.0, 230.0, 238.0], fin: [105.0, 125.0, 150.0], tailc: [105.0, 125.0, 150.0], ..PLAIN },
    // ---- small fish that school ----
    // neon tetra: dark, with a glowing blue stripe and a red tail
    Species { size: (0.24, 0.3), ry: 0.36, rz: 0.17, dorsal: (0.0, 0.3, 0.15), anal: 0.1, fork: 0.6, top: [75.0, 105.0, 155.0], belly: [235.0, 60.0, 50.0], fin: [170.0, 200.0, 220.0], tailc: [235.0, 70.0, 60.0], band: [70.0, 215.0, 255.0], lateral: 0.09, ..PLAIN },
    Species { size: (0.26, 0.32), ry: 0.45, rz: 0.18, dorsal: (0.0, 0.3, 0.15), anal: 0.1, top: [255.0, 200.0, 50.0], belly: [255.0, 240.0, 150.0], fin: [255.0, 220.0, 100.0], tailc: [255.0, 220.0, 100.0], ..PLAIN },
    Species { size: (0.24, 0.3), ry: 0.42, rz: 0.18, dorsal: (0.0, 0.3, 0.15), anal: 0.1, top: [255.0, 110.0, 190.0], belly: [255.0, 200.0, 230.0], fin: [255.0, 150.0, 210.0], tailc: [255.0, 150.0, 210.0], ..PLAIN },
    // silver, with one dark bar
    Species { size: (0.24, 0.3), ry: 0.5, rz: 0.15, dorsal: (0.0, 0.3, 0.15), anal: 0.2, top: [195.0, 210.0, 228.0], belly: [240.0, 245.0, 250.0], fin: [215.0, 228.0, 240.0], tailc: [215.0, 228.0, 240.0], band: [40.0, 40.0, 55.0], bands: &[(0.05, 0.06)], ..PLAIN },
    // rummy-nose: silver with a red head
    Species { size: (0.24, 0.3), ry: 0.36, rz: 0.16, dorsal: (0.0, 0.3, 0.15), anal: 0.1, fork: 0.7, top: [205.0, 215.0, 225.0], belly: [240.0, 244.0, 248.0], fin: [220.0, 228.0, 236.0], tailc: [235.0, 240.0, 245.0], band: [240.0, 60.0, 50.0], bands: &[(0.72, 0.2)], ..PLAIN },
    // chromis: bright sea-green, forked tail
    Species { size: (0.26, 0.32), ry: 0.48, rz: 0.17, dorsal: (0.0, 0.4, 0.16), anal: 0.12, fork: 0.9, top: [60.0, 215.0, 200.0], belly: [170.0, 245.0, 225.0], fin: [110.0, 230.0, 215.0], tailc: [110.0, 230.0, 215.0], ..PLAIN },
    // ---- the whale, which only ever passes far off ----
    Species { size: (5.0, 5.0), ry: 0.42, rz: 0.36, dorsal: (-0.5, 0.12, 0.1), anal: 0.05, tail: 0.7, fork: 0.4, tail_len: 0.7, top: [50.0, 70.0, 105.0], belly: [150.0, 170.0, 190.0], fin: [45.0, 62.0, 95.0], tailc: [45.0, 62.0, 95.0], ..PLAIN },
    // ---- the anglerfish: dark and round, all mouth; the light it carries is drawn separately ----
    Species { size: (1.5, 1.5), ry: 0.62, rz: 0.45, dorsal: (-0.2, 0.25, 0.2), anal: 0.12, tail: 0.4, fork: 0.1, tail_len: 0.5, top: [70.0, 55.0, 85.0], belly: [120.0, 85.0, 110.0], fin: [95.0, 70.0, 110.0], tailc: [95.0, 70.0, 110.0], ..PLAIN },
];
pub const SOLITARY: usize = 14; // species 0..14 swim alone
pub const SHARK: usize = 14;
pub const SCHOOLS: usize = 6; // the next six school
pub const WHALE: usize = 21;
pub const ANGLER: usize = 22; // only ever a visitor, and only at night
pub const TURTLE: usize = 100; // not fish species: these move like one but have their own shapes
pub const RAY: usize = 101;
pub const HAT: u8 = 5;

pub struct FishShape { pub sp: &'static Species, pub phase: f32, pub turn: f32, pub pc: f32, pub ps: f32, pub hat: bool, pub marks: Vec<(V, u8, Rgb)> }

impl FishShape {
    pub fn new(sp: &'static Species, phase: f32, turn: f32, facing_right: bool, hat: bool) -> FishShape {
        let (ps, pc) = (0.75 + 0.3 * (phase * 0.6).sin()).sin_cos();
        let gill = if facing_right { b'(' } else { b')' };
        let mut marks = Vec::new();
        for side in [1.0, -1.0] {
            marks.push((V(0.62, 0.3 * sp.ry, side * 0.75 * sp.rz), b'o', [250.0; 3]));
            marks.push((V(0.3, 0.0, side * 0.95 * sp.rz), gill, scale(sp.top, 0.55)));
        }
        FishShape { sp, phase, turn, pc, ps, hat, marks }
    }
    // The swimming wave travels down the body and grows toward the tail; a turn curls the whole fish.
    pub fn bend(&self, p: V) -> V {
        let s = ((0.7 - p.0) * 0.5).clamp(0.0, 1.25);
        V(p.0, p.1, p.2 - 0.16 * s * s * (3.0 * p.0 + self.phase).sin() - 0.1 * self.turn * p.0 * p.0)
    }
    pub fn barred(&self, q: V) -> bool { self.sp.bands.iter().any(|&(c, half)| (q.0 - c).abs() < half) }
}

impl Shape for FishShape {
    fn sdf(&self, p0: V) -> (f32, u8) {
        let s = self.sp;
        let p = self.bend(p0);
        let a = ell(p.0 - 0.15, p.1, p.2, 0.8, s.ry, s.rz);
        let b = ell(p.0 + 0.7, p.1, p.2, 0.5, 0.19, 0.09);
        let h = (0.5 + 0.5 * (b - a) / 0.2).clamp(0.0, 1.0);
        let mut best = (mix(b, a, h) - 0.2 * h * (1.0 - h), 0u8);
        // a fin is a flat outline with a little thickness
        let mut fin = |outline: f32, across: f32, half: f32, id: u8| {
            let d = outline.max(across.abs() - half);
            if d < best.0 { best = (d, id); }
        };
        let ay = p.1.abs();
        fin((p.0 + 1.0).max((ay - 0.06 + (1.0 + p.0) * s.tail) * 0.7).max((-1.45 - s.fork * ay - p.0) * 0.7).max(-1.0 - s.tail_len - p.0), p.2, 0.015, TAIL);
        fin(ell(p.0 - s.dorsal.0, p.1 - (s.ry - 0.1), 0.0, s.dorsal.1, s.dorsal.2, 1.0), p.2, 0.012, DORSAL);
        fin(ell(p.0 + 0.35, p.1 + (s.ry - 0.12), 0.0, 0.26, s.anal, 1.0), p.2, 0.012, ANAL);
        for side in [1.0f32, -1.0] {
            let (x, z) = (p.0 - 0.3, p.2 * side - (s.rz - 0.03));
            fin(ell(-x * self.pc + z * self.ps - 0.2, p.1 + 0.2 * s.ry, 0.0, 0.22, 0.13, 1.0), x * self.ps + z * self.pc, 0.012, 4);
        }
        if self.hat {
            // a pointed hat with a bobble, sat on the head
            let (brim, tip, rho) = (0.8 * s.ry, 0.8 * s.ry + 0.45, (p.0 - 0.45).hypot(p.2));
            let d = (((rho - 0.22 * (tip - p.1) / 0.45) * 0.85).max(brim - p.1)).min((p.0 - 0.45).hypot(p.1 - tip).hypot(p.2) - 0.08);
            if d < best.0 { best = (d, HAT); }
        }
        best
    }
    fn bounds(&self) -> (V, V) {
        let s = self.sp;
        let fan = 0.06 + s.tail_len * s.tail;
        let side = (s.rz + 0.25).max(0.6);
        let top = (s.ry - 0.1 + s.dorsal.2).max(fan).max(if self.hat { 0.8 * s.ry + 0.55 } else { 0.0 });
        (V(-1.05 - s.tail_len, -(s.ry - 0.12 + s.anal).max(fan) - 0.08, -side), V(1.0, top + 0.08, side))
    }
    fn paint(&self, part: u8, p: V) -> Rgb {
        let (s, q) = (self.sp, self.bend(p));
        match part {
            0 if self.barred(q) || (q.1.abs() < s.lateral && q.0 < 0.55) => s.band,
            0 => {
                let skin = mix3(s.belly, s.top, smooth(-0.5 * s.ry, 0.3 * s.ry, q.1));
                if s.spots && (q.0 * 13.0).sin() * (q.1 * 13.0).sin() > 0.5 { scale(skin, 0.55) } else { skin }
            }
            TAIL => s.tailc,
            HAT if q.1 < 0.8 * s.ry + 0.09 || q.1 > 0.8 * s.ry + 0.4 => [245.0; 3], // white trim and bobble
            HAT => [215.0, 35.0, 40.0],
            _ => s.fin,
        }
    }
    fn rays(&self, part: u8, p: V) -> Option<V> {
        let q = self.bend(p);
        match part { 0 if self.barred(q) => Some(V(0.0, 1.0, 0.0)), 0 | HAT => None, TAIL => Some(V(q.0 + 0.95, q.1, 0.0)), DORSAL => Some(V(-0.45, 1.0, 0.0)), ANAL => Some(V(-0.45, -1.0, 0.0)), _ => Some(V(-0.75, -0.25, 0.6 * q.2.signum())) }
    }
    fn marks(&self) -> &[(V, u8, Rgb)] { &self.marks }
}

// peek: counts down while this fish comes up to the glass for a look at you
pub struct Fish { pub sp: usize, pub size: f32, pub pos: V, pub yaw: f32, pub pitch: f32, pub yaw_rate: f32, pub speed: f32, pub cruise: f32, pub phase: f32, pub target: V, pub timer: f32, pub leader: Option<usize>, pub offset: V, pub peek: f32 }

impl Fish {
    pub fn pose(&self) -> Pose {
        let ((sy, cy), (sp, cp)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        Pose { pos: self.pos, f: V(cp * cy, sp, cp * sy), u: V(-sp * cy, cp, -sp * sy), r: V(-sy, 0.0, cy), size: self.size }
    }
    pub fn shape(&self, hat: bool) -> FishShape { FishShape::new(&SPECIES[self.sp], self.phase, self.yaw_rate, self.yaw.cos() > 0.0, hat) }
}

// ---------- jellyfish ----------

pub struct Jelly { pub pos: V, pub seed: f32, pub col: Rgb }
pub struct JellyShape { pub pulse: f32, pub t: f32, pub seed: f32, pub col: Rgb }

impl Shape for JellyShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let k = 1.0 + 0.13 * self.pulse.sin();
        let mut best = (ell(p.0, p.1, p.2, 0.55 * k, 0.45 / k, 0.55 * k).max(-p.1 - 0.02), 0u8);
        for i in 0..5 {
            let a = i as f32 * 1.2566 + self.seed;
            let sway = 0.1 * p.1 * (p.1 * 4.0 + self.t * 2.0 + i as f32).sin();
            let d = ((p.0 - 0.3 * a.cos() - sway).hypot(p.2 - 0.3 * a.sin()) - 0.04).max(p.1).max(-1.4 - p.1);
            if d < best.0 { best = (d, 1); }
        }
        best
    }
    fn bounds(&self) -> (V, V) { (V(-0.75, -1.45, -0.75), V(0.75, 0.6, 0.75)) }
    fn paint(&self, part: u8, _p: V) -> Rgb { if part == 0 { self.col } else { mix3(self.col, [255.0; 3], 0.4) } }
}

// ---------- sea turtle ----------
// x runs tail (-) to head (+). Seen from the side it is a domed shell with a flat belly, a head out in
// front, and long front flippers that hang down and out and beat slowly.

pub struct TurtleShape { pub flap: f32 }
pub const TURTLE_MARKS: &[(V, u8, Rgb)] = &[(V(0.78, 0.0, 0.11), b'o', [250.0; 3]), (V(0.78, 0.0, -0.11), b'o', [250.0; 3])];

impl Shape for TurtleShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let mut best = (ell(p.0, p.1 - 0.02, p.2, 0.55, 0.28, 0.42).max(-p.1 - 0.1), 0u8);
        let mut skin = |d: f32| if d < best.0 { best = (d, 1); };
        skin(ell(p.0 - 0.68, p.1 - 0.02, p.2, 0.22, 0.14, 0.14)); // head
        let out = (p.2.abs() - 0.36).max(0.0); // how far out from the shoulder
        skin(ell(p.0 - 0.22 + 0.35 * out, p.1 + out * (0.55 + 0.45 * self.flap.sin()), p.2.abs() - 0.66, 0.17, 0.04, 0.36));
        skin(ell(p.0 + 0.52, p.1 + 0.08, p.2.abs() - 0.32, 0.18, 0.04, 0.13)); // rear flippers
        (best.0 * 0.65, best.1) // the slanted, beating flippers bend space, so step short
    }
    fn bounds(&self) -> (V, V) { (V(-0.75, -0.8, -1.1), V(0.95, 0.4, 1.1)) }
    fn paint(&self, part: u8, p: V) -> Rgb {
        if part != 0 { return [140.0, 180.0, 95.0]; }
        // the plates of the shell, as darker seams
        let seam = (p.0 * 7.0).sin().abs().min((p.1 * 9.0 + p.2 * 6.0).sin().abs());
        mix3([52.0, 92.0, 50.0], [92.0, 150.0, 74.0], smooth(0.08, 0.3, seam))
    }
    fn marks(&self) -> &[(V, u8, Rgb)] { TURTLE_MARKS }
}

// ---------- stingray ----------
// x runs tail (-) to head (+). A flat diamond whose wings beat in a wave out to the tips, and a whip of a tail.

pub struct RayShape { pub flap: f32 }
pub const RAY_MARKS: &[(V, u8, Rgb)] = &[(V(0.3, 0.07, 0.14), b'o', [250.0; 3]), (V(0.3, 0.07, -0.14), b'o', [250.0; 3])];

impl RayShape {
    pub fn lift(&self, z: f32) -> f32 { let out = z.abs() / 0.85; 0.32 * out * out * (self.flap - out * 2.0).sin() }
}

impl Shape for RayShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let out = (p.2.abs() / 0.85).min(1.0);
        let wing = ((p.0.abs() / 0.55 + p.2.abs() / 0.85 - 1.0) * 0.45).max((p.1 - self.lift(p.2)).abs() - 0.02 - 0.09 * (1.0 - out));
        let tail = (p.1.hypot(p.2) - 0.025).max(p.0 + 0.45).max(-1.6 - p.0);
        (wing.min(tail) * 0.6, if tail < wing { 1 } else { 0 }) // the beating wings bend space, so step short
    }
    fn bounds(&self) -> (V, V) { (V(-1.65, -0.5, -0.9), V(0.6, 0.5, 0.9)) }
    fn paint(&self, part: u8, p: V) -> Rgb {
        if part == 1 { return [60.0, 75.0, 110.0]; }
        if p.1 < self.lift(p.2) { return [225.0, 230.0, 236.0]; } // pale underneath
        if (p.0 * 11.0).sin() * (p.2 * 11.0).sin() > 0.6 { [150.0, 175.0, 215.0] } else { [70.0, 92.0, 135.0] }
    }
    fn marks(&self) -> &[(V, u8, Rgb)] { RAY_MARKS }
}

// ---------- crab ----------
// It faces us and walks sideways. Both halves are worked out at once by folding left onto right.

pub struct CrabShape { pub step: f32, pub wave: f32 }
pub const CRAB_MARKS: &[(V, u8, Rgb)] = &[(V(0.09, 0.39, -0.17), b'.', [20.0; 3]), (V(-0.09, 0.39, -0.17), b'.', [20.0; 3])];

impl Shape for CrabShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let (side, q) = (p.0.signum(), V(p.0.abs(), p.1, p.2));
        let mut best = (ell(p.0, p.1 - 0.2, p.2, 0.3, 0.13, 0.22), 0u8);
        let mut limb = |d: f32, part: u8| if d < best.0 { best = (d, part); };
        let claw = V(0.44, 0.3 + 0.06 * (self.wave + side).sin(), -0.26); // held up and forward, bobbing
        limb(capsule(q, V(0.22, 0.22, -0.12), claw, 0.04), 1);
        limb(dot(q - claw, q - claw).sqrt() - 0.1, 1);
        for leg in [0.0f32, 1.0, 2.0] {
            let foot = V(0.52, 0.0, -0.06 + 0.13 * leg + 0.07 * (self.step + leg * 2.1 + side * 1.5).sin());
            limb(capsule(q, V(0.24, 0.17, -0.04 + 0.1 * leg), foot, 0.03), 1);
        }
        limb(capsule(q, V(0.09, 0.3, -0.12), V(0.09, 0.38, -0.14), 0.035), 2); // eyes on stalks
        best
    }
    fn bounds(&self) -> (V, V) { (V(-0.6, 0.0, -0.42), V(0.6, 0.46, 0.3)) }
    fn paint(&self, part: u8, _p: V) -> Rgb { [[215.0, 75.0, 45.0], [240.0, 120.0, 70.0], [245.0, 245.0, 240.0]][part as usize % 3] }
    fn marks(&self) -> &[(V, u8, Rgb)] { CRAB_MARKS }
}

// ---------- visitors ----------
// Things that pass through once in a long while: a submarine, a whale far off (a very big fish
// species), and a sea serpent. They cross from one side to the other and are gone.

pub struct SubShape;
pub const PORTHOLE: Rgb = [150.0, 235.0, 255.0];
pub const SUB_MARKS: &[(V, u8, Rgb)] = &[
    (V(0.65, 0.05, -0.41), b'o', PORTHOLE), (V(0.05, 0.05, -0.41), b'o', PORTHOLE), (V(-0.55, 0.05, -0.41), b'o', PORTHOLE),
    (V(0.65, 0.05, 0.41), b'o', PORTHOLE), (V(0.05, 0.05, 0.41), b'o', PORTHOLE), (V(-0.55, 0.05, 0.41), b'o', PORTHOLE),
];

impl Shape for SubShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let mut best = ((p.0 - p.0.clamp(-1.1, 1.1)).hypot(p.1).hypot(p.2) - 0.42, 0u8); // the hull: a capsule
        let mut part = |d: f32| if d < best.0 { best = (d, 1); };
        let (tx, ty, tz) = ((p.0 - 0.15).abs() - 0.3, (p.1 - 0.55).abs() - 0.22, p.2.abs() - 0.16);
        part(tx.max(0.0).hypot(ty.max(0.0)).hypot(tz.max(0.0)) + tx.max(ty).max(tz).min(0.0) - 0.04); // the tower
        part(((p.0 - 0.3).hypot(p.2) - 0.035).max(p.1 - 1.15).max(0.7 - p.1)); // periscope, and its eyepiece
        part(((p.1 - 1.12).hypot(p.2) - 0.035).max(p.0 - 0.52).max(0.3 - p.0));
        // tail fins: one upright, one level
        part(((p.0 + 1.35).abs() - 0.15).max((p.1.abs() - 0.5).max(p.2.abs() - 0.03).min((p.2.abs() - 0.5).max(p.1.abs() - 0.03))));
        best
    }
    fn bounds(&self) -> (V, V) { (V(-1.6, -0.55, -0.55), V(1.6, 1.2, 0.55)) }
    fn paint(&self, part: u8, _p: V) -> Rgb { if part == 0 { [245.0, 205.0, 40.0] } else { [215.0, 165.0, 30.0] } }
    fn marks(&self) -> &[(V, u8, Rgb)] { SUB_MARKS }
}

pub struct SerpentShape { pub t: f32 }
pub const SERPENT_MARKS: &[(V, u8, Rgb)] = &[(V(3.3, 0.08, 0.2), b'o', [255.0, 240.0, 120.0]), (V(3.3, 0.08, -0.2), b'o', [255.0, 240.0, 120.0])];

impl SerpentShape {
    // the humps travel down the body; the head stays level so it can look where it is going
    pub fn spine(&self, x: f32) -> f32 { 0.45 * smooth(3.0, 1.8, x) * (1.6 * x - 3.0 * self.t).sin() }
}

impl Shape for SerpentShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let x = p.0.clamp(-3.0, 3.0);
        let body = (p.0 - x).hypot(p.1 - self.spine(x)).hypot(p.2) - 0.24 * smooth(-3.3, -1.0, x);
        (body.min(ell(p.0 - 3.15, p.1, p.2, 0.42, 0.24, 0.26)) * 0.7, 0) // the humps bend space, so step short
    }
    fn bounds(&self) -> (V, V) { (V(-3.1, -0.8, -0.5), V(3.6, 0.8, 0.5)) }
    fn paint(&self, _part: u8, p: V) -> Rgb {
        let skin = mix3([190.0, 220.0, 150.0], [60.0, 150.0, 90.0], smooth(-0.1, 0.08, p.1 - self.spine(p.0.clamp(-3.0, 3.0))));
        if (p.0 * 7.0).sin() > 0.75 { scale(skin, 0.6) } else { skin } // dark rings
    }
    fn marks(&self) -> &[(V, u8, Rgb)] { SERPENT_MARKS }
}

// Two that only turn up in a tank that has been left running a long while.

pub struct DuckShape; // a rubber duck, bobbing along near the top
pub const DUCK_MARKS: &[(V, u8, Rgb)] = &[(V(0.52, 0.62, 0.24), b'o', [30.0, 30.0, 40.0]), (V(0.52, 0.62, -0.24), b'o', [30.0, 30.0, 40.0])];

impl Shape for DuckShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let body = ell(p.0, p.1, p.2, 0.62, 0.38, 0.45).min(ell(p.0 + 0.5, p.1 - 0.22, p.2, 0.26, 0.2, 0.22)); // with its tail turned up
        let head = (p.0 - 0.4).hypot(p.1 - 0.55).hypot(p.2) - 0.3;
        let beak = ell(p.0 - 0.72, p.1 - 0.5, p.2, 0.17, 0.07, 0.15);
        if beak < body.min(head) { (beak, 1) } else { (body.min(head), 0) }
    }
    fn bounds(&self) -> (V, V) { (V(-0.8, -0.42, -0.5), V(0.92, 0.9, 0.5)) }
    fn paint(&self, part: u8, _p: V) -> Rgb { if part == 0 { [255.0, 215.0, 50.0] } else { [255.0, 130.0, 40.0] } }
    fn marks(&self) -> &[(V, u8, Rgb)] { DUCK_MARKS }
}

pub struct SaucerShape { pub t: f32 }

impl Shape for SaucerShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let (disc, dome) = (ell(p.0, p.1, p.2, 1.0, 0.26, 1.0), ell(p.0, p.1 - 0.16, p.2, 0.42, 0.36, 0.42));
        if dome < disc { (dome, 1) } else { (disc * 0.8, 0) } // the disc is very flat, so step short
    }
    fn bounds(&self) -> (V, V) { (V(-1.05, -0.3, -1.05), V(1.05, 0.56, 1.05)) }
    fn paint(&self, part: u8, p: V) -> Rgb {
        if part == 1 { return [150.0, 255.0, 190.0]; } // the glass on top
        if p.0.hypot(p.2) < 0.72 { return [205.0, 212.0, 228.0]; }
        // lamps chase each other round the rim
        let n = (p.2.atan2(p.0) * 6.0 / std::f32::consts::PI + self.t * 3.0).floor() as i32;
        if n.rem_euclid(2) == 1 { [130.0, 138.0, 158.0] } else { [[255.0, 90.0, 90.0], [255.0, 230.0, 90.0], [110.0, 230.0, 255.0]][n.rem_euclid(6) as usize / 2] }
    }
}

pub struct GhostShape(pub JellyShape); // what comes out of the chest: pale, trailing, with two dark eyes
pub const GHOST_MARKS: &[(V, u8, Rgb)] = &[(V(0.2, 0.12, -0.48), b'o', [30.0, 30.0, 55.0]), (V(-0.2, 0.12, -0.48), b'o', [30.0, 30.0, 55.0])];

impl Shape for GhostShape {
    fn sdf(&self, p: V) -> (f32, u8) { self.0.sdf(p) }
    fn bounds(&self) -> (V, V) { self.0.bounds() }
    fn paint(&self, part: u8, p: V) -> Rgb { self.0.paint(part, p) }
    fn marks(&self) -> &[(V, u8, Rgb)] { GHOST_MARKS }
}

pub struct DiverShape { pub t: f32 } // in an old brass helmet, kicking along
pub const DIVER_MARKS: &[(V, u8, Rgb)] = &[(V(0.97, 0.05, 0.0), b'o', PORTHOLE), (V(0.75, 0.05, 0.27), b'o', PORTHOLE), (V(0.75, 0.05, -0.27), b'o', PORTHOLE)];

impl Shape for DiverShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let mut best = (capsule(p, V(-0.3, 0.0, 0.0), V(0.4, 0.0, 0.0), 0.22), 0u8); // the suit
        let mut part = |d: f32, k: u8| if d < best.0 { best = (d, k); };
        part((p.0 - 0.72).hypot(p.1 - 0.05).hypot(p.2) - 0.27, 1); // the helmet
        part(capsule(p, V(-0.2, 0.27, 0.0), V(0.3, 0.27, 0.0), 0.11), 2); // air on its back
        for side in [-1.0f32, 1.0] {
            let kick = 0.3 * (self.t * 4.0).sin() * side;
            part(capsule(p, V(0.3, -0.05, 0.26 * side), V(-0.15, -0.2, 0.32 * side), 0.08), 0); // arms held back
            part(capsule(p, V(-0.3, 0.0, 0.12 * side), V(-1.0, kick, 0.12 * side), 0.1), 0);
            part(ell(p.0 + 1.25, p.1 - kick * 1.3, p.2 - 0.12 * side, 0.3, 0.04, 0.14), 2); // flippers
        }
        best
    }
    fn bounds(&self) -> (V, V) { (V(-1.6, -0.5, -0.45), V(1.05, 0.5, 0.45)) }
    fn paint(&self, part: u8, _p: V) -> Rgb { [[225.0, 215.0, 190.0], [225.0, 165.0, 60.0], [90.0, 100.0, 120.0]][part as usize % 3] }
    fn marks(&self) -> &[(V, u8, Rgb)] { DIVER_MARKS }
}

pub struct BottleShape; // with a note rolled up inside

impl Shape for BottleShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let glass = capsule(p, V(-0.35, 0.0, 0.0), V(0.2, 0.0, 0.0), 0.2).min(capsule(p, V(0.2, 0.0, 0.0), V(0.6, 0.0, 0.0), 0.08));
        let cork = capsule(p, V(0.62, 0.0, 0.0), V(0.72, 0.0, 0.0), 0.075);
        if cork < glass { (cork, 1) } else { (glass, 0) }
    }
    fn bounds(&self) -> (V, V) { (V(-0.6, -0.25, -0.25), V(0.85, 0.25, 0.25)) }
    fn paint(&self, part: u8, p: V) -> Rgb {
        if part == 1 { [170.0, 120.0, 70.0] } else if (p.0 + 0.08).abs() < 0.2 { [245.0, 235.0, 200.0] } else { [120.0, 215.0, 170.0] } // the note shows through the middle
    }
}

pub struct SnailShape;
pub const SNAIL_MARKS: &[(V, u8, Rgb)] = &[(V(0.0, 0.32, 0.31), b'@', [120.0, 70.0, 40.0])]; // the whorl of its shell

impl Shape for SnailShape {
    fn sdf(&self, p: V) -> (f32, u8) {
        let foot = capsule(p, V(-0.4, 0.08, 0.0), V(0.5, 0.08, 0.0), 0.1)
            .min(capsule(p, V(0.48, 0.12, 0.07), V(0.6, 0.36, 0.1), 0.03)).min(capsule(p, V(0.48, 0.12, -0.07), V(0.6, 0.36, -0.1), 0.03)); // and two eye stalks
        let shell = (p.0 + 0.02).hypot(p.1 - 0.34).hypot(p.2) - 0.3;
        if shell < foot { (shell, 1) } else { (foot, 0) }
    }
    fn bounds(&self) -> (V, V) { (V(-0.55, 0.0, -0.35), V(0.68, 0.68, 0.35)) }
    fn paint(&self, part: u8, _p: V) -> Rgb { if part == 1 { [215.0, 150.0, 90.0] } else { [230.0, 215.0, 170.0] } }
    fn marks(&self) -> &[(V, u8, Rgb)] { SNAIL_MARKS }
}

pub struct Visitor { pub kind: usize, pub pos: V, pub dir: f32, pub age: f32, pub calf: bool } // kind: 0 submarine, 1 whale, 2 serpent, 3 a drift of jellyfish, 4 rubber duck, 5 flying saucer, 6 diver, 7 message in a bottle, 8 anglerfish. calf: the whale or the saucer has company
pub const VISITOR_DEPTH: [f32; 9] = [11.0, 20.0, 16.0, 10.0, 8.0, 9.0, 9.0, 7.5, 9.0];
pub const VISITOR_SPEED: [f32; 9] = [0.9, 1.5, 1.3, 0.55, 0.45, 1.1, 0.6, 0.3, 0.5];
pub const VISITOR_LENGTH: [f32; 9] = [4.0, 10.0, 7.0, 5.0, 2.0, 6.0, 2.5, 1.5, 3.0];

// How much of night it is, 0 to 1, by the clock on the wall: dark from ten at night, light again by seven.
// The local hour comes from the C library that std already links, so this is still no dependency.
#[repr(C)]
struct Tm { sec: i32, min: i32, hour: i32, mday: i32, mon: i32, year: i32, wday: i32, yday: i32, isdst: i32, gmtoff: i64, zone: *const u8 }
unsafe extern "C" { fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm; }
pub fn night() -> f32 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let mut tm = Tm { sec: 0, min: 0, hour: 12, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
    unsafe { localtime_r(&now, &mut tm); }
    let h = tm.hour as f32 + tm.min as f32 / 60.0;
    if h < 12.0 { 1.0 - smooth(5.0, 7.0, h) } else { smooth(20.0, 22.0, h) }
}

// The month, 1 to 12, from the clock (UTC). Some things only happen at certain times of year.
pub fn month() -> u32 {
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0) as i64 + 719468;
    let doe = days.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mp = (5 * (doe - (365 * yoe + yoe / 4 - yoe / 100)) + 2) / 153;
    (if mp < 10 { mp + 3 } else { mp - 9 }) as u32
}

#[cfg(test)]
mod tests {
    #[test]
    fn night_is_a_share() {
        assert!((0.0..=1.0).contains(&super::night()));
    }

    #[test]
    fn month_is_a_month() {
        assert!((1..=12).contains(&super::month()));
    }
}
