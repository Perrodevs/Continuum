use crate::{agent_workspace, db::Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::models::Task;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Architect,
    Developer,
    Tester,
    Reviewer,
}

impl Role {
    pub const ORDER: [Role; 4] = [
        Role::Architect,
        Role::Developer,
        Role::Tester,
        Role::Reviewer,
    ];

    pub fn task(self) -> Task {
        match self {
            Self::Architect => Task::Planning,
            Self::Developer => Task::Coding,
            Self::Tester => Task::Tests,
            Self::Reviewer => Task::Review,
        }
    }

    pub fn field(self) -> &'static str {
        match self {
            Self::Architect => "plan",
            Self::Developer => "change_proposals",
            Self::Tester => "verification_steps",
            Self::Reviewer => "findings",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Architect => "Architect",
            Self::Developer => "Developer",
            Self::Tester => "Tester",
            Self::Reviewer => "Reviewer",
        }
    }

    pub fn instruction(self) -> &'static str {
        match self {
            Self::Architect => "Break the objective into 1 to 4 short tasks. Include dependencies and acceptance criteria inside each plan item.",
            Self::Developer => "Use the supplied bounded source evidence and Architect plan. Describe minimal candidate edits or read-only observations; report each as a short proposal. Never claim any change was applied.",
            Self::Tester => "Describe how each criterion can be checked using existing source observations or supported guest verification. Separate proposed checks from observed results. Never claim a command ran.",
            Self::Reviewer => "Independently compare the original criteria, source references and earlier role notes. Identify gaps and risks. Suggest accept only if the visible evidence permits it. Your recommendation cannot pass verification.",
        }
    }

    pub fn schema(self, max_tasks: u8) -> Value {
        let mut schema = json!({
            "type":"object","additionalProperties":false,
            "properties":{
                "summary":{"type":"string","minLength":1,"maxLength":420},
                self.field():{"type":"array","minItems":1,"maxItems":4,
                    "items":{"type":"string","minLength":1,"maxLength":300}}
            },
            "required":["summary",self.field()]
        });
        if self == Self::Architect {
            schema["properties"][self.field()]["maxItems"] = json!(max_tasks);
        }
        if self == Self::Reviewer {
            schema["properties"]["recommendation"] =
                json!({"type":"string","enum":["accept","needs_review"]});
            schema["required"]
                .as_array_mut()
                .expect("fixed schema")
                .push(json!("recommendation"));
        }
        schema
    }

    pub fn validate(self, text: &str, max_tasks: u8) -> Result<Value> {
        let object: Value =
            serde_json::from_str(text).map_err(|_| "The role returned invalid JSON.")?;
        if agent_workspace::sensitive(text) || text.len() > 4096 {
            return Err("Role output was oversized or contained credential-shaped content.".into());
        }
        let validator = jsonschema::validator_for(&self.schema(max_tasks))
            .map_err(|_| "Role contract unavailable.")?;
        if !validator.is_valid(&object) {
            return Err("The role response did not satisfy its handoff contract.".into());
        }
        Ok(object)
    }
}

#[cfg(test)]
#[test]
fn handoff_contracts_reject_unexpected_authority_and_role_confusion() {
    let plan = r#"{"summary":"Read test cases","plan":["Inspect only the selected cases"]}"#;
    assert!(Role::Architect.validate(plan, 4).is_ok());
    assert!(Role::Developer.validate(plan, 4).is_err());
    let bad =
        r#"{"summary":"read","findings":["ok"],"recommendation":"accept","approval":"grant"}"#;
    assert!(Role::Reviewer.validate(bad, 4).is_err());
}
