//! Headless run-mode scaffold. Frame execution and screenshot capture are not implemented.
#[derive(Debug, Clone, Default)]
pub struct RunSummary {
    pub frames_requested: u64,
    pub frames_completed: u64,
    pub avg_fps: Option<f64>,
    pub min_fps: Option<f64>,
    pub max_fps: Option<f64>,
    pub crashed: bool,
}
impl RunSummary {
    pub fn is_complete(&self) -> bool {
        self.frames_completed == self.frames_requested && !self.crashed
    }
}
