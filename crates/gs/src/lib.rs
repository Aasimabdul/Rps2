//! Graphics Synthesizer model scaffold; no rasterization or wgpu backend yet.
pub use plugin_api::Renderer;
#[derive(Debug, Clone, Copy, Default)]
pub struct GsRegisters {
    pub pmode: u64,
    pub smode2: u64,
    pub dispfb1: u64,
    pub display1: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GsBackendKind {
    SoftwareRasterizer,
    Wgpu,
}
