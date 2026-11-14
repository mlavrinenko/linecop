#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Tweak the landing hero and hover cue",
  kind: "docs",
  difficulty: 2,
  tags: ("stateless", "docs"),
  status: done(
    2026,
    11,
    15,
  )[just check passes; the hero is compact and the first report row cues its trace.],
)

= AS-IS

+ Open the landing at `www/content/index.typ`.
+ 🔴 The old h1 is gone, and the replacement deck sentence repeats "files" and runs long.
+ 🔴 A floating sentence explains the hover trace instead of the report showing it.
+ 🔴 The hero and workbench top paddings leave too much air under the masthead.


= TO-BE

- 🟢 The hero leads with one full-width h1 and names both scopes once.
- 🟢 The install slip and metadata sit in their own row below the heading.
- 🟢 The first report row carries a hand pointer that hides when the trace starts.
- 🟢 The hero and workbench top paddings shrink by the same step.

```html
<h1 class="hero-deck">De-bloat whole files and comment blocks with your rules.</h1>
<div class="hero-aside">cargo install linecop …</div>
```


= Source of truth

- `examples/landing/.linecop.yaml`: the config the workbench shows.
- `www/generated/landing.ansi`: the report whose first row carries the hint.
- `DESIGN.md`: the site's component vocabulary.


= Changes

- `www/content/index.typ`: the hero, the new h1 and the hand pointer.
- `www/assets/styles/site.css`: the heading, compact hint and top paddings.
- `DESIGN.md`: document `trace-hint`.


= Out of scope

- The workbench content, captures and notes.
- The masthead, search and manual pages.

