use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SettingKind {
    Boolean,
    Number,
    String,
    Select,
    Hotkey,
    Textarea,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingDef {
    pub key: String,
    #[serde(rename = "type")]
    pub kind: SettingKind,
    pub default: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<SelectOption>>,
    pub label: String,
    pub category: String,
    pub description: String,
}

pub fn settings_schema() -> Vec<SettingDef> {
    vec![
        SettingDef {
            key: "general.startWithWindows".into(),
            kind: SettingKind::Boolean,
            default: json!(false),
            min: None,
            max: None,
            options: None,
            label: "Start with Windows".into(),
            category: "General".into(),
            description: "Launch Copse automatically when you sign in.".into(),
        },
        SettingDef {
            key: "general.showTrayIcon".into(),
            kind: SettingKind::Boolean,
            default: json!(true),
            min: None,
            max: None,
            options: None,
            label: "Show tray icon".into(),
            category: "General".into(),
            description: "Keep Copse accessible from the Windows system tray.".into(),
        },
        SettingDef {
            key: "hotkeys.togglePopup".into(),
            kind: SettingKind::Hotkey,
            default: json!("Ctrl+Shift+V"),
            min: None,
            max: None,
            options: None,
            label: "Toggle popup".into(),
            category: "Hotkeys".into(),
            description: "Global shortcut to open or hide the clipboard popup.".into(),
        },
        SettingDef {
            key: "hotkeys.openMain".into(),
            kind: SettingKind::Hotkey,
            default: json!("Ctrl+Shift+M"),
            min: None,
            max: None,
            options: None,
            label: "Open main window".into(),
            category: "Hotkeys".into(),
            description: "Global shortcut to open the full Copse window.".into(),
        },
        SettingDef {
            key: "popup.itemsPerPage".into(),
            kind: SettingKind::Number,
            default: json!(15),
            min: Some(5),
            max: Some(50),
            options: None,
            label: "Items per page".into(),
            category: "Popup".into(),
            description: "Number of clipboard items shown per popup page.".into(),
        },
        SettingDef {
            key: "popup.closeOnPaste".into(),
            kind: SettingKind::Boolean,
            default: json!(true),
            min: None,
            max: None,
            options: None,
            label: "Close popup after paste".into(),
            category: "Popup".into(),
            description: "Hide the popup immediately when pasting an item.".into(),
        },
        SettingDef {
            key: "appearance.theme".into(),
            kind: SettingKind::Select,
            default: json!("light"),
            min: None,
            max: None,
            options: Some(vec![
                SelectOption {
                    label: "Light".into(),
                    value: "light".into(),
                },
                SelectOption {
                    label: "Dark".into(),
                    value: "dark".into(),
                },
            ]),
            label: "Theme".into(),
            category: "Appearance".into(),
            description: "Color theme for the popup and main window.".into(),
        },
        SettingDef {
            key: "appearance.acrylic".into(),
            kind: SettingKind::Boolean,
            default: json!(true),
            min: None,
            max: None,
            options: None,
            label: "Windows Acrylic".into(),
            category: "Appearance".into(),
            description: "Use native Windows Acrylic translucency on windows.".into(),
        },
        SettingDef {
            key: "appearance.fontSize".into(),
            kind: SettingKind::Number,
            default: json!(14),
            min: Some(12),
            max: Some(18),
            options: None,
            label: "Font size (px)".into(),
            category: "Appearance".into(),
            description: "Base font size for clipboard previews.".into(),
        },
        SettingDef {
            key: "appearance.introAnimation".into(),
            kind: SettingKind::Select,
            default: json!("once"),
            min: None,
            max: None,
            options: Some(vec![
                SelectOption {
                    label: "Once per launch".into(),
                    value: "once".into(),
                },
                SelectOption {
                    label: "Every time".into(),
                    value: "every".into(),
                },
                SelectOption {
                    label: "Off".into(),
                    value: "off".into(),
                },
            ]),
            label: "Intro animation".into(),
            category: "Appearance".into(),
            description: "Play the Copse brand intro when opening the main window.".into(),
        },
        SettingDef {
            key: "appearance.showTransforms".into(),
            kind: SettingKind::Boolean,
            default: json!(true),
            min: None,
            max: None,
            options: None,
            label: "Show text transforms".into(),
            category: "Appearance".into(),
            description: "Show Transform controls (Trim, UPPERCASE, JSON Prettify) on text items."
                .into(),
        },
        SettingDef {
            key: "appearance.showSmartPreviews".into(),
            kind: SettingKind::Boolean,
            default: json!(true),
            min: None,
            max: None,
            options: None,
            label: "Show color swatches & link badges".into(),
            category: "Appearance".into(),
            description: "Display color squares on hex/RGB values and domain badges on URLs."
                .into(),
        },
        SettingDef {
            key: "capture.maxImageMb".into(),
            kind: SettingKind::Number,
            default: json!(25),
            min: Some(1),
            max: Some(100),
            options: None,
            label: "Max image size (MB)".into(),
            category: "Capture".into(),
            description: "Images larger than this limit are skipped.".into(),
        },
        SettingDef {
            key: "capture.ignoredApps".into(),
            kind: SettingKind::Textarea,
            default: json!("keepassxc.exe\n1password.exe\nbitwarden.exe"),
            min: None,
            max: None,
            options: None,
            label: "Ignored apps (one executable per line)".into(),
            category: "Capture".into(),
            description: "Copies from these apps are never stored.".into(),
        },
        SettingDef {
            key: "capture.paused".into(),
            kind: SettingKind::Boolean,
            default: json!(false),
            min: None,
            max: None,
            options: None,
            label: "Pause capture".into(),
            category: "Capture".into(),
            description: "Temporarily stop recording clipboard changes.".into(),
        },
        SettingDef {
            key: "search.matchMode".into(),
            kind: SettingKind::Select,
            default: json!("substring"),
            min: None,
            max: None,
            options: Some(vec![
                SelectOption {
                    label: "Substring (FTS5 Trigram)".into(),
                    value: "substring".into(),
                },
                SelectOption {
                    label: "Prefix".into(),
                    value: "prefix".into(),
                },
            ]),
            label: "Match mode".into(),
            category: "Search".into(),
            description: "How 3+ character search queries are matched.".into(),
        },
        SettingDef {
            key: "storage.enableLimits".into(),
            kind: SettingKind::Boolean,
            default: json!(false),
            min: None,
            max: None,
            options: None,
            label: "Enable storage limits (optional)".into(),
            category: "Storage".into(),
            description: "Off by default. History never auto-expires unless enabled.".into(),
        },
        SettingDef {
            key: "storage.maxItems".into(),
            kind: SettingKind::Number,
            default: json!(5000),
            min: Some(100),
            max: Some(100000),
            options: None,
            label: "Max stored items".into(),
            category: "Storage".into(),
            description: "Warn or prune when active items reach this count.".into(),
        },
        SettingDef {
            key: "storage.maxSizeMb".into(),
            kind: SettingKind::Number,
            default: json!(250),
            min: Some(10),
            max: Some(5000),
            options: None,
            label: "Max storage size (MB)".into(),
            category: "Storage".into(),
            description: "Maximum combined database and images size.".into(),
        },
        SettingDef {
            key: "storage.warnAtPercent".into(),
            kind: SettingKind::Number,
            default: json!(90),
            min: Some(50),
            max: Some(100),
            options: None,
            label: "Popup warning threshold (%)".into(),
            category: "Storage".into(),
            description: "Show a quick-clear banner in the popup when usage hits this %.".into(),
        },
        SettingDef {
            key: "storage.autoPruneOnLimit".into(),
            kind: SettingKind::Boolean,
            default: json!(false),
            min: None,
            max: None,
            options: None,
            label: "Auto-prune oldest unpinned items".into(),
            category: "Storage".into(),
            description: "Automatically move oldest unpinned items to Trash when over limit."
                .into(),
        },
        SettingDef {
            key: "storage.autoClearTrashDays".into(),
            kind: SettingKind::Number,
            default: json!(0),
            min: Some(0),
            max: Some(365),
            options: None,
            label: "Auto-empty Trash after (days, 0 = off)".into(),
            category: "Storage".into(),
            description: "Permanently delete Trash items older than N days (0 = never).".into(),
        },
        SettingDef {
            key: "privacy.maskSecrets".into(),
            kind: SettingKind::Boolean,
            default: json!(false),
            min: None,
            max: None,
            options: None,
            label: "Mask secret-like previews".into(),
            category: "Privacy".into(),
            description: "Visually mask tokens or API keys in previews without deleting them."
                .into(),
        },
        SettingDef {
            key: "privacy.maskCustomPatterns".into(),
            kind: SettingKind::Textarea,
            default: json!(""),
            min: None,
            max: None,
            options: None,
            label: "Custom secret prefixes (one per line)".into(),
            category: "Privacy".into(),
            description: "Extra prefixes (e.g. xoxb-, npm_) to mask in previews.".into(),
        },
        SettingDef {
            key: "privacy.clearOnExit".into(),
            kind: SettingKind::Boolean,
            default: json!(false),
            min: None,
            max: None,
            options: None,
            label: "Clear unpinned history on quit".into(),
            category: "Privacy".into(),
            description: "Automatically clear unpinned items when quitting Copse.".into(),
        },
    ]
}

#[derive(Clone)]
pub struct SettingsStore {
    values: Arc<RwLock<HashMap<String, Value>>>,
    path: PathBuf,
}

impl SettingsStore {
    pub fn load(path: PathBuf) -> Self {
        let mut map = HashMap::new();
        for def in settings_schema() {
            map.insert(def.key, def.default);
        }

        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(saved) = serde_json::from_str::<HashMap<String, Value>>(&raw)
        {
            for (k, v) in saved {
                if map.contains_key(&k) {
                    map.insert(k, v);
                }
            }
        }

        Self {
            values: Arc::new(RwLock::new(map)),
            path,
        }
    }

    pub fn get_all(&self) -> HashMap<String, Value> {
        self.values.read().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn get_value(&self, key: &str) -> Option<Value> {
        self.values.read().ok().and_then(|g| g.get(key).cloned())
    }

    pub fn get_bool(&self, key: &str, fallback: bool) -> bool {
        self.get_value(key)
            .and_then(|v| v.as_bool())
            .unwrap_or(fallback)
    }

    pub fn get_i64(&self, key: &str, fallback: i64) -> i64 {
        self.get_value(key)
            .and_then(|v| v.as_i64())
            .unwrap_or(fallback)
    }

    pub fn get_string(&self, key: &str, fallback: &str) -> String {
        self.get_value(key)
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| fallback.to_string())
    }

    pub fn set(&self, key: &str, value: Value) -> Result<HashMap<String, Value>, String> {
        let schema = settings_schema();
        let def = schema
            .into_iter()
            .find(|d| d.key == key)
            .ok_or_else(|| format!("Unknown setting: {key}"))?;

        if let (Some(min), Some(max), Some(n)) = (def.min, def.max, value.as_i64())
            && (n < min || n > max)
        {
            return Err(format!("{key} must be between {min} and {max}"));
        }

        {
            let mut guard = self
                .values
                .write()
                .map_err(|_| "Settings lock poisoned".to_string())?;
            guard.insert(key.to_string(), value);
        }
        self.persist()?;
        Ok(self.get_all())
    }

    pub fn reset(&self, key: &str) -> Result<HashMap<String, Value>, String> {
        let def = settings_schema()
            .into_iter()
            .find(|d| d.key == key)
            .ok_or_else(|| format!("Unknown setting: {key}"))?;
        self.set(key, def.default)
    }

    fn persist(&self) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create settings dir: {e}"))?;
        }
        let map = self.get_all();
        let json = serde_json::to_string_pretty(&map)
            .map_err(|e| format!("Failed to serialize settings: {e}"))?;
        fs::write(&self.path, json).map_err(|e| format!("Failed to write settings: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_persist_validate_and_reset() {
        let path = std::env::temp_dir().join("copse_settings_test.json");
        let _ = fs::remove_file(&path);

        let store = SettingsStore::load(path.clone());
        assert_eq!(store.get_value("popup.itemsPerPage"), Some(json!(15)));
        assert!(store.set("popup.itemsPerPage", json!(200)).is_err());

        store
            .set("popup.itemsPerPage", json!(25))
            .expect("set valid");
        let reloaded = SettingsStore::load(path.clone());
        assert_eq!(reloaded.get_value("popup.itemsPerPage"), Some(json!(25)));

        reloaded.reset("popup.itemsPerPage").expect("reset");
        assert_eq!(reloaded.get_value("popup.itemsPerPage"), Some(json!(15)));
        let _ = fs::remove_file(&path);
    }
}
