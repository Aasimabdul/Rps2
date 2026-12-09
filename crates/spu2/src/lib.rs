//! SPU2 voices, ADPCM, ADSR and reverb are planned for Phase 5.
pub use plugin_api::AudioBackend;
pub const VOICE_COUNT: usize = 48;
pub const CORE_COUNT: usize = 2;
#[derive(Debug, Clone, Copy, Default)]
pub struct VoiceState {
    pub pitch: u16,
    pub volume_left: i16,
    pub volume_right: i16,
    pub key_on: bool,
}
