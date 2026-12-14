//! Read-only command boundary for FND-02. No caller-supplied executable or flags.

use crate::{ProbeError, Reading, SmartTarget};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeCommand {
    Addresses,
    SmartHealth(SmartTarget),
}

pub struct CommandOutput {
    /// Probe-specific interpretation is required (smartctl returns a bitmask).
    pub status: u8,
    pub stdout: Vec<u8>,
}

pub trait Runner {
    fn run(&self, probe: ProbeCommand) -> Reading<CommandOutput>;
}

pub struct LinuxRunner;

#[cfg(not(target_os = "linux"))]
impl Runner for LinuxRunner {
    fn run(&self, _: ProbeCommand) -> Reading<CommandOutput> {
        Err(ProbeError::Missing)
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::io::{ErrorKind, Read};
    use std::os::fd::OwnedFd;
    use std::os::unix::net::UnixStream;
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    impl Runner for LinuxRunner {
        fn run(&self, probe: ProbeCommand) -> Reading<CommandOutput> {
            execute(command(probe), Duration::from_secs(5), 4 * 1024 * 1024)
        }
    }

    fn command(probe: ProbeCommand) -> Command {
        match probe {
            ProbeCommand::Addresses => {
                let mut ip = Command::new("/usr/sbin/ip");
                ip.args(["-j", "address", "show"]);
                ip
            }
            ProbeCommand::SmartHealth(target) => {
                let mut smartctl = Command::new("/usr/sbin/smartctl");
                smartctl.args(["-j", "-H"]);
                if !target.name().starts_with("nvme") {
                    // Request failure on standby or unsupported ATA power checks.
                    // Autodetection can still wake a disk, hence explicit targets only.
                    smartctl.args(["-n", "standby,2,2"]);
                }
                smartctl.arg(format!("/dev/{}", target.name()));
                smartctl
            }
        }
    }

    fn execute(mut cmd: Command, timeout: Duration, limit: usize) -> Reading<CommandOutput> {
        // A nonblocking reader lets one deadline cover silence, floods and early
        // stdout closure without leaking a blocked reader thread on timeout.
        let (reader, writer) = UnixStream::pair()?;
        reader.set_nonblocking(true)?;
        let mut child = cmd
            .env_clear()
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stdout(OwnedFd::from(writer))
            .stderr(Stdio::null())
            .spawn()?;
        drop(cmd); // Release the parent's writer so the child can signal EOF.
        let result = capture(&mut child, reader, timeout, limit);
        if result.is_err() {
            let _ = child.kill();
            let _ = child.wait();
        }
        result
    }

    fn capture(
        child: &mut Child,
        mut reader: UnixStream,
        timeout: Duration,
        limit: usize,
    ) -> Reading<CommandOutput> {
        let start = Instant::now();
        let mut stdout = Vec::new();
        let mut buf = [0; 8192];
        while start.elapsed() < timeout {
            match reader.read(&mut buf) {
                Ok(0) => {
                    if let Some(exit) = child.try_wait()? {
                        let status = exit
                            .code()
                            .and_then(|code| u8::try_from(code).ok())
                            .ok_or(ProbeError::CommandFailed)?;
                        return Ok(CommandOutput { status, stdout });
                    }
                }
                Ok(count) => {
                    if count > limit - stdout.len() {
                        return Err(ProbeError::LimitExceeded);
                    }
                    stdout.extend_from_slice(&buf[..count]);
                    continue;
                }
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) if err.kind() == ErrorKind::WouldBlock => {}
                Err(err) => return Err(err.into()),
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(ProbeError::Timeout)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // CN-008/009: inspect the exact command line without opening any disk.
        #[test]
        fn only_read_only_inventory_arguments() -> Reading<()> {
            let ip = command(ProbeCommand::Addresses);
            assert_eq!(ip.get_program(), "/usr/sbin/ip");
            assert!(ip.get_args().eq(["-j", "address", "show"]));

            let sata = command(ProbeCommand::SmartHealth(SmartTarget::new("sda")?));
            assert_eq!(sata.get_program(), "/usr/sbin/smartctl");
            assert!(sata
                .get_args()
                .eq(["-j", "-H", "-n", "standby,2,2", "/dev/sda"]));
            let nvme = command(ProbeCommand::SmartHealth(SmartTarget::new("nvme0n1")?));
            assert!(nvme.get_args().eq(["-j", "-H", "/dev/nvme0n1"]));
            Ok(())
        }

        #[test]
        fn preserves_stdout_and_exit_status() -> Reading<()> {
            let mut printf = Command::new("/usr/bin/printf");
            printf.arg("abc");
            let out = execute(printf, Duration::from_secs(2), 3)?;
            assert_eq!(out.stdout, b"abc");
            assert_eq!(out.status, 0);
            let out = execute(Command::new("/usr/bin/false"), Duration::from_secs(2), 3)?;
            assert_eq!(out.status, 1);
            Ok(())
        }

        #[test]
        fn rejects_excess_output() {
            let flood = Command::new("/usr/bin/yes");
            assert!(matches!(
                execute(flood, Duration::from_secs(2), 32),
                Err(ProbeError::LimitExceeded)
            ));
        }

        #[test]
        fn times_out_silent_process() {
            let mut sleeper = Command::new("/usr/bin/sleep");
            sleeper.arg("5");
            assert!(matches!(
                execute(sleeper, Duration::from_millis(30), 32),
                Err(ProbeError::Timeout)
            ));
        }
    }
}
