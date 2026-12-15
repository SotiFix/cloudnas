#![cfg(target_os = "linux")]
//! UI-02. Each process owns a fresh pseudoterminal. No host display is opened.
use rustix::{
    event::{poll, PollFd, PollFlags, Timespec},
    process::{kill_process, Pid, Signal},
    pty::{grantpt, ioctl_tiocgptpeer, openpt, unlockpt, OpenptFlags},
    termios::{
        tcgetattr, tcsetattr, tcsetwinsize, LocalModes, OptionalActions, SpecialCodeIndex, Termios,
        Winsize,
    },
};
use std::{
    fs::File,
    io::{self, Read, Write},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const BINARY: &str = env!("CARGO_BIN_EXE_cloudnas-console");

struct Session {
    master: File,
    slave: File,
    original: Termios,
    child: Child,
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn size(file: &File, cols: u16, rows: u16) -> io::Result<()> {
    tcsetwinsize(
        file,
        Winsize {
            ws_col: cols,
            ws_row: rows,
            ws_xpixel: 0,
            ws_ypixel: 0,
        },
    )?;
    Ok(())
}

impl Session {
    fn new(mode: &str, cols: u16, rows: u16) -> io::Result<Self> {
        Self::start("--demo", mode, cols, rows)
    }

    fn start(action: &str, mode: &str, cols: u16, rows: u16) -> io::Result<Self> {
        let flags = OpenptFlags::RDWR | OpenptFlags::NOCTTY | OpenptFlags::CLOEXEC;
        let master = openpt(flags)?;
        grantpt(&master)?;
        unlockpt(&master)?;
        let slave = File::from(ioctl_tiocgptpeer(&master, flags)?);
        size(&slave, cols, rows)?;
        let mut original = tcgetattr(&slave)?;
        original.special_codes[SpecialCodeIndex::VMIN] = 3;
        original.special_codes[SpecialCodeIndex::VTIME] = 2;
        tcsetattr(&slave, OptionalActions::Now, &original)?;
        let log = if action == "--boot-preview" {
            Stdio::piped()
        } else {
            Stdio::from(slave.try_clone()?)
        };
        let child = Command::new(BINARY)
            .args([action, &format!("--backend={mode}")])
            .stdin(slave.try_clone()?)
            .stdout(slave.try_clone()?)
            .stderr(log)
            .spawn()?;
        Ok(Self {
            master: master.into(),
            slave,
            original,
            child,
        })
    }

    fn expect(&mut self, marker: &str) -> io::Result<String> {
        let mut data = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && data.len() < 256 * 1024 {
            let mut fds = [PollFd::new(&self.master, PollFlags::IN)];
            if poll(
                &mut fds,
                Some(&Timespec {
                    tv_sec: 0,
                    tv_nsec: 100_000_000,
                }),
            )? == 0
            {
                continue;
            }
            let mut buffer = [0; 4096];
            let n = self.master.read(&mut buffer)?;
            data.extend_from_slice(&buffer[..n]);
            if data
                .windows(marker.len())
                .any(|window| window == marker.as_bytes())
            {
                return Ok(String::from_utf8_lossy(&data).into_owned());
            }
        }
        Err(io::Error::other(format!(
            "missing {marker:?} after {} bytes",
            data.len()
        )))
    }

    fn signal(&self, signal: Signal) -> io::Result<()> {
        let pid = Pid::from_raw(self.child.id() as i32).unwrap();
        kill_process(pid, signal)?;
        Ok(())
    }

    fn check_restored(&mut self, success: bool) -> io::Result<()> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(status) = self.child.try_wait()? {
                assert_eq!(status.success(), success);
                break;
            }
            assert!(Instant::now() < deadline, "console did not exit");
            std::thread::sleep(Duration::from_millis(10));
        }
        let after = tcgetattr(&self.slave)?;
        assert_eq!(after.local_modes, self.original.local_modes);
        assert_eq!(after.input_modes, self.original.input_modes);
        assert_eq!(after.output_modes, self.original.output_modes);
        assert_eq!(after.control_modes, self.original.control_modes);
        // These are the two control characters affected by make_raw().
        for index in [SpecialCodeIndex::VMIN, SpecialCodeIndex::VTIME] {
            assert_eq!(
                after.special_codes[index],
                self.original.special_codes[index]
            );
        }
        Ok(())
    }
}

// BOOT-01, CN-004/007/009/015. Only Enter transitions to the existing demo.
#[test]
fn installer_preview_requires_enter_and_keeps_status_off_screen() -> io::Result<()> {
    let mut p = Session::start("--boot-preview", "tty", 80, 30)?;
    let welcome = p.expect("<Enter> Preview console")?;
    assert!(welcome.contains("Welcome to the CloudNAS Installer"));
    assert!(welcome.contains("Installation is disabled."));
    assert!(!welcome.contains("<F2>"));
    p.master.write_all(b"\x1bOQ\x1b[24~\r")?;
    let demo = p.expect("Ctrl-C exits")?;
    assert!(demo.contains("<F2>") && !demo.contains("BOOT-01"));
    p.master.write_all(b"\x03")?;
    p.check_restored(true)?;
    let log = io::read_to_string(p.child.stderr.take().unwrap())?;
    assert_eq!(
        log.lines().collect::<Vec<_>>(),
        [
            "CloudNAS console backend=tty",
            "CloudNAS BOOT-01 welcome ready",
            "CloudNAS BOOT-01 preview started",
        ]
    );
    Ok(())
}

#[test]
fn installer_preview_waits_for_room_and_esc_exits() -> io::Result<()> {
    let mut p = Session::start("--boot-preview", "serial", 40, 10)?;
    p.expect("Resize to 64x16 or larger. Ctrl-C exits.")?;
    size(&p.slave, 64, 16)?;
    p.signal(Signal::WINCH)?;
    let welcome = p.expect("<Enter> Preview console")?;
    assert!(welcome.contains("read-only development preview"));
    assert!(welcome.contains("<Esc> Exit"));
    p.master.write_all(b"\x1b")?;
    p.expect("\x1b[?1049l")?;
    p.check_restored(true)?;
    let log = io::read_to_string(p.child.stderr.take().unwrap())?;
    assert_eq!(log.matches("welcome ready").count(), 1);
    assert!(!log.contains("preview started"));
    Ok(())
}

#[test]
fn interactive_auto_fallback_and_exit() -> io::Result<()> {
    let mut p = Session::new("auto", 80, 25)?;
    let start = p.expect("Ctrl-C exits")?;
    assert!(start.contains("backend=tty") && start.contains("<F2>"));
    assert!(start.contains("\x1b[48;2;0;59;126m") && start.contains("\x1b[48;2;0;147;209m"));
    assert!(!tcgetattr(&p.slave)?
        .local_modes
        .intersects(LocalModes::ECHO | LocalModes::ICANON));
    p.master.write_all(b"\x1bOQ")?;
    let auth = p.expect("Ctrl-C exits")?;
    assert!(auth.contains("Authentication Required"));
    assert!(auth.contains("Do not type credentials"));
    assert!(!auth.contains("Administrator credentials required"));
    p.master.write_all(b"never-echo-this\r")?;
    let menu = p.expect("Ctrl-C exits")?;
    assert!(menu.contains("System Customization") && !menu.contains("never-echo-this"));
    p.master.write_all(b"\x1b")?;
    assert!(p.expect("Ctrl-C exits")?.contains("<F2>"));
    p.master.write_all(b"\x03")?;
    assert!(p.expect("\x1b[?1049l")?.contains("\x1b[?25h"));
    p.check_restored(true)
}

#[test]
fn resize_recovery_and_termination_signal() -> io::Result<()> {
    let mut p = Session::new("tty", 40, 10)?;
    p.expect("Resize to 64x16 or larger. Ctrl-C exits.")?;
    size(&p.slave, 80, 30)?;
    p.signal(Signal::WINCH)?;
    assert!(p.expect("Ctrl-C exits")?.contains("CloudNAS"));
    p.signal(Signal::TERM)?;
    p.expect("\x1b[?1049l")?;
    p.check_restored(true)
}

#[test]
fn serial_uses_basic_colors_and_default_geometry() -> io::Result<()> {
    let mut p = Session::new("serial", 0, 0)?;
    let screen = p.expect("Ctrl-C exits")?;
    assert!(screen.contains("\x1b[44m") && screen.contains("\x1b[46m"));
    assert!(screen.contains("<F12>") && !screen.contains("48;2;"));
    p.master.write_all(b"\x1b[24~")?;
    assert!(p
        .expect("Ctrl-C exits")?
        .contains("Authentication Required: Shut Down"));
    p.master.write_all(b"\r")?;
    let power = p.expect("Ctrl-C exits")?;
    assert!(power.contains("Power actions disabled in this demo."));
    p.master.write_all(b"\x1b[B")?;
    let selected = p.expect("Ctrl-C exits")?;
    assert!(selected.contains("Restart") && selected != power);
    p.master.write_all(b"\r\x1b")?;
    assert!(p.expect("Ctrl-C exits")?.contains("<F12>"));
    p.master.write_all(b"\x03")?;
    p.check_restored(true)
}

#[test]
fn stalled_terminal_still_restores_termios() -> io::Result<()> {
    // Do not drain the master. The first 240x100 frame exceeds Linux PTY capacity.
    let mut p = Session::new("tty", 240, 100)?;
    p.check_restored(false)?;
    p.expect("backend=tty")?;
    Ok(())
}

#[test]
fn explicit_graphics_refuses_pty_and_restores_raw_mode() -> io::Result<()> {
    for mode in ["drm", "fb"] {
        let mut p = Session::new(mode, 80, 30)?;
        p.expect("active local VT")?;
        p.check_restored(false)?;
    }
    Ok(())
}

#[test]
fn requires_explicit_preview_and_a_terminal() -> io::Result<()> {
    for args in [
        &[][..],
        &["--demo"],
        &["--demo", "--backend=unknown"],
        &["--boot-preview"],
        &["--demo", "--boot-preview"],
    ] {
        let output = Command::new(BINARY).args(args).output()?;
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
    Ok(())
}
