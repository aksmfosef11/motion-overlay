use serde::{Deserialize, Serialize};

/// The optional centre cross. Off by default: most FPS games already draw one,
/// and a second one on top is both redundant and against some games' rules.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CrosshairSettings {
    pub enabled: bool,
    pub size: f32,
    pub thickness: f32,
    pub color: [u8; 4],
}

impl CrosshairSettings {
    const DEFAULT: Self = Self {
        enabled: false,
        size: 30.0,
        thickness: 2.0,
        color: [0, 255, 0, 255],
    };
}

impl Default for CrosshairSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What the peripheral rest frame looks like. Only one is ever shown:
/// stacking mitigation techniques can cancel their benefit (Kelly et al. 2025).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameStyle {
    /// Grains with the scene visible between them (Cao et al. 2021).
    Dots,
    /// Level line at both screen edges (Hemmerich et al. 2020).
    Horizon,
    /// Classic field-of-view restrictor (Fernandes & Feiner 2016).
    Vignette,
}

/// Sizes are visual angles, as in the papers, so they hold for any monitor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestFrameSettings {
    pub style: FrameStyle,
    /// Field of view (°) around the screen centre that is left untouched.
    pub inner_fov: i32,
    /// Field of view (°) from which the pattern has its full strength.
    pub outer_fov: i32,
    /// Opacity (%) while the camera is still.
    pub rest_opacity: i32,
    /// Opacity (%) while the camera is turning fast.
    pub turn_opacity: i32,
    /// Share of the periphery covered by dots (%).
    pub dot_density: i32,
    /// Dot diameter in tenths of a degree.
    pub dot_size: i32,
    /// Makes half of the dots white, to keep them visible in dark games.
    pub white_dots: bool,
    /// Distance from the eyes to the screen (cm).
    pub viewing_distance: i32,
    /// 1 = only fast turns count, 10 = slow turns count too.
    pub sensitivity: i32,
    /// Show the frame only while the mouse cursor is hidden, i.e. during mouse-look.
    pub only_in_game: bool,
}

impl RestFrameSettings {
    /// The rest-frame settings of Cao & Kopper (2023): black 1.5° grains covering
    /// 50%, clear within 36°, full from 80°, and opacity rising linearly from 0 to
    /// 100% with visual motion. The last three fields have no counterpart there.
    const DEFAULT: Self = Self {
        style: FrameStyle::Dots,
        inner_fov: 36,
        outer_fov: 80,
        rest_opacity: 0,
        turn_opacity: 100,
        dot_density: 50,
        dot_size: 15,
        white_dots: false,
        viewing_distance: 60,
        sensitivity: 5,
        only_in_game: true,
    };

    /// Switches to a style with the values of the study behind it, keeping what
    /// describes the player's own setup.
    pub fn use_published_values(&mut self, style: FrameStyle) {
        *self = Self {
            style,
            // Hemmerich et al. (2020) showed the horizon all the time. The restrictor
            // of Fernandes & Feiner (2016) has the same angles as the dots.
            rest_opacity: if style == FrameStyle::Horizon { 100 } else { 0 },
            viewing_distance: self.viewing_distance,
            sensitivity: self.sensitivity,
            only_in_game: self.only_in_game,
            ..Self::DEFAULT
        };
    }
}

impl Default for RestFrameSettings {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub crosshair: CrosshairSettings,
    pub rest_frame: RestFrameSettings,
}

impl AppSettings {
    const CONFIG_FILE: &'static str = "motion_overlay_config.json";

    pub const DEFAULT: Self = Self {
        crosshair: CrosshairSettings::DEFAULT,
        rest_frame: RestFrameSettings::DEFAULT,
    };

    /// Loads the saved settings. The flag is true when no rest-frame settings
    /// were saved yet: a first run, or an upgrade from 0.1.
    pub fn load() -> (Self, bool) {
        let contents = std::fs::read_to_string(Self::config_path()).unwrap_or_default();
        Self::parse(&contents)
    }

    fn parse(contents: &str) -> (Self, bool) {
        let json: serde_json::Value = serde_json::from_str(contents).unwrap_or_default();
        let first_run = json.get("rest_frame").is_none();
        let settings: Self = serde_json::from_value(json).unwrap_or_default();
        (settings.clamped(), first_run)
    }

    /// Keeps hand-edited files inside the ranges the settings window offers.
    fn clamped(mut self) -> Self {
        for slider in &SLIDERS {
            let value = (slider.get)(&self).clamp(slider.min, slider.max);
            (slider.set)(&mut self, value);
        }
        self
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let contents = serde_json::to_string_pretty(self)?;
        std::fs::write(Self::config_path(), contents)?;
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

/// A numeric setting and its valid range.
pub struct Slider {
    pub ko: &'static str,
    pub en: &'static str,
    pub min: i32,
    pub max: i32,
    pub get: fn(&AppSettings) -> i32,
    pub set: fn(&mut AppSettings, i32),
}

/// How many of `SLIDERS` belong to the rest frame; the others are the crosshair's.
pub const FRAME_SLIDERS: usize = 8;

pub static SLIDERS: [Slider; 10] = [
    Slider {
        ko: "비우는 중앙 (°)", en: "Clear centre (°)", min: 10, max: 60,
        get: |s| s.rest_frame.inner_fov, set: |s, v| s.rest_frame.inner_fov = v,
    },
    Slider {
        ko: "최대 농도 지점 (°)", en: "Full strength at (°)", min: 30, max: 120,
        get: |s| s.rest_frame.outer_fov, set: |s, v| s.rest_frame.outer_fov = v,
    },
    Slider {
        ko: "평소 농도 (%)", en: "Resting opacity (%)", min: 0, max: 100,
        get: |s| s.rest_frame.rest_opacity, set: |s, v| s.rest_frame.rest_opacity = v,
    },
    Slider {
        ko: "회전 시 농도 (%)", en: "Turning opacity (%)", min: 0, max: 100,
        get: |s| s.rest_frame.turn_opacity, set: |s, v| s.rest_frame.turn_opacity = v,
    },
    Slider {
        ko: "점 밀도 (%)", en: "Dot density (%)", min: 5, max: 75,
        get: |s| s.rest_frame.dot_density, set: |s, v| s.rest_frame.dot_density = v,
    },
    Slider {
        ko: "점 크기 (0.1°)", en: "Dot size (0.1°)", min: 1, max: 70,
        get: |s| s.rest_frame.dot_size, set: |s, v| s.rest_frame.dot_size = v,
    },
    Slider {
        ko: "눈과 화면 거리 (cm)", en: "Eyes to screen (cm)", min: 30, max: 200,
        get: |s| s.rest_frame.viewing_distance, set: |s, v| s.rest_frame.viewing_distance = v,
    },
    Slider {
        ko: "회전 민감도", en: "Turn sensitivity", min: 1, max: 10,
        get: |s| s.rest_frame.sensitivity, set: |s, v| s.rest_frame.sensitivity = v,
    },
    Slider {
        ko: "조준점 크기", en: "Cross size", min: 10, max: 100,
        get: |s| s.crosshair.size as i32, set: |s, v| s.crosshair.size = v as f32,
    },
    Slider {
        ko: "조준점 굵기", en: "Cross thickness", min: 1, max: 10,
        get: |s| s.crosshair.thickness as i32, set: |s, v| s.crosshair.thickness = v as f32,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_broken_file_gives_defaults() {
        for contents in ["", "not json", "[]"] {
            assert_eq!(AppSettings::parse(contents), (AppSettings::DEFAULT, true));
        }
    }

    #[test]
    fn upgrade_from_0_1_keeps_the_crosshair() {
        let old = r#"{
            "crosshair": {"enabled": true, "size": 40.0, "thickness": 3.0, "color": [255, 0, 255, 255]},
            "frame": {"enabled": true, "thickness_percent": 5.0, "opacity": 100.0, "color": [0, 0, 0]}
        }"#;
        let (settings, first_run) = AppSettings::parse(old);
        assert!(first_run);
        assert!(settings.crosshair.enabled);
        assert_eq!(settings.crosshair.size, 40.0);
        assert_eq!(settings.crosshair.color, [255, 0, 255, 255]);
        assert_eq!(settings.rest_frame, RestFrameSettings::DEFAULT);
    }

    #[test]
    fn saved_settings_round_trip() {
        let mut settings = AppSettings::DEFAULT;
        settings.rest_frame.style = FrameStyle::Horizon;
        settings.rest_frame.turn_opacity = 80;
        let json = serde_json::to_string(&settings).unwrap();
        assert_eq!(AppSettings::parse(&json), (settings, false));
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let (settings, _) = AppSettings::parse(r#"{"rest_frame": {"dot_density": 0, "inner_fov": 500}}"#);
        assert_eq!(settings.rest_frame.dot_density, 5);
        assert_eq!(settings.rest_frame.inner_fov, 60);
    }

    #[test]
    fn published_values_replace_the_look_but_keep_the_setup() {
        let mut frame = RestFrameSettings { dot_size: 3, white_dots: true, viewing_distance: 80, sensitivity: 8, ..RestFrameSettings::DEFAULT };
        frame.use_published_values(FrameStyle::Dots);
        assert_eq!(frame, RestFrameSettings { viewing_distance: 80, sensitivity: 8, ..RestFrameSettings::DEFAULT });
        frame.use_published_values(FrameStyle::Horizon);
        assert_eq!(frame.rest_opacity, 100);
    }
}
