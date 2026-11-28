use super::{requirements, Action, Draft, Plan, Step};
use crate::{agent_workspace as fs, db::Result};
use serde::Deserialize;
use serde_json::{json, Value};

pub(super) fn schema() -> Value {
    let text = json!({"type":"string"});
    let action = |tool: &str, fields: &[&str]| {
        let mut properties =
            serde_json::Map::from_iter([("tool".into(), json!({"type":"string","enum":[tool]}))]);
        for field in fields {
            properties.insert(
                (*field).into(),
                if *field == "args" {
                    json!({"type":"array","items":{"type":"string"}})
                } else {
                    text.clone()
                },
            );
        }
        let required = std::iter::once("tool")
            .chain(fields.iter().copied())
            .collect::<Vec<_>>();
        json!({"type":"object","properties":properties,"required":required,"additionalProperties":false})
    };
    json!({"type":"object","additionalProperties":false,"required":["summary","steps","actions"],
        "properties":{"summary":text,"steps":{"type":"array","items":{"type":"object","additionalProperties":false,
        "required":["title","criteria"],"properties":{"title":{"type":"string"},"criteria":{"type":"string"}}}},
        "actions":{"type":"array","items":{"anyOf":[action("create_file",&["path","content","reason"]),
        action("edit_file",&["path","find","replace","reason"]),action("apply_patch",&["path","patch","reason"]),action("create_directory",&["path","reason"]),
        action("propose_command",&["executable","args","working_directory","reason"])]}}}})
}

pub(super) fn review_schema(
    required: &requirements::Requirements,
    outline_saved: bool,
    verification_correction: bool,
) -> Value {
    let mut contract = schema();
    if required.files.is_empty() || verification_correction {
        let actions = contract["properties"]["actions"]["items"]["anyOf"]
            .as_array_mut()
            .expect("action schema");
        actions.retain(|a| {
            !matches!(
                a["properties"]["tool"]["enum"][0].as_str(),
                Some("edit_file" | "apply_patch")
            )
        });
        actions.push(super::precision::schema(!verification_correction));
    }
    if verification_correction || !required.files.is_empty() || !required.commands.is_empty() {
        let actions = contract["properties"]["actions"]["items"]["anyOf"]
            .as_array_mut()
            .expect("action schema");

        actions.retain(|action| {
            let tool = action["properties"]["tool"]["enum"][0].as_str();
            if verification_correction {
                tool == Some("precision_edit")
            } else if !required.files.is_empty() {
                tool == Some("create_file")
            } else {
                tool != Some("propose_command")
            }
        });
        if let Some(path) = required.files.first() {
            for action in actions.iter_mut() {
                action["properties"]["path"]["enum"] = json!([path]);
                if let (false, Some(content)) = (verification_correction, &required.exact_content) {
                    action["properties"]["content"]["enum"] = json!([content]);
                }
            }
            if !verification_correction {
                contract["properties"]["actions"]["items"] = actions[0].clone();
            }
            contract["properties"]["actions"]["minItems"] = json!(1);
            contract["properties"]["actions"]["maxItems"] = json!(1);
        }
    }
    if outline_saved {
        let properties = contract["properties"].as_object_mut().expect("plan schema");
        properties.remove("summary");
        properties.remove("steps");
        contract["required"] = json!(["actions"]);
    }
    contract
}

pub(super) fn attach_requirements(
    required: &requirements::Requirements,
    actions: &mut Vec<Action>,
    correction: bool,
) -> Result<()> {
    if let Some(path) = required.files.first() {
        let mut files = actions
            .iter()
            .filter(|action| !matches!(action, Action::ProposeCommand { .. }));
        let valid = match files.next() {
            Some(Action::CreateFile { path: found, .. }) => !correction && found == path,
            Some(Action::PrecisionEdit { path: found, .. }) => correction && found == path,
            _ => false,
        };
        if !valid || files.next().is_some() {
            return Err(if correction {
                "Correct only the originally requested workspace file."
            } else {
                "The file stage must create exactly the requested workspace file."
            }
            .into());
        }
    }
    if required.commands.is_empty() {
        return Ok(());
    }
    for action in actions.iter() {
        if let Action::ProposeCommand {
            executable,
            args,
            working_directory,
            ..
        } = action
        {
            if !required.commands.iter().any(|command| {
                &command.executable == executable
                    && &command.args == args
                    && &command.working_directory == working_directory
            }) {
                return Err(
                    "The model proposed a command that conflicts with the explicit requirement."
                        .into(),
                );
            }
        }
    }
    actions.retain(|action| !matches!(action, Action::ProposeCommand { .. }));
    actions.extend(
        required
            .commands
            .iter()
            .cloned()
            .map(|command| Action::ProposeCommand {
                executable: command.executable,
                args: command.args,
                working_directory: command.working_directory,
                reason: "Verify the development task using the explicit user requirement.".into(),
            }),
    );
    Ok(())
}

pub(super) fn valid_outline(summary: &str, steps: &[Step]) -> bool {
    !summary.trim().is_empty()
        && summary.len() <= 2000
        && !fs::sensitive(summary)
        && !steps.is_empty()
        && steps.len() <= 12
        && steps.iter().all(|step| {
            !step.title.trim().is_empty()
                && !step.criteria.trim().is_empty()
                && step.title.len() <= 250
                && step.criteria.len() <= 800
                && !fs::sensitive(&step.title)
                && !fs::sensitive(&step.criteria)
        })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ActionStage {
    actions: Vec<Action>,
}

pub(super) fn decode_stage(raw: &str, saved: &mut Option<Plan>) -> Result<Draft> {
    let raw = raw.trim();
    // Compatible providers occasionally wrap the entire result in one JSON fence.
    let raw = raw
        .strip_prefix("```json\n")
        .and_then(|text| text.strip_suffix("\n```"))
        .unwrap_or(raw);
    if let Some(outline) = saved {
        let stage: ActionStage = serde_json::from_str(raw).map_err(|error| {
            if error.is_syntax() || error.is_eof() {
                "Invalid JSON in the plan response."
            } else {
                "The file and action stage violated the plan schema."
            }
        })?;
        return Ok(Draft {
            summary: outline.summary.clone(),
            steps: outline.steps.clone(),
            actions: stage.actions,
        });
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Sections {
        summary: String,
        steps: Vec<Step>,
        #[serde(default)]
        actions: Option<Box<serde_json::value::RawValue>>,
    }
    let sections: Sections = serde_json::from_str(raw).map_err(|error| {
        if error.is_syntax() || error.is_eof() {
            "Invalid JSON in the plan response."
        } else {
            "Invalid structured plan from the selected model."
        }
    })?;
    if !valid_outline(&sections.summary, &sections.steps) {
        return Err("Plan does not meet structure or resource limits.".into());
    }
    *saved = Some(Plan {
        summary: sections.summary.clone(),
        steps: sections.steps.clone(),
    });
    let actions = sections
        .actions
        .and_then(|value| serde_json::from_str(value.get()).ok())
        .ok_or("The file and action stage violated the plan schema.")?;
    Ok(Draft {
        summary: sections.summary,
        steps: sections.steps,
        actions,
    })
}

/// Detect explicit competing runtime names in verification descriptions. The
/// registry still owns the executable and this heuristic grants no authority.
pub(super) fn validate_runtime_description(
    required: &requirements::Requirements,
    draft: &Draft,
) -> Result<()> {
    let node = required
        .commands
        .iter()
        .any(|command| matches!(command.executable.as_str(), "node" | "tsc"));
    if !node {
        return Ok(());
    }
    let descriptions = std::iter::once(draft.summary.as_str()).chain(
        draft
            .steps
            .iter()
            .flat_map(|step| [step.title.as_str(), step.criteria.as_str()]),
    );
    for description in descriptions {
        let lower = description.to_ascii_lowercase();
        for clause in lower.split(['.', '\n', ';']) {
            let words: Vec<_> = clause
                .split(|ch: char| !ch.is_ascii_alphanumeric())
                .filter(|word| !word.is_empty())
                .collect();
            for (index, word) in words.iter().enumerate() {
                if !matches!(*word, "deno" | "bun") {
                    continue;
                }
                let prior = &words[index.saturating_sub(4)..index];
                if !prior
                    .iter()
                    .any(|word| matches!(*word, "not" | "avoid" | "without" | "instead" | "no"))
                {
                    return Err(
                        "The plan describes a runtime that conflicts with the exact user command."
                            .into(),
                    );
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod semantic_tests {
    use super::*;
    #[test]
    fn catches_competing_runtime_and_allows_explicit_negation() {
        let required = requirements::Requirements::extract(
            "Propose node --test --test-reporter=tap example.mts",
            2,
        )
        .unwrap();
        for (criteria, valid) in [
            ("Run Deno test", false),
            ("Use Bun to check TAP", false),
            ("Run Node without Deno", true),
            ("Run Node TAP", true),
        ] {
            let draft = Draft {
                summary: "Check the tests".into(),
                steps: vec![Step {
                    title: "Verify".into(),
                    criteria: criteria.into(),
                }],
                actions: Vec::new(),
            };
            assert_eq!(
                validate_runtime_description(&required, &draft).is_ok(),
                valid
            );
        }
    }
}

#[cfg(test)]
mod correction_tests {
    use super::*;

    #[test]
    fn verification_correction_schema_can_edit_the_exact_previously_created_path() {
        let required = requirements::Requirements::extract(
            "Propose exactly one create_file for tests/check.test.mts. Propose node --test --test-reporter=tap tests/check.test.mts.", 2,
        ).unwrap();
        let schema = review_schema(&required, false, true);
        let actions = schema["properties"]["actions"]["items"]["anyOf"]
            .as_array()
            .unwrap();
        assert_eq!(actions.len(), 1);
        let edits = actions[0]["properties"]["edits"]["items"]["anyOf"]
            .as_array()
            .unwrap();
        assert!(edits
            .iter()
            .all(|edit| edit["properties"]["op"]["enum"][0] != "create_file"));
        assert!(edits
            .iter()
            .any(|edit| edit["properties"]["op"]["enum"][0] == "insert_before"));
        assert!(actions
            .iter()
            .all(|action| action["properties"]["path"]["enum"][0] == "tests/check.test.mts"));
        assert!(actions
            .iter()
            .all(|action| action["properties"]["tool"]["enum"][0] != "create_file"));
        let mut edits = vec![Action::PrecisionEdit {
            path: "tests/check.test.mts".into(),
            expected: crate::integrity::digest("a"),
            version: 1,
            edits: vec![super::super::precision::Edit::ReplaceExact {
                anchor: "a".into(),
                text: "b".into(),
            }],
            reason: "Correct failed check".into(),
        }];
        assert!(attach_requirements(&required, &mut edits, false).is_err());
        attach_requirements(&required, &mut edits, true).unwrap();
        assert_eq!(edits.len(), 2);
    }
}
