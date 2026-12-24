//! The few terminal operations the baseline needs.

use std::io::{self, Read, Write};
use std::mem::ManuallyDrop;
use std::os::fd::FromRawFd;
use std::sync::atomic::{AtomicBool, Ordering};

use shared::Rgb;

/// Raw mode and the alternate screen, undone on drop.
pub struct Session {
    original: libc::termios,
}

impl Session {
    pub fn start() -> io::Result<Session> {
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
        write("\x1b[?1049h\x1b[?25l")?;
        Ok(Session { original })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = write("\x1b[?25h\x1b[?1049l");
        // SAFETY: restores the valid mode read at the start.
        unsafe { libc::tcsetattr(0, libc::TCSANOW, &self.original) };
    }
}

/// Sends a whole frame at once, around the line buffer of `Stdout`.
pub fn write(frame: &str) -> io::Result<()> {
    // SAFETY: descriptor 1 is open for the whole program, and ManuallyDrop never closes it.
    let mut out = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(1) });
    out.write_all(frame.as_bytes())
}

pub fn size() -> io::Result<(u16, u16)> {
    let mut size = libc::winsize { ws_row: 0, ws_col: 0, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: TIOCGWINSZ fills in the winsize we pass.
    match unsafe { libc::ioctl(1, libc::TIOCGWINSZ, &mut size) } {
        0 => Ok((size.ws_col, size.ws_row)),
        _ => Err(io::Error::last_os_error()),
    }
}

/// The escape code for a text colour. `None` is the terminal's default.
pub fn fg(color: Option<Rgb>) -> String {
    color.map_or("\x1b[39m".into(), |Rgb(r, g, b)| format!("\x1b[38;2;{r};{g};{b}m"))
}

/// The escape code for a background colour. `None` is the terminal's default.
pub fn bg(color: Option<Rgb>) -> String {
    color.map_or("\x1b[49m".into(), |Rgb(r, g, b)| format!("\x1b[48;2;{r};{g};{b}m"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Quit,
}

pub enum Input {
    Key(Key),
    Resize,
}

fn parse(bytes: &[u8]) -> impl Iterator<Item = Input> {
    let key = |byte: &u8| if *byte == CTRL_Q { Key::Quit } else { Key::Char(*byte as char) };
    bytes.iter().map(key).map(Input::Key)
}

const CTRL_Q: u8 = 0x11;

static RESIZED: AtomicBool = AtomicBool::new(false);

/// Blocks until something happens, and passes on everything that is waiting. Returns on Ctrl+Q.
pub fn on_inputs(mut handle: impl FnMut(&[Input]) -> io::Result<()>) -> io::Result<()> {
    extern "C" fn resized(_: libc::c_int) {
        RESIZED.store(true, Ordering::Relaxed);
    }
    // SAFETY: the handler only stores to an atomic.
    unsafe { libc::signal(libc::SIGWINCH, resized as *const () as libc::sighandler_t) };
    let mut buffer = [0; 4096];
    let mut keyboard = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
    loop {
        // SAFETY: the pointer is valid for one entry. A signal interrupts the wait.
        unsafe { libc::poll(&mut keyboard, 1, -1) };
        let mut inputs = Vec::new();
        if RESIZED.swap(false, Ordering::Relaxed) {
            inputs.push(Input::Resize);
        }
        if std::mem::take(&mut keyboard.revents) != 0 {
            // Not through `Stdin`, whose own buffer would hide waiting keys from poll.
            // SAFETY: descriptor 0 stays open, and ManuallyDrop never closes it.
            let n = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(0) }).read(&mut buffer)?;
            if n == 0 {
                return Ok(());
            }
            inputs.extend(parse(&buffer[..n]));
        }
        let quit = inputs.iter().any(|input| matches!(input, Input::Key(Key::Quit)));
        if !inputs.is_empty() && !quit {
            handle(&inputs)?;
        }
        if quit {
            return Ok(());
        }
    }
}

/// Like [`on_inputs`], with only the keys. All waiting keys arrive together.
pub fn on_batches(mut handle: impl FnMut(&[Key]) -> io::Result<()>) -> io::Result<()> {
    on_inputs(|inputs| {
        let keys: Vec<Key> =
            inputs.iter().filter_map(|i| if let Input::Key(key) = i { Some(*key) } else { None }).collect();
        handle(&keys)
    })
}

/// One call per key.
pub fn on_keys(mut handle: impl FnMut(Key) -> io::Result<()>) -> io::Result<()> {
    on_batches(|keys| keys.iter().try_for_each(|key| handle(*key)))
}
