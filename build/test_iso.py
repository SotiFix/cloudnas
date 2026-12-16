"""CN-004/008/013. Negative package checks need no network, VM or Debian tools."""
import hashlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import iso


class InputTests(unittest.TestCase):
    def setUp(self):
        workspace = tempfile.TemporaryDirectory()
        self.addCleanup(workspace.cleanup)
        self.cache = Path(workspace.name)
        self.package = self.cache / "demo.deb"
        self.data = b"test package"
        digest = hashlib.sha256(self.data).hexdigest()
        lock = self.cache / "lock"
        lock.write_text(f"system demo 1 {digest} pool/main/d/demo/demo.deb\n")
        override = patch.object(iso, "LOCK", lock)
        override.start()
        self.addCleanup(override.stop)

    def test_verified_cache(self):
        self.package.write_bytes(self.data)
        rows = list(iso.packages(self.cache, offline=True))
        self.assertEqual(rows[0][-1], self.package)

    def test_offline_missing_package_never_downloads(self):
        with patch.object(iso, "run") as command:
            with self.assertRaises(FileNotFoundError):
                list(iso.packages(self.cache, offline=True))
            command.assert_not_called()

    def test_corrupt_cache_fails_before_extraction(self):
        self.package.write_bytes(self.data + b"!")
        with self.assertRaisesRegex(ValueError, "checksum failed"):
            list(iso.packages(self.cache, offline=False))

    def test_symlink_refused_even_if_contents_match(self):
        source = self.cache / "other"
        source.write_bytes(self.data)
        self.package.symlink_to(source)
        with self.assertRaisesRegex(ValueError, "regular file"):
            list(iso.packages(self.cache, offline=True))

    def test_corrupt_download_is_never_cached(self):
        def corrupt(*args):
            Path(args[args.index("-o") + 1]).write_bytes(b"corrupt")

        with patch.object(iso, "run", side_effect=corrupt):
            with self.assertRaisesRegex(ValueError, "checksum failed"):
                list(iso.packages(self.cache, offline=False))
        self.assertFalse(self.package.exists())


class LiveFileTests(unittest.TestCase):
    def test_live_checksums_cover_staged_bytes_and_build_id(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for name in iso.LIVE_FILES:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(name.encode())
            iso.live_checksums(root, "012345abcdef-dirty")
            self.assertEqual((root / "etc/cloudnas-build").read_text(), "012345abcdef-dirty\n")
            lines = (root / "etc/cloudnas.sha256").read_text().splitlines()
            self.assertEqual(len(lines), 7)
            for name, line in zip(iso.LIVE_FILES, lines, strict=True):
                digest = hashlib.sha256((root / name).read_bytes()).hexdigest()
                self.assertEqual(line, f"{digest}  {name}")
