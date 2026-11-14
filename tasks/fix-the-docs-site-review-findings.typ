#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Fix the docs site review findings",
  kind: "dev",
  difficulty: 3,
  tags: ("ci", "stateless"),
  status: done(2026, 11, 14),
)

= AS-IS

+ The generated site builds, but the design audit found layout and accessibility defects.
+ 🔴 The landing manual index breaks, headings skip levels, the sitemap doubles the prefix, code colors fail AA, and mobile tables lose headers.


= TO-BE

- 🟢 The manual index holds its two-column shape at 1440 and 390.
- 🟢 Heading levels descend without gaps; the sitemap resolves; code meets AA.
- 🟢 Mobile tables keep headers; links use final URLs; the remaining nits are fixed.

```
just docs::check
```


= Changes

- `www/tola.toml`, `www/generate*.sh`: the sitemap and the empty script.
- `www/utils/site.typ`, `www/assets/styles/site.css`, `www/templates/layout.typ`: layout, headings, contrast, tables, rail and focus.
- `www/content/*.typ`: accurate action, exit, library and usage claims.
- `tests/it/docs_site.rs`: direct-link and sitemap assertions.
- `.just/docs.just`, `Justfile`: cover the layout template with typstyle and Vale.


= Out of scope

- The release workflow; its own task.
- The root docs sources; their own task.

