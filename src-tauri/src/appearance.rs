use crate::db::{sql, Database, Result};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Singularity,
    #[default]
    Infinity,
    Wave,
    Void,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    mode: Mode,
    enabled: bool,
    motion: bool,
    speed: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: Mode::default(),
            enabled: true,
            motion: true,
            speed: 1.0,
        }
    }
}

fn validated(settings: Settings) -> Result<Settings> {
    if !(0.5..=1.5).contains(&settings.speed) {
        return Err("Choose an animation speed between 0.5 and 1.5.".into());
    }
    Ok(settings)
}

pub fn load(db: &Database) -> Result<Settings> {
    let value: Option<String> = db
        .lock()?
        .query_row(
            "SELECT value FROM settings WHERE key='appearance.v1'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql)?;
    match value {
        Some(value) => validated(
            serde_json::from_str(&value).map_err(|_| "Stored appearance settings are invalid.")?,
        ),
        None => Ok(Settings::default()),
    }
}
pub fn save(db: &Database, settings: Settings) -> Result<()> {
    let encoded = serde_json::to_string(&validated(settings)?)
        .map_err(|_| "Appearance settings could not be saved.")?;
    db.lock()?
        .execute(
            "INSERT INTO settings(key,value) VALUES('appearance.v1',?1)
        ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![encoded],
        )
        .map_err(sql)?;
    Ok(())
}

#[cfg(test)]
#[test]
fn appearance_settings_restore_and_invalid_speed_does_not_replace_them() {
    let temp = tempfile::tempdir().unwrap();
    let database = temp.path().join("display.sqlite3");
    let db = Database::open(&database).unwrap();
    assert_eq!(load(&db).unwrap().mode, Mode::Infinity);
    let updated = Settings {
        mode: Mode::Wave,
        motion: false,
        ..Settings::default()
    };
    save(&db, updated).unwrap();
    assert!(save(
        &db,
        Settings {
            speed: 2.0,
            ..updated
        }
    )
    .is_err());
    drop(db);
    let db = Database::open(&database).unwrap();
    let restored = load(&db).unwrap();
    assert_eq!(restored.mode, Mode::Wave);
    assert!(!restored.motion);
    assert_eq!(restored.speed, 1.0);
}
