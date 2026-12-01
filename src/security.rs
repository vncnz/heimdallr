use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MicCameraStatus {
    pub mic_active: Vec<String>,
    pub camera_active: Vec<String>,
    #[serde(skip)]
    pub pristine: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct PipewireStatus {
    pub mic_active: Vec<String>,
    pub camera_active: Vec<String>,
}

impl PipewireStatus {
    pub fn into_mic_camera_status(self) -> MicCameraStatus {
        MicCameraStatus {
            mic_active: self.mic_active,
            camera_active: self.camera_active,
            pristine: true,
        }
    }
}