//! Bounded memory-region primitives and PS2-sized memory layout scaffold.
#![allow(clippy::manual_is_multiple_of)] // Keep compatibility with the declared Rust 1.75 MSRV.
use std::fmt;
pub const EE_RAM_SIZE: usize = 32 * 1024 * 1024;
pub const IOP_RAM_SIZE: usize = 2 * 1024 * 1024;
pub const EE_SCRATCHPAD_SIZE: usize = 16 * 1024;
pub const VU0_DATA_SIZE: usize = 4 * 1024;
pub const VU1_DATA_SIZE: usize = 16 * 1024;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError { OutOfBounds { address: u32, size: usize, region_size: usize }, Unaligned { address: u32 } }
impl fmt::Display for MemoryError {
 fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result { match self {
 Self::OutOfBounds{address,size,region_size}=>write!(f,"memory out of bounds: {address:#010x} + {size} (region {region_size:#x})"),
 Self::Unaligned{address}=>write!(f,"unaligned 32-bit access at {address:#010x}") } }
}
impl std::error::Error for MemoryError {}
#[derive(Debug,Clone)]
pub struct MemoryRegion { bytes: Vec<u8> }
impl MemoryRegion {
 pub fn new(size:usize)->Self { Self{bytes:vec![0;size]} }
 pub fn len(&self)->usize { self.bytes.len() }
 pub fn is_empty(&self)->bool { self.bytes.is_empty() }
 pub fn read_u8(&self,address:u32)->Result<u8,MemoryError>{ self.bytes.get(address as usize).copied().ok_or(MemoryError::OutOfBounds{address,size:1,region_size:self.len()}) }
 pub fn write_u8(&mut self,address:u32,value:u8)->Result<(),MemoryError>{let n=self.len();let slot=self.bytes.get_mut(address as usize).ok_or(MemoryError::OutOfBounds{address,size:1,region_size:n})?;*slot=value;Ok(())}
 pub fn read_u32(&self,address:u32)->Result<u32,MemoryError>{if address&3!=0{return Err(MemoryError::Unaligned{address})}let s=address as usize;let e=s.checked_add(4).ok_or(MemoryError::OutOfBounds{address,size:4,region_size:self.len()})?;let b=self.bytes.get(s..e).ok_or(MemoryError::OutOfBounds{address,size:4,region_size:self.len()})?;Ok(u32::from_le_bytes([b[0],b[1],b[2],b[3]]))}
 pub fn write_u32(&mut self,address:u32,value:u32)->Result<(),MemoryError>{if address&3!=0{return Err(MemoryError::Unaligned{address})}let s=address as usize;let e=s.checked_add(4).ok_or(MemoryError::OutOfBounds{address,size:4,region_size:self.len()})?;let n=self.len();let b=self.bytes.get_mut(s..e).ok_or(MemoryError::OutOfBounds{address,size:4,region_size:n})?;b.copy_from_slice(&value.to_le_bytes());Ok(())}
 pub fn load(&mut self,offset:usize,source:&[u8])->Result<(),MemoryError>{let address=offset as u32;let end=offset.checked_add(source.len()).ok_or(MemoryError::OutOfBounds{address,size:source.len(),region_size:self.len()})?;let n=self.len();let b=self.bytes.get_mut(offset..end).ok_or(MemoryError::OutOfBounds{address,size:source.len(),region_size:n})?;b.copy_from_slice(source);Ok(())}
}
#[derive(Debug)]
pub struct Ps2Memory { pub ee_ram:MemoryRegion,pub iop_ram:MemoryRegion,pub ee_scratchpad:MemoryRegion,pub vu0_data:MemoryRegion,pub vu1_data:MemoryRegion }
impl Default for Ps2Memory { fn default()->Self{Self{ee_ram:MemoryRegion::new(EE_RAM_SIZE),iop_ram:MemoryRegion::new(IOP_RAM_SIZE),ee_scratchpad:MemoryRegion::new(EE_SCRATCHPAD_SIZE),vu0_data:MemoryRegion::new(VU0_DATA_SIZE),vu1_data:MemoryRegion::new(VU1_DATA_SIZE)}}}
#[cfg(test)] mod tests {use super::*;#[test]fn bounded_words(){let mut m=MemoryRegion::new(16);m.write_u32(4,0x1234abcd).unwrap();assert_eq!(m.read_u32(4).unwrap(),0x1234abcd);assert!(m.read_u32(16).is_err());}#[test]fn ps2_sizes(){let m=Ps2Memory::default();assert_eq!(m.ee_ram.len(),EE_RAM_SIZE);assert_eq!(m.iop_ram.len(),IOP_RAM_SIZE);}}
