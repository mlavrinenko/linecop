#import "@local/mindtape:0.4.0": *

#show: task.with(
  title: "Dogfood comment caps on the linecop source",
  kind: "fix",
  status: done(2026, 11, 13),
  difficulty: 2,
)

= Summary

Enabling the comment caps in `.linecop.yaml` made linecop report breaches in
12 of its own Rust files. Compact every over-long comment, keep the rustdoc
`# Errors` sections clippy requires, and regenerate the schema whose
descriptions follow the docs.

= Scope

- `src/config.rs`: at most 40 comment lines, no block over 4 lines.
- Every other flagged file: each block at most 4 lines and 400 bytes.
- `.linecop.yaml`: commit the caps that exposed this.
