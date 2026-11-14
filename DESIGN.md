# linecop design system

The site is a night patrol dossier. The landing is a dark field with a terminal
and a case board. The manual is paper. The logo is the same corn cob baton that
the first landing page used, redrawn at 64 units so it survives a 36px header.

## Direction

- The landing proves the tool with real output. The terminal runs a checked
  capture from `examples/patrol`, and the trace board wires the config rule to
  the report row it produced.
- The manual is for reading. It keeps the dense paper surface, the narrow
  measure, and the dark terminal panels for captured output.
- Amber is the lamp. Red and green are status. The palette never uses colour
  as decoration alone.

## Palette

| Token | Value | Role |
| --- | --- | --- |
| `--paper` | `#f2ebda` | Manual and case board ground |
| `--paper-raised` | `#fbf6e8` | Rule sheets and code blocks |
| `--ink` | `#131a24` | Paper text and key strokes |
| `--ink-2` | `#38434f` | Secondary paper text |
| `--muted` | `#5d6672` | Labels and metadata on paper |
| `--rule` | `#c9bda4` | Hairlines on paper |
| `--night` | `#0a0e1a` | Masthead, hero, footer |
| `--night-2` | `#111a2b` | Terminal bar |
| `--field` | `#0d1420` | Terminal body |
| `--field-ink` | `#f2ebda` | Text on night |
| `--field-muted` | `#a8b0be` | Secondary text on night |
| `--amber-soft` | `#ffc94a` | Lamp, primary button, focus on night |
| `--amber` | `#8a5600` | Amber text and near status on paper |
| `--signal` | `#a83a24` | Over status on paper and trace wires |
| `--signal-bright` | `#ff6b6b` | Over status on night |
| `--pass` | `#266045` | Passing text on paper |
| `--pass-bright` | `#6ec48b` | Passing text on night |

## Type

- Display, `Barlow Condensed` 600 and 700. Tight tracking, large sizes, short
  measures.
- Body, `Barlow` 400 and 600. Long-form manual pages use a 44rem measure.
- Code, `JetBrains Mono` 400 and 700. Terminal output keeps the ANSI colours
  linecop prints.

## Components

- `terminal` holds a command bar and a captured `<pre>`. The lamp is decorative,
  the command is real, and the exit badge names the code when the capture has a
  known result.
- `trace-row` pairs one rule sheet with one or more report rows. The wire column
  carries the status colour, and the rule sheet spans the rows it explains.
- The landing index is a nine-link grid with no descriptions. The manual pages
  own the descriptions.
- The manual shell is a sticky rail plus a 44rem prose column. Below 1060px the
  rail folds into a `details` element above the article.

## Logo

`www/assets/images/logo.svg` is the original corn cob baton, kept as the
identity. The dark badge circle, amber ring, amber kernels, green husk and brown
grip come from the first landing page. The kernel grid is reduced and the husk
leaves are drawn with strokes so the mark reads at header size.

## Rules

- No invented UI in the hero. A panel shows a capture or it does not ship.
- No section eyebrow. The heading carries its own label.
- Config excerpts come from `examples/patrol/.linecop.yaml`. The landing fails
  the build when a fragment no longer appears in the file.
- Captures come from `examples/*/.expected/`. `just check` fails on a byte
  change before the site is built.
- The prose gate runs `.config/vale/styles/Prose`, vendored from
  `tbhb/vale-ai-tells`, Google, Microsoft and write-good. See the rule set's
  `NOTICE.md`.
