//! BOOT-02. Detect corruption in the live root. The manifest and its files
//! share the same unsigned initramfs and cannot establish authenticity.
use rustix::fs::{openat2, Mode, OFlags, ResolveFlags, CWD};
use sha2::{Digest, Sha256};
use std::{
    fmt,
    fs::File,
    io::{self, Read},
    os::fd::AsRawFd,
    path::Path,
};

pub const FILES: [&str; 7] = [
    "etc/cloudnas-build",
    "init",
    "bin/busybox",
    "bin/cloudnas-console",
    "lib/x86_64-linux-gnu/ld-linux-x86-64.so.2",
    "lib/x86_64-linux-gnu/libc.so.6",
    "lib/x86_64-linux-gnu/libgcc_s.so.1",
];

const MANIFEST: &str = "etc/cloudnas.sha256";
const MAX_MANIFEST: u64 = 1024;
const MAX_FILE: u64 = 16 * 1024 * 1024;

#[derive(Debug)]
pub enum CheckError {
    Manifest,
    File(&'static str),
    Mismatch(&'static str),
    Progress(io::Error),
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Only names from FILES are displayed. Keep the message within the smallest viewport.
        let short = |path: &'static str| path.trim_start_matches("lib/x86_64-linux-gnu/");
        match self {
            Self::Manifest => f.write_str("Live system checksum list missing or invalid"),
            Self::File(path) => write!(f, "Cannot verify {}", short(path)),
            Self::Mismatch(path) => write!(f, "Checksum mismatch: {}", short(path)),
            Self::Progress(_) => f.write_str("Cannot update boot progress"),
        }
    }
}

impl std::error::Error for CheckError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Progress(e) => Some(e),
            _ => None,
        }
    }
}

// Pin the inode without triggering a device open or waiting on a FIFO. Procfs
// reopens that same descriptor for reading only after the file-type check.
fn regular(root: &File, path: &str, limit: u64) -> io::Result<File> {
    let pin = File::from(openat2(
        root,
        path,
        OFlags::PATH | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::BENEATH | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_XDEV,
    )?);
    let meta = pin.metadata()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    File::open(format!("/proc/self/fd/{}", pin.as_raw_fd()))
}

pub fn read_record(path: &str, limit: u64) -> io::Result<String> {
    let mut text = String::new();
    regular(&File::open("/")?, path, limit)?
        .take(limit + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > limit {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(text)
}

// Validate the entire list before reporting any progress. No path from the
// manifest ever becomes an open argument.
fn hashes(text: &str) -> Result<[&str; FILES.len()], CheckError> {
    let mut lines = text
        .strip_suffix('\n')
        .ok_or(CheckError::Manifest)?
        .split('\n');
    let mut expected = [""; FILES.len()];
    for (slot, name) in expected.iter_mut().zip(FILES) {
        let (hash, path) = lines
            .next()
            .and_then(|s| s.split_once("  "))
            .ok_or(CheckError::Manifest)?;
        if path != name
            || hash.len() != 64
            || !hash.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(CheckError::Manifest);
        }
        *slot = hash;
    }
    if lines.next().is_some() {
        return Err(CheckError::Manifest);
    }
    Ok(expected)
}

fn checksum(root: &File, path: &str) -> io::Result<String> {
    let file = regular(root, path, MAX_FILE)?;
    let mut digest = Sha256::new();
    let bytes = io::copy(&mut file.take(MAX_FILE + 1), &mut digest)?;
    if bytes == 0 || bytes > MAX_FILE {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(format!("{:x}", digest.finalize()))
}

pub fn verify(
    root: &Path,
    mut progress: impl FnMut(usize) -> io::Result<()>,
) -> Result<(), CheckError> {
    let root = openat2(
        CWD,
        root,
        OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
        ResolveFlags::NO_SYMLINKS,
    )
    .map(File::from)
    .map_err(|_| CheckError::Manifest)?;
    let mut text = String::new();
    regular(&root, MANIFEST, MAX_MANIFEST)
        .and_then(|f| f.take(MAX_MANIFEST + 1).read_to_string(&mut text))
        .map_err(|_| CheckError::Manifest)?;
    for (i, (name, expected)) in FILES.iter().zip(hashes(&text)?).enumerate() {
        if checksum(&root, name).map_err(|_| CheckError::File(name))? != expected {
            return Err(CheckError::Mismatch(name));
        }
        progress(i + 1).map_err(CheckError::Progress)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        os::unix::fs::{symlink, DirBuilderExt},
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    struct Fixture(PathBuf);

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    impl Fixture {
        fn new() -> io::Result<Self> {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "cloudnas-check-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::DirBuilder::new().mode(0o700).create(&path)?;
            let fixture = Self(path);
            let mut text = String::new();
            for name in FILES {
                let target = fixture.0.join(name);
                fs::create_dir_all(target.parent().unwrap())?;
                fs::write(target, b"abc")?;
                text.push_str(&format!("{ABC}  {name}\n"));
            }
            fs::write(fixture.0.join(MANIFEST), text)?;
            Ok(fixture)
        }
    }

    #[test]
    fn only_verified_files_advance_progress() -> io::Result<()> {
        let fixture = Fixture::new()?;
        let mut updates = Vec::new();
        let mut record = |n| {
            updates.push(n);
            Ok(())
        };
        verify(&fixture.0, &mut record).unwrap();
        fs::write(fixture.0.join("bin/busybox"), b"abd")?;
        let err = verify(&fixture.0, record).unwrap_err();
        assert!(matches!(err, CheckError::Mismatch("bin/busybox")));
        assert_eq!(err.to_string(), "Checksum mismatch: bin/busybox");
        assert_eq!(updates, [1, 2, 3, 4, 5, 6, 7, 1, 2]);
        Ok(())
    }

    #[test]
    fn invalid_lists_fail_before_any_digest_is_reported() -> io::Result<()> {
        let fixture = Fixture::new()?;
        let path = fixture.0.join(MANIFEST);
        let valid = fs::read_to_string(&path)?;
        for invalid in [
            valid.trim_end().to_owned(),
            format!("{valid}\n"),
            valid.replace('\n', "\r\n"),
            valid.replacen("  ", " ", 1),
            valid.replace(ABC, &ABC.to_uppercase()),
            valid.replace(ABC, &ABC[1..]),
            valid.replace(FILES[6], FILES[5]),
            valid.replace(FILES[6], "../../other"),
            valid
                .lines()
                .rev()
                .map(|line| format!("{line}\n"))
                .collect(),
            "a".repeat(MAX_MANIFEST as usize + 1),
        ] {
            fs::write(&path, invalid)?;
            assert!(matches!(
                verify(&fixture.0, |_| panic!()),
                Err(CheckError::Manifest)
            ));
        }
        Ok(())
    }

    #[test]
    fn symlinks_and_special_files_are_refused() -> io::Result<()> {
        let fixture = Fixture::new()?;
        let check = || verify(&fixture.0, |_| Ok(()));
        let bin = fixture.0.join("bin");
        let moved = fixture.0.join("moved");
        fs::rename(&bin, &moved)?;
        symlink(&moved, &bin)?;
        assert!(matches!(check(), Err(CheckError::File("bin/busybox"))));
        let init = fixture.0.join("init");
        fs::remove_file(&init)?;
        assert!(matches!(check(), Err(CheckError::File("init"))));
        symlink("etc/cloudnas-build", &init)?;
        assert!(matches!(check(), Err(CheckError::File("init"))));
        fs::remove_file(&init)?;
        rustix::fs::mkfifoat(CWD, &init, Mode::RUSR | Mode::WUSR)?;
        assert!(matches!(check(), Err(CheckError::File("init"))));
        Ok(())
    }

    #[test]
    fn oversized_file_and_interrupted_display_stop_the_check() -> io::Result<()> {
        let fixture = Fixture::new()?;
        File::create(fixture.0.join("init"))?.set_len(MAX_FILE + 1)?;
        assert!(matches!(
            verify(&fixture.0, |_| Ok(())),
            Err(CheckError::File("init"))
        ));
        let err = verify(&fixture.0, |_| Err(io::Error::other("private details"))).unwrap_err();
        assert!(matches!(err, CheckError::Progress(_)));
        assert!(!err.to_string().contains("private details"));
        Ok(())
    }
}
