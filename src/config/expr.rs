//! `where` expressions: a boolean grammar over groups and `languages.<name>`.

use anyhow::{Result, anyhow, bail};
use evalexpr::{DefaultNumericTypes, Node, Operator, build_operator_tree};
use tokei::LanguageType;

use super::Config;
use super::group::is_name;

/// Validates every rule's `where`, naming the rule in each error.
///
/// # Errors
/// Fails on an expression evalexpr cannot parse, an operator outside
/// variables, parentheses, `&&`, `||` and `!`, or an unknown group or
/// language reference.
pub(super) fn validate(config: &Config) -> Result<()> {
    for (idx, rule) in config.rules.iter().enumerate() {
        let location = format!("rule #{}", idx + 1);
        let source = rule.r#where.trim();
        let tree = build_operator_tree::<DefaultNumericTypes>(source)
            .map_err(|err| anyhow!("{location}: invalid `where` expression {source:?}: {err}"))?;
        walk(&tree, config, &location)?;
    }
    Ok(())
}

fn walk(node: &Node, config: &Config, location: &str) -> Result<()> {
    match node.operator() {
        Operator::RootNode | Operator::Not => {
            let [inner] = node.children() else {
                bail!("{location}: invalid `where` expression: malformed tree");
            };
            walk(inner, config, location)
        }
        Operator::And | Operator::Or => {
            let [left, right] = node.children() else {
                bail!("{location}: invalid `where` expression: malformed tree");
            };
            walk(left, config, location)?;
            walk(right, config, location)
        }
        Operator::VariableIdentifierRead { identifier } => resolve(identifier, config, location),
        Operator::VariableIdentifierWrite { .. }
        | Operator::Assign
        | Operator::AddAssign
        | Operator::SubAssign
        | Operator::MulAssign
        | Operator::DivAssign
        | Operator::ModAssign
        | Operator::ExpAssign
        | Operator::AndAssign
        | Operator::OrAssign => bail!("{location}: `where` does not support assignments"),
        Operator::FunctionIdentifier { identifier } => {
            bail!("{location}: `where` does not support the function call {identifier:?}")
        }
        Operator::Chain => bail!("{location}: `where` does not support `;` chains"),
        Operator::Tuple => bail!("{location}: `where` does not support tuples"),
        Operator::Const { value } => {
            bail!("{location}: `where` does not support the literal `{value}`")
        }
        other => bail!("{location}: `where` does not support the operator `{other}`"),
    }
}

fn resolve(identifier: &str, config: &Config, location: &str) -> Result<()> {
    if let Some((namespace, name)) = identifier.split_once('.') {
        return resolve_dotted(identifier, namespace, name, location);
    }
    if config.groups.contains_key(identifier) {
        return Ok(());
    }
    if matches!(identifier, "languages" | "true" | "false") {
        bail!("{location}: {identifier:?} is reserved; use a group name instead");
    }
    bail!("{location}: unknown group {identifier:?}")
}

fn resolve_dotted(identifier: &str, namespace: &str, name: &str, location: &str) -> Result<()> {
    if namespace != "languages" {
        bail!(
            "{location}: {identifier:?} is not a group; the only dotted reference \
             is `languages.<name>`"
        );
    }
    if !is_name(name) {
        bail!(
            "{location}: {identifier:?} is not a language reference; write \
             `languages.<name>` with letters, digits or `_` (`C#` is `CSharp`, \
             `C++` is `CPlusPlus`)"
        );
    }
    if language_for_alias(name).is_none() {
        bail!(
            "{location}: unknown language {name:?}; `languages.` takes tokei's \
             name with `#` as `Sharp` and `+` as `Plus`, e.g. `languages.CSharp` \
             or `languages.PlainText`"
        );
    }
    Ok(())
}

/// The tokei language an identifier-safe alias names.
pub(super) fn language_for_alias(alias: &str) -> Option<LanguageType> {
    if !is_name(alias) {
        return None;
    }
    LanguageType::list()
        .iter()
        .map(|(language, _)| *language)
        .find(|language| alias_of(*language) == alias)
}

/// `language`'s tokei name made identifier-safe: `#` becomes `Sharp`, `+`
/// becomes `Plus`, and other punctuation is dropped.
fn alias_of(language: LanguageType) -> String {
    let mut alias = String::new();
    for ch in language.name().chars() {
        match ch {
            '#' => alias.push_str("Sharp"),
            '+' => alias.push_str("Plus"),
            ch if ch.is_ascii_alphanumeric() || ch == '_' => alias.push(ch),
            _ => {}
        }
    }
    alias
}
