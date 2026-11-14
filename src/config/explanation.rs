//! The chain of rules and caps that explains one file's resolution.

use super::resolve::Resolution;
use super::{Apply, CapSet, Count};

/// A group in a matching rule's `where` expression that selected the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedGroup {
    /// The group's name in the `where` expression.
    pub name: String,
    /// The selector that matched, rendered for the explanation.
    pub selector: String,
}

/// One restriction a matching rule applied, with the caps it set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedRestriction {
    /// The restriction's name.
    pub name: String,
    /// The caps the restriction sets, as written.
    pub caps: CapSet,
}

/// One matching rule with the selectors that matched and the restrictions it applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedRule {
    /// The rule's 1-based position in the config.
    pub number: usize,
    /// The `where` expression as written.
    pub r#where: String,
    /// What the rule does when it matches.
    pub apply: Apply,
    /// The groups in the expression that selected the file.
    pub groups: Vec<MatchedGroup>,
    /// The restrictions the rule applied, in order.
    pub restrictions: Vec<MatchedRestriction>,
}

/// The whole chain that decides one file's caps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    /// The configured line-count mode.
    pub count: Count,
    /// The cap set every file starts from.
    pub default: CapSet,
    /// Every rule that matched, in config order.
    pub rules: Vec<MatchedRule>,
    /// The final caps, or the `ignore` that stopped the chain.
    pub resolution: Resolution,
}
