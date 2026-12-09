//! User-supplied ISO reader; not a full PS2 CDVD device.
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};
pub const SECTOR_SIZE: u64 = 2048;
#[derive(Debug)]
pub struct IsoImage {
    path: PathBuf,
    file: File,
    size: u64,
}
impl IsoImage {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let file = File::open(&path)?;
        let size = file.metadata()?.len();
        Ok(Self { path, file, size })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn size_bytes(&self) -> u64 {
        self.size
    }
    pub fn sector_count(&self) -> u64 {
        self.size / SECTOR_SIZE
    }
    pub fn read_sector(&mut self, lba: u64) -> io::Result<[u8; 2048]> {
        let offset = lba
            .checked_mul(SECTOR_SIZE)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "sector offset overflow"))?;
        if match offset.checked_add(SECTOR_SIZE) {
            Some(end) => end > self.size,
            None => true,
        } {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "sector outside ISO image",
            ));
        }
        self.file.seek(SeekFrom::Start(offset))?;
        let mut sector = [0u8; 2048];
        self.file.read_exact(&mut sector)?;
        Ok(sector)
    }
    pub fn has_iso9660_pvd(&mut self) -> io::Result<bool> {
        if self.sector_count() <= 16 {
            return Ok(false);
        }
        let s = self.read_sector(16)?;
        Ok(&s[1..6] == b"CD001" && s[0] == 1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn temp_iso(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "rustps2-{label}-{}.iso",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn bounds_check_sector() {
        let path = temp_iso("bounds");
        fs::write(&path, [0u8; 16]).unwrap();
        let mut image = IsoImage::open(&path).unwrap();
        assert!(image.read_sector(0).is_err());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn detects_iso9660_primary_volume_descriptor() {
        let path = temp_iso("pvd");
        let mut bytes = vec![0u8; (17 * SECTOR_SIZE) as usize];
        let start = (16 * SECTOR_SIZE) as usize;
        bytes[start] = 1;
        bytes[start + 1..start + 6].copy_from_slice(b"CD001");
        bytes[start + 6] = 1;
        fs::write(&path, bytes).unwrap();
        let mut image = IsoImage::open(&path).unwrap();
        assert!(image.has_iso9660_pvd().unwrap());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_invalid_volume_descriptor_signature() {
        let path = temp_iso("bad-pvd");
        fs::write(&path, vec![0u8; (17 * SECTOR_SIZE) as usize]).unwrap();
        let mut image = IsoImage::open(&path).unwrap();
        assert!(!image.has_iso9660_pvd().unwrap());
        fs::remove_file(path).unwrap();
    }
}
