//! UI-02 graphical backends. The caller owns the active VT and its KD mode.
use drm::buffer::{Buffer, DrmFourcc};
use drm::control::{connector, crtc, dumbbuffer::DumbBuffer, framebuffer as kms, Device};
use drm::Device as _;
use framebuffer::{Bitfield, FixScreeninfo, Framebuffer, VarScreeninfo};
use rustix::fs::{makedev, OFlags};
use std::fs::File;
use std::io::{self, Error, ErrorKind};
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::fs::{FileExt, FileTypeExt, MetadataExt, OpenOptionsExt};

fn node(path: &'static str, major: u32) -> io::Result<File> {
    let file = File::options()
        .read(true)
        .write(true)
        .custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32)
        .open(path)?;
    let meta = file.metadata()?;
    if !meta.file_type().is_char_device() || meta.rdev() != makedev(major, 0) {
        return Err(Error::new(
            ErrorKind::PermissionDenied,
            "unexpected display device",
        ));
    }
    Ok(file)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    size: (u32, u32),
    pitch: usize,
    bytes: usize,
}

impl Layout {
    fn new(size: (u32, u32), pitch: u32) -> io::Result<Self> {
        // Bound allocation and transfer sizes, including any padding per scanline.
        let (width, height) = size;
        let bytes = u64::from(height) * u64::from(pitch);
        if width == 0
            || height == 0
            || u64::from(width) * 4 > u64::from(pitch)
            || bytes > 64 * 1024 * 1024
        {
            return Err(Error::new(
                ErrorKind::Unsupported,
                "invalid or oversized scanout",
            ));
        }
        Ok(Self {
            size,
            pitch: pitch as usize,
            bytes: bytes as usize,
        })
    }

    fn copy(self, pixels: &[u32], target: &mut [u8]) -> io::Result<()> {
        let width = self.size.0 as usize;
        if pixels.len() != width * self.size.1 as usize || target.len() < self.bytes {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "display buffer length mismatch",
            ));
        }
        for (row, dest) in pixels
            .chunks_exact(width)
            .zip(target.chunks_exact_mut(self.pitch))
        {
            for (pixel, bytes) in row.iter().zip(dest.chunks_exact_mut(4)) {
                bytes.copy_from_slice(&pixel.to_le_bytes());
            }
        }
        Ok(())
    }
}

struct Card(File);

impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
impl drm::Device for Card {}
impl Device for Card {}

impl Card {
    fn acquire() -> io::Result<Self> {
        let card = Card(node("/dev/dri/card0", 226)?);
        // Do not use fbdev to bypass another owner's DRM master lock.
        card.acquire_master_lock()
            .map_err(|e| Error::new(ErrorKind::PermissionDenied, e))?;
        Ok(card)
    }
}

pub struct KmsDisplay {
    card: Card,
    connector: connector::Handle,
    saved: crtc::Info,
    surfaces: [(DumbBuffer, kms::Handle); 2],
    active: Option<usize>,
}

impl KmsDisplay {
    pub fn open() -> io::Result<Self> {
        let card = Card::acquire()?;
        let mut output = None;
        for &handle in card.resource_handles()?.connectors() {
            let info = card.get_connector(handle, false)?;
            if info.state() == connector::State::Connected && output.replace(info).is_some() {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "multiple connected displays",
                ));
            }
        }
        let inactive = || Error::new(ErrorKind::Unsupported, "no active KMS output");
        let connector = output.ok_or_else(inactive)?;
        let encoder = card.get_encoder(connector.current_encoder().ok_or_else(inactive)?)?;
        let saved = card.get_crtc(encoder.crtc().ok_or_else(inactive)?)?;
        saved.framebuffer().ok_or_else(inactive)?;
        let (w, h) = saved.mode().ok_or_else(inactive)?.size();
        let size = (u32::from(w), u32::from(h));
        Layout::new(size, size.0 * 4)?;
        // Alternate scanouts so shadow-buffer drivers also see complete frame changes.
        // On setup failure, closing this private DRM file releases its pending resources.
        let surface = || -> io::Result<_> {
            let buffer = card.create_dumb_buffer(size, DrmFourcc::Xrgb8888, 32)?;
            Layout::new(size, buffer.pitch())?;
            let fb = card.add_framebuffer(&buffer, 24, 32)?;
            Ok((buffer, fb))
        };
        let surfaces = [surface()?, surface()?];
        Ok(Self {
            card,
            connector: connector.handle(),
            saved,
            surfaces,
            active: None,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.surfaces[0].0.size()
    }

    pub fn present(&mut self, pixels: &[u32]) -> io::Result<()> {
        let next = usize::from(self.active == Some(0));
        let (buffer, fb) = &mut self.surfaces[next];
        let layout = Layout::new(buffer.size(), buffer.pitch())?;
        layout.copy(pixels, &mut self.card.map_dumb_buffer(buffer)?)?;
        self.card.set_crtc(
            self.saved.handle(),
            Some(*fb),
            (0, 0),
            &[self.connector],
            self.saved.mode(),
        )?;
        self.active = Some(next);
        Ok(())
    }

    pub fn restore(&mut self) -> io::Result<()> {
        if self.active.is_some() {
            self.card.set_crtc(
                self.saved.handle(),
                self.saved.framebuffer(),
                self.saved.position(),
                &[self.connector],
                self.saved.mode(),
            )?;
            self.active = None;
        }
        Ok(())
    }
}

impl Drop for KmsDisplay {
    fn drop(&mut self) {
        let _ = self.restore();
        for (buffer, fb) in self.surfaces {
            let _ = self.card.destroy_framebuffer(fb);
            let _ = self.card.destroy_dumb_buffer(buffer);
        }
        // Closing the private card descriptor also releases DRM master.
    }
}

fn fb_layout(fixed: &FixScreeninfo, var: &VarScreeninfo) -> io::Result<Layout> {
    let channel = |field: &Bitfield, offset| {
        field.offset == offset && field.length == 8 && field.msb_right == 0
    };
    let layout = Layout::new((var.xres, var.yres), fixed.line_length)?;
    // FB_TYPE_PACKED_PIXELS, FB_VISUAL_TRUECOLOR and a linear XRGB8888 viewport.
    if fixed.fb_type != 0
        || fixed.visual != 2
        || layout.bytes > fixed.smem_len as usize
        || var.bits_per_pixel != 32
        || var.grayscale != 0
        || var.nonstd != 0
        || var.xoffset != 0
        || var.yoffset != 0
        || var.rotate != 0
        || var.xres_virtual < var.xres
        || var.yres_virtual < var.yres
        || !channel(&var.red, 16)
        || !channel(&var.green, 8)
        || !channel(&var.blue, 0)
        || var.transp.length != 0
        || cfg!(target_endian = "big")
    {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "fbdev requires linear XRGB8888",
        ));
    }
    Ok(layout)
}

fn query(file: &File) -> io::Result<Layout> {
    let fixed = Framebuffer::get_fix_screeninfo(file).map_err(Error::other)?;
    let var = Framebuffer::get_var_screeninfo(file).map_err(Error::other)?;
    fb_layout(&fixed, &var)
}

pub struct FbDisplay {
    file: File,
    _master: Option<Card>,
    layout: Layout,
    saved: Vec<u8>,
    frame: Vec<u8>,
    dirty: bool,
}

impl FbDisplay {
    pub fn open() -> io::Result<Self> {
        let master = match Card::acquire() {
            Ok(card) => Some(card),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        let file = node("/dev/fb0", 29)?;
        let layout = query(&file)?;
        let mut saved = Vec::new();
        saved
            .try_reserve_exact(layout.bytes)
            .map_err(Error::other)?;
        saved.resize(layout.bytes, 0);
        file.read_exact_at(&mut saved, 0)?;
        // Keep the original contents of padding bytes untouched in every frame.
        let mut frame = Vec::new();
        frame
            .try_reserve_exact(layout.bytes)
            .map_err(Error::other)?;
        frame.extend_from_slice(&saved);
        Ok(Self {
            file,
            _master: master,
            layout,
            saved,
            frame,
            dirty: false,
        })
    }

    pub fn dimensions(&self) -> (u32, u32) {
        self.layout.size
    }

    fn write(&self, bytes: &[u8]) -> io::Result<()> {
        if !crate::terminal::on_active_vt() || query(&self.file)? != self.layout {
            return Err(Error::other("active VT or fbdev mode changed"));
        }
        self.file.write_all_at(bytes, 0)
    }

    pub fn present(&mut self, pixels: &[u32]) -> io::Result<()> {
        self.layout.copy(pixels, &mut self.frame)?;
        // A failed write can still have modified part of the screen.
        self.dirty = true;
        self.write(&self.frame)
    }

    pub fn restore(&mut self) -> io::Result<()> {
        if self.dirty {
            self.write(&self.saved)?;
            self.dirty = false;
        }
        Ok(())
    }
}

impl Drop for FbDisplay {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_bounds_include_pitch_before_allocation() {
        for (width, height, pitch) in [
            (0, 10, 40),
            (10, 0, 40),
            (10, 10, 39),
            (1, 4096, 16385),
            (u32::MAX, u32::MAX, u32::MAX),
        ] {
            let err = Layout::new((width, height), pitch).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::Unsupported);
        }
    }

    #[test]
    fn scanlines_preserve_padding_and_reject_mismatches_before_writing() {
        let layout = Layout::new((2, 2), 12).unwrap();
        let mut frame = [0xff; 24];
        assert!(layout.copy(&[0; 3], &mut frame).is_err());
        assert!(layout.copy(&[0; 5], &mut frame).is_err());
        assert!(layout.copy(&[0; 4], &mut frame[..23]).is_err());
        assert_eq!(frame, [0xff; 24]);
        let pixels = [0x003b7e, 0x0093d1, 0xabcdef, 0x123456];
        layout.copy(&pixels, &mut frame).unwrap();
        assert_eq!(&frame[..8], &[0x7e, 0x3b, 0, 0, 0xd1, 0x93, 0, 0]);
        assert_eq!(&frame[8..12], &[0xff; 4]);
        assert_eq!(&frame[12..20], &[0xef, 0xcd, 0xab, 0, 0x56, 0x34, 0x12, 0]);
        assert_eq!(&frame[20..], &[0xff; 4]);
    }

    #[test]
    #[cfg(target_endian = "little")]
    fn fbdev_requires_a_fully_backed_linear_xrgb_viewport() {
        let channel = |offset| Bitfield {
            offset,
            length: 8,
            msb_right: 0,
        };
        let mut fixed = FixScreeninfo {
            visual: 2,
            line_length: 12,
            smem_len: 24,
            ..Default::default()
        };
        let mut var = VarScreeninfo {
            xres: 2,
            yres: 2,
            xres_virtual: 2,
            yres_virtual: 2,
            bits_per_pixel: 32,
            red: channel(16),
            green: channel(8),
            blue: channel(0),
            ..Default::default()
        };
        assert_eq!(fb_layout(&fixed, &var).unwrap().bytes, 24);
        std::mem::swap(&mut var.red, &mut var.blue);
        assert!(fb_layout(&fixed, &var).is_err());
        std::mem::swap(&mut var.red, &mut var.blue);
        var.yoffset = 1;
        assert!(fb_layout(&fixed, &var).is_err());
        var.yoffset = 0;
        fixed.smem_len = 23;
        assert!(fb_layout(&fixed, &var).is_err());
    }
}
