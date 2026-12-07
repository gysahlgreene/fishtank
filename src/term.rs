// Putting the terminal into, and back out of, full-screen raw mode. No dependencies: std already
// links libc, so the few calls needed are declared by hand.

use std::io::Write;

pub type Termios = [u64; 16]; // opaque and larger than the real struct on macOS and Linux
unsafe extern "C" {
    fn tcgetattr(fd: i32, t: *mut Termios) -> i32;
    fn tcsetattr(fd: i32, action: i32, t: *const Termios) -> i32;
    fn cfmakeraw(t: *mut Termios);
    fn ioctl(fd: i32, request: std::ffi::c_ulong, ...) -> i32;
}

pub struct Term { pub saved: Termios }

impl Term {
    pub fn enter() -> Option<Term> {
        let mut saved: Termios = [0; 16];
        if unsafe { tcgetattr(0, &mut saved) } != 0 { return None; }
        let mut raw = saved;
        unsafe { cfmakeraw(&mut raw); tcsetattr(0, 0, &raw); }
        print!("\x1b[?1049h\x1b[?25l");
        Some(Term { saved })
    }
}

// Runs on a normal exit and on a panic, so the terminal is never left raw.
impl Drop for Term {
    fn drop(&mut self) {
        unsafe { tcsetattr(0, 0, &self.saved); }
        print!("\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = std::io::stdout().flush();
    }
}

pub fn term_size() -> (usize, usize) {
    let mut ws = [0u16; 4];
    let request = if cfg!(target_os = "macos") { 0x40087468 } else { 0x5413 }; // TIOCGWINSZ
    if unsafe { ioctl(1, request, ws.as_mut_ptr()) } == 0 && ws[0] > 0 && ws[1] > 0 { (ws[1] as usize, ws[0] as usize) } else { (80, 24) }
}
