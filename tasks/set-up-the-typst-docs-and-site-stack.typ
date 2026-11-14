#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Set up the Typst docs and site stack",
  kind: "dev",
  difficulty: 3,
  tags: ("stateless",),
  status: done(2026, 11, 14),
)

= AS-IS

+ Root docs are hand-written Markdown; the site is a hand-written `www/index.html`.
+ 🔴 There is no docs toolchain, no site build and no prose gate.


= TO-BE

- 🟢 `docs/src/*.typ` renders root Markdown with typlite.
- 🟢 `www/` builds with tola from generated facts.
- 🟢 Vale checks Typst prose through `typst2vast`.

```
just docs::check
```


= Changes

- `flake.nix`, `flake.lock`: tola input, tinymist, typst, yq, Vale and typst2vast.
- `.just/docs.just`, `Justfile`: the docs recipes.
- `docs/generate-md.sh`: the renderer.
- `www/generate.sh`, `www/generate-facts.sh`, `www/tola.toml`, stub content and templates.
- `.config/vale.ini`, `.config/vale/styles`: the prose rules.
- `.github/workflows/ci.yml`, `pages.yml`: the Nix docs build.
- `AGENT.md` renamed to `AGENTS.md`; `CLAUDE.md` deleted; `.gitignore`.


= Out of scope

- The final root docs content and skill prose; the next task owns the sources.
- The final site design; the site task owns it.

