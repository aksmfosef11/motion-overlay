use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrosshairSettings {
    pub enabled: bool,
    pub size: f32,
    pub thickness: f32,
    pub color: [u8; 4],
}

impl Default for CrosshairSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            size: 30.0,
            thickness: 2.0,
            color: [0, 255, 0, 255],
        }
    }
}

impl CrosshairSettings {
    pub const fn new_const() -> Self {
        Self {
            enabled: true,
            size: 30.0,
            thickness: 2.0,
            color: [0, 255, 0, 255],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameSettings {
    pub enabled: bool,
    pub thickness_percent: f32,
    pub opacity: f32,
    pub color: [u8; 3],
}

impl Default for FrameSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            thickness_percent: 5.0,
            opacity: 100.0,
            color: [0, 0, 0],
        }
    }
}

impl FrameSettings {
    pub const fn new_const() -> Self {
        Self {
            enabled: true,
            thickness_percent: 5.0,
            opacity: 100.0,
            color: [0, 0, 0],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    pub crosshair: CrosshairSettings,
    pub frame: FrameSettings,
}

impl AppSettings {
    const CONFIG_FILE: &'static str = "motion_overlay_config.json";

    pub const fn new_const() -> Self {
        Self {
            crosshair: CrosshairSettings::new_const(),
            frame: FrameSettings::new_const(),
        }
    }

    pub fn load() -> Self {
        let config_path = Self::config_path();
        if config_path.exists() {
            if let Ok(contents) = std::fs::read_to_string(&config_path) {
                if let Ok(settings) = serde_json::from_str(&contents) {
                    return settings;
                }
            }
        }
        let default = Self::default();
        let _ = default.save();
        default
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = Self::config_path();
        let contents = serde_json::to_string_pretty(self)?;
        std::fs::write(config_path, contents)?;
        Ok(())
    }

    fn config_path() -> std::path::PathBuf {
        if let Some(config_dir) = dirs::config_dir() {
            let app_dir = config_dir.join("motion-overlay");
            let _ = std::fs::create_dir_all(&app_dir);
            app_dir.join(Self::CONFIG_FILE)
        } else {
            std::path::PathBuf::from(Self::CONFIG_FILE)
        }
    }
}
