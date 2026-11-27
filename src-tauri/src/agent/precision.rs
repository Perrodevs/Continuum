//! Resolve every instruction against the same immutable preimage.
use crate::{agent_workspace::MAX_FILE, db::Result, integrity::digest};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::ops::Range;

#[derive(Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Edit {
    ReplaceExact {
        anchor: String,
        text: String,
    },
    InsertBefore {
        anchor: String,
        text: String,
    },
    InsertAfter {
        anchor: String,
        text: String,
    },
    ReplaceRange {
        first: usize,
        last: usize,
        anchor: String,
        text: String,
    },
    DeleteRange {
        first: usize,
        last: usize,
        anchor: String,
    },
    CreateFile {
        text: String,
    },
}

pub(super) fn schema(allow_creation: bool) -> Value {
    let mut choices = Vec::new();
    for (name, keys) in [
        ("replace_exact", &["anchor", "text"][..]),
        ("insert_before", &["anchor", "text"]),
        ("insert_after", &["anchor", "text"]),
        ("replace_range", &["first", "last", "anchor", "text"]),
        ("delete_range", &["first", "last", "anchor"]),
        ("create_file", &["text"]),
    ] {
        if name == "create_file" && !allow_creation {
            continue;
        }
        let mut props = json!({"op":{"type":"string","enum":[name]}});
        for key in keys {
            props[key] = if matches!(*key, "first" | "last") {
                json!({"type":"integer","minimum":1})
            } else {
                json!({"type":"string"})
            };
        }
        choices.push(json!({"type":"object","additionalProperties":false,"properties":props,"required":std::iter::once("op").chain(keys.iter().copied()).collect::<Vec<_>>() }));
    }
    json!({"type":"object","additionalProperties":false,"required":["tool","version","path","expected","edits","reason"],
        "properties":{"tool":{"type":"string","enum":["precision_edit"]},"version":{"type":"integer","enum":[1]},
        "path":{"type":"string"},"expected":{"type":"string"},"edits":{"type":"array","minItems":1,"maxItems":12,"items":{"anyOf":choices}},"reason":{"type":"string"}}})
}

/// A single localized compiler error can use a verbatim, unique line as an anchor.
pub(super) fn diagnostic_anchor(source: &str, line: usize) -> Option<&str> {
    let anchor = source.lines().nth(line.checked_sub(1)?)?;
    (anchor.len() <= 240 && unique(source, anchor).is_ok()).then_some(anchor)
}

pub(super) fn matches_line(edits: &[Edit], line: &str) -> bool {
    matches!(edits, [Edit::ReplaceExact {anchor,text}] if anchor==line && text!=line && !text.contains(['\n','\r']) && text.len()<=512)
}

pub(super) fn focus_on_line(action: &mut Value, anchor: &str) {
    let edits = &mut action["properties"]["edits"];
    edits["maxItems"] = json!(1);
    edits["items"] = json!({"type":"object","additionalProperties":false,
        "required":["op","anchor","text"],"properties":{
            "op":{"type":"string","enum":["replace_exact"]},
            "anchor":{"type":"string","enum":[anchor]},"text":{"type":"string","maxLength":512}}});
}

fn unique(source: &str, anchor: &str) -> Result<Range<usize>> {
    let start = source
        .find(anchor)
        .filter(|_| !anchor.is_empty())
        .ok_or("Precision anchor missing or empty.")?;
    let next = start + source[start..].chars().next().unwrap().len_utf8();
    if source[next..].contains(anchor) {
        return Err("Precision anchor ambiguous. Include adjacent source text.".into());
    }
    Ok(start..start + anchor.len())
}

pub(super) fn render(
    version: u8,
    expected: &str,
    before: Option<&str>,
    edits: &[Edit],
) -> Result<String> {
    if version != 1 || edits.is_empty() || edits.len() > 12 {
        return Err("Unsupported precision version or edit count.".into());
    }
    let Some(source) = before else {
        return match edits {
            [Edit::CreateFile { text }] if expected == "absent" && text.len() <= MAX_FILE => {
                Ok(text.clone())
            }
            _ => Err("Creation requires an absent target and one create_file operation.".into()),
        };
    };
    if digest(source) != expected {
        return Err("Precision source hash changed. Inspect the current file.".into());
    }
    let crlf = source.contains("\r\n");
    let plain = source.replace("\r\n", "\n");
    if plain.contains('\r')
        || (crlf && source.matches('\n').count() != source.matches("\r\n").count())
    {
        return Err("Mixed or unsupported source line endings.".into());
    }
    let normalize = |text: &str| -> Result<String> {
        let s = text.replace("\r\n", "\n");
        if s.contains('\r') {
            Err("Unsupported carriage return in precision edit.".into())
        } else {
            Ok(s)
        }
    };
    let mut offsets = vec![0];
    offsets.extend(plain.match_indices('\n').map(|(i, _)| i + 1));
    let lines = plain.split_inclusive('\n').count();
    let mut spans = Vec::new();
    for edit in edits {
        let (reference, write, text) = match edit {
            Edit::ReplaceExact { anchor, text }
            | Edit::InsertBefore { anchor, text }
            | Edit::InsertAfter { anchor, text } => {
                let r = unique(&plain, &normalize(anchor)?)?;
                let write = match edit {
                    Edit::InsertBefore { .. } => r.start..r.start,
                    Edit::InsertAfter { .. } => r.end..r.end,
                    _ => r.clone(),
                };
                (r, write, normalize(text)?)
            }
            Edit::ReplaceRange {
                first,
                last,
                anchor,
                ..
            }
            | Edit::DeleteRange {
                first,
                last,
                anchor,
            } => {
                if *first == 0 || first > last || *last > lines {
                    return Err("Precision line range outside source.".into());
                }
                let r = offsets[first - 1]..offsets.get(*last).copied().unwrap_or(plain.len());
                if plain[r.clone()] != normalize(anchor)? {
                    return Err("Precision range text differs from the observed lines.".into());
                }
                let text = if let Edit::ReplaceRange { text, .. } = edit {
                    normalize(text)?
                } else {
                    String::new()
                };
                (r.clone(), r, text)
            }
            Edit::CreateFile { .. } => return Err("Creation target already exists.".into()),
        };
        if spans
            .iter()
            .any(|(r, w, _): &(Range<usize>, Range<usize>, String)| {
                r.start < reference.end && reference.start < r.end || w.start == write.start
            })
        {
            return Err("Precision edits overlap or share an insertion point.".into());
        }
        spans.push((reference, write, text));
    }
    spans.sort_by_key(|(_, w, _)| std::cmp::Reverse(w.start));
    let mut result = plain.clone();
    for (_, w, text) in spans {
        result.replace_range(w, &text);
    }
    if result == plain {
        return Err("Precision proposal makes no change.".into());
    }
    if crlf {
        result = result.replace('\n', "\r\n");
    }
    if result.len() > MAX_FILE || source.starts_with('\u{feff}') != result.starts_with('\u{feff}') {
        return Err("Precision output exceeds limits or changes the encoding marker.".into());
    }
    Ok(result)
}

/// Keep the original envelope and valid slots immutable during one bounded schema retry.
pub(super) struct Repair {
    action: Value,
    slots: Vec<usize>,
}

impl Repair {
    pub(super) fn capture(raw: &str, target: &str) -> Option<Self> {
        let doc: Value = serde_json::from_str(raw).ok()?;
        let [action] = doc["actions"].as_array()?.as_slice() else {
            return None;
        };
        if action["tool"] != "precision_edit" || action["version"] != 1 || action["path"] != target
        {
            return None;
        }
        let edits = action["edits"].as_array()?;
        if edits.len() > 12 {
            return None;
        }
        let slots: Vec<_> = edits
            .iter()
            .enumerate()
            .filter_map(|(i, v)| {
                serde_json::from_value::<Edit>(v.clone())
                    .is_err()
                    .then_some(i)
            })
            .collect();
        if slots.is_empty() || slots.len() == edits.len() {
            return None;
        }
        Some(Self {
            action: action.clone(),
            slots,
        })
    }
    pub(super) fn schema(&self) -> Value {
        json!({"type":"object","additionalProperties":false,"required":["repairs"],"properties":{"repairs":{"type":"array","minItems":self.slots.len(),"maxItems":self.slots.len(),"items":schema(self.action["expected"] == "absent")["properties"]["edits"]["items"]}}})
    }
    pub(super) fn hint(&self) -> String {
        format!("Repair only malformed edit slots {:?} (zero-based), in order. The application retains the original target, source hash and other instructions. Return only the repairs array in its object.",self.slots)
    }
    pub(super) fn merge(&self, raw: &str) -> Result<String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Reply {
            repairs: Vec<Edit>,
        }
        let reply: Reply =
            serde_json::from_str(raw).map_err(|_| "Invalid precision repair response.")?;
        if reply.repairs.len() != self.slots.len() {
            return Err("Invalid precision repair response.".into());
        }
        let mut action = self.action.clone();
        for (&slot, edit) in self.slots.iter().zip(reply.repairs) {
            action["edits"][slot] = json!(edit);
        }
        Ok(json!({"actions":[action]}).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn localized_repair_binds_unique_source_and_leaves_replacement_to_model() {
        assert!(diagnostic_anchor("foo\nfoo", 2).is_none());
        let line = diagnostic_anchor("header\nincorrect call\n", 2).unwrap();
        let mut action = schema(false);
        focus_on_line(&mut action, line);
        let item = &action["properties"]["edits"]["items"]["properties"];
        assert_eq!(item["op"]["enum"][0], "replace_exact");
        assert_eq!(item["anchor"]["enum"][0], "incorrect call");
        assert!(item["text"].get("enum").is_none());
    }
    fn run(s: &str, operations: Value) -> Result<String> {
        render(
            1,
            &digest(s),
            Some(s),
            &serde_json::from_value::<Vec<Edit>>(operations).unwrap(),
        )
    }
    #[test]
    fn repair_cannot_replace_valid_slots_or_change_scope() {
        let original = json!({"actions":[{"tool":"precision_edit","version":1,"expected":"v","path":"x.ts","edits":[{"op":"insert_before","anchor":"a","text":"z"},{"op":"unknown"}],"reason":"fix"}]});
        let saved = Repair::capture(&original.to_string(), "x.ts").unwrap();
        assert!(saved.merge(r#"{"path":"other.ts","repairs":[]}"#).is_err());
        let merged: Value = serde_json::from_str(
            &saved
                .merge(r#"{"repairs":[{"op":"replace_exact","anchor":"b","text":"c"}]}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            merged["actions"][0]["edits"][0],
            original["actions"][0]["edits"][0]
        );
        assert_eq!(merged["actions"][0]["expected"], "v");
    }
    #[test]
    fn multiple_original_coordinates_preserve_unicode_and_crlf() {
        let s = "α\r\nxx\r\nlast";
        assert_eq!(
            run(
                s,
                json!([{"op":"insert_after","anchor":"α","text":"!"},
          {"op":"replace_range","first":2,"last":2,"anchor":"xx\n","text":"yy\n"},
          {"op":"insert_before","anchor":"last","text":"end "}])
            )
            .unwrap(),
            "α!\r\nyy\r\nend last"
        );
        assert_eq!(
            run(
                s,
                json!([{"op":"delete_range","first":2,"last":2,"anchor":"xx\n"}])
            )
            .unwrap(),
            "α\r\nlast"
        );
    }
    #[test]
    fn rejects_stale_ambiguous_overlapping_and_invalid_edits() {
        let edits = json!([{"op":"replace_exact","anchor":"aa","text":"b"}]);
        assert!(run("aaa", edits.clone()).is_err());
        assert!(render(
            1,
            &digest("old"),
            Some("aa"),
            &serde_json::from_value::<Vec<Edit>>(edits).unwrap()
        )
        .is_err());
        assert!(run("abc",json!([{"op":"replace_exact","anchor":"ab","text":"x"},{"op":"insert_after","anchor":"bc","text":"y"}])).is_err());
        assert!(serde_json::from_value::<Edit>(
            json!({"op":"delete_range","first":1,"last":2,"anchor":"x","unexpected":true})
        )
        .is_err());
        let create = [Edit::CreateFile { text: "ok".into() }];
        assert_eq!(render(1, "absent", None, &create).unwrap(), "ok");
        assert!(render(1, "absent", Some(""), &create).is_err());
    }
}
