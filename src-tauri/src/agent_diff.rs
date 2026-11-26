use crate::{agent_workspace::MAX_FILE, db::Result};
use diffy::{
    patch_set::{ParseOptions, PatchSet},
    HunkRange, Line,
};

fn offset(range: HunkRange) -> Result<usize> {
    if range.is_empty() {
        Ok(range.start())
    } else {
        range
            .start()
            .checked_sub(1)
            .ok_or("Invalid zero-based patch line.".into())
    }
}

pub fn apply_exact(path: &str, before: &str, diff: &str) -> Result<String> {
    if diff.len() > MAX_FILE || !diff.starts_with("--- ") {
        return Err("Expected a bounded unified diff starting with a file header.".into());
    }
    let mut files = PatchSet::parse(diff, ParseOptions::unidiff());
    let file = files
        .next()
        .ok_or("Missing unified diff.")?
        .map_err(|_| "Invalid unified diff.")?;
    if files.next().is_some() {
        return Err("A patch proposal must affect exactly one file.".into());
    }
    let patch = file.patch().as_text().ok_or("Expected a text patch.")?;
    let old = patch
        .original()
        .filter(|header| *header == path || header.strip_prefix("a/") == Some(path));
    let new = patch
        .modified()
        .filter(|header| *header == path || header.strip_prefix("b/") == Some(path));
    if old.is_none() || new.is_none() || patch.hunks().is_empty() {
        return Err("Patch headers and hunks must target the exact existing file.".into());
    }

    let original: Vec<_> = before.split_inclusive('\n').collect();
    let mut position = 0;
    let mut output_lines = 0;
    let mut after = String::with_capacity(before.len());
    for hunk in patch.hunks() {
        let start = offset(hunk.old_range())?;
        let unchanged = original
            .get(position..start)
            .ok_or("Overlapping or out-of-range patch hunk.")?;
        for line in unchanged {
            after.push_str(line);
        }
        output_lines += unchanged.len();
        if output_lines != offset(hunk.new_range())? {
            return Err("Patch new-file offsets are inconsistent.".into());
        }
        position = start;
        for line in hunk.lines() {
            if let Line::Context(expected) | Line::Delete(expected) = line {
                if original.get(position) != Some(expected) {
                    return Err("Patch context does not match at the requested line.".into());
                }
                position += 1;
            }
            if let Line::Context(content) | Line::Insert(content) = line {
                after.push_str(content);
                output_lines += 1;
            }
        }
    }
    for line in &original[position..] {
        after.push_str(line);
    }
    if after == before || after.len() > MAX_FILE {
        return Err("Patch produces no change or exceeds the file size limit.".into());
    }
    Ok(after)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_paths_ranges_context_and_single_file() {
        let diff = "--- a/main.txt\n+++ b/main.txt\n@@ -2 +2 @@\n-old\n+new\n";
        assert_eq!(
            apply_exact("main.txt", "top\nold\nend\n", diff).unwrap(),
            "top\nnew\nend\n"
        );
        assert!(apply_exact("main.txt", "old\nwrong\nend\n", diff).is_err());
        assert!(apply_exact("other.txt", "top\nold\nend\n", diff).is_err());
        assert!(apply_exact("main.txt", "top\nold\nend\n", &format!("{diff}{diff}")).is_err());
        let insert = "--- main.txt\n+++ main.txt\n@@ -1,0 +2 @@\n+middle\n";
        assert_eq!(
            apply_exact("main.txt", "first\nlast\n", insert).unwrap(),
            "first\nmiddle\nlast\n"
        );
    }
}
