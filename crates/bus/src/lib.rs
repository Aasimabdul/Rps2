//! Early bus model with RAM/scratchpad address decoding; devices are not cycle-accurate.
use ps2_memory::{MemoryError, Ps2Memory, EE_RAM_SIZE, EE_SCRATCHPAD_SIZE, IOP_RAM_SIZE};
use std::fmt;

pub const EE_RAM_MASK: u32 = (EE_RAM_SIZE as u32) - 1;
pub const EE_SCRATCHPAD_BASE: u32 = 0x7000_0000;
pub const EE_BIOS_BASE: u32 = 0x1fc0_0000;
pub const IOP_RAM_BASE: u32 = 0x1c00_0000;
pub const IOP_BIOS_BASE: u32 = 0x1fc0_0000;
const BIOS_MAPPING_SIZE: u32 = 0x0040_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusError {
    Memory(MemoryError),
    UnmappedAddress(u32),
}
impl From<MemoryError> for BusError {
    fn from(value: MemoryError) -> Self {
        Self::Memory(value)
    }
}
impl fmt::Display for BusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Memory(e) => write!(f, "{e}"),
            Self::UnmappedAddress(a) => write!(f, "unmapped bus address {a:#010x}"),
        }
    }
}
impl std::error::Error for BusError {}

#[derive(Debug, Clone, Copy, Default)]
pub struct Timer {
    pub counter: u32,
    pub compare: u32,
    pub enabled: bool,
    pub interrupt_pending: bool,
}
impl Timer {
    pub fn tick(&mut self, cycles: u32) {
        if !self.enabled {
            return;
        }
        let old = self.counter;
        self.counter = self.counter.wrapping_add(cycles);
        if self.compare != 0 && (self.counter >= self.compare || self.counter < old) {
            self.interrupt_pending = true;
        }
    }
    pub fn acknowledge(&mut self) {
        self.interrupt_pending = false;
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct InterruptController {
    pub status: u32,
    pub mask: u32,
}
impl InterruptController {
    pub fn raise(&mut self, line: u8) {
        if line < 32 {
            self.status |= 1u32 << line;
        }
    }
    pub fn clear(&mut self, bits: u32) {
        self.status &= !bits;
    }
    pub fn pending(&self) -> u32 {
        self.status & self.mask
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct DmaChannel {
    pub madr: u32,
    pub qwc: u32,
    pub chcr: u32,
    pub active: bool,
}
impl DmaChannel {
    pub fn start(&mut self, address: u32, quadwords: u32, control: u32) {
        self.madr = address;
        self.qwc = quadwords;
        self.chcr = control;
        self.active = true;
    }
    pub fn complete(&mut self) {
        self.active = false;
        self.qwc = 0;
        self.chcr &= !(1 << 8);
    }
}
#[derive(Debug, Default)]
pub struct DmaController {
    pub vif0: DmaChannel,
    pub vif1: DmaChannel,
    pub gif: DmaChannel,
    pub sif0: DmaChannel,
    pub sif1: DmaChannel,
    pub sif2: DmaChannel,
    pub spr: DmaChannel,
    pub ipu: DmaChannel,
}

/// A simple bus shell. MMIO, cache behavior, and DMA data movement remain TODO.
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

fn iop_physical_address(address: u32) -> u32 {
    if (0x8000_0000..0xc000_0000).contains(&address) {
        address & 0x1fff_ffff
    } else {
        address
    }
}

impl Ps2Bus {
    pub fn read_ee_u32(&self, address: u32) -> Result<u32, BusError> {
        let address = ee_physical_address(address);
        if (EE_BIOS_BASE..EE_BIOS_BASE + BIOS_MAPPING_SIZE).contains(&address) {
            return Ok(self.memory.bios_rom.read_u32(address - EE_BIOS_BASE)?);
        }
        if (EE_SCRATCHPAD_BASE..EE_SCRATCHPAD_BASE + EE_SCRATCHPAD_SIZE as u32).contains(&address) {
            return Ok(self
                .memory
                .ee_scratchpad
                .read_u32(address - EE_SCRATCHPAD_BASE)?);
        }
        // EE RAM appears in the low physical segment and cached/uncached aliases.
        if let Some(physical) = ee_ram_offset(address) {
            return Ok(self.memory.ee_ram.read_u32(physical)?);
        }
        Err(BusError::UnmappedAddress(address))
    }

    pub fn write_ee_u32(&mut self, address: u32, value: u32) -> Result<(), BusError> {
        let address = ee_physical_address(address);
        if (EE_BIOS_BASE..EE_BIOS_BASE + BIOS_MAPPING_SIZE).contains(&address) {
            return Err(BusError::Memory(MemoryError::ReadOnly));
        }
        if (EE_SCRATCHPAD_BASE..EE_SCRATCHPAD_BASE + EE_SCRATCHPAD_SIZE as u32)
            .contains(&address)
        {
            return Ok(self
                .memory
                .ee_scratchpad
                .write_u32(address - EE_SCRATCHPAD_BASE, value)?);
        }
        if let Some(physical) = ee_ram_offset(address) {
            return Ok(self.memory.ee_ram.write_u32(physical, value)?);
        }
        Err(BusError::UnmappedAddress(address))
    }

    pub fn read_iop_u32(&self, address: u32) -> Result<u32, BusError> {
        let physical = iop_physical_address(address);
        if (IOP_BIOS_BASE..IOP_BIOS_BASE + BIOS_MAPPING_SIZE).contains(&physical) {
            return Ok(self.memory.bios_rom.read_u32(physical - IOP_BIOS_BASE)?);
        }
        if physical < IOP_RAM_SIZE as u32 {
            return Ok(self.memory.iop_ram.read_u32(physical)?);
        }
        if (IOP_RAM_BASE..IOP_RAM_BASE + IOP_RAM_SIZE as u32).contains(&physical) {
            return Ok(self.memory.iop_ram.read_u32(physical - IOP_RAM_BASE)?);
        }
        Err(BusError::UnmappedAddress(address))
    }

    pub fn write_iop_u32(&mut self, address: u32, value: u32) -> Result<(), BusError> {
        let physical = iop_physical_address(address);
        if (IOP_BIOS_BASE..IOP_BIOS_BASE + BIOS_MAPPING_SIZE).contains(&physical) {
            return Err(BusError::Memory(MemoryError::ReadOnly));
        }
        if physical < IOP_RAM_SIZE as u32 {
            return Ok(self.memory.iop_ram.write_u32(physical, value)?);
        }
        if (IOP_RAM_BASE..IOP_RAM_BASE + IOP_RAM_SIZE as u32).contains(&physical) {
            return Ok(self
                .memory
                .iop_ram
                .write_u32(physical - IOP_RAM_BASE, value)?);
        }
        Err(BusError::UnmappedAddress(address))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_interrupt() {
        let mut timer = Timer {
            counter: 0,
            compare: 10,
            enabled: true,
            interrupt_pending: false,
        };
        timer.tick(10);
        assert!(timer.interrupt_pending);
    }

    #[test]
    fn interrupt_mask() {
        let mut controller = InterruptController::default();
        controller.raise(2);
        controller.mask = 1 << 2;
        assert_eq!(controller.pending(), 4);
        controller.clear(4);
        assert_eq!(controller.pending(), 0);
    }

    #[test]
    fn dma_complete() {
        let mut dma = DmaChannel::default();
        dma.start(0x1000, 4, 1 << 8);
        dma.complete();
        assert!(!dma.active);
        assert_eq!(dma.qwc, 0);
    }

    #[test]
    fn ee_ram_aliases_share_storage() {
        let mut bus = Ps2Bus::default();
        bus.write_ee_u32(0x100, 0x1234_5678).unwrap();
        assert_eq!(bus.read_ee_u32(0x2000_0100).unwrap(), 0x1234_5678);
        assert_eq!(bus.read_ee_u32(0x3000_0100).unwrap(), 0x1234_5678);
    }

    #[test]
    fn scratchpad_is_mapped() {
        let mut bus = Ps2Bus::default();
        bus.write_ee_u32(EE_SCRATCHPAD_BASE, 7).unwrap();
        assert_eq!(bus.read_ee_u32(EE_SCRATCHPAD_BASE).unwrap(), 7);
    }

    #[test]
    fn ee_kseg0_and_kseg1_aliases_share_ram() {
        let mut bus = Ps2Bus::default();
        bus.write_ee_u32(0x8000_0100, 0xfeed_beef).unwrap();
        assert_eq!(bus.read_ee_u32(0x0000_0100).unwrap(), 0xfeed_beef);
        assert_eq!(bus.read_ee_u32(0xa000_0100).unwrap(), 0xfeed_beef);
    }

    #[test]
    fn bios_is_reachable_through_kseg1_reset_vector() {
        let mut bus = Ps2Bus::default();
        bus.memory.bios_rom =
            ps2_memory::BiosRom::from_bytes(vec![0x78, 0x56, 0x34, 0x12]).unwrap();
        assert_eq!(bus.read_ee_u32(0xbfc0_0000).unwrap(), 0x1234_5678);
        assert!(matches!(
            bus.write_ee_u32(0xbfc0_0000, 0),
            Err(BusError::Memory(MemoryError::ReadOnly))
        ));
    }

    #[test]
    fn bios_rom_is_mapped_and_read_only() {
        let mut bus = Ps2Bus::default();
        bus.memory.bios_rom =
            ps2_memory::BiosRom::from_bytes(vec![0x78, 0x56, 0x34, 0x12]).unwrap();
        assert_eq!(bus.read_ee_u32(EE_BIOS_BASE).unwrap(), 0x1234_5678);
        assert!(matches!(
            bus.write_ee_u32(EE_BIOS_BASE, 0),
            Err(BusError::Memory(MemoryError::ReadOnly))
        ));
    }

    #[test]
    fn iop_ram_kseg_aliases_share_storage() {
        let mut bus = Ps2Bus::default();
        bus.write_iop_u32(0x9c00_0100, 0xfeed_beef).unwrap();
        assert_eq!(bus.read_iop_u32(0x1c00_0100).unwrap(), 0xfeed_beef);
        assert_eq!(bus.read_iop_u32(0xbc00_0100).unwrap(), 0xfeed_beef);
    }

    #[test]
    fn iop_bios_is_reachable_through_reset_vector_and_read_only() {
        let mut bus = Ps2Bus::default();
        bus.memory.bios_rom =
            ps2_memory::BiosRom::from_bytes(vec![0x78, 0x56, 0x34, 0x12]).unwrap();
        assert_eq!(bus.read_iop_u32(0xbfc0_0000).unwrap(), 0x1234_5678);
        assert_eq!(bus.read_iop_u32(0x9fc0_0000).unwrap(), 0x1234_5678);
        assert_eq!(bus.read_iop_u32(IOP_BIOS_BASE).unwrap(), 0x1234_5678);
        assert!(matches!(
            bus.write_iop_u32(0xbfc0_0000, 0),
            Err(BusError::Memory(MemoryError::ReadOnly))
        ));
    }

    #[test]
    fn unmapped_addresses_fail() {
        let bus = Ps2Bus::default();
        assert!(matches!(
            bus.read_ee_u32(0x1000_0000),
            Err(BusError::UnmappedAddress(_))
        ));
    }

    #[test]
    fn iop_low_ram_and_segmented_ram_aliases_share_storage() {
        let mut bus = Ps2Bus::default();
        bus.write_iop_u32(0x0000_0200, 0x1357_9bdf).unwrap();
        assert_eq!(bus.read_iop_u32(0x0000_0200).unwrap(), 0x1357_9bdf);
        assert_eq!(bus.read_iop_u32(IOP_RAM_BASE + 0x200).unwrap(), 0x1357_9bdf);
        assert_eq!(bus.read_iop_u32(0x8000_0200).unwrap(), 0x1357_9bdf);
        assert_eq!(bus.read_iop_u32(0xa000_0200).unwrap(), 0x1357_9bdf);
    }

    #[test]
    fn iop_ram_last_word_is_mapped_but_next_word_is_not() {
        let mut bus = Ps2Bus::default();
        let last_word = IOP_RAM_SIZE as u32 - 4;
        bus.write_iop_u32(last_word, 0xa5a5_5a5a).unwrap();
        assert_eq!(
            bus.read_iop_u32(IOP_RAM_BASE + last_word).unwrap(),
            0xa5a5_5a5a
        );
        assert!(matches!(
            bus.read_iop_u32(IOP_RAM_SIZE as u32),
            Err(BusError::UnmappedAddress(_))
        ));
        assert!(matches!(
            bus.write_iop_u32(IOP_RAM_BASE + IOP_RAM_SIZE as u32, 1),
            Err(BusError::UnmappedAddress(_))
        ));
    }

    #[test]
    fn ee_and_iop_unmapped_writes_are_rejected_without_ram_mutation() {
        let mut bus = Ps2Bus::default();
        bus.write_ee_u32(0x100, 0x1122_3344).unwrap();
        bus.write_iop_u32(0x100, 0x5566_7788).unwrap();

        assert!(matches!(
            bus.write_ee_u32(0x1000_0000, 0),
            Err(BusError::UnmappedAddress(_))
        ));
        assert!(matches!(
            bus.write_iop_u32(0x0800_0000, 0),
            Err(BusError::UnmappedAddress(_))
        ));

        assert_eq!(bus.read_ee_u32(0x100).unwrap(), 0x1122_3344);
        assert_eq!(bus.read_iop_u32(0x100).unwrap(), 0x5566_7788);
    }
}
