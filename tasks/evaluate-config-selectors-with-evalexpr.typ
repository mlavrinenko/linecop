#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Evaluate config selectors with evalexpr",
  kind: "feat",
  difficulty: 5,
  tags: ("config", "stateless"),
  status: done(2026, 11, 14),
  links: parent("rework-config-around-groups-restrictions-and-rules.typ")
    + depends-on(
      "replace-the-config-shape-with-groups-restrictions-and-rules.typ",
    ),
)

= AS-IS

+ Read a rule that wants Rust files under a generated path.
+ The old shape can only combine `limits.Rust` with an `overrides` pattern; no reusable selector or boolean composition exists.
+ 🔴 A language and a path cannot be matched together, and a hand-written parser would be a second language to maintain.

= TO-BE

- 🟢 A group is a list of selectors: `path` and `language` in one selector are AND, list entries are OR.
- 🟢 A rule's `where` is an evalexpr boolean over group names and `languages.<name>`.
- 🟢 Only variables, parentheses, `&&`, `||` and `!` are accepted; assignments, chains, tuples, comparisons, arithmetic, literals and calls are rejected.
- 🟢 Load validates every expression and reference, naming the rule.
- 🟢 A group name is `[A-Za-z_][A-Za-z0-9_]*`; `languages`, `true`, `false` are reserved. A `language` selector group covers `C#`, `C++`, `Plain Text`.
- 🟢 A group and selector are non-empty; paths are positive gitignore lines, so `!`, `#` and empty patterns are rejected.

```yaml
groups:
  generated: [{ path: "src/generated_*.rs" }]
  rust_tests: [{ path: "tests/**", language: Rust }]
  plain_text: [{ language: Plain Text }]
rules: [{ where: "languages.Rust && generated", apply: hardcore }]
```

= Changes

- `Cargo.toml`: add evalexpr.
- `tests/it/config_selectors.rs`: the red test first, for group AND/OR, language canonicalization, expression operators, unknown references, reserved names, empty selectors and groups, rejected `!`/`#` paths, invalid evalexpr forms and the special-language group.
- `tests/it/main.rs`: register the new test module.
- `src/config/group.rs`: selectors, canonical languages and compiled patterns.
- `src/config/expr.rs`: the evalexpr parse and AST walk; variables resolve to groups or languages.
- `src/config.rs`: validate group names and every `where` at load.

= Alternatives

- A hand-written parser: evalexpr already parses; do not maintain a second grammar.
- A structured `where: {all, any}`: more verbose and still needs the same validation.
- `language.Rust` singular: `languages` names the built-in collection and leaves room for more.

= Out of scope

- evalexpr functions, comparisons, arithmetic or string literals.
- Regex or AST selectors.
- Groups named `languages`, `true` or `false`.
