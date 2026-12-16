"""BOOT-01/02 (CN-003/004/007/008/009/015). Boot a hybrid ISO via firmware and GRUB.

Run python3 tests/qemu/boot.py path/to.iso [bios-cd uefi-cd bios-usb uefi-usb bios-serial].
Keep the builder's manifest.json beside the ISO for the serial case.
Use boot_fault.py to exercise the separate failure cases.
Override OVMF_CODE and OVMF_VARS for a non-system installation. BOOT01_RESULTS
can name a new directory for the ISO digest, serial logs and PPM captures.
"""
import argparse
from contextlib import suppress
import hashlib
import json
import os
from pathlib import Path
import re
import select
import shutil
import signal
import socket
import subprocess
import tempfile
import time

from console import check_frame, qmp

CASES = ("bios-cd", "uefi-cd", "bios-usb", "uefi-usb", "bios-serial")
FAULTS = {
    "bios-fault": (b"Checksum mismatch: bin/busybox", 2),
    "bios-fifo": (b"Missing or invalid build identifier", 0),
}
DARK, LIGHT = (0, 59, 126), (0, 147, 209)
WHITE, BLACK = (255, 255, 255), (0, 0, 0)


def regular_file(path):
    path = Path(path).resolve(strict=True)
    if not path.is_file():
        raise ValueError(f"Expected a regular file, got {path}")
    return path


def drive(path, options):
    # Pass absolute, local paths and escape commas in QEMU's keyval syntax.
    return ["-drive", f"file={str(path).replace(',', ',,')},format=raw,{options}"]


def build_reference(iso, digest):
    # Use the host build record. PID 1 must never open unverified metadata.
    path = regular_file(iso.with_name("manifest.json"))
    if path.stat().st_size > 64 * 1024:
        raise ValueError("Oversized build manifest")
    record = json.loads(path.read_bytes())
    if record["sha256"][iso.name] != digest:
        raise ValueError("ISO does not match the build manifest")
    if not re.fullmatch("[0-9a-f]{40}", record["source_sha"]) or type(record["dirty"]) is not bool:
        raise ValueError("Invalid source revision")
    build = record["source_sha"][:12] + ("-dirty" if record["dirty"] else "")
    if record["build_id"] != build:
        raise ValueError("Inconsistent build ID")
    return build.encode("ascii")


def command(iso, case, work):
    args = [
        "qemu-system-x86_64", "-no-user-config", "-nodefaults", "-no-reboot",
        "-machine", "pc,accel=tcg", "-cpu", "max", "-smp", "2", "-m", "1024",
        "-nic", "none", "-display", "none", "-device", "VGA", "-monitor", "none",
        "-serial", "stdio", "-qmp", f"unix:{work}/qmp.sock,server=on,wait=off",
        "-boot", "strict=on",
    ]
    if case.startswith("uefi"):
        code = regular_file(os.getenv("OVMF_CODE", "/usr/share/OVMF/OVMF_CODE_4M.fd"))
        template = regular_file(os.getenv("OVMF_VARS", "/usr/share/OVMF/OVMF_VARS_4M.fd"))
        variables = work / "vars.fd"
        shutil.copyfile(template, variables)
        args += drive(code, "if=pflash,unit=0,readonly=on")
        args += drive(variables, "if=pflash,unit=1")
    if not case.endswith("usb"):
        args += drive(iso, "if=none,id=source,media=cdrom,readonly=on")
        args += ["-device", "ide-cd,bus=ide.1,drive=source,bootindex=1"]
    else:
        args += drive(iso, "if=none,id=source,media=disk,readonly=on")
        args += ["-device", "qemu-xhci,id=xhci", "-device",
                 "usb-storage,bus=xhci.0,drive=source,bootindex=1"]
    return args


def key(stream, *keys):
    qmp(stream, "send-key", keys=[{"type": "qcode", "data": k} for k in keys])
    time.sleep(0.15)  # Allow QEMU to release the keys.


def pixels(path):
    header, size, depth, rgb = path.read_bytes().split(b"\n", 3)
    if (header, size, depth, len(rgb)) != (b"P6", b"800 600", b"255", 800 * 600 * 3):
        return []
    return list(zip(rgb[::3], rgb[1::3], rgb[2::3]))


def check_grub(stream, path):
    # Guard against a broken theme or a background obscuring the lower help text.
    deadline = time.monotonic() + 1.5
    while time.monotonic() < deadline:
        qmp(stream, "screendump", filename=str(path))
        colors = pixels(path)
        if (set(colors) == {DARK, LIGHT, WHITE, BLACK} and colors[0] == DARK
                and colors[800 * 340] == LIGHT and BLACK in colors[800 * 365:800 * 400]
                and WHITE in colors[800 * 560:]):
            return
        time.sleep(0.02)
    raise RuntimeError("Missing GRUB theme, preview warning or keyboard hints")


def boot_screen(stream, results, case, screen):
    # The marker reports a completed draw. The virtual display may still be
    # scanning out the previous frame, particularly after the first modeset.
    path = results / f"{case}-{screen}.ppm"
    for _ in range(20):
        qmp(stream, "screendump", filename=str(path))
        colors = pixels(path)
        if not colors:
            time.sleep(0.02)
            continue
        if screen == "log":
            if (colors[0] == colors[-1] == LIGHT and colors[800 * 40] == BLACK
                    and set(colors) == {LIGHT, WHITE, BLACK}
                    and WHITE in colors[800 * 60:800 * 580]):
                return path.read_bytes()
        else:
            heading = BLACK if screen == "failure" else LIGHT
            bar = colors[800 * 409 + 30:800 * 409 + 770]
            if screen == "failure":
                filled = (74 * FAULTS[case][1] // 7) * 10
                if bar != [WHITE] * filled + [BLACK] * (740 - filled):
                    continue
            elif WHITE not in bar:
                continue
            if (colors[0] == DARK and colors[800 * 300] == LIGHT and colors[-1] == BLACK
                    and colors[800 * 320 + 740] == heading and bar[-1] == BLACK
                    and set(bar) <= {WHITE, BLACK} and bar == sorted(bar, reverse=True)
                    and set(colors) == {DARK, LIGHT, WHITE, BLACK}):
                return path.read_bytes()
        time.sleep(0.02)
    raise RuntimeError(f"Missing BOOT-02 {screen} at {path}")


def check_serial(vm, expect, serial, cpu, memory_kib, build):
    start = expect(b"CloudNAS console backend=serial")
    end = expect(b"Welcome to the CloudNAS Installer")
    splash = serial[start:end]
    for label in (b"Starting CloudNAS", b"Build " + build, b"Logical processors: " + cpu,
                  f"Memory: {memory_kib // 1024} MiB".encode(), b"Firmware: BIOS", b"Display: serial"):
        if not re.search(re.escape(label) + rb"(?=[ \x1b])", splash):
            raise RuntimeError(f"Missing or incorrect splash label {label!r}")
    counts = re.findall(rb"([0-9]+) of 7 complete", splash)
    if counts != [str(i).encode() for i in range(1, 8)]:
        raise RuntimeError(f"Expected all seven progress steps in order, got {counts!r}")
    expect(b"Installation is disabled. No disks are changed.")
    expect(b"<F11> Boot log")
    vm.stdin.write(b"\x1b[23~")
    vm.stdin.flush()
    expect(b"CloudNAS boot log")
    expect(b"Verified bin/busybox")
    expect(b"Live file checks passed")
    expect(b"<F11> Back")
    vm.stdin.write(b"\x1b[23~")
    vm.stdin.flush()
    expect(b"Welcome to the CloudNAS Installer")
    vm.stdin.write(b"\x1b")
    vm.stdin.flush()


def check(vm, stream, case, results, serial, build):
    consumed = 0

    def expect(marker, seconds=35):
        nonlocal consumed
        deadline = time.monotonic() + seconds
        while serial.find(marker, consumed) == -1:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not select.select([vm.stdout], [], [], remaining)[0]:
                raise TimeoutError(f"{case} timed out waiting for {marker!r}")
            data = os.read(vm.stdout.fileno(), 4096)
            if not data or len(serial) + len(data) > 1024 * 1024:
                raise RuntimeError(f"{case} no serial evidence of {marker!r}")
            serial.extend(data)
        consumed = serial.index(marker, consumed) + len(marker)
        return consumed

    expect(b"CloudNAS boot menu")
    # The first marker precedes theme rendering. Wait for actual menu entries.
    expect(b"Installer preview")
    expect(b"Serial diagnostics (115200 baud)")
    check_grub(stream, results / f"{case}-grub.ppm")
    if case == "bios-serial":
        key(stream, "down")
    key(stream, "ret")
    # Require GRUB to select the entry before its five-second timeout.
    expect(b"CloudNAS GRUB", seconds=3)
    firmware = case.split("-")[0]
    # TCG can spend over 35 seconds loading the kernel on a shared host.
    expect(f"CloudNAS BOOT-01 firmware={firmware}".encode(), seconds=75)
    start = expect(b"CloudNAS BOOT-02 reference ")
    end = expect(b"\n")
    reference = re.fullmatch(rb"cpu=([0-9]+) memory_kib=([0-9]{1,7})", serial[start:end].strip())
    if not reference or reference[1] != b"2" or not 0 < int(reference[2]) <= 1024 * 1024:
        raise RuntimeError("Unexpected guest CPU or memory reference")
    expect(b"CloudNAS BOOT-01 console uid=1000")
    if case == "bios-serial":
        check_serial(vm, expect, serial, reference[1], int(reference[2]), build)
    else:
        check_graphics(stream, case, results, expect, serial)
    expect(b"CloudNAS BOOT-01 console stopped")
    if case in FAULTS and any(marker in serial for marker in (
            b"BOOT-02 checks passed", b"BOOT-01 welcome ready", b"BOOT-01 preview started")):
        raise RuntimeError("Damaged image bypassed startup failure")
    # With -no-reboot, even a guest reset can return exit code zero.
    for line in stream:
        event = json.loads(line)
        if event.get("event") == "SHUTDOWN":
            if event["data"]["reason"] == "guest-shutdown" and vm.wait(timeout=10) == 0:
                return
            break
    raise RuntimeError(f"{case} guest did not power off cleanly")


def check_graphics(stream, case, results, expect, serial):
    backend = expect(b"CloudNAS console backend=")
    expect(b"\n")
    if case not in FAULTS or FAULTS[case][1]:
        expect(b"CloudNAS BOOT-02 checking live files")
    if not serial[backend:].startswith((b"drm", b"fb")):
        raise RuntimeError(f"{case} did not select a graphical console")

    if case in FAULTS:
        expect(b"CloudNAS BOOT-02 checks failed: " + FAULTS[case][0])
        failure = boot_screen(stream, results, case, "failure")
        key(stream, "ret")  # An error must remain blocking even after Enter.
        key(stream, "f11")
        expect(b"CloudNAS BOOT-02 log open")
        boot_screen(stream, results, case, "log")
        key(stream, "f11")
        if boot_screen(stream, results, case, "failure") != failure:
            raise RuntimeError("Failure screen changed after closing the log")
        key(stream, "esc")
        return

    boot_screen(stream, results, case, "splash")
    expect(b"CloudNAS BOOT-02 checks passed")
    expect(b"CloudNAS BOOT-01 welcome ready")
    # Both dialogs share geometry. Wait for scanout and check the same palette
    # and background samples, then require different content after pressing F2.
    dialog = results / f"{case}-auth.ppm"
    installer = results / f"{case}-installer.ppm"
    check_frame(stream, results, case, "auth")
    dialog.rename(installer)
    key(stream, "f11")
    expect(b"CloudNAS BOOT-02 log open")
    boot_screen(stream, results, case, "log")
    key(stream, "f11")
    expect(b"CloudNAS BOOT-01 welcome ready")
    check_frame(stream, results, case, "auth")
    if dialog.read_bytes() != installer.read_bytes():
        raise RuntimeError("Installer screen changed after closing the log")
    key(stream, "ret")
    expect(b"CloudNAS BOOT-01 preview started")
    check_frame(stream, results, case, "welcome")
    for button, name in (("f2", "auth"), ("ret", "menu"), ("esc", "return")):
        key(stream, button)
        check_frame(stream, results, case, name)
    if dialog.read_bytes() == installer.read_bytes():
        raise RuntimeError(f"{case} expected distinct installer and login dialogs")
    key(stream, "ctrl", "c")


def timeout(*_):
    raise TimeoutError("QEMU boot test exceeded 135 seconds")


def run(iso, case, results, build):
    print(f"Booting {case}...", flush=True)
    serial = bytearray()
    with tempfile.TemporaryDirectory() as tmp, (results / f"{case}-qemu.log").open("wb") as err:
        work = Path(tmp)
        with subprocess.Popen(command(iso, case, work), stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, stderr=err) as vm:
            signal.alarm(135)
            try:
                monitor = work / "qmp.sock"
                while not monitor.exists() and vm.poll() is None:
                    time.sleep(0.05)
                with socket.socket(socket.AF_UNIX) as sock:
                    sock.settimeout(10)
                    sock.connect(str(monitor))
                    with sock.makefile("rwb", buffering=0) as stream:
                        json.loads(stream.readline())["QMP"]
                        qmp(stream, "qmp_capabilities")
                        try:
                            check(vm, stream, case, results, serial, build)
                        except Exception:
                            with suppress(OSError, ValueError, RuntimeError):
                                qmp(stream, "screendump", filename=str(results / f"{case}-failed.ppm"))
                            raise
            finally:
                signal.alarm(0)
                vm.kill()
                (results / f"{case}.log").write_bytes(serial)
    state = "blocked startup" if case in FAULTS else "installer welcome"
    print(f"PASS {case} GRUB, {state}, boot log, keyboard and shutdown", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=regular_file)
    parser.add_argument("cases", nargs="*", metavar="CASE")
    args = parser.parse_args()
    if set(args.cases) - set(CASES) and not (len(args.cases) == 1 and args.cases[0] in FAULTS):
        parser.error(f"Choose from {', '.join(CASES)}, or run a single fault case")
    if "BOOT01_RESULTS" in os.environ:
        results = Path(os.environ["BOOT01_RESULTS"]).resolve()
        results.mkdir(mode=0o700)
    else:
        results = Path(tempfile.mkdtemp(prefix="cloudnas-boot-"))
    with args.iso.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    print(f"ISO SHA-256 {digest}\nResults {results}", flush=True)
    (results / "SHA256SUMS").write_text(f"{digest}  {args.iso.name}\n")
    signal.signal(signal.SIGALRM, timeout)
    cases = args.cases or CASES
    build = build_reference(args.iso, digest) if "bios-serial" in cases else None
    for case in cases:
        run(args.iso, case, results, build)


if __name__ == "__main__":
    main()
