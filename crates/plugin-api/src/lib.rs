//! Stable, backend-neutral interfaces for future replaceable device backends.
pub trait Renderer {
    type Error;
    fn submit_packet(&mut self, packet: &[u8]) -> Result<(), Self::Error>;
    fn present(&mut self) -> Result<(), Self::Error>;
    fn scale(&mut self, factor: u8) -> Result<(), Self::Error>;
}
pub trait AudioBackend {
    type Error;
    fn push_samples(&mut self, interleaved_stereo: &[i16]) -> Result<(), Self::Error>;
    fn latency_frames(&self) -> u32;
}
pub trait InputBackend {
    type Error;
    fn poll(&mut self) -> Result<InputState, Self::Error>;
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputState {
    pub buttons: u16,
    pub left_x: i8,
    pub left_y: i8,
    pub right_x: i8,
    pub right_y: i8,
}
