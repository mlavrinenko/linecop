//! Renders how one file's caps resolve, for `linecop explain`.

use std::fmt::Write as _;
use std::path::Path;

use crate::config::{
    Apply, CapSet, CapValue, Count, EffectiveCaps, Explanation, MatchedRule, Resolution,
};

/// Renders the count mode, the default, every matching rule and the final caps.
pub(crate) fn render(path: &Path, language: &str, explanation: &Explanation) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{}  {language}", path.display());
    let _ = writeln!(out, "  count: {}", count_name(explanation.count));
    let _ = writeln!(out, "  default: {}", cap_set(&explanation.default));
    for rule in &explanation.rules {
        rule_text(&mut out, rule);
    }
    match &explanation.resolution {
        Resolution::Ignored => {
            let rule = explanation.rules.last().map_or(0, |rule| rule.number);
            let _ = writeln!(out, "  ignored by rule {rule}; no caps apply");
        }
        Resolution::Capped(caps) => {
            if caps.is_empty() {
                let _ = writeln!(out, "  effective: none (no caps)");
            } else {
                let _ = writeln!(out, "  effective: {}", effective_caps(caps));
            }
        }
    }
    out.trim_end().to_owned()
}

/// Renders one matching rule, the selectors that matched and its restrictions.
fn rule_text(out: &mut String, rule: &MatchedRule) {
    let _ = writeln!(
        out,
        "  rule {}: where {} -> {}",
        rule.number,
        rule.r#where,
        action(&rule.apply)
    );
    for group in &rule.groups {
        let _ = writeln!(out, "    matched {}: {}", group.name, group.selector);
    }
    for restriction in &rule.restrictions {
        let _ = writeln!(
            out,
            "    {}: {}",
            restriction.name,
            cap_set(&restriction.caps)
        );
    }
}

/// The rule's action, as the config spells it.
fn action(apply: &Apply) -> String {
    match apply {
        Apply::Ignore => "ignore".to_owned(),
        Apply::Restriction(name) => name.clone(),
        Apply::Restrictions(names) => format!("[{}]", names.join(", ")),
    }
}

/// The count mode's config spelling.
fn count_name(count: Count) -> &'static str {
    match count {
        Count::Total => "total",
        Count::Code => "code",
        Count::CodeComments => "code-comments",
    }
}

/// A cap set, one `measure.field = value` per count.
fn cap_set(caps: &CapSet) -> String {
    let parts: Vec<String> = caps
        .iter()
        .map(|(name, value)| cap_text(name, value))
        .collect();
    if parts.is_empty() {
        "none".to_owned()
    } else {
        parts.join(", ")
    }
}

/// The effective caps, one `measure.field = value` per count.
fn effective_caps(caps: &EffectiveCaps) -> String {
    caps.iter()
        .map(|(name, entry)| cap_text(name, &entry.value))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One measure's cap: `file.lines = 100`, both counts, or `false`.
fn cap_text(measure: &str, value: &CapValue) -> String {
    match value {
        CapValue::Off => format!("{measure} = false"),
        CapValue::Limited(cap) => {
            let mut fields = Vec::new();
            if let Some(lines) = cap.lines {
                fields.push(format!("{measure}.lines = {lines}"));
            }
            if let Some(bytes) = cap.bytes {
                fields.push(format!("{measure}.bytes = {bytes}"));
            }
            fields.join(", ")
        }
    }
}
