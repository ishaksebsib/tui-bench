//! Runs a program in a pseudo-terminal and timestamps everything it writes.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

pub struct Chunk {
    /// Taken right after `read` returned, on a thread that does nothing else.
    pub at: Instant,
    pub bytes: Vec<u8>,
}

pub struct Pty {
    pub pid: libc::pid_t,
    pub spawned: Instant,
    pub output: Receiver<Chunk>,
    master: File,
}

/// Held while descriptors are open that a child started by another thread must not inherit.
static SPAWNING: Mutex<()> = Mutex::new(());

/// A made-up but fixed cell size in pixels, for programs that ask.
pub const CELL_PIXELS: (u16, u16) = (9, 18);

impl Pty {
    pub fn spawn(program: &Path, args: &[String], cols: u16, rows: u16) -> io::Result<Pty> {
        let _guard = SPAWNING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut size = winsize(cols, rows);
        let (mut master, mut slave) = (-1, -1);
        // SAFETY: all pointers are valid for the call; null means "no name" and "default modes".
        let result = unsafe {
            libc::openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null_mut(), &raw mut size)
        };
        if result != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: openpty just gave us these two descriptors and nobody else owns them.
        let (master, slave) = unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) };
        // SAFETY: setting a flag on a descriptor we own. The child must not inherit the master side.
        unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) };

        let mut command = Command::new(program);
        command
            .args(args)
            // The same small environment for every entry. Several variables change what libraries send.
            .env_clear()
            .env("TERM", "xterm-256color")
            .env("COLORTERM", "truecolor")
            .env("LANG", "en_US.UTF-8")
            .env("PATH", "/usr/bin:/bin")
            .stdin(Stdio::from(slave.try_clone()?))
            .stdout(Stdio::from(slave.try_clone()?))
            .stderr(Stdio::from(slave));
        if let Some(home) = std::env::var_os("HOME") {
            command.env("HOME", home);
        }
        // SAFETY: only async-signal-safe calls between fork and exec.
        unsafe {
            command.pre_exec(|| {
                // Become a session leader that owns this terminal, as in a real terminal window.
                if libc::setsid() == -1 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) == -1 {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let spawned = Instant::now();
        let child = command.spawn()?;
        // Closes our copies of the slave side, so reading ends when the program exits.
        drop(command);

        let master = File::from(master);
        let mut reader = master.try_clone()?;
        let (sender, output) = channel();
        std::thread::spawn(move || {
            let mut buffer = vec![0; 1 << 16];
            // Linux reports the end as an error, macOS as an empty read.
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                let chunk = Chunk { at: Instant::now(), bytes: buffer[..n].to_vec() };
                if sender.send(chunk).is_err() {
                    break;
                }
            }
        });
        Ok(Pty { pid: child.id() as libc::pid_t, spawned, output, master })
    }

    /// Writes input for the program. Returns the moment just before the write.
    pub fn write(&mut self, bytes: &[u8]) -> io::Result<Instant> {
        let at = Instant::now();
        self.master.write_all(bytes)?;
        Ok(at)
    }

    /// Changes the terminal's size, which signals the program. Returns the moment just before.
    pub fn resize(&mut self, cols: u16, rows: u16) -> io::Result<Instant> {
        let (size, at) = (winsize(cols, rows), Instant::now());
        // SAFETY: TIOCSWINSZ reads the winsize we pass.
        match unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ, &raw const size) } {
            0 => Ok(at),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

fn winsize(cols: u16, rows: u16) -> libc::winsize {
    libc::winsize { ws_row: rows, ws_col: cols, ws_xpixel: cols * CELL_PIXELS.0, ws_ypixel: rows * CELL_PIXELS.1 }
}
