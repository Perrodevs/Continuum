//! Static inspection of explicit TypeScript imports for the fixed offline NodeNext profile.
use crate::{agent_workspace as fs, db::Result};
use cap_std::fs::Dir;
use std::path::{Component, Path, PathBuf};
use tree_sitter::{Node, Parser};

fn relative(target: &str, spec: &str) -> Result<String> {
    let mut path = PathBuf::from(target)
        .parent()
        .unwrap_or(Path::new(""))
        .to_owned();
    for part in Path::new(spec).components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if path.pop() => {}
            Component::Normal(name) => path.push(name),
            _ => return Err("Source preflight: reference leaves the approved workspace.".into()),
        }
    }
    let path = path.to_str().ok_or("Unsupported source path.")?;
    fs::validate_path(path)?;
    Ok(path.to_owned())
}
fn parser() -> Result<Parser> {
    let mut p = Parser::new();
    p.set_language(&tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())
        .map_err(|_| "TypeScript parser unavailable.")?;
    Ok(p)
}

fn has_export(source: &str, wanted: &str) -> Option<bool> {
    let tree = parser().ok()?.parse(source, None)?;
    let root = tree.root_node();
    if root.has_error() {
        return None;
    }
    let mut cur = root.walk();
    let mut unknown = false;
    for n in root
        .named_children(&mut cur)
        .filter(|n| n.kind() == "export_statement")
    {
        let mut tokens = n.walk();
        if n.children(&mut tokens)
            .any(|child| child.kind() == "default")
        {
            continue;
        }
        if let Some(d) = n.child_by_field_name("declaration") {
            if d.child_by_field_name("name")
                .is_some_and(|name| &source[name.byte_range()] == wanted)
            {
                return Some(true);
            }
            if d.kind() == "lexical_declaration" {
                let mut c = d.walk();
                for var in d.named_children(&mut c) {
                    if let Some(name) = var.child_by_field_name("name") {
                        if name.kind() != "identifier" {
                            unknown = true
                        }
                        if &source[name.byte_range()] == wanted {
                            return Some(true);
                        }
                    }
                }
            }
        } else {
            unknown = true;
        }
    }
    (!unknown).then_some(false)
}

fn named_imports<'a>(n: Node<'a>, source: &'a str, names: &mut Vec<&'a str>) {
    if n.kind() == "import_specifier" {
        if let Some(name) = n.child_by_field_name("name") {
            names.push(&source[name.byte_range()]);
        }
        return;
    }
    let mut c = n.walk();
    for child in n.named_children(&mut c) {
        named_imports(child, source, names);
    }
}

/// Discover bounded, local ambient Node declarations without evaluating TypeScript.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub(super) struct Dependency {
    pub path: String,
    pub sha256: String,
    pub modules: Vec<String>,
    #[serde(default)]
    pub estimated_tokens: usize,
}

fn ambient_modules(source: &str) -> Option<Vec<String>> {
    let tree = parser().ok()?.parse(source, None)?;
    let root = tree.root_node();
    if root.has_error() {
        return None;
    }
    let mut top = root.walk();
    if root
        .named_children(&mut top)
        .any(|n| matches!(n.kind(), "import_statement" | "export_statement"))
    {
        return None; // External module declarations may be augmentations.
    }
    let mut modules = Vec::new();
    let mut cursor = root.walk();
    for decl in root
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "ambient_declaration")
    {
        let Some(module) = decl.named_child(0) else {
            continue;
        };
        let Some(name) = module.child_by_field_name("name") else {
            continue;
        };
        let literal = source[name.byte_range()].trim_matches(['\'', '"']);
        if name.kind() == "string" && literal.starts_with("node:") && literal.len() <= 100 {
            modules.push(literal.to_owned());
        }
    }
    modules.sort();
    modules.dedup();
    Some(modules)
}

pub(super) fn dependencies(
    dir: &Dir,
    entries: &[fs::Entry],
    objective: &str,
) -> Result<Vec<Dependency>> {
    let mut files: Vec<_> = entries
        .iter()
        .filter(|e| !e.directory && e.path.ends_with(".d.ts") && e.bytes <= 16_384)
        .collect();
    files.sort_by_key(|e| !objective.contains(&e.path));
    let mut dependencies = Vec::new();
    for entry in files.into_iter().take(8) {
        let Ok(Some(text)) = fs::text(dir, &entry.path) else {
            continue;
        };
        if let Some(modules) = ambient_modules(&text).filter(|m| !m.is_empty() && m.len() <= 16) {
            dependencies.push(Dependency {
                path: entry.path.clone(),
                sha256: crate::integrity::digest(&text),
                modules,
                estimated_tokens: 0,
            });
        }
    }
    Ok(dependencies)
}

pub(super) fn validate(dir: &Dir, target: &str, source: &str) -> Result<()> {
    let tree = parser()?
        .parse(source, None)
        .ok_or("Cannot inspect TypeScript source.")?;
    let root = tree.root_node();
    let mut c = root.walk();
    let mut references = 0;
    let mut node_imports = std::collections::BTreeSet::new();
    let mut linked = std::collections::BTreeSet::new();
    let mut prologue = true;
    let mut indirect = false;
    for n in root.named_children(&mut c) {
        let raw = &source[n.byte_range()];
        let reference = n.kind() == "comment";
        prologue &= reference;
        let spec = if reference {
            let Some(t) = raw
                .strip_prefix("///")
                .and_then(|t| t.trim_start().strip_prefix("<reference"))
                .and_then(|t| t.trim_start().strip_prefix("path"))
                .and_then(|t| t.trim_start().strip_prefix('='))
            else {
                continue;
            };
            let t = t.trim_start();
            let Some(q) = t.chars().next().filter(|c| matches!(c, '\'' | '"')) else {
                continue;
            };
            let Some((value, _)) = t[1..].split_once(q) else {
                continue;
            };
            value
        } else if n.kind() == "import_statement" {
            let Some(s) = n.child_by_field_name("source") else {
                continue;
            };
            let value = &source[s.byte_range()];
            value.trim_matches(['\'', '"'])
        } else {
            continue;
        };
        if spec.len() > 240 || spec.contains(['\\', '\0']) || fs::sensitive(spec) {
            return Err("Source preflight: unsupported module specifier.".into());
        }
        if !reference && !spec.starts_with("./") && !spec.starts_with("../") {
            if spec.starts_with("node:") {
                node_imports.insert(spec);
                continue;
            }
            return Err(format!("Source preflight at line {}: bare module {spec:?} is outside the fixed offline Node profile. Inspect the module relative to the proposed file.",n.start_position().row+1));
        }
        references += 1;
        if references > 24 {
            return Err(
                "Source preflight: too many local module references for one candidate.".into(),
            );
        }
        let resolved = relative(target, spec)?;
        if !reference
            && !matches!(
                Path::new(&resolved).extension().and_then(|s| s.to_str()),
                Some("ts" | "mts" | "cts" | "js" | "mjs" | "cjs")
            )
        {
            return Err(format!("Source preflight at line {}: an explicit runtime extension is required for this import.",n.start_position().row+1));
        }
        let mut names = Vec::new();
        if !reference {
            named_imports(n, source, &mut names);
        }
        let dep=fs::text(dir,&resolved).ok().flatten().ok_or_else(||format!("Source preflight at line {}: reference {spec:?} cannot be read relative to {target:?}. Inspect the original directory and filename.",n.start_position().row+1))?;
        // Defer transitive or augmented declarations to the actual compiler.
        if (!reference || prologue)
            && (dep.contains("<reference") || dep.contains(" from ") || dep.contains("import "))
        {
            indirect = true;
        }
        if prologue || !reference {
            if let Some(modules) = ambient_modules(&dep) {
                linked.extend(modules);
            }
        }
        if names.len() > 24 {
            return Err("Source preflight: too many named imports in one clause.".into());
        }
        for name in names {
            if has_export(&dep, name) == Some(false) {
                return Err(format!("Source preflight at line {}: {name:?} is not directly exported by {resolved:?}. Inspect its public declarations.",n.start_position().row+1));
            }
        }
    }
    if let Some(name) = node_imports
        .into_iter()
        .find(|name| !indirect && !linked.contains(*name))
    {
        let deps = dependencies(dir, &fs::index(dir)?, target)?;
        if let Some(dep) = deps.iter().find(|d| d.modules.iter().any(|m| m == name)) {
            return Err(format!("Source preflight: offline strict single-file profile requires a leading path reference to the local ambient declaration for {name:?}. Inspect {:?} relative to {target:?} and include it in the reviewed snapshot.",dep.path));
        }
        return Err(format!("Source preflight: no linked local declaration was found for {name:?} in the offline single-file profile. Inspect the workspace declaration inputs before proposing the test."));
    }
    Ok(())
}

/// Confirm the indicated TypeScript line owns a complete, parsed statement.
pub(super) fn diagnostic_statement(source: &str, line: usize) -> bool {
    let Some(row) = line.checked_sub(1) else {
        return false;
    };
    let Some(text) = source.lines().nth(row) else {
        return false;
    };
    let (start, end) = (text.len() - text.trim_start().len(), text.trim_end().len());
    if start >= end {
        return false;
    }
    let Ok(mut parser) = parser() else {
        return false;
    };
    let Some(tree) = parser.parse(source, None) else {
        return false;
    };
    let root = tree.root_node();
    if root.has_error() {
        return false;
    }
    let first = tree_sitter::Point::new(row, start);
    let last = tree_sitter::Point::new(row, end);
    let mut node = root.named_descendant_for_point_range(first, last);
    while let Some(found) = node {
        if found.start_position() == first
            && found.end_position() == last
            && matches!(
                found.kind(),
                "return_statement"
                    | "expression_statement"
                    | "lexical_declaration"
                    | "import_statement"
                    | "type_alias_declaration"
                    | "export_statement"
            )
        {
            return true;
        }
        node = found.parent();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_function_name_is_not_a_named_export() {
        assert_eq!(
            has_export("export default function internal() {}", "internal"),
            Some(false)
        );
    }
    #[test]
    fn checks_real_module_from_nested_destination() {
        let t = tempfile::tempdir().unwrap();
        let root = Dir::open_ambient_dir(t.path(), cap_std::ambient_authority()).unwrap();
        root.create_dir("src").unwrap();
        root.create_dir("tests").unwrap();
        root.write(
            "src/module.ts",
            "const privateName = 1; export function publicName() {}",
        )
        .unwrap();
        assert!(
            validate(&root, "tests/sample.mts", "import test from 'node:test';")
                .unwrap_err()
                .contains("no linked local declaration")
        );
        root.write("tests/node.d.ts", "declare module 'node:test' {}")
            .unwrap();
        assert!(
            validate(&root, "tests/sample.mts", "import test from 'node:test';")
                .unwrap_err()
                .contains("node.d.ts")
        );
        assert!(validate(
            &root,
            "tests/sample.mts",
            "import test from 'node:test';\n/// <reference path='./node.d.ts' />"
        )
        .is_err());
        validate(
            &root,
            "tests/sample.mts",
            "/// <reference path='./node.d.ts' />\nimport test from 'node:test';",
        )
        .unwrap();
        for code in [
            "/// <reference path='tests/node.d.ts' />",
            "import {publicName} from 'src/module';",
            "import {privateName} from '../src/module.ts';",
            "import '../outside/../../x.ts';",
        ] {
            assert!(validate(&root, "tests/sample.mts", code).is_err(), "{code}");
        }
        validate(&root,"tests/sample.mts","/// <reference path='./node.d.ts' />\nimport {publicName as local} from '../src/module.ts';").unwrap();
    }
}

#[test]
fn diagnostic_statement_bounds_valid_typescript_and_rejects_fragments() {
    let source = "function show() {\n  return wrong(1);\n}\n";
    assert!(diagnostic_statement(source, 2));
    assert!(!diagnostic_statement(source, 1));
    assert!(!diagnostic_statement(source, 3));
}
