//! BOOT-02. The unprivileged live console accepts only known init events.
//! Neither a missing boot record nor an incomplete file check may open the preview.
use crate::{
    integrity::{self, CheckError, FILES},
    output::Output,
    terminal::{boot_progress, Decoder, Input},
};
use cloudnas_console_engine::{input::Key, BootView, Scene, SystemInfo};
use cloudnas_hardware::Inventory;
use std::{
    io,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};

const BAD_LOG: &str = "Missing or invalid early boot log";
const BAD_BUILD: &str = "Missing or invalid build identifier";

fn build_id(value: &str) -> Result<&str, &'static str> {
    let id = value.strip_suffix('\n').ok_or(BAD_BUILD)?;
    let sha = id.strip_suffix("-dirty").unwrap_or(id);
    if sha.len() != 12 || !sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(BAD_BUILD);
    }
    Ok(id)
}

// /proc/uptime reports seconds with two fractional digits. The first mount
// precedes procfs and has no timestamp. Reject reordering and extra records.
fn early_log(text: &str) -> Result<(&'static str, Vec<String>), &'static str> {
    let mut firmware = "";
    let mut previous = 0;
    let mut lines = Vec::new();
    for (i, line) in text
        .strip_suffix('\n')
        .ok_or(BAD_LOG)?
        .split('\n')
        .enumerate()
    {
        let (stamp, event) = line.split_once(' ').ok_or(BAD_LOG)?;
        let label = match (i, event) {
            (0, "devtmpfs") if stamp == "-" => "Device filesystem mounted",
            (1, "procfs") => "Process filesystem mounted",
            (2, "sysfs") => "System filesystem mounted",
            (3, "firmware=bios") => {
                firmware = "BIOS";
                "BIOS boot detected"
            }
            (3, "firmware=uefi") => {
                firmware = "UEFI";
                "UEFI boot detected"
            }
            (4, "modules=loaded") => "Display modules loaded",
            (4, "modules=degraded") => "Warning: display module load failed",
            (4, "serial") => "Serial diagnostics selected",
            (5, "permissions") => "Console permissions configured",
            _ => return Err(BAD_LOG),
        };
        if i == 0 {
            lines.push(format!("   early  {label}"));
            continue;
        }
        let (seconds, fraction) = stamp.split_once('.').ok_or(BAD_LOG)?;
        if seconds.is_empty()
            || seconds.len() > 10
            || fraction.len() != 2
            || !seconds
                .bytes()
                .chain(fraction.bytes())
                .all(|b| b.is_ascii_digit())
        {
            return Err(BAD_LOG);
        }
        let ticks = seconds.parse::<u64>().map_err(|_| BAD_LOG)? * 100
            + fraction.parse::<u64>().map_err(|_| BAD_LOG)?;
        if ticks < previous {
            return Err(BAD_LOG);
        }
        previous = ticks;
        lines.push(format!("{stamp:>7}s  {label}"));
    }
    if lines.len() != 6 {
        return Err(BAD_LOG);
    }
    Ok((firmware, lines))
}

#[derive(Default)]
struct Report {
    build: String,
    firmware: &'static str,
    lines: Vec<String>,
    completed: usize,
    failure: Option<String>,
}

impl Report {
    fn load(&mut self) -> Result<(), &'static str> {
        let log = integrity::read_record("run/cloudnas.init", 512).map_err(|_| BAD_LOG)?;
        (self.firmware, self.lines) = early_log(&log)?;
        let build = integrity::read_record("etc/cloudnas-build", 32).map_err(|_| BAD_BUILD)?;
        self.build = build_id(&build)?.to_owned();
        Ok(())
    }

    fn view(&self, backend: &'static str) -> BootView<'_> {
        BootView {
            build: &self.build,
            firmware: self.firmware,
            backend,
            status: self
                .failure
                .as_deref()
                .unwrap_or("Checking live system files"),
            completed: self.completed,
            total: FILES.len(),
            failed: self.failure.is_some(),
            lines: &self.lines,
        }
    }

    fn event(&mut self, started: Instant, label: &str) {
        // Relative to console startup, unlike the kernel uptime in init's log.
        self.lines
            .push(format!("+{:>6}ms  {label}", started.elapsed().as_millis()));
    }

    fn inventory(&mut self, hardware: &Inventory, backend: &str, started: Instant) {
        self.event(started, &format!("Console started on {backend}"));
        self.event(started, &format!("Build {}", self.build));
        if let Ok(release) = &hardware.kernel_release {
            if release.len() <= 40 && release.bytes().all(|b| b.is_ascii_graphic()) {
                self.event(started, &format!("Linux {release}"));
            }
        }
        if hardware.cpu.is_err() || hardware.memory.is_err() {
            self.event(started, "Warning: hardware inventory incomplete");
        } else {
            self.event(started, "CPU and memory inventory read");
        }
        let network = match &hardware.interfaces {
            Ok(devices) if devices.iter().all(|d| d.name == "lo") => "No external network adapter",
            Ok(_) => "Network adapters detected",
            Err(_) => "Network inventory unavailable",
        };
        self.event(started, network);
    }
}

pub fn start(
    output: &mut Output<'_>,
    info: &SystemInfo<'_>,
    hardware: &Inventory,
    started: Instant,
    stop: &AtomicBool,
    resize: &AtomicBool,
) -> io::Result<bool> {
    let backend = output.name();
    let mut report = Report::default();
    if let Err(reason) = report.load() {
        report.failure = Some(reason.into());
    } else {
        report.inventory(hardware, backend, started);
        let result = integrity::verify(Path::new("/"), |count| {
            if stop.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::Interrupted.into());
            }
            report.completed = count;
            report.event(started, &format!("Verified {}", FILES[count - 1]));
            let view = report.view(backend);
            output.present(|size| Scene::boot_splash(size, info, &view))?;
            if count == 1 {
                boot_progress("CloudNAS BOOT-02 checking live files");
            }
            Ok(())
        });
        match result {
            Ok(()) => {
                report.event(started, "Live file checks passed");
                boot_progress("CloudNAS BOOT-02 checks passed");
            }
            Err(CheckError::Progress(_)) if stop.load(Ordering::Relaxed) => return Ok(false),
            Err(CheckError::Progress(error)) => return Err(error),
            Err(error) => report.failure = Some(error.to_string()),
        }
    }
    if let Some(reason) = &report.failure {
        report.event(started, &format!("Error: {reason}"));
    }
    prompt(output, info, &report.view(backend), stop, resize)
}

fn prompt(
    output: &mut Output<'_>,
    info: &SystemInfo<'_>,
    view: &BootView<'_>,
    stop: &AtomicBool,
    resize: &AtomicBool,
) -> io::Result<bool> {
    let mut decoder = Decoder::default();
    let mut log = false;
    let mut scroll: usize = 0;
    let mut max_scroll = 0;
    let mut redraw = true;
    let mut visible = false;
    while !stop.load(Ordering::Relaxed) {
        if resize.swap(false, Ordering::Relaxed) || redraw {
            visible = output.present(|size| {
                if log {
                    max_scroll = view.lines.len().saturating_sub(size.dimensions().1 - 4);
                    scroll = scroll.min(max_scroll);
                    Scene::boot_log(size, view, scroll)
                } else if view.failed {
                    Scene::boot_splash(size, info, view)
                } else {
                    Scene::live_welcome(size)
                }
            })?;
            if visible {
                if log {
                    boot_progress("CloudNAS BOOT-02 log open");
                } else if view.failed {
                    boot_progress(&format!("CloudNAS BOOT-02 checks failed: {}", view.status));
                } else {
                    boot_progress("CloudNAS BOOT-01 welcome ready");
                }
            }
            redraw = false;
        }
        let before = (log, scroll);
        match decoder.next()? {
            Input::Quit => break,
            Input::Key(Key::Escape) if !log => break,
            Input::Key(Key::F11 | Key::Escape) if visible => {
                log = !log;
                scroll = 0;
            }
            Input::Key(Key::Up) if log => scroll = (scroll + 1).min(max_scroll),
            Input::Key(Key::Down) if log => scroll = scroll.saturating_sub(1),
            Input::Key(Key::Enter) if visible && !log && !view.failed => {
                boot_progress("CloudNAS BOOT-01 preview started");
                return Ok(true);
            }
            _ => {}
        }
        redraw |= before != (log, scroll);
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "- devtmpfs\n1.00 procfs\n1.01 sysfs\n1.02 firmware=uefi\n1.03 modules=loaded\n1.04 permissions\n";

    #[test]
    fn init_records_are_ordered_and_allowlisted() {
        let (firmware, lines) = early_log(LOG).unwrap();
        assert_eq!(firmware, "UEFI");
        assert_eq!(lines.len(), 6);
        let degraded = LOG.replace("modules=loaded", "modules=degraded");
        assert!(early_log(&degraded).unwrap().1[4].contains("Warning"));
        let uart = LOG
            .replace("modules=loaded", "serial")
            .replace("uefi", "bios");
        assert_eq!(early_log(&uart).unwrap().0, "BIOS");
        for invalid in [
            LOG.replace("1.03", "0.03"),
            LOG.replace("procfs", "sysfs"),
            LOG.replace("1.01", "nan"),
            LOG.replace("uefi", "\x1b[31m"),
            LOG.replace("1.04 permissions\n", ""),
            format!("{LOG}1.05 arbitrary\n"),
        ] {
            assert_eq!(early_log(&invalid), Err(BAD_LOG));
        }
    }

    #[test]
    fn build_id_matches_builder_format() {
        for valid in ["012345abcdef\n", "012345abcdef-dirty\n"] {
            assert_eq!(build_id(valid), Ok(valid.trim()));
        }
        for bad in [
            "\n",
            "deadbeef\n",
            "abcdefghijkl\n",
            "012345abcdef\nsecret\n",
            "012345abcdef-dirty-dirty\n",
        ] {
            assert_eq!(build_id(bad), Err(BAD_BUILD));
        }
    }
}
