use super::{native, Event, Phase, Settings};
use crate::db::{sql, Database, Result};
use rusqlite::OptionalExtension;
use std::time::Duration;
use tokio::io::BufReader;
use tokio_util::sync::CancellationToken;

pub(super) trait Synthesizer {
    async fn speak(
        &self,
        phrase: &str,
        voice: (&str, f64),
        limit: Duration,
        cancelled: &CancellationToken,
        emit: &impl Fn(Event) -> Result<()>,
    ) -> Result<()>;
}

pub(super) struct Apple<'a>(pub &'a Settings);

impl Synthesizer for Apple<'_> {
    async fn speak(
        &self,
        phrase: &str,
        voice: (&str, f64),
        limit: Duration,
        cancelled: &CancellationToken,
        emit: &impl Fn(Event) -> Result<()>,
    ) -> Result<()> {
        let mut child = native::worker("speak", Some(serde_json::json!({
            "voice":voice.0, "text":phrase, "rate":voice.1, "volume":self.0.volume, "pitch":self.0.pitch
        }))).await?;
        let mut stdout = BufReader::new(child.stdout.take().ok_or("Invalid playback stream.")?);
        let mut started = false;
        let mut buffer = Vec::new();
        let result = tokio::select! {
            biased;
            _ = cancelled.cancelled() => Err("Playback interrupted.".into()),
            result = tokio::time::timeout(limit.min(Duration::from_secs(45)), async {
                loop {
                    match native::event(&mut stdout, &mut buffer).await? {
                        Some(native::NativeEvent::Speaking) if !started => {
                            started = true;
                            emit(Event::State { phase: Phase::Speaking })?;
                            // AVSpeechSynthesizer callbacks expose playback state without output samples.
                            emit(Event::OutputLevel { level: None })?;
                        }
                        Some(native::NativeEvent::Finished) if started => {
                            if child.wait().await.is_ok_and(|status| status.success()) {
                                return Ok(());
                            }
                            return Err("Native playback did not exit successfully.".into());
                        }
                        Some(native::NativeEvent::Error { code }) => return Err(native::failure(&code).into()),
                        _ => return Err("Native playback ended before confirmation.".into()),
                    }
                }
            }) => result.unwrap_or_else(|_| Err("Playback reached its time limit.".into())),
        };
        if result.is_err() {
            native::stop(&mut child).await;
        }
        result
    }
}

fn credential_like(text: &str) -> bool {
    let lower = text.to_lowercase();
    [
        "password",
        "passphrase",
        "api key",
        "api_key",
        "apikey",
        "credential",
        "contraseña",
        "clave secreta",
        "private key",
        "secret",
        "bearer ",
        "token",
        "ghp_",
        "sk-",
        "ssh-rsa",
        "-----begin",
        "access key",
    ]
    .iter()
    .any(|word| lower.contains(word))
        || lower
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| word.len() >= 22 && word.bytes().any(|b| b.is_ascii_digit()))
}

// Playback is limited to public-facing completed Chat prose, never tool output or source excerpts.
pub(super) fn approved_reply(db: &Database, message: i64) -> Result<(i64, Vec<String>)> {
    let db = db.lock()?;
    let reply: Option<(i64, String, String)> = db.query_row(
        "SELECT c.id,m.content,u.content FROM messages m JOIN conversations c ON m.conversation_id=c.id
         JOIN messages u ON u.id=m.reply_to AND u.conversation_id=c.id
         JOIN context_runs r ON r.message_id=m.id
         WHERE m.id=?1 AND m.role='assistant' AND m.status='complete' AND u.role='user'
           AND c.mode='chat' AND c.workspace_id IS NULL AND c.system_prompt=''
           AND r.memory_refs='[]' AND r.compaction_id IS NULL",
        [message], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
    ).optional().map_err(sql)?;
    let (session, text, user) = reply.ok_or(
        "Playback is limited to completed, unscoped Chat replies without retrieved memory.",
    )?;
    if credential_like(&text) || credential_like(&user) {
        return Err("Playback skipped because this turn may contain credentials.".into());
    }
    let phrases = plain_phrases(&text)?;
    Ok((session, phrases))
}

fn plain_phrases(text: &str) -> Result<Vec<String>> {
    if text.len() > 2200
        || text.contains("http:")
        || text.contains("https:")
        || text.contains('`')
        || text.contains('<')
        || text.contains('>')
        || text.contains('{')
        || text.contains('}')
        || text.contains('[')
        || text.contains(']')
        || text.contains('|')
    {
        return Err(
            "Playback skipped for long or structured output. Read the original reply in Chat."
                .into(),
        );
    }
    let cleaned = text.replace(['*', '#', '_', '~'], " ");
    let cleaned = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() {
        return Err("No plain speech is available.".into());
    }
    let mut phrases: Vec<String> = Vec::new();
    for part in cleaned.split_inclusive(['.', '!', '?', ';']) {
        match phrases.last_mut() {
            Some(current) if current.len() + part.len() <= 400 => current.push_str(part),
            _ if part.len() <= 1800 => phrases.push(part.trim_start().into()),
            _ => return Err("This reply has no bounded speech phrase.".into()),
        }
    }
    if phrases.len() > 8 {
        return Err("This reply exceeds the playback queue limit.".into());
    }
    Ok(phrases)
}

pub(super) fn sample(voice: &str) -> &'static str {
    if voice == super::settings::ES_VOICE {
        "Hola. Esta es una muestra de voz de Continuum."
    } else {
        "Hello. This is how Continuum sounds with this voice."
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    #[test]
    fn playback_rejects_nonfinal_tool_memory_and_credential_like_content() {
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        let session = crate::chat::create(&db, "chat", None).unwrap();
        let user;
        let response;
        {
            let db = db.lock().unwrap();
            db.execute(
                "INSERT INTO messages(conversation_id,role,content,status)
                VALUES(?1,'user','Say something simple','complete')",
                [session],
            )
            .unwrap();
            user = db.last_insert_rowid();
            db.execute(
                "INSERT INTO messages(conversation_id,role,content,status,reply_to)
                VALUES(?1,'assistant','Hello. Welcome to Continuum.','complete',?2)",
                params![session, user],
            )
            .unwrap();
            response = db.last_insert_rowid();
            db.execute(
                "INSERT INTO context_runs(message_id,usage,memory_refs) VALUES(?1,'{}','[]')",
                [response],
            )
            .unwrap();
        }
        assert_eq!(
            approved_reply(&db, response).unwrap().1,
            [String::from("Hello. Welcome to Continuum.")]
        );
        for content in [
            "My password is synthetic.",
            "{ tool: private }",
            "A `code` reference.",
        ] {
            db.lock()
                .unwrap()
                .execute(
                    "UPDATE messages SET content=?1 WHERE id=?2",
                    params![content, response],
                )
                .unwrap();
            assert!(approved_reply(&db, response).is_err());
        }
        db.lock()
            .unwrap()
            .execute(
                "UPDATE messages SET content='hello',status='streaming' WHERE id=?1",
                [response],
            )
            .unwrap();
        assert!(approved_reply(&db, response).is_err());
        db.lock()
            .unwrap()
            .execute(
                "UPDATE messages SET status='complete' WHERE id=?1",
                [response],
            )
            .unwrap();
        db.lock()
            .unwrap()
            .execute(
                "UPDATE context_runs SET memory_refs='[1]' WHERE message_id=?1",
                [response],
            )
            .unwrap();
        assert!(approved_reply(&db, response).is_err());
    }
}
