#import "../templates/layout.typ": page
#import "../utils/routes.typ": href
#import "../utils/site.typ": scan

#show: page.with(
  title: "Agent skill",
  summary: "Load the linecop skill before a file grows.",
  route: "skill",
)

#link("https://github.com/mlavrinenko/linecop/blob/main/skills/linecop/SKILL.md")[`skills/linecop/SKILL.md`] is an agent skill: a short instruction file that shows a coding agent how to check a file's headroom before writing into it. It is plain Markdown with YAML frontmatter, so an agent that reads skills can load it without a runtime.

== When it triggers

Load the skill in any repository with `.linecop.yaml` or `.config/linecop.yaml`, before growing an existing file, and whenever size comes up without the tool's name:

- "this file is too long"
- "the size gate is failing"
- "split this module"
- "what is near the limit"
- "how much room is left"

The gate fails a file over its limit. The skill moves that information before the edit, so you spend the change on the work, not on squeezing a file back under the line.

== What it covers

- The headroom check: `linecop --baseline 85` and `linecop --top 10`.
- Where a limit comes from: the nearest config, `default`, restrictions, groups, and rules.
- Splitting a file versus raising a limit.
- `--format paths`, `--format json`, and `-q` for scripts and gates.
- Why to trust linecop's numbers instead of `wc -l`, and why an existing violation is not part of the current change.

The skill also says not to parse the text output. A script uses `--format json` or `--format paths`.

== How to load it

Copy or symlink the `skills/linecop` directory into the skills directory your agent reads. For one project, that is `.agents/skills/linecop`. For every project, that is `~/.agents/skills/linecop`. The directory must contain `SKILL.md`.

```sh
mkdir -p .agents/skills
ln -s ../../skills/linecop .agents/skills/linecop
```

Check that the link resolves to the `SKILL.md` in this repository. A copy works too. Update it when the skill changes.

== A short example

A user asks an agent to add pagination to a file that is already large. The agent loads the skill, checks the file, and sees that the file is near its cap before it writes:

#let near = scan.filter(file => file.at("status") == "near").first()
#raw(
  "~~~ "
    + near.at("path")
    + ": "
    + str(near.at("lines"))
    + " lines (limit: "
    + str(near.at("limit"))
    + ", "
    + str(calc.round(near.at("lines") * 100 / near.at("limit")))
    + "% of limit; "
    + near.at("message")
    + ")",
  block: true,
  lang: "text",
)

The skill's answer is to put the new code in its own module from the start, not to delete comments or join lines to make room. If the file is over, the skill says to name the existing violation and leave it for its own change.

The #link("https://github.com/mlavrinenko/linecop/blob/main/skills/linecop/evals/README.md")[eval notes] describe the fixture that checks changes to the skill. The #link(href("usage"))[usage page] covers the commands the skill runs.
