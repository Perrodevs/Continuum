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

pub(super) fn review_schema(required: &requirements::Requirements, outline_saved: bool) -> Value {
    let mut contract = schema();
    if !required.files.is_empty() || !required.commands.is_empty() {
        let actions = contract["properties"]["actions"]["items"]["anyOf"]
            .as_array_mut()
            .expect("action schema");
        actions.retain(|action| {
            let tool = action["properties"]["tool"]["enum"][0].as_str();
            if !required.files.is_empty() {
                tool == Some("create_file")
            } else {
                tool != Some("propose_command")
            }
        });
        if let Some(path) = required.files.first() {
            let mut action = actions[0].clone();
            action["properties"]["path"]["enum"] = json!([path]);
            contract["properties"]["actions"]["items"] = action;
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
) -> Result<()> {
    if let Some(path) = required.files.first() {
        let mut files = actions
            .iter()
            .filter(|action| !matches!(action, Action::ProposeCommand { .. }));
        if !matches!(files.next(),Some(Action::CreateFile {path: found,..}) if found == path)
            || files.next().is_some()
        {
            return Err("The file stage must create exactly the requested workspace file.".into());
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
