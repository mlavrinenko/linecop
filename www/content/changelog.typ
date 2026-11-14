#import "../templates/layout.typ": page
#import "../utils/site.typ": version

#show: page.with(
  title: "Changelog",
  summary: "Release notes for each version.",
  route: "changelog",
)

The current release is linecop #version. The full history lives in #link("https://github.com/mlavrinenko/linecop/blob/main/CHANGELOG.md")[CHANGELOG.md], and every tag is on the #link("https://github.com/mlavrinenko/linecop/releases")[releases page].

== 0.9.0

The first config v1 release:

- A new config shape: `version`, `count`, `default`, `restrictions`, `groups`, `rules`, `scopes`, `root`, and `hidden`.
- `explain FILE` prints the count mode, every matching rule, and the effective caps.
- `--top N` ranks files by the least headroom, and `--baseline` moves the exit line.
- Scoped caps for comment blocks and comment lines, plus custom scopes with a required message.
- A composite GitHub Action with annotations, a step summary, and a `violations` output.
- `check_content`, a library entry point for an in-memory buffer.

This release is a breaking minor: config v1 replaces the old shape with no migration command, `comment` and `counter` are internal, and the MSRV is 1.90. The changelog names every break.

The #link("https://github.com/mlavrinenko/linecop/blob/main/CHANGELOG.md")[full changelog] has the patch releases and the complete bullet list.
