#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Build the generated docs site",
  kind: "feat",
  difficulty: 5,
  tags: ("docs", "stateless"),
  status: done(2026, 11, 14),
)

= AS-IS

+ `www/index.html` is a 19 KB hand-written page with inline CSS.
+ 🔴 The docs site has no generated pages, navigation or docs depth.


= TO-BE

- 🟢 Tola builds every page from `www/content/*.typ`.
- 🟢 The design is unique to linecop, self-contained and responsive.
- 🟢 Pages quote facts captured from the binary and the workflow.

```
just docs::build
```


= Changes

- `tests/it/docs_site.rs`: the red test for the route manifest and content pages.
- `tests/it/main.rs`: wire the test module.
- `www/content/**`: the landing and docs pages.
- `www/templates/**`, `www/utils/**`, `www/assets/**`: layout, tokens and styles.
- `www/generate*.sh`: extend captures and facts as needed.


= Alternatives

- Keep the hand-written page and add generated fragments: the layout would still be edited by hand.
- A Markdown SSG: the stack task already builds tola, and Typst pages can read the captured JSON.


= Out of scope

- Root Markdown sources; the docs task owns them.
- The Nix and CI plumbing; the stack task owns it.

