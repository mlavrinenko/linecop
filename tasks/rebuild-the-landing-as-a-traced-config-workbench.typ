#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Rebuild the landing as a traced config workbench",
  kind: "docs",
  difficulty: 6,
  tags: ("docs", "stateless"),
  status: done(
    2026,
    11,
    15,
  )[just check passes; the landing renders one config and report workbench, the Manual menu opens on hover or focus, and the footer is one copyright line.],
)

= AS-IS

+ Open the landing at `www/content/index.typ`.
+ It repeats the scan in a hero terminal and a trace board, then repeats the manual routes in a closing index.
+ 🔴 Byte caps, comment scopes, the checked example path, the header menu and the footer all sit outside the workbench story.


= TO-BE

- 🟢 One config sheet and one checked report sit side by side.
- 🟢 Hover or focus lights related lines in both panels and opens a note from the example.
- 🟢 The example covers a line cap, a byte cap, `comment-block`, a custom scope, the default and an ignore rule.
- 🟢 The masthead Manual item opens the route groups; the footer keeps only the copyright.

```
$ just check
examples/landing: 1 cases passed
```


= Source of truth

- `examples/landing/.expect.toml`: the command, exit code and snapshot.
- `www/generated/landing.yaml`, `www/generated/landing.ansi`: the config and report the page reads.
- `www/assets/scripts/landing.js`: the hover trace.


= Changes

- `examples/landing/.linecop.yaml`, `examples/landing/.expect.toml`, `examples/landing/.expected/scan.txt`: the checked workbench example.
- `examples/landing/docs/guide.md`, `examples/landing/src/*.rs`, `examples/landing/scripts/release.sh`: the fixture files.
- `www/content/index.typ`: the config and report panels, line marks and notes.
- `www/assets/scripts/landing.js`: the hover and focus trace.
- `www/assets/styles/site.css`: the sheet, terminal lines, header menu and one-line footer.
- `www/utils/site.typ`, `www/templates/layout.typ`: the manual menu and simplified footer.
- `www/generate.sh`: copy the landing config beside its capture.
- `DESIGN.md`: the workbench, menu and footer notes.


= Out of scope

- New linecop behavior; the page quotes the current binary.
- Changes to manual page content beyond the shared shell.

