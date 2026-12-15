//! Linux UI-02 and BOOT-01 previews. No production session or installation.
#[cfg(target_os = "linux")]
mod display;
#[cfg(target_os = "linux")]
mod output;
#[cfg(target_os = "linux")]
mod terminal;

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("cloudnas-console requires Linux");
    std::process::ExitCode::FAILURE
}

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            terminal::diagnostic(&error.to_string());
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(target_os = "linux")]
fn run() -> std::io::Result<()> {
    use cloudnas_console_engine::{Management, SystemInfo};
    use cloudnas_hardware::{collect, LinuxSource};
    use signal_hook::consts::signal::*;
    use std::{
        io,
        sync::{atomic::AtomicBool, Arc},
    };

    const USAGE: &str =
        "Usage: cloudnas-console (--demo|--boot-preview) [--backend=tty|serial|auto|drm|fb]\n\
        --boot-preview opens the read-only installer welcome before the console demo.\n\
        Development preview. Login is simulated. Do not enter credentials. Ctrl-C exits.";
    let mut args = std::env::args_os().skip(1);
    let boot_preview = match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--help") => {
            println!("{USAGE}");
            return Ok(());
        }
        Some("--demo") => false,
        Some("--boot-preview") => true,
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
    };
    let choice = args.next().unwrap_or_else(|| "--backend=tty".into());
    let mode = choice.to_str().and_then(|s| s.strip_prefix("--backend="));
    let Some(mode @ ("tty" | "serial" | "drm" | "fb" | "auto")) = mode else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE));
    };
    if args.next().is_some() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE));
    }

    let hardware = collect(&LinuxSource);
    let cpu = hardware.cpu.as_ref().ok();
    let info = SystemInfo {
        cpu_model: cpu.and_then(|cpu| cpu.model.as_deref()),
        logical_processors: cpu.map(|cpu| cpu.logical_processors),
        memory_bytes: hardware.memory.ok().map(|memory| memory.total_bytes),
        management: Management::Unavailable,
    };
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM, SIGHUP, SIGQUIT, SIGTSTP] {
        signal_hook::flag::register(signal, stop.clone())?;
    }
    let resize = Arc::new(AtomicBool::new(false));
    signal_hook::flag::register(SIGWINCH, resize.clone())?;

    let mut tty = terminal::Terminal::enter()?;
    let mut output = output::Output::open(mode, &mut tty)?;
    terminal::diagnostic(&format!("CloudNAS console backend={}", output.name()));
    let result = event_loop(boot_preview, &info, &mut output, &stop, &resize);
    // Always attempt both cleanups. The RAII guards cover early errors and unwinding.
    let restored = output.restore();
    drop(output);
    result.and(restored).and(tty.restore())
}

#[cfg(target_os = "linux")]
fn event_loop(
    boot_preview: bool,
    info: &cloudnas_console_engine::SystemInfo<'_>,
    output: &mut output::Output,
    stop: &std::sync::atomic::AtomicBool,
    resize: &std::sync::atomic::AtomicBool,
) -> std::io::Result<()> {
    use cloudnas_console_engine::input::{Console, Intent, Key, KeyEvent};
    use std::sync::atomic::Ordering;
    use terminal::{Decoder, Input};

    let mut decoder = Decoder::default();
    if boot_preview {
        let mut visible = output.draw_boot_preview()?;
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(());
            }
            if resize.swap(false, Ordering::Relaxed) {
                visible = output.draw_boot_preview()?;
            }
            match decoder.next()? {
                Input::Quit | Input::Key(Key::Escape) => return Ok(()),
                Input::Key(Key::Enter) if visible => break,
                _ => {}
            }
        }
        terminal::boot_progress("CloudNAS BOOT-01 preview started");
    }
    let mut console = Console::default();
    output.draw(&console, info)?;
    while !stop.load(Ordering::Relaxed) {
        if resize.swap(false, Ordering::Relaxed) {
            output.draw(&console, info)?;
        }
        match decoder.next()? {
            Input::Quit => break,
            Input::Ignore => continue,
            Input::Key(key) => {
                let before = (
                    console.screen(),
                    console.selected(),
                    console.password_focused(),
                );
                // Only this explicit development demo supplies a synthetic response.
                // Printable input is discarded. No shell or power action is invoked.
                if let Some(Intent::Authenticate(_)) = console.handle(KeyEvent::press(key)) {
                    if let Some(request) = console.pending_auth() {
                        console.authentication_result(request, true);
                    }
                }
                if before
                    != (
                        console.screen(),
                        console.selected(),
                        console.password_focused(),
                    )
                {
                    output.draw(&console, info)?;
                }
            }
        }
    }
    Ok(())
}
