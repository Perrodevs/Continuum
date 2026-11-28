use crate::{
    db::{sql, Database, Result},
    integrity::digest,
    provider::ProviderManager,
};
use rusqlite::{params, OptionalExtension};

#[derive(Default)]
pub struct Selection {
    pub hits: Vec<(i64, String)>,
    pub failed: bool,
}

pub async fn rank(
    db: &Database,
    manager: &ProviderManager,
    session: i64,
    input: Option<&str>,
) -> Selection {
    let prepared = || -> Result<Option<_>> {
        let db = db.lock()?;
        if !crate::db::enabled(&db, "retrieve_memory")? {
            return Ok(None);
        }
        let model: String = db
            .query_row(
                "SELECT value FROM settings WHERE key='embedding_model'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?
            .unwrap_or_default();
        if model.is_empty() {
            return Ok(None);
        }
        let prompt = if let Some(input) = input {
            input.to_owned()
        } else {
            db.query_row("SELECT content FROM messages WHERE conversation_id=?1 AND role='user' ORDER BY id DESC LIMIT 1",
                [session],|r|r.get(0)).optional().map_err(sql)?.unwrap_or_default()
        };
        if prompt.trim().is_empty() || crate::automatic_memory::sensitive(&prompt) {
            return Ok(None);
        }
        let workspace: Option<i64> = db
            .query_row(
                "SELECT workspace_id FROM conversations WHERE id=?1",
                [session],
                |r| r.get(0),
            )
            .map_err(sql)?;
        let Some(workspace) = workspace else {
            return Ok(None);
        };
        if !db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM permissions WHERE workspace_id=?1 AND read_enabled=1)",
                [workspace],
                |row| row.get::<_, bool>(0),
            )
            .map_err(sql)?
        {
            return Ok(None);
        }
        let mut statement=db.prepare("SELECT id,body FROM memory m WHERE workspace_id IS ?1 AND pinned=0 AND recall_enabled=1 AND verification<>'disputed'
            AND (topic='' OR NOT EXISTS(SELECT 1 FROM memory x WHERE x.workspace_id IS m.workspace_id AND x.category=m.category
                AND x.topic=m.topic AND x.id<>m.id AND x.verification<>'disputed')) ORDER BY importance DESC,updated_at DESC,id DESC LIMIT 16").map_err(sql)?;
        let candidates = statement
            .query_map(params![workspace], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(sql)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(sql)?;
        let candidates: Vec<_> = candidates
            .into_iter()
            .filter(|(_, text)| !crate::automatic_memory::sensitive(text))
            .collect();
        Ok((!candidates.is_empty()).then_some((model, prompt, candidates)))
    };
    let (model, prompt, candidates) = match prepared() {
        Ok(Some(batch)) => batch,
        Ok(None) => return Selection::default(),
        Err(_) => {
            return Selection {
                failed: true,
                ..Selection::default()
            }
        }
    };
    let mut texts = vec![prompt.chars().take(1200).collect()];
    texts.extend(
        candidates
            .iter()
            .map(|(_, text)| text.chars().take(512).collect::<String>()),
    );
    let Ok(embeddings) = manager.embeddings(&model, &texts).await else {
        return Selection {
            failed: true,
            ..Selection::default()
        };
    };
    let mut matches = candidates
        .into_iter()
        .zip(&embeddings[1..])
        .filter_map(|((id, text), vector)| {
            cosine(&embeddings[0], vector)
                .filter(|score| *score >= 0.45)
                .map(|score| (score, id, digest(text)))
        })
        .collect::<Vec<_>>();
    matches.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Selection {
        hits: matches
            .into_iter()
            .take(5)
            .map(|(_, id, digest)| (id, digest))
            .collect(),
        failed: false,
    }
}

fn cosine(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let (dot, left, right) = a
        .iter()
        .zip(b)
        .fold((0.0, 0.0, 0.0), |(sum, x2, y2), (x, y)| {
            (sum + x * y, x2 + x * x, y2 + y * y)
        });
    let score = dot / (left * right).sqrt();
    score.is_finite().then_some(score)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cosine_rejects_invalid_dimensions_and_zero_vectors() {
        assert_eq!(cosine(&[1.0, 0.0], &[1.0, 0.0]), Some(1.0));
        assert_eq!(cosine(&[1.0, 0.0], &[0.0, 1.0]), Some(0.0));
        assert!(cosine(&[1.0], &[0.0]).is_none());
        assert!(cosine(&[1.0], &[1.0, 0.0]).is_none());
    }
}
