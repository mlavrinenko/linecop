#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Add a Pagefind search box to the docs header",
  kind: "feat",
  difficulty: 3,
  tags: ("stateless", "docs"),
  status: wip(
    2026,
    11,
    15,
  )[The layout, styles, build step and flake entry are in place; add the regression test and run the gate.],
)

= AS-IS

+ Build the docs site with `just docs::build`.
+ Open any page and look at the masthead.
+ 🔴 The masthead has no search, so a reader has to know the route or reach for the browser.

= TO-BE

- 🟢 Every page, the landing included, searches the manual from the masthead.
- 🟢 A matching term lists pages in a paper drawer under the input; an outside click or Escape closes it.
- 🟢 Result links keep the `/linecop/` prefix, and the rail and page links stay out of the index.
- 🟢 `docs::check` builds the index, so CI fails if the search step breaks.

```
just docs::build
pagefind --site www/public/linecop --silent
```

= Changes

- `tests/it/docs_site.rs`: the regression test for the masthead mount, the index exclusions and both pagefind steps.
- `www/templates/layout.typ`: mount the masthead search, inject the Pagefind bundle at runtime, and scope the index to `<main>`.
- `www/utils/site.typ`: mark the rail, rail toggle and page nav `data-pagefind-ignore`.
- `www/assets/styles/site.css`: style the night input and the paper results drawer, full width below 760px.
- `.just/docs.just`: index in `docs::build` and `docs::check`, so the gate fails when pagefind cannot build the index.
- `flake.nix`: add pagefind to the dev shell.

= Alternatives

- A hand-written JSON index: it needs its own fetch and result rendering, and Pagefind already ships both.
- A dedicated search route: it costs a page and a navigation step, where the masthead box searches from anywhere.
- The browser's find: it sees only the rendered page, not the manual.

= Out of scope

- The root Markdown copies; this task covers the docs site only.
- Search under `just docs::serve`; it serves no built index.
