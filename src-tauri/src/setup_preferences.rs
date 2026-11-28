use crate::db::{sql, Database, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

const KEY: &str = "setup_experience_v1";
const LAST_STEP: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Simple,
    Advanced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experience {
    pub mode: Mode,
    pub step: u8,
    pub completed: bool,
    pub invitation_dismissed: bool,
}

fn load(conn: &Connection) -> Result<Experience> {
    let stored: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key=?1", [KEY], |row| {
            row.get(0)
        })
        .optional()
        .map_err(sql)?;
    if let Some(raw) = stored {
        let parsed: Experience =
            serde_json::from_str(&raw).map_err(|_| "Stored onboarding preferences are invalid.")?;
        validate(parsed)?;
        return Ok(parsed);
    }
    let existing: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM conversations)
          OR EXISTS(SELECT 1 FROM workspaces)
          OR EXISTS(SELECT 1 FROM memory)
          OR EXISTS(SELECT 1 FROM settings WHERE key='model')",
            [],
            |row| row.get(0),
        )
        .map_err(sql)?;
    Ok(Experience {
        mode: if existing {
            Mode::Advanced
        } else {
            Mode::Simple
        },
        step: 0,
        completed: false,
        invitation_dismissed: existing,
    })
}

fn validate(experience: Experience) -> Result<()> {
    if experience.step > LAST_STEP || (experience.completed && experience.step != LAST_STEP) {
        return Err("Invalid setup step.".into());
    }
    Ok(())
}

pub fn get(db: &Database) -> Result<Experience> {
    let conn = db.lock()?;
    let experience = load(&conn)?;
    // Pin the default at first read so creating a chat does not change modes.
    write(&conn, experience)?;
    Ok(experience)
}

fn write(conn: &Connection, experience: Experience) -> Result<()> {
    let value = serde_json::to_string(&experience).map_err(|_| "Unable to save onboarding.")?;
    conn.execute(
        "INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value WHERE settings.value<>excluded.value",
        params![KEY,value],
    ).map_err(sql)?;
    Ok(())
}

pub fn save(db: &Database, experience: Experience) -> Result<()> {
    validate(experience)?;
    write(&*db.lock()?, experience)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_defaults_stay_simple_after_chat_and_existing_profiles_keep_advanced() {
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        assert_eq!(get(&db).unwrap().mode, Mode::Simple);
        crate::chat::create(&db, "chat", None).unwrap();
        assert_eq!(get(&db).unwrap().mode, Mode::Simple);

        let prior = Database::open(std::path::Path::new(":memory:")).unwrap();
        crate::chat::create(&prior, "agent", None).unwrap();
        let prefs = get(&prior).unwrap();
        assert_eq!(prefs.mode, Mode::Advanced);
        assert!(prefs.invitation_dismissed);
    }

    #[test]
    fn resumable_skip_completion_and_mode_changes_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("setup.sqlite3");
        let db = Database::open(&path).unwrap();
        let mut experience = get(&db).unwrap();
        experience.step = 2;
        experience.invitation_dismissed = true;
        save(&db, experience).unwrap();
        drop(db);
        let db = Database::open(&path).unwrap();
        assert_eq!(get(&db).unwrap(), experience);
        assert!(save(
            &db,
            Experience {
                completed: true,
                ..experience
            }
        )
        .is_err());
        experience.mode = Mode::Advanced;
        experience.step = LAST_STEP;
        experience.completed = true;
        save(&db, experience).unwrap();
        drop(db);
        let db = Database::open(&path).unwrap();
        assert_eq!(get(&db).unwrap(), experience);
        assert_eq!(crate::db::schema_version(&db.lock().unwrap()).unwrap(), 15);
    }
}
