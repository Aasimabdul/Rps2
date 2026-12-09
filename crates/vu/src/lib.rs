//! Vector Unit execution is planned for Phase 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorUnit {
    Vu0,
    Vu1,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vector128(pub [f32; 4]);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VuMode {
    Macro,
    Micro,
}
