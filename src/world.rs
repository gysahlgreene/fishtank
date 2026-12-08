// The tank: what is in it, how it all moves from one moment to the next, and drawing a frame of it.

use crate::creatures::*;
use crate::draw::*;
use crate::frame::*;
use crate::geom::*;
use crate::scenery::*;
use std::f32::consts::PI;

pub struct Bubble { pub pos: V, pub age: f32, pub seed: f32 }
pub struct Decor { pub kind: u8, pub at: V, pub yaw: f32, pub size: f32, pub col: Rgb, pub seed: f32 } // something standing on the sand
pub struct Crab { pub x: f32, pub z: f32, pub to: f32, pub pause: f32, pub step: f32 } // to: where along the sand it is heading

pub struct World {
    pub w: usize, pub h: usize, pub t: f32, pub spread: f32,
    pub fish: Vec<Fish>, pub jellies: Vec<Jelly>, pub kelp: Vec<Kelp>, pub bubbles: Vec<Bubble>, pub pebbles: Vec<(V, u8)>,
    pub castle_at: Option<V>, pub rng: Rng,
    pub chest_at: Option<V>, pub chest_open: f32, pub chest_timer: f32,
    pub visitor: Option<Visitor>, pub next_event: f32, pub egg: Option<usize>, // egg: which surprise comes next, if chosen
    pub decor: Vec<Decor>, pub cache: Vec<Option<Blit>>, pub frame: usize, // cache: the last drawing of each thing in decor
    pub crabs: Vec<Crab>,
    pub flakes: Vec<V>, pub feeding: Option<(f32, f32)>, pub eaten: usize, // feeding: seconds of food still to fall, and where along the tank
    pub solo: usize, pub festive: bool, // solo: how many of the first fish swim alone. festive: it is December
}

// Somewhere to swim to. The tank is wider than the view, so fish wander off the sides and come back.
// `spread` is how far the view reaches sideways per unit of depth, which depends on the window's shape.
pub fn roam(rng: &mut Rng, near: f32, far: f32, spread: f32) -> V {
    let z = rng.range(near, far);
    V(rng.range(-1.0, 1.0) * (spread * z + 1.5), rng.range(-1.5, 0.6 * z - 1.0), z)
}

impl World {
    pub fn new(w: usize, h: usize, seed: u32) -> World {
        let mut rng = Rng(seed | 1);
        let spread = w as f32 / (2.0 * h as f32) / FOC;
        let k = (w * h) as f32 / 11780.0; // how full to make the tank: 1 at 190x62
        let mut fish = Vec::new();
        let add = |rng: &mut Rng, sp: usize, pos: V, leader: Option<usize>, offset: V, fish: &mut Vec<Fish>| {
            let size = match sp { TURTLE => (0.9, 1.2), RAY => (0.8, 1.1), _ => SPECIES[sp].size };
            fish.push(Fish { sp, size: rng.range(size.0, size.1), pos, yaw: rng.range(-PI, PI), pitch: 0.0, yaw_rate: 0.0, speed: 0.7, cruise: 0.8, phase: rng.range(0.0, 6.0), target: pos, timer: 0.0, leader, offset, peek: 0.0 });
        };
        let (solo, first) = ((9.0 * k).clamp(3.0, 16.0) as usize, (rng.f() * SOLITARY as f32) as usize); // a different mix each run
        for n in 0..solo {
            let at = roam(&mut rng, 5.0, 14.0, spread);
            add(&mut rng, (first + n) % SOLITARY, at, None, V(0.0, 0.0, 0.0), &mut fish);
        }
        if k > 0.5 { let at = roam(&mut rng, 8.0, 13.0, spread); add(&mut rng, SHARK, at, None, V(0.0, 0.0, 0.0), &mut fish); }
        if k > 0.4 { let at = roam(&mut rng, 6.0, 12.0, spread); add(&mut rng, TURTLE, at, None, V(0.0, 0.0, 0.0), &mut fish); }
        if k > 0.6 { let at = roam(&mut rng, 6.0, 12.0, spread); add(&mut rng, RAY, at, None, V(0.0, 0.0, 0.0), &mut fish); }
        for n in 0..(2.0 * k).clamp(1.0, 3.0) as usize {
            // a school: one leader, the rest keep their place beside it
            let (sp, at, lead) = (SHARK + 1 + (first + n) % SCHOOLS, roam(&mut rng, 5.0, 12.0, spread), fish.len());
            add(&mut rng, sp, at, None, V(0.0, 0.0, 0.0), &mut fish);
            for _ in 0..6 {
                let off = V(rng.range(-1.3, 1.3), rng.range(-0.6, 0.6), rng.range(-0.8, 0.8));
                add(&mut rng, sp, at + off, Some(lead), off, &mut fish);
            }
        }
        let jellies = (0..(2.0 * k).clamp(1.0, 3.0) as usize).map(|_| Jelly { pos: roam(&mut rng, 6.0, 12.0, spread), seed: rng.range(0.0, 6.28), col: [[255.0, 150.0, 210.0], [190.0, 160.0, 255.0], [150.0, 230.0, 255.0]][(rng.f() * 3.0) as usize % 3] }).collect();
        let kelp = (0..w / 22).map(|_| {
            let z = rng.range(6.5, 14.0);
            let at = V(rng.range(-1.0, 1.0) * (spread * z + 0.5), FLOOR, z);
            let blades = (0..rng.range(3.0, 6.0) as usize).map(|_| Blade { dx: rng.range(-0.45, 0.45), dz: rng.range(-0.25, 0.25), len: rng.range(0.9, 2.8), width: rng.range(0.13, 0.2), seed: rng.range(0.0, 6.28) }).collect();
            Kelp { at, blades }
        }).collect();
        let pebbles = (0..(110.0 * k) as usize).map(|n| {
            let z = 6.0 + 10.0 * rng.f().powi(2);
            (V(rng.range(-1.0, 1.0) * (spread * z + 0.5), FLOOR, z), b".,.:.o.*"[n % 8])
        }).collect();
        let castle_at = (w >= 60 && h >= 24).then_some(V(spread * 7.5 - 2.3, FLOOR, 7.5)); // whole, toward the right
        let chest_at = (w >= 60 && h >= 24).then_some(V(-0.45 * spread * 8.5, FLOOR, 8.5));
        let mut decor: Vec<Decor> = Vec::new();
        let stand = |kind: u8, at: V, yaw: f32, size: f32| Decor { kind, at, yaw, size, col: [0.0; 3], seed: 0.0 };
        decor.extend(castle_at.map(|c| stand(CASTLE, c, 0.4, 1.0))); // turned a little, so two of its faces show
        decor.extend(chest_at.map(|c| stand(CHEST, c, -0.35, 0.9)));
        // rocks and corals, kept clear of each other and of the castle and chest
        const CORAL: [Rgb; 5] = [[240.0, 110.0, 130.0], [255.0, 150.0, 70.0], [170.0, 100.0, 220.0], [245.0, 200.0, 60.0], [110.0, 190.0, 150.0]];
        for n in 0..(8.0 * k).clamp(3.0, 14.0) as usize {
            for _attempt in 0..20 {
                let z = rng.range(6.8, 13.0);
                let at = V(rng.range(-1.0, 1.0) * spread * z, FLOOR, z);
                if decor.iter().all(|d| (d.at.0 - at.0).hypot(d.at.2 - at.2) > if d.kind == CASTLE { 2.6 } else { 1.3 }) {
                    let kind = [ROCK, BRANCH, BRAIN, TUBES, FAN, ROCK, BRANCH, TUBES][n % 8];
                    decor.push(Decor { kind, at, yaw: rng.range(-0.5, 0.5), size: rng.range(0.7, 1.2), col: CORAL[(rng.f() * 5.0) as usize % 5], seed: rng.range(0.0, 6.28) });
                    break;
                }
            }
        }
        let crabs = (0..if k > 0.5 { 2 } else { 1 }).map(|_| {
            let z = rng.range(6.5, 7.4); // near the front, where the sand is in view
            let x = rng.range(-0.8, 0.8) * spread * z;
            Crab { x, z, to: x, pause: rng.range(0.0, 3.0), step: 0.0 }
        }).collect();
        World { w, h, t: 0.0, spread, fish, jellies, kelp, bubbles: vec![], pebbles, castle_at,
            chest_at, chest_open: 0.0, chest_timer: rng.range(12.0, 30.0), cache: decor.iter().map(|_| None).collect(), decor, frame: 0, crabs,
            visitor: None, next_event: rng.range(40.0, 90.0), egg: None, flakes: vec![], feeding: None, eaten: 0, solo, festive: month() == 12, rng }
    }

    pub fn cam(&self) -> Cam { Cam::new(V(0.6 * (self.t * 0.13).sin(), 0.1 * (self.t * 0.1).sin(), 0.0), self.w, self.h) } // a slow sway, so depth shows

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        let leaders: Vec<(V, f32)> = self.fish.iter().map(|f| (f.pos, f.speed)).collect();
        let shark = self.fish.iter().position(|f| f.sp == SHARK).map(|k| leaders[k].0);
        let castle = self.castle_at;
        for k in 0..self.fish.len() {
            let roll = (self.rng.f(), self.rng.range(0.0, 6.28));
            let f = &mut self.fish[k];
            f.timer -= dt;
            if f.peek > 0.0 {
                // coming up to the glass for a look: swim to a spot right in front, then turn and face you for a while
                f.peek -= dt;
                let gap = V(0.0, -0.1, 3.4) - f.pos;
                if f.peek > 4.5 && dot(gap, gap).sqrt() > 0.8 { (f.target, f.cruise) = (f.pos + gap, 1.0); } else { (f.target, f.cruise, f.peek) = (f.pos + V(0.0, 0.0, -2.0), 0.02, f.peek.min(4.5)); }
                f.timer = if f.peek > 0.0 { 1.0 } else { -1.0 }; // no wandering off until it is done
            }
            if f.leader.is_none() && f.peek <= 0.0 && f.sp < SHARK && !self.flakes.is_empty() {
                // feeding time: everyone makes for a flake of their own
                (f.target, f.cruise, f.timer) = (self.flakes[k % self.flakes.len()], 1.3, 1.0);
            }
            let mut to = f.target - f.pos;
            if let Some(l) = f.leader {
                // keep station on the leader, hurrying when left behind
                f.target = leaders[l].0 + f.offset;
                to = f.target - f.pos;
                f.cruise = leaders[l].1 * (0.9 + 0.5 * dot(to, to).sqrt().min(2.0));
            } else if dot(to, to).sqrt() < 0.9 * f.size || f.timer < 0.0 {
                // the shark often heads for another fish; everything else just wanders
                let prey = leaders[(self.rng.f() * leaders.len() as f32) as usize % leaders.len()].0;
                f.target = if f.sp != SHARK { roam(&mut self.rng, 5.0, 14.0, self.spread) } else if self.rng.f() < 0.6 { prey } else { roam(&mut self.rng, 8.0, 14.0, self.spread) };
                f.cruise = self.rng.range(0.6, 1.3) * if f.sp == TURTLE || f.sp == RAY { 0.5 } else { 1.0 };
                f.timer = self.rng.range(8.0, 20.0);
                to = f.target - f.pos;
            }
            let mut hurry = 1.0;
            if let Some(c) = castle {
                // swim round the castle, not through it
                let away = V(f.pos.0 - c.0, 0.0, f.pos.2 - c.2);
                if dot(away, away).sqrt() < 2.2 + f.size && f.pos.1 < c.1 + 3.2 { to = norm(away) * 3.0 + V(0.0, 1.5, 0.0); }
            }
            if let (Some(s), true) = (shark, f.sp != SHARK) {
                // and bolt when the shark gets close
                let away = f.pos - s;
                if dot(away, away).sqrt() < 2.4 { (to, hurry) = (norm(away) * 3.0, 2.0); }
            }
            let d = (to.2.atan2(to.0) - f.yaw + PI).rem_euclid(2.0 * PI) - PI;
            let agile = 1.1 / f.size.sqrt();
            f.yaw_rate += ((d * 1.5).clamp(-agile, agile) - f.yaw_rate) * (dt * 3.0).min(1.0);
            f.yaw += f.yaw_rate * dt;
            let want_pitch = (to.1 / (to.0.hypot(to.2) + 0.5)).atan().clamp(-0.35, 0.35);
            f.pitch += (want_pitch - f.pitch) * (dt * 1.5).min(1.0);
            // slower through a tight turn, and the tail beats in step with the speed
            f.speed += (f.cruise * hurry * (1.0 - 0.5 * (d.abs() / PI)) - f.speed) * (dt * hurry).min(1.0);
            let fwd = f.pose().f;
            f.pos = f.pos + fwd * (f.speed * dt);
            f.phase += dt * (2.0 + 6.0 * f.speed / f.size.sqrt());
            if f.size > 0.45 && roll.0 < dt * 0.03 { self.bubbles.push(Bubble { pos: f.pos + fwd * (0.9 * f.size), age: 0.0, seed: roll.1 }); }
        }
        for j in self.jellies.iter_mut() {
            j.pos.0 += 0.12 * dt * (j.seed * 7.0).sin();
            j.pos.1 += 0.18 * dt * (self.t * 0.25 + j.seed).sin();
        }
        // crabs scuttle a little way along the sand, stop for a while, then go somewhere else
        for c in self.crabs.iter_mut() {
            if c.pause > 0.0 { c.pause -= dt; continue; }
            if (c.to - c.x).abs() < 0.05 { (c.pause, c.to) = (self.rng.range(2.0, 7.0), self.rng.range(-0.9, 0.9) * self.spread * c.z); continue; }
            c.x += (c.to - c.x).signum() * 0.45 * dt;
            c.step += dt * 9.0;
        }
        // the chest opens by itself now and then and lets out a rush of bubbles
        if let Some(c) = self.chest_at {
            self.chest_timer -= dt;
            if self.chest_timer < 0.0 { self.chest_timer = self.rng.range(25.0, 50.0); }
            let want = if self.chest_timer < 5.0 { 1.0 } else { 0.0 }; // open for the last few seconds of each wait
            self.chest_open += (want - self.chest_open) * (dt * 2.5).min(1.0);
            if self.chest_open > 0.6 && self.rng.f() < dt * 10.0 {
                let b = Bubble { pos: c + V(self.rng.range(-0.3, 0.3), 0.45, self.rng.range(-0.15, 0.15)), age: 0.0, seed: self.rng.range(0.0, 6.28) };
                self.bubbles.push(b);
            }
        }
        // once in a long while something unusual happens
        self.next_event -= dt;
        if self.next_event < 0.0 && self.visitor.is_none() {
            self.next_event = self.rng.range(60.0, 160.0);
            let kind = self.egg.take().unwrap_or([0, 1, 2, 3, 5, 5, 6][(self.rng.f() * 7.0) as usize % 7]); // food comes round most often
            if kind == 5 {
                self.feeding = Some((7.0, self.rng.range(-0.5, 0.5) * self.spread * 8.0)); // a pinch of food is dropped in
            } else if kind == 4 {
                self.chest_timer = 5.0; // only when asked for: the chest opens right away
            } else if kind == 3 {
                let k = (self.rng.f() * self.solo as f32) as usize % self.solo.max(1);
                self.fish[k].peek = 14.0; // one fish comes to have a look at you
            } else {
                let dir = if self.rng.f() < 0.5 { 1.0 } else { -1.0 };
                let kind = if kind == 6 { 3 } else { kind }; // the jellyfish are the fourth kind of visitor
                let z = VISITOR_DEPTH[kind];
                self.visitor = Some(Visitor { kind, pos: V(-dir * (self.spread * z + VISITOR_LENGTH[kind]), self.rng.range(0.12, 0.28) * z, z), dir, age: 0.0, calf: self.rng.f() < 0.5 }); // farther off, so higher, to sit mid-window
            }
        }
        let mut gone = false;
        if let Some(v) = &mut self.visitor {
            v.age += dt;
            v.pos.0 += v.dir * VISITOR_SPEED[v.kind] * dt;
            if v.kind == 0 && self.rng.f() < dt * 6.0 { self.bubbles.push(Bubble { pos: v.pos - V(v.dir * 2.1, 0.0, 0.0), age: 0.0, seed: v.age }); }
            gone = v.pos.0 * v.dir > self.spread * v.pos.2 + VISITOR_LENGTH[v.kind] + 1.0;
        }
        if gone { self.visitor = None; }
        // food: flakes fall in at the top, drift down, and are gone when a fish reaches them or they touch the sand
        if let Some((left, x)) = self.feeding {
            if self.rng.f() < dt * 5.0 {
                let z = self.rng.range(6.5, 9.5);
                self.flakes.push(V(x + self.rng.range(-2.2, 2.2), 0.74 * z, z));
            }
            self.feeding = (left > dt).then_some((left - dt, x));
        }
        let t = self.t;
        for (n, f) in self.flakes.iter_mut().enumerate() { f.1 -= 0.4 * dt; f.0 += (t * 1.7 + n as f32).sin() * 0.2 * dt; }
        let before = self.flakes.len();
        let fish = &self.fish;
        self.flakes.retain(|&f| !fish.iter().any(|s| { let d = s.pos + s.pose().f * (0.6 * s.size) - f; dot(d, d).sqrt() < 0.3 + 0.3 * s.size }));
        self.eaten += before - self.flakes.len();
        self.flakes.retain(|f| f.1 > FLOOR);
        // an air stone beside the castle
        if let Some(c) = self.castle_at {
            if self.rng.f() < dt * 1.2 {
                let b = Bubble { pos: V(c.0 - 2.1 + self.rng.range(0.0, 0.15), FLOOR, c.2 - 0.3), age: 0.0, seed: self.rng.range(0.0, 6.28) };
                self.bubbles.push(b);
            }
        }
        for b in self.bubbles.iter_mut() {
            b.age += dt;
            b.pos.1 += 0.9 * dt;
            b.pos.0 += (b.age * 3.0 + b.seed).sin() * 0.15 * dt;
        }
        self.bubbles.retain(|b| b.pos.1 < 0.76 * b.pos.2); // gone once they are off the top of the view
    }

    pub fn render(&mut self, fr: &mut Frame) {
        self.frame += 1;
        let (w, h, t, paint) = (self.w as i32, self.h as i32, self.t, fr.paint);
        let cam = self.cam();
        let bands = 190.0 / (w as f32).max(60.0); // keeps the light bands the same share of a small window
        // each swimmer's shadow on the sand: the line of its body, how wide, and how high above the floor it is
        let shadows: Vec<(f32, f32, f32, f32, f32, f32)> = self.fish.iter().filter(|f| f.pos.1 - FLOOR < 4.0).map(|f| {
            let fwd = f.pose().f;
            (f.pos.0 - fwd.0 * 1.2 * f.size, f.pos.2 - fwd.2 * 1.2 * f.size, fwd.0 * 2.0 * f.size, fwd.2 * 2.0 * f.size, 0.45 * f.size + 0.1, f.pos.1 - FLOOR)
        }).collect();
        for j in 0..h {
            for i in 0..w {
                let (fi, fj) = (i as f32, j as f32);
                let (ch, mut fg) = (b' ', [0.0; 3]);
                let (mut mask, mut fill) = (0u8, false);
                // water: lighter near the top, with slanting bands of light that fade with depth
                let d = fj / h as f32;
                let c = mix3([14.0, 82.0, 118.0], [3.0, 16.0, 42.0], d.powf(0.7));
                let u = (fi + fj * 1.2) * bands;
                let ray = ((u * 0.045 + t * 0.12).sin() + 0.6 * (u * 0.11 - t * 0.07 + 2.0).sin() - 0.2).max(0.0);
                let add = (ray * (1.0 - d).powf(1.5) * 10.0).floor() * 2.0; // stepped, so runs of cells share a colour
                let mut bg = [c[0] + add * 0.4, c[1] + add * 0.9, c[2] + add];
                // the sand floor, running away into the dark, with sunlight shifting over it.
                // Two samples per cell, its top half and its bottom half, so the light moves smoothly.
                let far = if paint { bg } else { [10.0, 26.0, 44.0] };
                let sand = |row: f32| {
                    let rd = cam.ray(fi + 0.5, row);
                    if rd.1 > -0.005 { return None; }
                    let k = (FLOOR - cam.pos.1) / rd.1;
                    let (px, pz) = (cam.pos.0 + rd.0 * k, rd.2 * k);
                    let near = (-(pz - 6.0).max(0.0) * 0.12).exp();
                    if near < 0.14 { return None; } // too far to see: the floor ends here
                    let ripple = 0.5 + 0.5 * (pz * 2.2 + 1.5 * (px * 0.5).sin()).sin();
                    let mut dark = 0.0f32;
                    for &(ax, az, ex, ez, r, lift) in &shadows {
                        if (pz - az - ez * 0.5).abs() > 2.5 { continue; }
                        let u = (((px - ax) * ex + (pz - az) * ez) / (ex * ex + ez * ez).max(1e-6)).clamp(0.0, 1.0);
                        let d = (px - ax - ex * u).hypot(pz - az - ez * u);
                        dark = dark.max(smooth(r + 0.3 * lift, r * 0.3, d) * 0.55 / (1.0 + 0.4 * lift)); // higher up: wider and fainter
                    }
                    // in steps, so neighbouring cells share a colour and a slow change does not redraw every cell every frame
                    let lum = ((0.55 + 0.15 * ripple + 0.55 * caust(px * 0.8, pz * 0.8, t)) * (1.0 - dark) * 14.0).round() / 14.0;
                    Some((mix3(far, [168.0 * lum, 142.0 * lum, 96.0 * lum], (near * 12.0).round() / 12.0), near))
                };
                if let (top, Some((bottom, near))) = (sand(fj + 0.25), sand(fj + 0.75)) {
                    // toward its far edge the sand thins out into grains instead of stopping dead
                    let cover = (near - 0.14) / 0.12;
                    match top {
                        Some((top, _)) if cover >= 1.0 => (mask, fg, bg, fill) = (64, top, bottom, true),
                        _ => (mask, fg) = ((0..6).filter(|&s| hash(i * 2 + s % 2, j * 3 + s / 2) < cover).fold(0, |m, s| m | 1 << s), bottom),
                    }
                }
                fr.cells[(j * w + i) as usize] = Cell { ch, mask, fg, bg, fill };
            }
        }
        for &(at, ch) in &self.pebbles {
            if let Some((sx, sy, z)) = cam.project(at) {
                fr.glyph(sx as i32, sy as i32, ch, if ch == b'*' { [255.0, 120.0, 70.0] } else { [92.0, 76.0, 50.0] }, fog(z + 2.0));
            }
        }

        enum Body<'a> { Fish(Pose, FishShape), Turtle(Pose, TurtleShape), Ray(Pose, RayShape), Jelly(Pose, JellyShape), Kelp(Pose, KelpShape<'a>), Castle(Pose), Chest(Pose, ChestShape), Decor(Pose, DecorShape), Crab(Pose, CrabShape), Sub(Pose), Serpent(Pose, SerpentShape) }
        let mut bodies: Vec<Body> = self.fish.iter().map(|f| match f.sp {
            TURTLE => Body::Turtle(f.pose(), TurtleShape { flap: f.phase * 0.4 }),
            RAY => Body::Ray(f.pose(), RayShape { flap: f.phase * 0.5 }),
            _ => Body::Fish(f.pose(), f.shape(self.festive && f.sp == SHARK)), // in December the shark dresses up
        }).collect();
        let upright = |pos: V, yaw: f32, size: f32| { let (sy, cy) = yaw.sin_cos(); Pose { pos, f: V(cy, 0.0, sy), u: V(0.0, 1.0, 0.0), r: V(-sy, 0.0, cy), size } };
        bodies.extend(self.crabs.iter().map(|c| Body::Crab(upright(V(c.x, FLOOR, c.z), 0.0, 0.6), CrabShape { step: c.step, wave: t * 2.0 + c.z })));
        if let Some(v) = &self.visitor {
            let pose = Pose { pos: v.pos, f: V(v.dir, 0.0, 0.0), u: V(0.0, 1.0, 0.0), r: V(0.0, 0.0, v.dir), size: [1.4, 5.0, 1.6, 0.6][v.kind] };
            bodies.push(match v.kind {
                0 => Body::Sub(pose),
                1 => Body::Fish(pose, FishShape::new(&SPECIES[WHALE], v.age * 1.3, 0.0, v.dir > 0.0, false)),
                2 => Body::Serpent(pose, SerpentShape { t: v.age }),
                _ => Body::Jelly(pose, JellyShape { pulse: t * 2.2, t, seed: 0.0, col: [150.0, 230.0, 255.0] }),
            });
            if v.kind == 1 && v.calf {
                // a calf keeps close, a little behind and below
                bodies.push(Body::Fish(Pose { pos: v.pos + V(-v.dir * 4.5, -1.8, -1.5), size: 2.3, ..pose }, FishShape::new(&SPECIES[WHALE], v.age * 2.0, 0.0, v.dir > 0.0, false)));
            }
            if v.kind == 3 {
                // the rest of the drift, strung out behind the first, each bobbing in its own time
                const TINT: [Rgb; 3] = [[255.0, 150.0, 210.0], [190.0, 160.0, 255.0], [150.0, 230.0, 255.0]];
                for n in 1..9 {
                    let s = n as f32 * 2.4;
                    let at = v.pos + V(-v.dir * (0.9 * n as f32 + s.sin()), 1.6 * (s * 1.7).sin() + 0.25 * (t * 0.6 + s).sin(), 2.0 * (s * 2.3).sin());
                    bodies.push(Body::Jelly(Pose { pos: at, size: 0.45 + 0.2 * (s * 3.1).sin().abs(), ..pose }, JellyShape { pulse: t * 2.2 + s, t, seed: s, col: TINT[n % 3] }));
                }
            }
        }
        bodies.extend(self.kelp.iter().map(|k| Body::Kelp(Pose { pos: k.at, f: V(1.0, 0.0, 0.0), u: V(0.0, 1.0, 0.0), r: V(0.0, 0.0, 1.0), size: 1.0 }, KelpShape { blades: &k.blades, t })));
        bodies.extend(self.jellies.iter().map(|j| Body::Jelly(
            Pose { pos: j.pos, f: V(1.0, 0.0, 0.0), u: V(0.0, 1.0, 0.0), r: V(0.0, 0.0, 1.0), size: 0.8 },
            JellyShape { pulse: t * 2.2 + j.seed, t, seed: j.seed, col: j.col },
        )));
        // Things standing on the sand hardly change from one frame to the next (only the slow sway of the
        // view moves them), so each is redrawn every fourth frame, in turn, and its last drawing reused
        // in between. The chest is the exception while its lid is moving.
        let mut slots: Vec<Option<usize>> = bodies.iter().map(|_| None).collect(); // which cache entry a body refreshes
        for (i, d) in self.decor.iter().enumerate() {
            let lid_moving = d.kind == CHEST && self.chest_open > 0.01 && self.chest_open < 0.99;
            if self.cache[i].is_some() && !lid_moving && (self.frame + i) % 4 != 0 { continue; }
            let pose = upright(d.at, d.yaw, d.size);
            bodies.push(match d.kind { CASTLE => Body::Castle(pose), CHEST => Body::Chest(pose, ChestShape { open: self.chest_open }), _ => Body::Decor(pose, DecorShape { kind: d.kind, col: d.col, seed: d.seed }) });
            slots.push(Some(i));
        }
        let work: Vec<(Option<usize>, &Body)> = slots.into_iter().zip(&bodies).collect();
        let one = |&(slot, b): &(Option<usize>, &Body)| (slot, match b {
                    Body::Fish(p, sh) => draw(&cam, p, sh), Body::Turtle(p, sh) => draw(&cam, p, sh), Body::Ray(p, sh) => draw(&cam, p, sh), Body::Jelly(p, sh) => draw(&cam, p, sh),
                    Body::Kelp(p, sh) => draw(&cam, p, sh), Body::Castle(p) => draw(&cam, p, &CastleShape { t }), Body::Chest(p, sh) => draw(&cam, p, sh), Body::Decor(p, sh) => draw(&cam, p, sh),
                    Body::Crab(p, sh) => draw(&cam, p, sh), Body::Sub(p) => draw(&cam, p, &SubShape), Body::Serpent(p, sh) => draw(&cam, p, sh),
                });
        // One thread: it is the cheapest way to draw, and a slow machine gets fewer frames instead (see main).
        let drawn: Vec<(Option<usize>, Option<Blit>)> = work.iter().map(one).collect();
        let mut blits: Vec<Blit> = Vec::new();
        for (slot, blit) in drawn {
            match slot { Some(i) => self.cache[i] = blit, None => blits.extend(blit) }
        }

        // everything with a depth, drawn far to near so nearer things cover farther ones
        let mut order: Vec<(f32, u8, usize)> = Vec::new();
        order.extend(blits.iter().enumerate().map(|(k, b)| (b.z, 0, k)));
        order.extend(self.cache.iter().enumerate().filter_map(|(k, b)| b.as_ref().map(|b| (b.z, 1, k))));
        order.extend(self.bubbles.iter().enumerate().map(|(k, b)| (b.pos.2, 3, k)));
        order.extend(self.flakes.iter().enumerate().map(|(k, f)| (f.2, 4, k)));
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (z, kind, k) in order {
            let haze = fog(z) * if fr.paint { 1.0 } else { 0.7 }; // less haze when it has to stand out against a wallpaper
            match kind {
                0 => fr.blit(&blits[k], haze),
                1 => if let Some(b) = &self.cache[k] { fr.blit(b, haze) },
                4 => if let Some((sx, sy, _)) = cam.project(self.flakes[k]) { fr.bubble(sx, sy, 0.0, [[240.0, 170.0, 70.0], [215.0, 120.0, 60.0], [250.0, 215.0, 120.0]][k % 3], haze) }, // a flake of food
                _ => {
                    // a bubble is a small disc, a little bigger as it rises
                    let b = &self.bubbles[k];
                    let Some((sx, sy, z)) = cam.project(b.pos) else { continue };
                    let size = (0.035 + 0.02 * (b.seed * 7.0).sin().abs()) * (1.0 + 0.3 * (b.age / 4.0).min(1.0));
                    fr.bubble(sx, sy, size / z * FOC * 0.5 * h as f32, [190.0, 230.0, 250.0], haze);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 1.0 / 24.0;

    #[test]
    fn fish_stay_in_the_tank() {
        let mut world = World::new(215, 59, 7);
        for _ in 0..24 * 180 { world.step(TICK); }
        for f in &world.fish {
            let p = f.pos;
            assert!(p.0.is_finite() && p.1.is_finite() && p.2.is_finite(), "a fish went missing");
            assert!((1.0..22.0).contains(&p.2), "a fish is at depth {}", p.2);
            assert!(p.0.abs() < world.spread * p.2 + 10.0, "a fish is {} to the side at depth {}", p.0, p.2);
            assert!((FLOOR - 0.5..15.0).contains(&p.1), "a fish is at height {}", p.1);
        }
    }

    #[test]
    fn the_fish_eat_what_is_dropped_in() {
        let mut world = World::new(215, 59, 7);
        (world.egg, world.next_event) = (Some(5), 0.0);
        for _ in 0..24 * 5 { world.step(TICK); }
        assert!(!world.flakes.is_empty(), "no food fell");
        for _ in 0..24 * 60 { world.step(TICK); }
        assert!(world.eaten > 5, "only {} flakes were eaten", world.eaten);
        assert!(world.flakes.is_empty() && world.feeding.is_none(), "the food never ran out");
    }

    #[test]
    fn a_visitor_crosses_and_leaves() {
        let mut world = World::new(215, 59, 7);
        (world.egg, world.next_event) = (Some(0), 0.0);
        world.step(TICK);
        assert!(world.visitor.is_some(), "nothing turned up");
        let mut ticks = 0;
        while world.visitor.is_some() && ticks < 24 * 120 { world.step(TICK); ticks += 1; }
        assert!(world.visitor.is_none(), "it never left");
        assert!(world.next_event > 0.0, "the next one is not scheduled");
    }

    #[test]
    fn a_fish_comes_to_the_glass_then_goes() {
        let mut world = World::new(215, 59, 7);
        (world.egg, world.next_event) = (Some(3), 0.0);
        world.step(TICK);
        let k = world.fish.iter().position(|f| f.peek > 0.0).expect("no fish was chosen");
        // it arrives when it arrives, so count how long it spends up close and facing us
        let mut looking = 0;
        for _ in 0..24 * 16 {
            world.step(TICK);
            let f = &world.fish[k];
            if f.peek > 0.0 && f.pos.2 < 4.5 && f.yaw.sin() < -0.95 { looking += 1; }
        }
        assert!(looking >= 24 * 3, "it faced us up close for only {} s", looking as f32 * TICK);
        assert!(world.fish[k].peek <= 0.0, "it never went back to swimming");
    }

    #[test]
    fn the_chest_opens_and_shuts() {
        let mut world = World::new(215, 59, 7);
        let (mut widest, mut shut_again) = (0.0f32, false);
        for _ in 0..24 * 90 {
            world.step(TICK);
            widest = widest.max(world.chest_open);
            shut_again |= widest > 0.95 && world.chest_open < 0.05;
        }
        assert!(widest > 0.95, "it only opened to {widest}");
        assert!(shut_again, "it never shut");
    }
}
