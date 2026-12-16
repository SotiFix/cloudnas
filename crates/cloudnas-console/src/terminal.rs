//! Terminal ownership and bounded decoding of VT, Linux console and xterm input.
use cloudnas_console_engine::input::Key;
use rustix::{
    event::{poll, PollFd, PollFlags, Timespec},
    fs::{fstat, open, Mode, OFlags},
    io::Errno,
    termios::{self, OptionalActions, Termios},
};
use std::{
    io::{self, IsTerminal, Write},
    os::fd::{AsFd, OwnedFd},
    time::{Duration, Instant},
};

pub struct Terminal {
    saved: Option<Termios>,
    writer: OwnedFd,
    alternate: bool,
    graphics: bool,
}

impl Terminal {
    pub fn enter() -> io::Result<Self> {
        let input = io::stdin();
        let output = io::stdout();
        if !input.is_terminal()
            || !output.is_terminal()
            || fstat(&input)?.st_rdev != fstat(&output)?.st_rdev
        {
            return Err(io::Error::other("stdin and stdout must share a terminal"));
        }
        if let Ok(foreground) = termios::tcgetpgrp(&input) {
            if foreground != rustix::process::getpgrp() {
                return Err(io::Error::other("terminal is in the background"));
            }
        }
        let writer = nonblocking_tty("/proc/self/fd/1", output)?;
        let saved = termios::tcgetattr(&input)?;
        let mut raw = saved.clone();
        raw.make_raw();
        termios::tcsetattr(&input, OptionalActions::Now, &raw)?;
        Ok(Self {
            saved: Some(saved),
            writer,
            alternate: false,
            graphics: false,
        })
    }

    pub fn enter_text(&mut self) -> io::Result<()> {
        self.alternate = true;
        self.write_frame(b"\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[2J\x1b[H")
    }

    pub fn write_frame(&self, bytes: &[u8]) -> io::Result<()> {
        write_all(&self.writer, bytes, Duration::from_secs(1))
    }

    pub fn enter_graphics(&mut self) -> io::Result<()> {
        framebuffer::Framebuffer::set_kd_mode(framebuffer::KdMode::Graphics)
            .map_err(io::Error::other)?;
        self.graphics = true;
        Ok(())
    }

    pub fn restore(&mut self) -> io::Result<()> {
        let mut result = Ok(());
        if self.graphics {
            result = framebuffer::Framebuffer::set_kd_mode(framebuffer::KdMode::Text)
                .map(|_| self.graphics = false)
                .map_err(io::Error::other);
        }
        if std::mem::take(&mut self.alternate) {
            result = result.and(write_all(
                &self.writer,
                b"\x1b[0m\x1b[?7h\x1b[2J\x1b[H\x1b[?25h\x1b[?1049l",
                Duration::from_millis(250),
            ));
        }
        if let Some(saved) = &self.saved {
            // Discard any remaining demo input before returning control to the shell.
            let _ = termios::tcflush(io::stdin(), termios::QueueSelector::IFlush);
            termios::tcsetattr(io::stdin(), OptionalActions::Now, saved)?;
            self.saved = None;
        }
        result
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

// A dup would share O_NONBLOCK with the caller's shell and possibly stdin.
fn nonblocking_tty(path: &str, source: impl AsFd) -> io::Result<OwnedFd> {
    let flags = OFlags::WRONLY | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK;
    let fd = open(path, flags, Mode::empty())?;
    if !termios::isatty(&fd) || fstat(&fd)?.st_rdev != fstat(source)?.st_rdev {
        return Err(io::Error::other("terminal identity changed"));
    }
    Ok(fd)
}

// A disconnected UART or stalled terminal must not strand the caller in raw mode.
fn write_all(fd: &OwnedFd, mut bytes: &[u8], idle: Duration) -> io::Result<()> {
    let mut progress = Instant::now();
    while !bytes.is_empty() {
        if progress.elapsed() >= idle {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "terminal stalled"));
        }
        match rustix::io::write(fd, bytes) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(n) => {
                bytes = &bytes[n..];
                progress = Instant::now();
            }
            Err(Errno::AGAIN) => {
                let mut fds = [PollFd::new(fd, PollFlags::OUT)];
                let timeout = Timespec {
                    tv_sec: 0,
                    tv_nsec: 50_000_000,
                };
                match poll(&mut fds, Some(&timeout)) {
                    Ok(_) | Err(Errno::INTR) => {}
                    Err(e) => return Err(e.into()),
                }
            }
            Err(Errno::INTR) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

/// Progress goes to the guest's serial log. Never overwrite a rendered
/// welcome dialog when a developer runs the preview with stderr on the same tty.
pub fn boot_progress(message: &str) {
    if let (Ok(log), Ok(screen)) = (fstat(io::stderr()), fstat(io::stdout())) {
        if log.st_rdev != screen.st_rdev {
            diagnostic(message);
        }
    }
}

/// stderr may share the stalled output terminal, including on the error path.
pub fn diagnostic(message: &str) {
    let err = io::stderr();
    if !err.is_terminal() {
        let _ = writeln!(err.lock(), "{message}");
    } else if let Ok(fd) = nonblocking_tty("/proc/self/fd/2", err) {
        let _ = write_all(
            &fd,
            format!("{message}\n").as_bytes(),
            Duration::from_millis(100),
        );
    }
}

fn serial_path(path: &str) -> bool {
    ["/dev/ttyS", "/dev/ttyUSB", "/dev/ttyAMA", "/dev/ttyACM"]
        .iter()
        .any(|prefix| {
            path.strip_prefix(prefix)
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
}

pub fn is_serial() -> bool {
    termios::ttyname(io::stdin(), Vec::new()).is_ok_and(|path| path.to_str().is_ok_and(serial_path))
}

/// Never open a display from SSH, a pseudoterminal, or an inactive VT.
pub fn on_active_vt() -> bool {
    if termios::tcgetpgrp(io::stdin()) != Ok(rustix::process::getpgrp()) {
        return false;
    }
    let Ok(tty) = termios::ttyname(io::stdin(), Vec::new()) else {
        return false;
    };
    let Ok(active) = std::fs::read_to_string("/sys/class/tty/tty0/active") else {
        return false;
    };
    let name = active.trim();
    name.strip_prefix("tty")
        .and_then(|n| n.parse::<u8>().ok())
        .is_some_and(|n| n > 0)
        && tty.as_bytes() == format!("/dev/{name}").as_bytes()
}

pub enum Input {
    Key(Key),
    Quit,
    Ignore,
}

#[derive(Default)]
pub struct Decoder {
    sequence: Vec<u8>,
}

impl Decoder {
    pub fn feed(&mut self, byte: u8) -> Input {
        use Key::*;
        if byte == 3 {
            return Input::Quit;
        }
        if self.sequence.is_empty() {
            return match byte {
                27 => {
                    self.sequence.push(byte);
                    Input::Ignore
                }
                b'\r' | b'\n' => Input::Key(Enter),
                b'\t' => Input::Key(Tab),
                _ => Input::Ignore,
            };
        }
        self.sequence.push(byte);
        let key = match self.sequence.as_slice() {
            b"\x1bOQ" | b"\x1b[[B" | b"\x1b[12~" => F2,
            b"\x1b[23~" => F11,
            b"\x1b[24~" => F12,
            b"\x1b[A" | b"\x1bOA" => Up,
            b"\x1b[B" | b"\x1bOB" => Down,
            b"\x1b[C" | b"\x1bOC" => Right,
            b"\x1b[D" | b"\x1bOD" => Left,
            b"\x1b[Z" => Tab,
            b"\x1bO" | b"\x1b[" | b"\x1b[[" | b"\x1b[1" | b"\x1b[12" | b"\x1b[2" | b"\x1b[23"
            | b"\x1b[24" => return Input::Ignore,
            _ => {
                self.sequence.clear();
                return Input::Ignore;
            }
        };
        self.sequence.clear();
        Input::Key(key)
    }

    fn timeout(&mut self) -> Input {
        let escape = self.sequence == [27];
        self.sequence.clear();
        if escape {
            Input::Key(Key::Escape)
        } else {
            Input::Ignore
        }
    }

    /// One byte per read avoids buffering an incomplete sequence across polls.
    /// A bounded wait permits signal handling even when the tty is idle.
    pub fn next(&mut self) -> io::Result<Input> {
        let input = io::stdin();
        let mut fds = [PollFd::new(&input, PollFlags::IN)];
        let ms = if self.sequence.is_empty() { 200 } else { 90 };
        let timeout = Timespec {
            tv_sec: 0,
            tv_nsec: ms * 1_000_000,
        };
        match poll(&mut fds, Some(&timeout)) {
            Ok(0) => return Ok(self.timeout()),
            Err(Errno::INTR) => return Ok(Input::Ignore),
            Err(err) => return Err(err.into()),
            _ => {}
        }
        let mut byte = [0u8; 1];
        match rustix::io::read(input, &mut byte) {
            Ok(0) => Ok(Input::Quit),
            Ok(_) => Ok(self.feed(byte[0])),
            Err(Errno::INTR) => Ok(Input::Ignore),
            Err(err) => Err(err.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_nodes_have_a_numeric_suffix() {
        for path in [
            "/dev/ttyS0",
            "/dev/ttyUSB12",
            "/dev/ttyAMA0",
            "/dev/ttyACM3",
        ] {
            assert!(serial_path(path));
        }
        for path in ["/dev/tty1", "/dev/ttyS", "/dev/ttyS1x", "/dev/pts/2"] {
            assert!(!serial_path(path));
        }
    }

    #[test]
    fn linux_and_serial_sequences_survive_fragmentation() {
        for (seq, key) in [
            ("\x1b[[B", Key::F2),
            ("\x1bOQ", Key::F2),
            ("\x1b[12~", Key::F2),
            ("\x1b[23~", Key::F11),
            ("\x1b[24~", Key::F12),
            ("\x1b[B", Key::Down),
            ("\x1bOA", Key::Up),
        ] {
            let mut decoder = Decoder::default();
            let keys: Vec<_> = seq
                .bytes()
                .filter_map(|b| match decoder.feed(b) {
                    Input::Key(key) => Some(key),
                    _ => None,
                })
                .collect();
            assert_eq!(keys, [key]);
        }
    }

    #[test]
    fn lone_escape_cancels_but_partial_or_modified_sequences_do_not() {
        let mut decoder = Decoder::default();
        decoder.feed(27);
        assert!(matches!(decoder.timeout(), Input::Key(Key::Escape)));
        for seq in ["\x1b[", "\x1b[1;3Q", "\x1b[24", "typed text"] {
            for b in seq.bytes() {
                assert!(matches!(decoder.feed(b), Input::Ignore));
            }
            assert!(matches!(decoder.timeout(), Input::Ignore));
        }
        decoder.feed(27);
        assert!(matches!(decoder.feed(3), Input::Quit));
    }
}
