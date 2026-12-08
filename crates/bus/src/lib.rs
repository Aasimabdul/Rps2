//! Early bus model with RAM/scratchpad address decoding; devices are not cycle-accurate.
use ps2_memory::{MemoryError, Ps2Memory, EE_RAM_SIZE, EE_SCRATCHPAD_SIZE, IOP_RAM_SIZE};
use std::fmt;

pub const EE_RAM_MASK: u32 = (EE_RAM_SIZE as u32) - 1;
pub const EE_SCRATCHPAD_BASE: u32 = 0x7000_0000;
pub const EE_BIOS_BASE: u32 = 0x1fc0_0000;
pub const IOP_RAM_BASE: u32 = 0x1c00_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusError { Memory(MemoryError), UnmappedAddress(u32) }
impl From<MemoryError> for BusError { fn from(value: MemoryError) -> Self { Self::Memory(value) } }
impl fmt::Display for BusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::Memory(e) => write!(f, "{e}"), Self::UnmappedAddress(a) => write!(f, "unmapped bus address {a:#010x}") }
    }
}
impl std::error::Error for BusError {}

#[derive(Debug, Clone, Copy, Default)]
pub struct Timer { pub counter: u32, pub compare: u32, pub enabled: bool, pub interrupt_pending: bool }
impl Timer {
    pub fn tick(&mut self, cycles: u32) {
        if !self.enabled { return; }
        let old = self.counter;
        self.counter = self.counter.wrapping_add(cycles);
        if self.compare != 0 && (self.counter >= self.compare || self.counter < old) { self.interrupt_pending = true; }
    }
    pub fn acknowledge(&mut self) { self.interrupt_pending = false; }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct InterruptController { pub status: u32, pub mask: u32 }
impl InterruptController {
    pub fn raise(&mut self, line: u8) { if line < 32 { self.status |= 1u32 << line; } }
    pub fn clear(&mut self, bits: u32) { self.status &= !bits; }
    pub fn pending(&self) -> u32 { self.status & self.mask }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct DmaChannel { pub madr: u32, pub qwc: u32, pub chcr: u32, pub active: bool }
impl DmaChannel {
    pub fn start(&mut self, address: u32, quadwords: u32, control: u32) { self.madr = address; self.qwc = quadwords; self.chcr = control; self.active = true; }
    pub fn complete(&mut self) { self.active = false; self.qwc = 0; self.chcr &= !(1 << 8); }
}
#[derive(Debug, Default)]
pub struct DmaController {
    pub vif0: DmaChannel, pub vif1: DmaChannel, pub gif: DmaChannel,
    pub sif0: DmaChannel, pub sif1: DmaChannel, pub sif2: DmaChannel,
    pub spr: DmaChannel, pub ipu: DmaChannel,
}

/// A simple bus shell. BIOS ROM, MMIO, cache behavior, and DMA data movement remain TODO.
#[derive(Debug, Default)]
pub struct Ps2Bus {
    pub memory: Ps2Memory,
    pub ee_timer: Timer,
    pub iop_timer: Timer,
    pub intc: InterruptController,
    pub dma: DmaController,
}
/// Translate EE KSEG0/KSEG1 virtual addresses to their physical address.
/// Other addresses are already treated as physical bus addresses by this scaffold.
fn ee_physical_address(address: u32) -> u32 {
    if (0x8000_0000..0xc000_0000).contains(&address) {
        address & 0x1fff_ffff
    } else {
        address
    }
}

fn ee_ram_offset(address: u32) -> Option<u32> {
    let address = ee_physical_address(address);
    let bases = [0x0000_0000, 0x2000_0000, 0x3000_0000];
    bases.into_iter().find_map(|base| {
        let offset = address.checked_sub(base)?;
        (offset < EE_RAM_SIZE as u32).then_some(offset)
    })
}

impl Ps2Bus {
    pub fn read_ee_u8(&self, address: u32) -> Result<u8, BusError> {
        let a=ee_physical_address(address); if let Some(p)=ee_ram_offset(a){return Ok(self.memory.ee_ram.read_u8(p)?)} if a>=EE_SCRATCHPAD_BASE && a-EE_SCRATCHPAD_BASE<EE_SCRATCHPAD_SIZE as u32{return Ok(self.memory.ee_scratchpad.read_u8(a-EE_SCRATCHPAD_BASE)?)} Err(BusError::UnmappedAddress(a))
    }
    pub fn read_ee_u16(&self, address: u32) -> Result<u16, BusError> {
        let a=ee_physical_address(address); if a>=EE_BIOS_BASE && a-EE_BIOS_BASE<0x0040_0000{return Ok(self.memory.bios_rom.read_u16(a-EE_BIOS_BASE)?)} if let Some(p)=ee_ram_offset(a){return Ok(self.memory.ee_ram.read_u16(p)?)} if a>=EE_SCRATCHPAD_BASE && a-EE_SCRATCHPAD_BASE<EE_SCRATCHPAD_SIZE as u32{return Ok(self.memory.ee_scratchpad.read_u16(a-EE_SCRATCHPAD_BASE)?)} Err(BusError::UnmappedAddress(a))
    }
    pub fn write_ee_u16(&mut self, address: u32, value: u16) -> Result<(), BusError> {
        let a=ee_physical_address(address); if a>=EE_BIOS_BASE && a-EE_BIOS_BASE<0x0040_0000{return Err(BusError::Memory(MemoryError::ReadOnly))} if let Some(p)=ee_ram_offset(a){return Ok(self.memory.ee_ram.write_u16(p,value)?)} if a>=EE_SCRATCHPAD_BASE && a-EE_SCRATCHPAD_BASE<EE_SCRATCHPAD_SIZE as u32{return Ok(self.memory.ee_scratchpad.write_u16(a-EE_SCRATCHPAD_BASE,value)?)} Err(BusError::UnmappedAddress(a))
    }
    pub fn read_ee_u32(&self, address: u32) -> Result<u32, BusError> {
        let address = ee_physical_address(address);
        if (address >= EE_BIOS_BASE) && (address - EE_BIOS_BASE < 0x0040_0000) {
            return Ok(self.memory.bios_rom.read_u32(address - EE_BIOS_BASE)?);
        }
        if (address >= EE_SCRATCHPAD_BASE) && (address - EE_SCRATCHPAD_BASE < EE_SCRATCHPAD_SIZE as u32) {
            return Ok(self.memory.ee_scratchpad.read_u32(address - EE_SCRATCHPAD_BASE)?);
        }
        // EE RAM appears in the low physical segment and cached/uncached aliases.
        if let Some(physical) = ee_ram_offset(address) {
            return Ok(self.memory.ee_ram.read_u32(physical)?);
        }
        Err(BusError::UnmappedAddress(address))
    }
    pub fn write_ee_u32(&mut self, address: u32, value: u32) -> Result<(), BusError> {
        let address = ee_physical_address(address);
        if (address >= EE_BIOS_BASE) && (address - EE_BIOS_BASE < 0x0040_0000) {
            return Err(BusError::Memory(MemoryError::ReadOnly));
        }
        if (address >= EE_SCRATCHPAD_BASE) && (address - EE_SCRATCHPAD_BASE < EE_SCRATCHPAD_SIZE as u32) {
            return Ok(self.memory.ee_scratchpad.write_u32(address - EE_SCRATCHPAD_BASE, value)?);
        }
        if let Some(physical) = ee_ram_offset(address) {
            return Ok(self.memory.ee_ram.write_u32(physical, value)?);
        }
        Err(BusError::UnmappedAddress(address))
    }
    pub fn read_iop_u8(&self, address: u32) -> Result<u8, BusError> { let p=address&0x1fff_ffff; if p<IOP_RAM_SIZE as u32{return Ok(self.memory.iop_ram.read_u8(p)?)} if address>=IOP_RAM_BASE && address-IOP_RAM_BASE<IOP_RAM_SIZE as u32{return Ok(self.memory.iop_ram.read_u8(address-IOP_RAM_BASE)?)} Err(BusError::UnmappedAddress(address)) }
    pub fn read_iop_u16(&self, address: u32) -> Result<u16, BusError> { let p=address&0x1fff_ffff; if p<IOP_RAM_SIZE as u32{return Ok(self.memory.iop_ram.read_u16(p)?)} if address>=IOP_RAM_BASE && address-IOP_RAM_BASE<IOP_RAM_SIZE as u32{return Ok(self.memory.iop_ram.read_u16(address-IOP_RAM_BASE)?)} Err(BusError::UnmappedAddress(address)) }
    pub fn write_iop_u16(&mut self, address: u32, value: u16) -> Result<(), BusError> { let p=address&0x1fff_ffff; if p<IOP_RAM_SIZE as u32{return Ok(self.memory.iop_ram.write_u16(p,value)?)} if address>=IOP_RAM_BASE && address-IOP_RAM_BASE<IOP_RAM_SIZE as u32{return Ok(self.memory.iop_ram.write_u16(address-IOP_RAM_BASE,value)?)} Err(BusError::UnmappedAddress(address)) }
    pub fn read_iop_u32(&self, address: u32) -> Result<u32, BusError> {
        let physical = address & 0x1fff_ffff;
        if physical < IOP_RAM_SIZE as u32 { return Ok(self.memory.iop_ram.read_u32(physical)?); }
        if (address >= IOP_RAM_BASE) && (address - IOP_RAM_BASE < IOP_RAM_SIZE as u32) {
            return Ok(self.memory.iop_ram.read_u32(address - IOP_RAM_BASE)?);
        }
        Err(BusError::UnmappedAddress(address))
    }
    pub fn write_iop_u32(&mut self, address: u32, value: u32) -> Result<(), BusError> {
        let physical = address & 0x1fff_ffff;
        if physical < IOP_RAM_SIZE as u32 { return Ok(self.memory.iop_ram.write_u32(physical, value)?); }
        if (address >= IOP_RAM_BASE) && (address - IOP_RAM_BASE < IOP_RAM_SIZE as u32) {
            return Ok(self.memory.iop_ram.write_u32(address - IOP_RAM_BASE, value)?);
        }
        Err(BusError::UnmappedAddress(address))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn timer_interrupt() { let mut t=Timer{counter:0,compare:10,enabled:true,interrupt_pending:false}; t.tick(10); assert!(t.interrupt_pending); }
    #[test] fn interrupt_mask() { let mut i=InterruptController::default(); i.raise(2); i.mask=1<<2; assert_eq!(i.pending(),4); i.clear(4); assert_eq!(i.pending(),0); }
    #[test] fn dma_complete() { let mut d=DmaChannel::default(); d.start(0x1000,4,1<<8); d.complete(); assert!(!d.active); assert_eq!(d.qwc,0); }
    #[test] fn ee_ram_aliases_share_storage() { let mut b=Ps2Bus::default(); b.write_ee_u32(0x100,0x12345678).unwrap(); assert_eq!(b.read_ee_u32(0x20000100).unwrap(),0x12345678); assert_eq!(b.read_ee_u32(0x30000100).unwrap(),0x12345678); }
    #[test] fn scratchpad_is_mapped() { let mut b=Ps2Bus::default(); b.write_ee_u32(EE_SCRATCHPAD_BASE,7).unwrap(); assert_eq!(b.read_ee_u32(EE_SCRATCHPAD_BASE).unwrap(),7); }
    #[test] fn ee_kseg0_and_kseg1_aliases_share_ram() {
        let mut b = Ps2Bus::default();
        b.write_ee_u32(0x8000_0100, 0xfeed_beef).unwrap();
        assert_eq!(b.read_ee_u32(0x0000_0100).unwrap(), 0xfeed_beef);
        assert_eq!(b.read_ee_u32(0xa000_0100).unwrap(), 0xfeed_beef);
    }
    #[test] fn bios_is_reachable_through_kseg1_reset_vector() {
        let mut b = Ps2Bus::default();
        b.memory.bios_rom = ps2_memory::BiosRom::from_bytes(vec![0x78, 0x56, 0x34, 0x12]).unwrap();
        assert_eq!(b.read_ee_u32(0xbfc0_0000).unwrap(), 0x1234_5678);
        assert!(matches!(b.write_ee_u32(0xbfc0_0000, 0), Err(BusError::Memory(MemoryError::ReadOnly))));
    }
    #[test] fn bios_rom_is_mapped_and_read_only() {
        let mut b = Ps2Bus::default();
        b.memory.bios_rom = ps2_memory::BiosRom::from_bytes(vec![0x78, 0x56, 0x34, 0x12]).unwrap();
        assert_eq!(b.read_ee_u32(EE_BIOS_BASE).unwrap(), 0x1234_5678);
        assert!(matches!(b.write_ee_u32(EE_BIOS_BASE, 0), Err(BusError::Memory(MemoryError::ReadOnly))));
    }
    #[test] fn unmapped_addresses_fail() { let b=Ps2Bus::default(); assert!(matches!(b.read_ee_u32(0x10000000),Err(BusError::UnmappedAddress(_)))); }
}
