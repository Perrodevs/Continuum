use crate::db::{sql, Database, Result};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const EN_VOICE: &str = "com.apple.voice.compact.en-US.Samantha";
pub const ES_VOICE: &str = "com.apple.voice.compact.es-ES.Monica";

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Es,
}

impl Language {
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }
    fn default_voice(self) -> &'static str {
        match self {
            Self::En => EN_VOICE,
            Self::Es => ES_VOICE,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preference {
    voice: Option<String>,
    rate: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub input_device: Option<String>,
    pub language: Language,
    pub voice: Option<String>,
    pub rate: Option<f64>,
    pub volume: f64,
    pub pitch: f64,
    pub push_to_talk: bool,
    pub auto_submit: bool,
    pub auto_play: bool,
    pub vad: bool,
    pub vad_silence_ms: u32,
    pub personalities: BTreeMap<String, Preference>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            input_device: None,
            language: Language::En,
            voice: None,
            rate: None,
            volume: 0.85,
            pitch: 1.0,
            push_to_talk: false,
            auto_submit: false,
            auto_play: false,
            vad: false,
            vad_silence_ms: 1000,
            personalities: BTreeMap::new(),
        }
    }
}

impl Settings {
    fn validate(&self) -> Result<()> {
        if self
            .input_device
            .as_ref()
            .is_some_and(|id| id.is_empty() || id.len() > 200 || id.chars().any(char::is_control))
            || !(0.0..=1.0).contains(&self.volume)
            || !(0.8..=1.2).contains(&self.pitch)
            || !(400..=3000).contains(&self.vad_silence_ms)
            || self.personalities.len() > 64
            || self.personalities.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "engineer" | "friendly" | "minimal" | "futuristic" | "mentor"
                ) && uuid::Uuid::parse_str(key).is_err()
            })
        {
            return Err("Invalid local audio settings.".into());
        }
        let valid = |voice: Option<&str>, rate: Option<f64>| {
            voice.is_none_or(|id| matches!(id, EN_VOICE | ES_VOICE))
                && rate.is_none_or(|value| (0.75..=1.35).contains(&value))
        };
        if !valid(self.voice.as_deref(), self.rate)
            || self
                .personalities
                .values()
                .any(|value| !valid(value.voice.as_deref(), value.rate))
        {
            return Err("Invalid voice or speaking rate.".into());
        }
        Ok(())
    }

    pub fn effective(&self, personality: Option<&str>) -> (&str, f64) {
        let preference = personality.and_then(|id| self.personalities.get(id));
        let voice = self
            .voice
            .as_deref()
            .or_else(|| preference.and_then(|item| item.voice.as_deref()))
            .unwrap_or_else(|| self.language.default_voice());
        let rate = self
            .rate
            .or_else(|| preference.and_then(|item| item.rate))
            .unwrap_or(1.0);
        (voice, rate)
    }
}

pub fn load(db: &Database) -> Result<Settings> {
    let stored: Option<String> = db
        .lock()?
        .query_row(
            "SELECT value FROM settings WHERE key='voice.v1'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql)?;
    let settings: Settings = stored
        .map(|json| serde_json::from_str(&json))
        .transpose()
        .map_err(|_| "Stored voice configuration is invalid.")?
        .unwrap_or_default();
    settings.validate()?;
    Ok(settings)
}

pub fn save(db: &Database, settings: &Settings) -> Result<()> {
    settings.validate()?;
    let value = serde_json::to_string(settings).map_err(|_| "Cannot encode voice preferences.")?;
    db.lock()?
        .execute(
            "INSERT INTO settings(key,value) VALUES('voice.v1',?1)
        ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            [value],
        )
        .map_err(sql)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_survive_restart_and_explicit_voice_wins_over_personality() {
        let file = tempfile::NamedTempFile::new().unwrap();
        {
            let db = Database::open(file.path()).unwrap();
            let mut settings = load(&db).unwrap();
            assert!(!settings.enabled && !settings.auto_submit && !settings.auto_play);
            settings.language = Language::Es;
            settings.personalities.insert(
                "mentor".into(),
                Preference {
                    voice: Some(EN_VOICE.into()),
                    rate: Some(0.8),
                },
            );
            assert_eq!(settings.effective(Some("mentor")), (EN_VOICE, 0.8));
            settings.voice = Some(ES_VOICE.into());
            save(&db, &settings).unwrap();
            settings.voice = Some("remote voice".into());
            assert!(save(&db, &settings).is_err());
        }
        let db = Database::open(file.path()).unwrap();
        assert_eq!(
            load(&db).unwrap().effective(Some("mentor")),
            (ES_VOICE, 0.8)
        );
    }
}
