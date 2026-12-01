use serde::Deserialize;

#[derive(Debug, PartialEq, Clone, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CountdownDirection {
    #[default]
    Down,
    Up,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct CountdownData {
    pub active: bool,
    pub direction: CountdownDirection,
    pub passed: bool,
    pub progress: f64,
    pub remaining_secs: u64,
    pub text: String,
    pub warn: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Countdown {
    pub active: bool,
    pub direction: CountdownDirection,
    pub passed: bool,
    pub progress: f64,
    pub remaining_secs: u64,
    pub text: String,
    pub warning: f64,
}

impl Countdown {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, data: CountdownData) {
        self.active = data.active;
        self.direction = data.direction;
        self.passed = data.passed;
        self.progress = data.progress.clamp(0.0, 1.0);
        self.remaining_secs = data.remaining_secs;
        self.text = data.text;
        self.warning = data.warn;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}
