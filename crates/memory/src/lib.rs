//! Bounded memory regions and PS2-sized memory layout scaffolding.
use std::{fmt, fs, io, path::Path};

pub const EE_RAM_SIZE: usize = 32 * 1024 * 1024;
pub const IOP_RAM_SIZE: usize = 2 * 1024 * 1024;
pub const EE_SCRATCHPAD_SIZE: usize = 16 * 1024;
pub const VU0_DATA_SIZE: usize = 4 * 1024;
pub const VU1_DATA_SIZE: usize = 16 * 1024;
pub const BIOS_ROM_MAX_SIZE: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    OutOfBounds {
        address: u32,
        size: usize,
        region_size: usize,
    },
    Unaligned {
        address: u32,
    },
    UnalignedHalfword {
        address: u32,
    },
    ReadOnly,
}
impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds {
                address,
                size,
                region_size,
            } => write!(
                f,
                "memory out of bounds: {address:#010x} + {size} (region {region_size:#x})"
            ),
            Self::Unaligned { address } => write!(f, "unaligned 32-bit access at {address:#010x}"),
            Self::UnalignedHalfword { address } => {
                write!(f, "unaligned 16-bit access at {address:#010x}")
            }
            Self::ReadOnly => write!(f, "attempted write to read-only BIOS ROM"),
        }
    }
}
impl std::error::Error for MemoryError {}

#[derive(Debug, Clone)]
pub struct MemoryRegion {
    bytes: Vec<u8>,
}
impl MemoryRegion {
    pub fn new(size: usize) -> Self {
        Self {
            bytes: vec![0; size],
        }
    }
    pub fn len(&self) -> usize {
        self.bytes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
    pub fn read_u8(&self, address: u32) -> Result<u8, MemoryError> {
        self.bytes
            .get(address as usize)
            .copied()
            .ok_or(MemoryError::OutOfBounds {
                address,
                size: 1,
                region_size: self.len(),
            })
    }
    pub fn write_u8(&mut self, address: u32, value: u8) -> Result<(), MemoryError> {
        let len = self.len();
        let slot = self
            .bytes
            .get_mut(address as usize)
            .ok_or(MemoryError::OutOfBounds {
                address,
                size: 1,
                region_size: len,
            })?;
        *slot = value;
        Ok(())
    }
    /// Read a little-endian 16-bit value. Halfword accesses must be 2-byte aligned.
    pub fn read_u16(&self, address: u32) -> Result<u16, MemoryError> {
        if address & 1 != 0 {
            return Err(MemoryError::UnalignedHalfword { address });
        }
        let start = address as usize;
        let end = start.checked_add(2).ok_or(MemoryError::OutOfBounds {
            address,
            size: 2,
            region_size: self.len(),
        })?;
        let bytes = self.bytes.get(start..end).ok_or(MemoryError::OutOfBounds {
            address,
            size: 2,
            region_size: self.len(),
        })?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }
    /// Write a little-endian 16-bit value. Halfword accesses must be 2-byte aligned.
    pub fn write_u16(&mut self, address: u32, value: u16) -> Result<(), MemoryError> {
        if address & 1 != 0 {
            return Err(MemoryError::UnalignedHalfword { address });
        }
        let start = address as usize;
        let end = start.checked_add(2).ok_or(MemoryError::OutOfBounds {
            address,
            size: 2,
            region_size: self.len(),
        })?;
        let len = self.len();
        let bytes = self
            .bytes
            .get_mut(start..end)
            .ok_or(MemoryError::OutOfBounds {
                address,
                size: 2,
                region_size: len,
            })?;
        bytes.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }
    pub fn read_u32(&self, address: u32) -> Result<u32, MemoryError> {
        if address & 3 != 0 {
            return Err(MemoryError::Unaligned { address });
        }
        let start = address as usize;
        let end = start.checked_add(4).ok_or(MemoryError::OutOfBounds {
            address,
            size: 4,
            region_size: self.len(),
        })?;
        let bytes = self.bytes.get(start..end).ok_or(MemoryError::OutOfBounds {
            address,
            size: 4,
            region_size: self.len(),
        })?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }
    pub fn write_u32(&mut self, address: u32, value: u32) -> Result<(), MemoryError> {
        if address & 3 != 0 {
            return Err(MemoryError::Unaligned { address });
        }
        let start = address as usize;
        let end = start.checked_add(4).ok_or(MemoryError::OutOfBounds {
            address,
            size: 4,
            region_size: self.len(),
        })?;
        let len = self.len();
        let bytes = self
            .bytes
            .get_mut(start..end)
            .ok_or(MemoryError::OutOfBounds {
                address,
                size: 4,
                region_size: len,
            })?;
        bytes.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }
    pub fn load(&mut self, offset: usize, source: &[u8]) -> Result<(), MemoryError> {
        let address = offset as u32;
        let end = offset
            .checked_add(source.len())
            .ok_or(MemoryError::OutOfBounds {
                address,
                size: source.len(),
                region_size: self.len(),
            })?;
        let len = self.len();
        let bytes = self
            .bytes
            .get_mut(offset..end)
            .ok_or(MemoryError::OutOfBounds {
                address,
                size: source.len(),
                region_size: len,
            })?;
        bytes.copy_from_slice(source);
        Ok(())
    }
}

/// User-supplied, read-only BIOS image. No firmware is bundled with RustPS2.
#[derive(Debug, Clone, Default)]
pub struct BiosRom {
    bytes: Vec<u8>,
}
impl BiosRom {
    pub fn from_bytes(bytes: Vec<u8>) -> io::Result<Self> {
        if bytes.len() > BIOS_ROM_MAX_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "BIOS image exceeds the 4 MiB mapping",
            ));
        }
        Ok(Self { bytes })
    }
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::from_bytes(fs::read(path)?)
    }
    pub fn len(&self) -> usize {
        self.bytes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
    pub fn read_u32(&self, offset: u32) -> Result<u32, MemoryError> {
        if offset & 3 != 0 {
            return Err(MemoryError::Unaligned { address: offset });
        }
        let start = offset as usize;
        let end = start.checked_add(4).ok_or(MemoryError::OutOfBounds {
            address: offset,
            size: 4,
            region_size: self.len(),
        })?;
        let bytes = self.bytes.get(start..end).ok_or(MemoryError::OutOfBounds {
            address: offset,
            size: 4,
            region_size: self.len(),
        })?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }
}

#[derive(Debug)]
pub struct Ps2Memory {
    pub ee_ram: MemoryRegion,
    pub iop_ram: MemoryRegion,
    pub ee_scratchpad: MemoryRegion,
    pub vu0_data: MemoryRegion,
    pub vu1_data: MemoryRegion,
    pub bios_rom: BiosRom,
}
impl Default for Ps2Memory {
    fn default() -> Self {
        Self {
            ee_ram: MemoryRegion::new(EE_RAM_SIZE),
            iop_ram: MemoryRegion::new(IOP_RAM_SIZE),
            ee_scratchpad: MemoryRegion::new(EE_SCRATCHPAD_SIZE),
            vu0_data: MemoryRegion::new(VU0_DATA_SIZE),
            vu1_data: MemoryRegion::new(VU1_DATA_SIZE),
            bios_rom: BiosRom::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_words() {
        let mut memory = MemoryRegion::new(16);
        memory.write_u32(4, 0x1234_abcd).unwrap();
        assert_eq!(memory.read_u32(4).unwrap(), 0x1234_abcd);
        assert!(memory.read_u32(16).is_err());
    }
    #[test]
    fn halfword_round_trip_is_little_endian() {
        let mut memory = MemoryRegion::new(8);
        memory.write_u16(2, 0x1234).unwrap();
        assert_eq!(memory.read_u16(2).unwrap(), 0x1234);
        assert_eq!(memory.read_u8(2).unwrap(), 0x34);
        assert_eq!(memory.read_u8(3).unwrap(), 0x12);
    }
    #[test]
    fn halfword_access_checks_alignment_and_bounds() {
        let mut memory = MemoryRegion::new(4);
        assert_eq!(
            memory.read_u16(1),
            Err(MemoryError::UnalignedHalfword { address: 1 })
        );
        assert_eq!(
            memory.write_u16(3, 1),
            Err(MemoryError::UnalignedHalfword { address: 3 })
        );
        assert!(matches!(
            memory.read_u16(4),
            Err(MemoryError::OutOfBounds { .. })
        ));
        assert!(matches!(
            memory.write_u16(4, 1),
            Err(MemoryError::OutOfBounds { .. })
        ));
    }
    #[test]
    fn ps2_sizes() {
        let memory = Ps2Memory::default();
        assert_eq!(memory.ee_ram.len(), EE_RAM_SIZE);
        assert_eq!(memory.iop_ram.len(), IOP_RAM_SIZE);
        assert!(memory.bios_rom.is_empty());
    }
    #[test]
    fn bios_rom_is_read_only_by_interface() {
        let bios = BiosRom::from_bytes(vec![0x78, 0x56, 0x34, 0x12]).unwrap();
        assert_eq!(bios.read_u32(0).unwrap(), 0x1234_5678);
        assert!(bios.read_u32(4).is_err());
    }
}
