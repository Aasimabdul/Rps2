//! Serialization/compression is planned; this crate does not yet serialize emulator state.
pub const SAVE_STATE_MAGIC: &[u8; 8] = b"RUSTPS2S";
pub const SAVE_STATE_VERSION: u32 = 1;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveStateHeader {
    pub version: u32,
    pub payload_len: u64,
}
impl SaveStateHeader {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != SAVE_STATE_VERSION {
            return Err("unsupported save-state version");
        }
        Ok(())
    }
}
