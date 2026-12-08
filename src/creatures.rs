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
];
pub const SOLITARY: usize = 14; // species 0..14 swim alone
pub const SHARK: usize = 14;
pub const SCHOOLS: usize = 6; // the next six school
pub const WHALE: usize = 21;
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

pub struct Visitor { pub kind: usize, pub pos: V, pub dir: f32, pub age: f32, pub calf: bool } // kind: 0 submarine, 1 whale (sometimes with a calf), 2 serpent, 3 a drift of jellyfish
pub const VISITOR_DEPTH: [f32; 4] = [11.0, 20.0, 16.0, 10.0];
pub const VISITOR_SPEED: [f32; 4] = [0.9, 1.5, 1.3, 0.55];
pub const VISITOR_LENGTH: [f32; 4] = [4.0, 10.0, 7.0, 5.0];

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
    fn month_is_a_month() {
        assert!((1..=12).contains(&super::month()));
    }
}
