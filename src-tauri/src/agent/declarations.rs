//! Bounded, verbatim observations from TypeScript syntax trees. Never execute source.
use super::planning::SourceRef;
use serde::Serialize;
use tree_sitter::Parser;

#[derive(Serialize)]
pub(super) struct Declaration {
    #[serde(flatten)]
    source: SourceRef,
    kind: String,
    text: String,
}

pub(super) fn inspect(path: &str, source: &str, objective: &str) -> Vec<Declaration> {
    let language = match path.rsplit('.').next() {
        Some("ts" | "mts" | "cts") => tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
        Some("tsx") => tree_sitter_typescript::LANGUAGE_TSX,
        _ => return vec![],
    };
    let mut parser = Parser::new();
    if parser.set_language(&language.into()).is_err() {
        return vec![];
    }
    let Some(tree) = parser.parse(source, None) else {
        return vec![];
    };
    let root = tree.root_node();
    let mut cursor = root.walk();
    let mut observed = Vec::new();
    let hash = crate::integrity::digest(source);
    for top in root.named_children(&mut cursor) {
        let node = top.child_by_field_name("declaration").unwrap_or(top);
        if node.has_error()
            || !matches!(
                node.kind(),
                "function_declaration"
                    | "interface_declaration"
                    | "type_alias_declaration"
                    | "enum_declaration"
                    | "lexical_declaration"
                    | "import_statement"
                    | "export_statement"
            )
        {
            continue;
        }
        let mut end = node.end_byte();
        if let Some(body) = node
            .child_by_field_name("body")
            .filter(|_| node.kind() == "function_declaration")
        {
            end = body.start_byte();
        }
        let text = source[top.start_byte()..end].trim_end();
        if text.is_empty() || text.len() > 500 {
            continue;
        }
        let name = node
            .child_by_field_name("name")
            .map(|n| &source[n.byte_range()]);
        let priority = if name.is_some_and(|n| objective.contains(n)) {
            0
        } else if node.kind() == "lexical_declaration" {
            1
        } else {
            2
        };
        let start = top.start_position().row + 1;
        observed.push((
            priority,
            Declaration {
                source: SourceRef {
                    path: path.into(),
                    sha256: hash.clone(),
                    start_line: start,
                    end_line: start + text.lines().count() - 1,
                },
                kind: node.kind().into(),
                text: text.into(),
            },
        ));
    }
    observed.sort_by_key(|(priority, _)| *priority);
    observed.into_iter().take(8).map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observations_are_syntax_nodes_and_retain_literal_states() {
        let input="// export type Invented = 'working';\nconst states = ['running', 'paused'] as const;\nexport function label(value: string[]) { return value[0]; }";
        let found = inspect("src/model.ts", input, "label");
        assert_eq!(found[0].text, "export function label(value: string[])");
        assert_eq!(found[0].source.start_line, 3);
        assert!(found.iter().any(|d| d.text.contains("'running', 'paused'")));
        assert!(!found.iter().any(|d| d.text.contains("Invented")));
    }
}
