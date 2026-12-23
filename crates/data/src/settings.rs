use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths::DataPaths;

/// Small UI preferences, stored as JSON next to the database.
///
/// Unknown fields are ignored so a settings file from an older build keeps
/// working, and missing fields fall back to these defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme: String,
    pub ui_language: String,
    pub last_imported_path: Option<String>,
    pub backup_retention: usize,
    pub minimize_to_tray: bool,
    pub weekly_goal_minutes: i32,
    pub font_scale_percent: i32,
    pub high_contrast: bool,
    pub session_reminder_minutes: i32,
    pub dashboard_widget_order: String,
    pub recent_searches: Vec<String>,
    pub show_onboarding: bool,
    pub window_width: f64,
    pub window_height: f64,
    pub is_maximized: bool,
    pub last_page: i32,
    pub low_space_threshold_gb: f64,
    pub show_journey_card: bool,
    pub show_chart_card: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            ui_language: "id".into(),
            last_imported_path: None,
            backup_retention: 20,
            minimize_to_tray: false,
            weekly_goal_minutes: 0,
            font_scale_percent: 100,
            high_contrast: false,
            session_reminder_minutes: 0,
            dashboard_widget_order: String::new(),
            recent_searches: Vec::new(),
            show_onboarding: true,
            window_width: 1280.0,
            window_height: 800.0,
            is_maximized: false,
            last_page: 0,
            low_space_threshold_gb: 100.0,
            show_journey_card: true,
            show_chart_card: true,
        }
    }
}

impl AppSettings {
    pub fn load(paths: &DataPaths) -> Self {
        Self::load_from(&paths.settings_file())
    }

    pub fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, paths: &DataPaths) -> Result<()> {
        self.save_to(&paths.settings_file())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(temp, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_dark_and_indonesian() {
        let settings = AppSettings::default();
        assert_eq!(settings.theme, "dark");
        assert_eq!(settings.ui_language, "id");
        assert_eq!(settings.backup_retention, 20);
    }

    #[test]
    fn unknown_fields_are_ignored() {
        let parsed: AppSettings =
            serde_json::from_str(r#"{"theme":"light","from_the_future":true}"#).expect("parse");
        assert_eq!(parsed.theme, "light");
        assert_eq!(parsed.ui_language, "id");
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("settings.json");
        let settings = AppSettings {
            ui_language: "en".into(),
            ..Default::default()
        };
        settings.save_to(&path).expect("save");
        assert_eq!(AppSettings::load_from(&path), settings);
    }
}
