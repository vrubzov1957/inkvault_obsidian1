use super::types::AutomationError;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum FrontmatterPatchOp {
    SetPath { path: Vec<String>, value: Value },
    DeletePath { path: Vec<String> },
}

/// Applies the intentionally small P2A source-preserving frontmatter subset. Only top-level
/// scalar keys are accepted. Complex YAML is rejected with a typed unsupported error instead of
/// being reparsed and serialized in a way that could rewrite comments, ordering or quoting.
pub fn apply_frontmatter_patch(
    source: &str,
    operations: &[FrontmatterPatchOp],
) -> Result<String, AutomationError> {
    let mut current = source.to_owned();
    for operation in operations {
        current = apply_one(&current, operation)?;
    }
    Ok(current)
}

fn apply_one(source: &str, operation: &FrontmatterPatchOp) -> Result<String, AutomationError> {
    let (path, value) = match operation {
        FrontmatterPatchOp::SetPath { path, value } => (path.as_slice(), Some(value)),
        FrontmatterPatchOp::DeletePath { path } => (path.as_slice(), None),
    };
    if path.len() != 1 {
        return Err(AutomationError::Unsupported(
            "frontmatter preview supports top-level scalar paths only".into(),
        ));
    }
    let key = &path[0];
    validate_key(key)?;
    if let Some(value) = value {
        validate_scalar(value)?;
    }

    let Some(frontmatter) = locate_frontmatter(source)? else {
        return match value {
            Some(value) => create_frontmatter(source, key, value),
            None => Ok(source.to_owned()),
        };
    };

    let mut matches = Vec::new();
    for line in frontmatter.body_lines(source) {
        let logical = line.logical_text(source);
        if logical.trim().is_empty() || logical.trim_start().starts_with('#') {
            continue;
        }
        if logical.starts_with(' ') || logical.starts_with('\t') || logical.starts_with('-') {
            continue;
        }
        let Some(colon) = logical.find(':') else {
            continue;
        };
        if logical[..colon].trim() == key {
            matches.push((line, colon));
        }
    }
    if matches.len() > 1 {
        return Err(AutomationError::Unsupported(format!(
            "frontmatter key `{key}` is duplicated"
        )));
    }

    match (matches.pop(), value) {
        (Some((line, colon)), Some(value)) => {
            validate_existing_scalar_line(source, line, colon, key)?;
            let replacement = format!("{key}: {}", encode_scalar(value));
            let mut out = String::with_capacity(source.len() + replacement.len());
            out.push_str(&source[..line.start]);
            out.push_str(&replacement);
            out.push_str(line.line_ending(source));
            out.push_str(&source[line.end..]);
            Ok(out)
        }
        (Some((line, colon)), None) => {
            validate_existing_scalar_line(source, line, colon, key)?;
            let mut out = String::with_capacity(source.len());
            out.push_str(&source[..line.start]);
            out.push_str(&source[line.end..]);
            Ok(out)
        }
        (None, Some(value)) => {
            let ending = frontmatter.line_ending;
            let insertion = format!("{key}: {}{ending}", encode_scalar(value));
            let mut out = String::with_capacity(source.len() + insertion.len());
            out.push_str(&source[..frontmatter.close_start]);
            out.push_str(&insertion);
            out.push_str(&source[frontmatter.close_start..]);
            Ok(out)
        }
        (None, None) => Ok(source.to_owned()),
    }
}

fn validate_existing_scalar_line(
    source: &str,
    line: SourceLine,
    colon: usize,
    key: &str,
) -> Result<(), AutomationError> {
    let logical = line.logical_text(source);
    let current_value = logical[colon + 1..].trim();
    let key_prefix = &logical[..colon];
    if current_value.is_empty()
        || current_value.contains('#')
        || starts_complex_yaml(current_value)
        || key_prefix.trim() != key_prefix
    {
        return Err(AutomationError::Unsupported(format!(
            "frontmatter key `{key}` uses a YAML shape that cannot be patched safely"
        )));
    }
    Ok(())
}

fn create_frontmatter(source: &str, key: &str, value: &Value) -> Result<String, AutomationError> {
    let ending = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut out = String::with_capacity(source.len() + key.len() + 32);
    out.push_str("---");
    out.push_str(ending);
    out.push_str(key);
    out.push_str(": ");
    out.push_str(&encode_scalar(value));
    out.push_str(ending);
    out.push_str("---");
    out.push_str(ending);
    out.push_str(source);
    Ok(out)
}

fn validate_key(key: &str) -> Result<(), AutomationError> {
    if key.is_empty()
        || key.trim() != key
        || key.chars().any(char::is_control)
        || key.contains(':')
        || key.contains('#')
        || matches!(
            key.chars().next(),
            Some('-' | '?' | '&' | '*' | '!' | '[' | '{')
        )
    {
        return Err(AutomationError::Unsupported(format!(
            "frontmatter key `{key}` is outside the source-preserving scalar subset"
        )));
    }
    Ok(())
}

fn validate_scalar(value: &Value) -> Result<(), AutomationError> {
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Ok(()),
        Value::Array(_) | Value::Object(_) => Err(AutomationError::Unsupported(
            "frontmatter preview supports scalar values only".into(),
        )),
    }
}

fn encode_scalar(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => serde_json::to_string(value).unwrap_or_else(|_| "\"\"".into()),
        Value::Array(_) | Value::Object(_) => unreachable!("validated before encoding"),
    }
}

fn starts_complex_yaml(value: &str) -> bool {
    matches!(
        value.chars().next(),
        Some('|' | '>' | '[' | '{' | '&' | '*' | '!')
    )
}

#[derive(Clone, Copy, Debug)]
struct FrontmatterRange<'a> {
    body_start: usize,
    close_start: usize,
    line_ending: &'a str,
}

impl FrontmatterRange<'_> {
    fn body_lines(self, source: &str) -> Vec<SourceLine> {
        source[self.body_start..self.close_start]
            .split_inclusive('\n')
            .scan(self.body_start, |offset, text| {
                let start = *offset;
                *offset += text.len();
                Some(SourceLine {
                    start,
                    end: *offset,
                })
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug)]
struct SourceLine {
    start: usize,
    end: usize,
}

impl SourceLine {
    fn logical_text<'a>(self, source: &'a str) -> &'a str {
        source[self.start..self.end].trim_end_matches(['\r', '\n'])
    }

    fn line_ending<'a>(self, source: &'a str) -> &'a str {
        let line = &source[self.start..self.end];
        if line.ends_with("\r\n") {
            "\r\n"
        } else if line.ends_with('\n') {
            "\n"
        } else {
            ""
        }
    }
}

fn locate_frontmatter(source: &str) -> Result<Option<FrontmatterRange<'_>>, AutomationError> {
    let (body_start, ending) = if source.starts_with("---\r\n") {
        (5, "\r\n")
    } else if source.starts_with("---\n") {
        (4, "\n")
    } else {
        return Ok(None);
    };
    let mut offset = body_start;
    for line in source[body_start..].split_inclusive('\n') {
        let logical = line.trim_end_matches(['\r', '\n']);
        if logical == "---" {
            return Ok(Some(FrontmatterRange {
                body_start,
                close_start: offset,
                line_ending: ending,
            }));
        }
        offset += line.len();
    }
    Err(AutomationError::Unsupported(
        "frontmatter opening marker has no closing marker".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_preserves_unrelated_source_bytes_and_comments() {
        let source = "---\ntitle: \"Old\"\n# keep this comment\ntags: [a, b]\n---\nBody\n";
        let patched = apply_frontmatter_patch(
            source,
            &[FrontmatterPatchOp::SetPath {
                path: vec!["title".into()],
                value: Value::String("New".into()),
            }],
        )
        .expect("patch");
        assert_eq!(
            patched,
            "---\ntitle: \"New\"\n# keep this comment\ntags: [a, b]\n---\nBody\n"
        );
    }

    #[test]
    fn insertion_and_delete_touch_only_the_target_line() {
        let source = "---\nalpha: 1\n# comment\n---\nBody\n";
        let inserted = apply_frontmatter_patch(
            source,
            &[FrontmatterPatchOp::SetPath {
                path: vec!["beta".into()],
                value: Value::Bool(true),
            }],
        )
        .expect("insert");
        assert_eq!(
            inserted,
            "---\nalpha: 1\n# comment\nbeta: true\n---\nBody\n"
        );
        let deleted = apply_frontmatter_patch(
            &inserted,
            &[FrontmatterPatchOp::DeletePath {
                path: vec!["alpha".into()],
            }],
        )
        .expect("delete");
        assert_eq!(deleted, "---\n# comment\nbeta: true\n---\nBody\n");
    }

    #[test]
    fn complex_target_shapes_fail_instead_of_reserializing_yaml() {
        let source = "---\ntags: [a, b]\n---\n";
        let result = apply_frontmatter_patch(
            source,
            &[FrontmatterPatchOp::SetPath {
                path: vec!["tags".into()],
                value: Value::String("x".into()),
            }],
        );
        assert!(matches!(result, Err(AutomationError::Unsupported(_))));
    }

    #[test]
    fn block_mapping_target_is_rejected_for_set_and_delete() {
        let source = "---\nsettings:\n  enabled: true\n---\n";
        let set = apply_frontmatter_patch(
            source,
            &[FrontmatterPatchOp::SetPath {
                path: vec!["settings".into()],
                value: Value::Bool(false),
            }],
        );
        assert!(matches!(set, Err(AutomationError::Unsupported(_))));
        let delete = apply_frontmatter_patch(
            source,
            &[FrontmatterPatchOp::DeletePath {
                path: vec!["settings".into()],
            }],
        );
        assert!(matches!(delete, Err(AutomationError::Unsupported(_))));
    }

    #[test]
    fn nested_paths_are_explicitly_unsupported_in_preview_subset() {
        let result = apply_frontmatter_patch(
            "Body\n",
            &[FrontmatterPatchOp::SetPath {
                path: vec!["nested".into(), "value".into()],
                value: Value::String("x".into()),
            }],
        );
        assert!(matches!(result, Err(AutomationError::Unsupported(_))));
    }
}
