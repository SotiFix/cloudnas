"""Boot the real ISO twice using exclusively private sparse regular-file fixtures."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time

OUT = Path("/out/tests")
ISO, = Path("/out").glob("*.iso")
ACCEL = "kvm" if os.access("/dev/kvm", os.R_OK | os.W_OK) else "tcg"


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def scenario(work, firmware):
    disks = []
    for index in range(5):
        disk = work / f"disk{index}.raw"
        with disk.open("xb") as f:
            f.truncate((32 if index == 0 else 8) * 1024**3)
        disks.append(disk)
    subprocess.run(["mkfs.ext4", "-q", "-F", "-L", "user-fixture", disks[1]], check=True)
    subprocess.run(["mkswap", "-L", "existing-swap", disks[2]], check=True)
    subprocess.run(["sfdisk", disks[3]], input="label: gpt\nsize=1G,type=linux\n", text=True, check=True)
    before = {p.name: digest(p) for p in disks[1:]}
    report = {"firmware": firmware, "accelerator": ACCEL, "before": before, "iso_sha256": digest(ISO)}
    logfile = OUT / f"{firmware}.serial.log"
    serial = work / "serial"
    monitor = work / "monitor"
    args = ["qemu-system-x86_64", "-machine", f"q35,accel={ACCEL}", "-smp", "4", "-m", "8192",
            "-display", "none", "-chardev", f"socket,id=console,path={serial},server=on,wait=off,logfile={logfile}",
            "-serial", "chardev:console", "-monitor", f"unix:{monitor},server=on,wait=off",
            "-boot", "order=d", "-cdrom", str(ISO), "-no-reboot"]
    if firmware == "efi":
        code = Path("/usr/share/OVMF/OVMF_CODE_4M.fd")
        variables = work / "vars.fd"
        shutil.copy("/usr/share/OVMF/OVMF_VARS_4M.fd", variables)
        args += ["-drive", f"if=pflash,format=raw,readonly=on,file={code}", "-drive", f"if=pflash,format=raw,file={variables}"]
        disk_order = [0, 4, 2, 1, 3]
        args += ["-netdev", "hubport,id=isolated,hubid=0", "-device", "virtio-net-pci,netdev=isolated"]
    else:
        code = Path("/usr/share/seabios/bios-256k.bin")
        args += ["-bios", str(code), "-netdev", "user,id=net,restrict=on", "-device", "virtio-net-pci,netdev=net"]
        disk_order = list(range(5))
    report.update(firmware_sha256=digest(code), disk_order=disk_order)
    for i in disk_order:
        args += ["-drive", f"if=none,id=d{i},file={disks[i]},format=raw",
                 "-device", f"virtio-blk-pci,drive=d{i},serial=CNAS{i}"]
    started = time.monotonic()
    with subprocess.Popen(args) as vm:
        try:
            while time.monotonic() - started < 180 and vm.poll() is None:
                log = logfile.read_text(errors="replace") if logfile.exists() else ""
                if "CloudNAS console ready." in log:
                    break
                time.sleep(1)
            else:
                raise RuntimeError(f"{firmware}: console failed to boot in 180 seconds")
            report["boot_seconds"] = round(time.monotonic() - started, 2)
            for marker in ["CloudNAS 0.0.1", "Architecture: x86_64", "Kernel: ", "CPU: ", "RAM: ",
                           "Live root: overlay=true squashfs=true", *[f"vd{x}=" for x in "abcde"]]:
                if marker not in log:
                    raise RuntimeError(f"Missing {marker!r} on {firmware}")
            interfaces = next(line for line in log.splitlines() if line.startswith("Network interfaces:"))
            if not any("=" in item and not item.startswith("lo=") for item in interfaces.split()):
                raise RuntimeError("Missing virtual NIC")
            with socket.socket(socket.AF_UNIX) as terminal:
                terminal.connect(str(serial))
                terminal.sendall(b"\r")
                deadline = time.monotonic() + 12
                while time.monotonic() < deadline:
                    if logfile.read_text(errors="replace").count("CloudNAS console ready.") >= 2:
                        report["console_refresh"] = True
                        break
                    time.sleep(0.2)
                else:
                    raise RuntimeError("Local console did not answer Enter")
            with socket.socket(socket.AF_UNIX) as sock:
                sock.connect(str(monitor))
                sock.sendall(b"system_powerdown\n")
                report["exit_code"] = vm.wait(timeout=60)
            if report["exit_code"] != 0:
                raise RuntimeError("VM shutdown failed")
        finally:
            if vm.poll() is None:
                vm.kill()
                vm.wait()
            report["after"] = {p.name: digest(p) for p in disks[1:]}
            (OUT / f"{firmware}.json").write_text(json.dumps(report, indent=2))
            if before != report["after"]:
                raise RuntimeError(f"{firmware}: data disk write detected")


for mode in ("bios", "efi"):
    with tempfile.TemporaryDirectory() as temp:
        scenario(Path(temp), mode)
