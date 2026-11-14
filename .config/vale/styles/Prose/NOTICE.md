# Rule provenance

These rules are vendored, so `just docs::prose` runs offline and `vale
sync` installs nothing. Each file is the upstream rule with its `level` line
removed. The level lives in `.config/vale.ini`. Project exceptions are marked
in the rule file beside the entry they exempt.

- The 32 AI-tell rules, from `AICompoundPhrases` to `UnpackExplore`, come
  from [tbhb/vale-ai-tells](https://github.com/tbhb/vale-ai-tells) v1.37.0,
  MIT.
- `Latin` and `HeadingCase` come from Google's Vale style, MIT.
- `PassiveVoice`, `Wordiness`, `Semicolon`, `SentenceLength` and
  `HeadingPunctuation` come from Microsoft's Vale style, MIT.
- `Weasel` comes from write-good, MIT.
- `History`, `Shouting`, `EmDash` and `ProductName` are this repo's own rules.
- `Spelling` is this repo's rule over Vale's built-in American dictionary.
  `words.txt` holds the technical words that dictionary lacks.

The upstream names differ where the project renamed a rule: `Headings` became
`HeadingCase`, and `Microsoft.Passive` became `PassiveVoice`.
