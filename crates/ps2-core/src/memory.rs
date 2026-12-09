#![allow(clippy::manual_is_multiple_of)] // Keep compatibility with the declared Rust 1.75 MSRV.

use std::fmt;

/// Simple little-endian byte memory for synthetic tests. Not a PS2 memory map.
#[derive(Debug, Clone)]
pub struct Memory {
    bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    OutOfBounds { address: u32, size: usize },
    Unaligned { address: u32 },
}

impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds { address, size } => write!(
                f,
                "memory access out of bounds: address={address:#x}, size={size}"
            ),
            Self::Unaligned { address } => write!(f, "unaligned word access: address={address:#x}"),
        }
    }
}
impl std::error::Error for MemoryError {}

impl Memory {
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

    pub fn read_u32(&self, address: u32) -> Result<u32, MemoryError> {
        if address % 4 != 0 {
            return Err(MemoryError::Unaligned { address });
        }
        let start = address as usize;
        let end = start
            .checked_add(4)
            .ok_or(MemoryError::OutOfBounds { address, size: 4 })?;
        let slice = self
            .bytes
            .get(start..end)
            .ok_or(MemoryError::OutOfBounds { address, size: 4 })?;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    pub fn write_u32(&mut self, address: u32, value: u32) -> Result<(), MemoryError> {
        if address % 4 != 0 {
            return Err(MemoryError::Unaligned { address });
        }
        let start = address as usize;
        let end = start
            .checked_add(4)
            .ok_or(MemoryError::OutOfBounds { address, size: 4 })?;
        let slice = self
            .bytes
            .get_mut(start..end)
            .ok_or(MemoryError::OutOfBounds { address, size: 4 })?;
        slice.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_round_trip() {
        let mut memory = Memory::new(64);
        memory.write_u32(8, 0x1234_abcd).unwrap();
        assert_eq!(memory.read_u32(8).unwrap(), 0x1234_abcd);
    }

    #[test]
    fn rejects_unaligned_access() {
        let memory = Memory::new(64);
        assert_eq!(
            memory.read_u32(2),
            Err(MemoryError::Unaligned { address: 2 })
        );
    }

    #[test]
    fn rejects_out_of_bounds_access() {
        let memory = Memory::new(8);
        assert!(matches!(
            memory.read_u32(8),
            Err(MemoryError::OutOfBounds { .. })
        ));
    }
}
