//! Patch schema scaffolding only; CRC calculation and patch application are not implemented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamePatchSet {
    pub schema_version: u32,
    pub game_id: String,
    pub crc32: u32,
    pub patches: Vec<GamePatch>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamePatch {
    pub id: String,
    pub kind: PatchKind,
    pub enabled_by_default: bool,
    pub description: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchKind {
    Widescreen,
    FrameRate,
    CompatibilityHack,
}
impl GamePatchSet {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.schema_version != 1 {
            return Err("unsupported patch schema version");
        }
        if self.game_id.trim().is_empty() {
            return Err("game_id must not be empty");
        }
        if self.patches.iter().any(|p| p.id.trim().is_empty()) {
            return Err("patch id must not be empty");
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unknown_schema() {
        let db = GamePatchSet {
            schema_version: 99,
            game_id: "SLUS-00000".into(),
            crc32: 0,
            patches: vec![],
        };
        assert!(db.validate().is_err());
    }
}
