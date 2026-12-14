"""Diskless QEMU/TCG checks for UI-02 (CN-003, CN-007, CN-015)."""
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import time

MODES = ("drm", "fb", "tty", "serial", "auto-drm", "auto-fb", "auto", "auto-serial")


def qmp(stream, command, **arguments):
    stream.write(json.dumps({"execute": command, "arguments": arguments}).encode() + b"\n")
    while True:
        reply = json.loads(stream.readline())
        if "error" in reply:
            raise RuntimeError(reply["error"])
        if "return" in reply:
            return


def check_frame(stream, directory, mode, screen):
    # The 800x600 Bochs output has solid brand-color bands. Check stable
    # background pixels independent of antialiasing or host font settings.
    dark = (0, 59, 126)
    light = (0, 147, 209)
    white = (255, 255, 255)
    samples = {
        "welcome": (dark, light, light),
        "return": (dark, light, light),
        "auth": (dark, dark, white),
        "menu": (light, light, dark),
    }
    path = directory / f"{mode}-{screen}.ppm"
    welcome = (directory / f"{mode}-welcome.ppm").read_bytes() if screen == "return" else None
    for _ in range(50):
        qmp(stream, "screendump", filename=str(path))
        frame = path.read_bytes()
        header, dimensions, depth, rgb = frame.split(b"\n", 3)
        if (header, dimensions, depth, len(rgb)) != (b"P6", b"800 600", b"255", 800 * 600 * 3):
            time.sleep(0.1)
            continue
        offsets = [3 * (800 * y + x) for x, y in [(80, 65), (250, 360), (530, 390)]]
        actual = tuple(tuple(rgb[i:i + 3]) for i in offsets)
        colors = set(zip(rgb[0::3], rgb[1::3], rgb[2::3]))
        if (actual == samples[screen] and colors == {dark, light, white, (0, 0, 0)}
                and (welcome is None or frame == welcome)):
            return
        time.sleep(0.1)
    raise RuntimeError(f"No matching {screen} frame at {path}")


def check(mode, vm, stream, directory, serial):
    backend = "tty" if mode == "auto" else mode.removeprefix("auto-")
    consumed = 0

    def expect(marker):
        nonlocal consumed
        while serial.find(marker, consumed) < 0:
            chunk = vm.stdout.read1(4096)
            if not chunk or len(serial) > 512 * 1024:
                raise RuntimeError(f"Expected {marker!r}, serial tail: {(serial + chunk)[-700:]!r}")
            serial.extend(chunk)
        consumed = serial.index(marker, consumed) + len(marker)

    def screen(name, text):
        if backend in ("drm", "fb"):
            check_frame(stream, directory, mode, name)
        else:
            expect((b"VCS " if backend == "tty" else b"") + text)

    def key(raw, *names):
        if backend == "serial":
            vm.stdin.write(raw)
            vm.stdin.flush()
        else:
            qmp(stream, "send-key", keys=[{"type": "qcode", "data": name} for name in names])
            time.sleep(0.15)  # Allow QEMU's 100 ms key release.

    expect(f"CloudNAS console backend={backend}".encode())
    if backend == "serial":
        expect(b"CloudNAS ")
    screen("welcome", b"<F2>")
    key(b"\x1bOQ", "f2")
    screen("auth", b"Authentication Required: System Customization")
    key(b"\r", "ret")
    if backend == "serial":
        expect(b"System Customization")
    screen("menu", b"Configure Password")
    key(b"\x1b", "esc")
    screen("return", b"<F2>")
    key(b"\x03", "ctrl", "c")
    if backend == "serial":
        expect(b"\x1b[?1049l")
    expect(f"CLOUDNAS-CONSOLE-RESTORED {mode}".encode())
    if vm.wait(timeout=10) != 0:
        raise RuntimeError("Unexpected QEMU exit code")


def run(mode, kernel, image):
    directory = Path(image).parent.resolve()
    monitor = directory / f"{mode}.sock"
    results = Path(os.environ.get("UI02_RESULTS") or directory).resolve()
    serial = bytearray()
    args = [
        "qemu-system-x86_64", "-machine", "pc,accel=tcg", "-m", "512", "-smp", "2",
        "-cpu", "max", "-nic", "none", "-display", "none", "-vga", "std", "-no-reboot",
        "-serial", "stdio", "-monitor", "none", "-qmp", f"unix:{monitor},server=on,wait=off",
        "-kernel", kernel, "-initrd", image, "-append",
        "console=tty0 console=ttyS0,115200 quiet loglevel=3 panic=-1 rdinit=/init "
        f"video=Virtual-1:800x600 ui02={mode}",
    ]
    print(f"Booting {mode}...", flush=True)
    with subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as vm:
        signal.alarm(60)
        try:
            while not monitor.exists() and vm.poll() is None:
                time.sleep(0.05)
            with socket.socket(socket.AF_UNIX) as sock:
                sock.connect(str(monitor))
                with sock.makefile("rwb", buffering=0) as stream:
                    json.loads(stream.readline())["QMP"]
                    qmp(stream, "qmp_capabilities")
                    check(mode, vm, stream, results, serial)
        finally:
            signal.alarm(0)
            vm.kill()
            (results / f"{mode}.log").write_bytes(serial)
    print(f"PASS {mode} welcome -> F2 -> Enter -> Esc -> Ctrl+C, terminal restored")


def timeout(*_):
    raise TimeoutError("QEMU console check timed out")


if __name__ == "__main__":
    signal.signal(signal.SIGALRM, timeout)
    for backend in sys.argv[3:] or MODES:
        if backend not in MODES:
            sys.exit(f"Unknown backend {backend!r}")
        run(backend, sys.argv[1], sys.argv[2])
