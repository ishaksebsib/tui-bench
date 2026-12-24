//! The baseline: no library, only escape codes. It shows roughly how little work each
//! workload needs. It knows what changed, so it has nothing to lay out or compare.

mod dashboard;

use std::io::{self, Read, Write};

use shared::App;

/// Raw mode and the alternate screen, undone on drop.
struct Session {
    original: libc::termios,
}

impl Session {
    fn start() -> io::Result<Session> {
        let mut mode = std::mem::MaybeUninit::<libc::termios>::uninit();
        // SAFETY: tcgetattr fills the struct when it returns 0, and only then do we read it.
        let original = unsafe {
            if libc::tcgetattr(0, mode.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error());
            }
            mode.assume_init()
        };
        let mut raw = original;
        // SAFETY: both calls get a valid termios.
        unsafe {
            libc::cfmakeraw(&mut raw);
            if libc::tcsetattr(0, libc::TCSANOW, &raw) != 0 {
                return Err(io::Error::last_os_error());
            }
        }
        write(b"\x1b[?1049h\x1b[?25l")?;
        Ok(Session { original })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = write(b"\x1b[?25h\x1b[?1049l");
        // SAFETY: restores the valid mode read at the start.
        unsafe { libc::tcsetattr(0, libc::TCSANOW, &self.original) };
    }
}

/// Sends a whole frame at once.
fn write(bytes: &[u8]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(bytes)?;
    out.flush()
}

fn size() -> io::Result<(u16, u16)> {
    let mut size = libc::winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: TIOCGWINSZ fills in the winsize we pass.
    match unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut size) } {
        0 => Ok((size.ws_col, size.ws_row)),
        _ => Err(io::Error::last_os_error()),
    }
}

/// Blocks until keys arrive, and calls `step` once per step key. Returns on the quit key.
fn on_keys(mut step: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    let mut keys = [0; 1024];
    loop {
        let n = io::stdin().lock().read(&mut keys)?;
        if n == 0 {
            return Ok(());
        }
        for &key in &keys[..n] {
            match key as char {
                shared::KEY_STEP => step()?,
                shared::KEY_QUIT => return Ok(()),
                _ => {}
            }
        }
    }
}

fn main() -> io::Result<()> {
    let app = App::from_args();
    let _session = Session::start()?;
    match app {
        App::Dashboard => dashboard::run(),
    }
}
