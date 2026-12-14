# UI-02 console smoke test

Run from the repository root on Debian 13 amd64 with the Rust toolchain,
Python 3, QEMU (`qemu-system-x86`, `seabios`), `cpio`, `gzip`, `xz-utils`,
`busybox-static`, `kmod` and a readable Debian amd64 kernel with matching
Bochs DRM modules and dependency index. Use trusted local packages and a
locally built binary. The script uses `ldd` to collect its runtime libraries.

```sh
cargo build --release --locked -p cloudnas-console
tests/qemu/console.sh
```

By default, the script uses the running kernel release and system packages.
Set `UI02_KERNEL` to the release suffix of `/boot/vmlinuz-*` to test another
installed kernel. For an extracted Debian tree, set `UI02_SYSROOT` to its
absolute path. This redirects kernel, modules, BusyBox, kmod and cpio lookups.
Run `depmod -b "$UI02_SYSROOT/usr" "$UI02_KERNEL"` with the matching kmod
if the extracted modules lack an index. QEMU must be on `PATH`.

Pass backend names to select cases. Set `UI02_RESULTS` to a new directory to
keep SHA-256 digests, serial logs and graphics screenshots. The initramfs is
temporary. For example, to capture only the graphics cases, run

```sh
UI02_RESULTS="$PWD/target/console-$(date +%s)" tests/qemu/console.sh drm fb
```

Each case boots a fresh TCG guest with 512 MiB RAM, no disks, no network,
no host device passthrough and a 60-second timeout. No host root privileges
or KVM are needed. All cases run `cloudnas-console --demo` with simulated
login and check the selected backend, F2, Enter, Esc, Ctrl+C, successful
exit and restoration of the original terminal settings.

| Case | Observation |
| --- | --- |
| `drm`, `fb` | QMP keyboard on tty1. Check the full four-color palette and screen-specific background samples in 800×600 VGA captures. Require the same welcome image byte for byte after Esc. |
| `tty` | QMP keyboard on tty1. Check the actual text in `/dev/vcs1`. VT colors may be quantized. |
| `serial` | Send keys and verify ANSI screen content on ttyS0 at 80×25. |
| `auto-drm` | With both graphics APIs available on tty1, require automatic DRM selection and the same graphics checks. |
| `auto-fb` | Mount tmpfs over the guest's `/dev/dri` only, require fallback to fbdev and run the same graphics checks. |
| `auto` | Omit Bochs modules, verify there is no DRM card or framebuffer and require automatic fallback to tty1. |
| `auto-serial` | Keep Bochs loaded, use ttyS0 without setting a window size and require automatic serial selection. |

These checks cover parts of T-012, T-014 and T-015 in
[the test matrix](../../docs/TESTING.md). ISO boot, production authentication,
physical hardware and owner approval of visual baselines remain separate.
