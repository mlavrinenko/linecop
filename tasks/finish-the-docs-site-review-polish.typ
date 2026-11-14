#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Finish the docs site review polish",
  kind: "dev",
  difficulty: 3,
  tags: ("ci", "stateless"),
  status: done(2026, 11, 14),
)

= AS-IS

+ The site action page still says the action rejects only `--format` and `--quiet`.
+ 🔴 The prose contradicts the guard and the input table, which name `-q`; desktop docket captions stay at 9.3 to 9.6px; the `www/**` exemption is undocumented.


= TO-BE

- 🟢 The action prose names `-q`, `--quiet` and `--format` together.
- 🟢 Desktop docket captions match the readable mobile size.
- 🟢 The site sources fall under the normal cap, or the exemption says why.

```
just docs::check
```


= Changes

- `www/content/action.typ`: the rejected flags.
- `www/assets/styles/site.css`: the desktop docket labels.
- `.linecop.yaml`: remove the stale `www/**` ignore or document it.


= Out of scope

- A redesign, new pages or new action behavior.

