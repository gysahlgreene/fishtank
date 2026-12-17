// fishtank: a 3D aquarium for the terminal. Fish, a shark, a turtle, jellyfish, seaweed and a castle are
// real 3D bodies, drawn with mosaic block characters so their edges are crisp, over a sand floor with
// shifting light.
// No dependencies: std already links libc, so the few terminal calls are declared by hand.

mod creatures;
mod draw;
mod frame;
mod geom;
mod scenery;
mod term;
mod world;

use frame::Frame;
use geom::mix;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::{Duration, Instant};
use term::{Term, term_size};
use world::World;

static QUIT: AtomicBool = AtomicBool::new(false);
static KEY: AtomicU8 = AtomicU8::new(0);

// Being told to stop (terminal closed, kill) ends the loop, so the terminal is still put back.
unsafe extern "C" { fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize; }
extern "C" fn on_signal(_: i32) { QUIT.store(true, Ordering::Relaxed); }

const HELP: &str = "Fishtank in your terminal

  fishtank [--water] [--compat] [--day] [--fps N]

  --water    also paint the water and sand (the default leaves the window see-through)
  --compat   draw edges with quarter-cell blocks, for terminals that show boxes instead of fish
  --day      keep the lights on (after dark the tank dims, by your clock)
  --fps N    frames a second, 5 to 120 (default 24)
  --version  print the version

  while running:  q quit   w water on/off   s show the frame rate";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |name: &str| args.iter().any(|a| a == name);
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|k| args.get(k + 1)).and_then(|v| v.parse::<f32>().ok());
    if has("--help") || has("-h") { println!("{HELP}"); return; }
    if has("--version") || has("-V") { println!("fishtank {}", env!("CARGO_PKG_VERSION")); return; }
    let (paint, compat) = (has("--water"), has("--compat"));
    let egg = value("--egg").map(|k| k as usize % 18); // 0 submarine, 1 whale, 2 serpent, 3 a curious fish, 4 open the chest, 5 feeding time, 6 jellyfish drift, 7 rubber duck, 8 flying saucer, 9 three saucers, 10 diver, 11 message in a bottle, 12 a ghost from the chest, 13 anglerfish, 14 dolphins, 15 giant squid, 16 the eel looks out, 17 the octopus moves house
    // Dev aids: --date M-D and --moon 0..1 stand in for the calendar, and --night can take how dark (0.5 is dusk).
    let date: Option<(u32, u32)> = args.iter().position(|a| a == "--date").and_then(|k| args.get(k + 1)).and_then(|v| { let (m, d) = v.split_once('-')?; Some((m.parse().ok()?, d.parse().ok()?)) }).or(has("--festive").then_some((12, 25)));
    // by the clock and the calendar, unless told
    let dress = |world: &mut World| {
        let now = creatures::clock();
        world.night = if has("--night") { value("--night").unwrap_or(1.0) } else if has("--day") { 0.0 } else { creatures::night(now.hour) };
        world.moon = value("--moon").unwrap_or(now.moon);
        world.season = date.map_or(creatures::season(now.month, now.day, now.weekday), |(m, d)| creatures::season(m, d, 0));
    };
    let age = value("--age").unwrap_or(0.0) * 60.0; // pretend it has been running this many minutes already, to see what a long run brings
    if args.get(1).map(String::as_str) == Some("--html") {
        // Dev aid: one frame as an HTML page (--html seconds [cols rows]), to check the look outside a terminal.
        let num = |k: usize, d: f32| args.get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
        let (secs, w, h) = (num(2, 0.0), num(3, 190.0) as usize, num(4, 62.0) as usize);
        let mut world = World::new(w, h, 7);
        world.up = age as f64;
        dress(&mut world);
        if !has("--night") { world.night = 0.0; } // the same picture whatever time it is run
        world.egg = egg;
        if egg.is_some() { world.next_event = 0.0; }
        for _ in 0..(secs * 30.0) as usize { world.step(1.0 / 30.0); }
        let mut frame = Frame::new(w, h, paint, compat);
        world.render(&mut frame);
        print!("{}", frame.html());
        return;
    }
    if has("--bench") {
        // Dev aid: how long a frame takes to draw and how much it sends, with no terminal involved.
        let (w, h) = (value("--cols").unwrap_or(215.0) as usize, value("--rows").unwrap_or(59.0) as usize);
        let (mut world, mut frame, mut out, mut bytes) = (World::new(w, h, 7), Frame::new(w, h, paint, compat), Vec::new(), 0);
        let start = Instant::now();
        for _ in 0..300 { world.step(1.0 / 30.0); world.render(&mut frame); frame.ansi(&mut out); bytes += out.len(); }
        println!("{w}x{h}: {:.2} ms a frame, {} KB a frame", start.elapsed().as_secs_f32() * 1000.0 / 300.0, bytes / 300 / 1024);
        return;
    }

    let Some(_term) = Term::enter() else {
        eprintln!("fishtank needs to run in a terminal");
        std::process::exit(1);
    };
    for sig in [1, 2, 15] { unsafe { signal(sig, on_signal); } } // hangup, interrupt, terminate
    std::thread::spawn(|| {
        let mut b = [0u8; 1];
        // q, Esc or Ctrl-C stop it, and so does the input going away; other keys are passed on
        while std::io::stdin().read(&mut b).map(|n| n > 0).unwrap_or(false) && !matches!(b[0], b'q' | b'Q' | 27 | 3) { KEY.store(b[0], Ordering::Relaxed); }
        QUIT.store(true, Ordering::Relaxed);
    });

    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(7);
    let pace = Duration::from_secs_f32(1.0 / value("--fps").unwrap_or(24.0).clamp(5.0, 120.0));
    let mut world = World::new(1, 1, seed);
    world.up = age as f64;
    let mut frame = Frame::new(1, 1, paint, compat);
    let mut out = Vec::new();
    let (mut fps, mut last, mut stats) = (30.0f32, Instant::now(), false);
    while !QUIT.load(Ordering::Relaxed) {
        let start = Instant::now();
        let dt = (start - last).as_secs_f32().min(0.5); // a long gap (the machine slept) is not caught up on
        last = start;
        fps = mix(fps, 1.0 / dt.max(1e-3), 0.05);
        match KEY.swap(0, Ordering::Relaxed) {
            b's' => stats = !stats,
            b'w' => { frame.paint = !frame.paint; frame.shown.clear(); } // everything changes, so send it all again
            _ => {}
        }
        let (w, h) = term_size();
        if (w, h) != (frame.w, frame.h) {
            // a resize starts a fresh tank laid out for the new size
            frame = Frame::new(w, h, frame.paint, compat);
            let up = world.up; // the tank is new but it has been running just as long, which is what the rare visitors go by
            world = World::new(w, h, seed);
            world.up = up;
            world.egg = egg;
            if egg.is_some() { world.next_event = 0.0; }
        }
        dress(&mut world);
        // in steps of a tenth of a second at most, so a slow frame rate keeps everything at its real speed
        for k in 0..(dt / 0.1).ceil() as usize { world.step((dt - 0.1 * k as f32).min(0.1)); }
        world.render(&mut frame);
        if stats {
            // also what is passing through, and how long until the next thing, to check the surprises without guessing
            let passing = world.visitor.as_ref().map_or("nothing", |v| ["submarine", "whale", "serpent", "jellyfish", "duck", "saucer", "diver", "bottle", "anglerfish", "dolphins", "squid"][v.kind]);
            frame.label(&format!(" {w}x{h}  {} swimmers  {fps:.0} fps  running {:.0} min  passing: {passing}{}  next in {:.0}s ", world.fish.len() + world.jellies.len(), world.up / 60.0, if world.ghost.is_some() { " + ghost" } else { "" }, world.next_event.max(0.0)));
        }
        frame.ansi(&mut out);
        let mut so = std::io::stdout().lock();
        if so.write_all(&out).and_then(|_| so.flush()).is_err() { break; }
        drop(so);
        // Rest at least twice as long as the frame took, so a slow machine or a huge window lowers the
        // frame rate instead of using more than a third of one core.
        let took = start.elapsed();
        std::thread::sleep(pace.saturating_sub(took).max(took * 2));
    }
}
