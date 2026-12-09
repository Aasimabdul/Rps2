//! Input device abstraction scaffold; gilrs polling is planned for peripheral phase.
pub use plugin_api::{InputBackend, InputState};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControllerType {
    DualShock2,
}
