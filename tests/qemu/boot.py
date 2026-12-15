"""BOOT-01 (CN-003/004/007/008/015). Boot a hybrid ISO via firmware and GRUB.

Run python3 tests/qemu/boot.py path/to.iso [bios-cd uefi-cd bios-usb uefi-usb bios-serial].
Override OVMF_CODE and OVMF_VARS for a non-system installation. BOOT01_RESULTS
can name a new directory for the ISO digest, serial logs and PPM captures.
"""
import argparse
from contextlib import suppress
import hashlib
import json
import os
from pathlib import Path
import select
import shutil
import signal
import socket
import subprocess
import tempfile
import time

from console import check_frame, qmp

CASES = ("bios-cd", "uefi-cd", "bios-usb", "uefi-usb", "bios-serial")


def regular_file(path):
    path = Path(path).resolve(strict=True)
    if not path.is_file():
        raise ValueError(f"Expected a regular file, got {path}")
    return path


def drive(path, options):
    # Pass absolute, local paths and escape commas in QEMU's keyval syntax.
    return ["-drive", f"file={str(path).replace(',', ',,')},format=raw,{options}"]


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


def check_grub(path):
    # Guard against a broken theme or a background obscuring the lower help text.
    header, size, depth, rgb = path.read_bytes().split(b"\n", 3)
    if (header, size, depth, len(rgb)) != (b"P6", b"800 600", b"255", 800 * 600 * 3):
        raise RuntimeError("Unexpected GRUB screen size")
    colors = list(zip(rgb[::3], rgb[1::3], rgb[2::3]))
    dark, light = (0, 59, 126), (0, 147, 209)
    white, black = (255, 255, 255), (0, 0, 0)
    if (set(colors) != {dark, light, white, black} or colors[0] != dark
            or colors[800 * 340] != light or black not in colors[800 * 365:800 * 400]
            or white not in colors[800 * 560:]):
        raise RuntimeError("Missing GRUB theme, preview warning or keyboard hints")


def check(vm, stream, case, results, serial):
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
    time.sleep(0.75)
    qmp(stream, "screendump", filename=str(results / f"{case}-grub.ppm"))
    check_grub(results / f"{case}-grub.ppm")
    if case == "bios-serial":
        key(stream, "down")
    key(stream, "ret")
    # Require GRUB to select the entry before its five-second timeout.
    expect(b"CloudNAS GRUB", seconds=3)
    firmware = case.split("-")[0]
    expect(f"CloudNAS BOOT-01 firmware={firmware}".encode())
    expect(b"CloudNAS BOOT-01 console uid=1000")
    if case == "bios-serial":
        expect(b"CloudNAS console backend=serial")
        expect(b"Welcome to the CloudNAS Installer")
        expect(b"Installation is disabled. No disks are changed.")
        vm.stdin.write(b"\x1b")
        vm.stdin.flush()
    else:
        check_graphics(stream, case, results, expect, serial)
    expect(b"CloudNAS BOOT-01 console stopped")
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
    expect(b"CloudNAS BOOT-01 welcome ready")
    if not serial[backend:].startswith((b"drm", b"fb")):
        raise RuntimeError(f"{case} did not select a graphical console")

    # Both dialogs share geometry. Wait for scanout and check the same palette
    # and background samples, then require different content after pressing F2.
    dialog = results / f"{case}-auth.ppm"
    installer = results / f"{case}-installer.ppm"
    check_frame(stream, results, case, "auth")
    dialog.rename(installer)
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
    raise TimeoutError("QEMU boot test exceeded 90 seconds")


def run(iso, case, results):
    print(f"Booting {case}...", flush=True)
    serial = bytearray()
    with tempfile.TemporaryDirectory() as tmp, (results / f"{case}-qemu.log").open("wb") as err:
        work = Path(tmp)
        with subprocess.Popen(command(iso, case, work), stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, stderr=err) as vm:
            signal.alarm(90)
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
                            check(vm, stream, case, results, serial)
                        except Exception:
                            with suppress(OSError, ValueError, RuntimeError):
                                qmp(stream, "screendump", filename=str(results / f"{case}-failed.ppm"))
                            raise
            finally:
                signal.alarm(0)
                vm.kill()
                (results / f"{case}.log").write_bytes(serial)
    print(f"PASS {case} GRUB, installer welcome, keyboard and shutdown", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("iso", type=regular_file)
    parser.add_argument("cases", nargs="*", metavar="CASE")
    args = parser.parse_args()
    if set(args.cases) - set(CASES):
        parser.error(f"Choose from {', '.join(CASES)}")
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
    for case in args.cases or CASES:
        run(args.iso, case, results)


if __name__ == "__main__":
    main()
