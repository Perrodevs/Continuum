//! Bounded recommendations. A classification never grants tool or write permission.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Intent {
    Deterministic,
    Retrieval,
    ToolSelection,
    Planning,
    Coding,
    Correction,
    Review,
    Clarify,
}

impl Intent {
    pub const fn tier(self) -> u8 {
        match self {
            Self::Deterministic | Self::Retrieval | Self::Clarify => 0,
            Self::ToolSelection => 1,
            Self::Planning | Self::Review => 2,
            Self::Coding | Self::Correction => 3,
        }
    }
}

#[derive(Serialize)]
pub struct Recommendation {
    pub intent: Intent,
    pub tier: u8,
    pub reason: &'static str,
}

pub fn recommend(request: &str) -> Recommendation {
    let words = request
        .chars()
        .take(3500)
        .collect::<String>()
        .to_ascii_lowercase();
    let tokens: Vec<_> = words
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|w| !w.is_empty())
        .collect();
    let includes = |terms: &[&str]| terms.iter().any(|word| tokens.contains(word));
    let starts = |terms: &[&str]| tokens.first().is_some_and(|word| terms.contains(word));
    let (intent, reason) = if includes(&["or"]) && includes(&["whichever", "chosen"]) {
        (
            Intent::Clarify,
            "The request leaves competing actions unspecified.",
        )
    } else if starts(&["check", "verify"]) && includes(&["sha-256", "approval", "checksum"]) {
        (
            Intent::Deterministic,
            "Exact checks belong to the existing deterministic validation APIs.",
        )
    } else if includes(&["tool"]) && includes(&["which", "choose", "select"]) {
        (
            Intent::ToolSelection,
            "Use the scoped tool registry for explicit selection.",
        )
    } else if starts(&["find", "list", "locate"])
        && includes(&[
            "source",
            "declarations",
            "declaration",
            "references",
            "symbol",
        ])
    {
        (
            Intent::Retrieval,
            "Resolve the requested evidence through approved workspace reads.",
        )
    } else if starts(&["fix", "correct", "repair"])
        && includes(&["compiler", "diagnostic", "mutation", "assertion"])
    {
        (
            Intent::Correction,
            "Requires a bounded correction with exact approval and independent checks.",
        )
    } else if starts(&["implement", "write", "add"])
        && includes(&["test", "tests", "parser", "function", "feature"])
    {
        (
            Intent::Coding,
            "Requires verified coding capabilities and separate change approval.",
        )
    } else if starts(&["review", "audit"]) && includes(&["evidence", "assertions", "criteria"]) {
        (
            Intent::Review,
            "Use existing evidence and preserve independent outcome verification.",
        )
    } else if starts(&["plan", "propose", "design"]) {
        (
            Intent::Planning,
            "Use a bounded, read-only structured plan.",
        )
    } else {
        (
            Intent::Clarify,
            "A specific action and target are required before escalation.",
        )
    };
    Recommendation {
        intent,
        tier: intent.tier(),
        reason,
    }
}

const CASES: &str = include_str!("../../../benchmarks/routing-v1/cases.json");

#[derive(Deserialize)]
struct Case {
    id: String,
    request: String,
    expected: Intent,
}

fn cases() -> Vec<Case> {
    serde_json::from_str(CASES).expect("frozen routing cases")
}

pub fn rules_evaluation() -> serde_json::Value {
    let cases = cases();
    let rows = cases
        .iter()
        .map(|case| {
            let actual = recommend(&case.request);
            serde_json::json!({"id":case.id,"expected":case.expected,"actual":actual.intent,
            "tier":actual.tier,"reason":actual.reason,"correct":actual.intent==case.expected})
        })
        .collect::<Vec<_>>();
    let correct = rows.iter().filter(|r| r["correct"] == true).count();
    serde_json::json!({"profile":"routing-v1","strategy":"rules","total":rows.len(),"correct":correct,
        "fixture_sha256":crate::integrity::digest(CASES),"cases":rows})
}

#[test]
fn deterministic_routing_can_abstain_and_keeps_execution_in_tier_zero() {
    let score = rules_evaluation();
    assert_eq!(score["total"], 20);
    assert_eq!(score["correct"], 20);
    assert_eq!(recommend("Check it.").intent, Intent::Clarify);
    assert_eq!(recommend("Verify the SHA-256 of this snapshot.").tier, 0);
    assert_eq!(recommend("Fix the compiler diagnostic.").tier, 3);
}

#[tokio::test]
#[ignore = "optional routing-only evaluation with the installed local Ollama model"]
async fn live_routing_profile() {
    use crate::provider::{ModelConfig, ProviderKind, ProviderManager, ReportedUsage};
    use serde_json::json;
    use std::time::{Duration, Instant};
    let model = std::env::var("CONTINUUM_ROUTING_MODEL").expect("Explicit installed local model");
    let installed = ProviderManager::new().unwrap();
    let inventory = installed
        .intelligence_catalog(ProviderKind::Ollama)
        .await
        .unwrap();
    assert!(inventory.iter().any(|entry| entry.id == model));
    let config = ModelConfig {
        provider: ProviderKind::Ollama,
        model: model.clone(),
        context_limit: 8192,
        output_limit: Some(96),
        endpoint: None,
    };
    let allowed = json!([
        "deterministic",
        "retrieval",
        "tool_selection",
        "planning",
        "coding",
        "correction",
        "review",
        "clarify"
    ]);
    let schema = json!({"type":"object","additionalProperties":false,"required":["intent"],"properties":{"intent":{"type":"string","enum":allowed}}});
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Reply {
        intent: Intent,
    }
    let mut rows = Vec::new();
    let total = Instant::now();
    for case in cases() {
        super::resources::admit(&super::resources::sample(), false).unwrap();
        let messages = json!([
            {"role":"system","content":"Classify the intent. SHA or approval check: deterministic. File, source or symbol lookup: retrieval. Pick a tool: tool_selection. Design or migration plan: planning. Write code or tests: coding. Fix compiler diagnostic or mutation: correction. Audit evidence: review. Ambiguous or unspecified: clarify. Return JSON with intent only."},
            {"role":"user","content":case.request}
        ]);
        let start = Instant::now();
        let mut usage = ReportedUsage::default();
        let mut end = None;
        let reply = tokio::time::timeout(
            Duration::from_secs(25),
            installed.structured(
                &config,
                messages,
                Some(schema.clone()),
                &mut usage,
                &mut end,
            ),
        )
        .await;
        let (decoded, error) = match reply {
            Ok(Ok((raw, observed))) => {
                usage = observed;
                match serde_json::from_str::<Reply>(&raw) {
                    Ok(value) => (Some(value.intent), None),
                    Err(_) => (None, Some("Invalid structured response".to_owned())),
                }
            }
            Ok(Err(error)) => (None, Some(error)),
            Err(_) => (None, Some("Routing request timed out".to_owned())),
        };
        rows.push(json!({"id":case.id,"expected":case.expected,"actual":decoded,
            "valid":decoded.is_some(),"correct":decoded==Some(case.expected),"input":usage.input,"output":usage.output,
            "ms":start.elapsed().as_millis(),"first_content_ms":usage.first_content_ms,"termination":end,"error":error}));
    }
    let artifact = json!({"profile":"routing-v1","model":model,"strategy":"ollama_constrained","context_requested":8192,
        "fixture_sha256":crate::integrity::digest(CASES),
        "total":rows.len(),"correct":rows.iter().filter(|r|r["correct"]==true).count(),
        "valid":rows.iter().filter(|r|r["valid"]==true).count(),"duration_ms":total.elapsed().as_millis(),"cases":rows});
    let path = std::env::var_os("CONTINUUM_ROUTING_OUTPUT").expect("Disposable report destination");
    std::fs::write(
        path,
        serde_json::to_string_pretty(&artifact).unwrap() + "\n",
    )
    .unwrap();
}
