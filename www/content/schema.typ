#import "../templates/layout.typ": page
#import "../utils/routes.typ": href
#import "../utils/site.typ": code, init-capture, schema-excerpt

#show: page.with(
  title: "Schema",
  summary: "The JSON Schema for the configuration file.",
  route: "schema",
)

`linecop schema` prints the JSON Schema for `.linecop.yaml`. The schema is generated from the same types the binary parses, so it tracks the config model in that release.

The repository keeps the generated file at #link("https://github.com/mlavrinenko/linecop/blob/main/linecop-schema.json")[linecop-schema.json]. Use it as the schema a YAML language server reads, or vendor a copy next to your config.

== A starter file

`linecop init` writes a config with the default limit and a schema comment:

#code(init-capture, lang: "yaml", label: "linecop init")

The comment points at the schema for the matching release tag. A YAML language server reads it and offers completion and validation for the file.

`linecop init --no-schema` writes the file without the comment. `linecop init --schema URL` embeds a custom URL instead.

== A representative excerpt

#code(schema-excerpt, lang: "json", label: "linecop schema (excerpt)")

The full file describes every measure, cap, group, rule, and scope. The `version` property pins the value to `1`, and the `count` property refers to a shared definition with the three allowed values.

== Use it in an editor

Point the language server at a local copy:

```sh
linecop schema > linecop-schema.json
```

Then set the comment at the top of `.linecop.yaml`:

```yaml
# yaml-language-server: $schema=./linecop-schema.json
version: 1
default: 500
```

The generated file is an ordinary JSON Schema document. It works with any editor or validator that reads JSON Schema draft 2020-12.

== When the schema moves

The schema is part of the release, so a new config key arrives with the release that reads it. Regenerate a vendored copy after an upgrade with the new binary, not with an older one.

The #link(href("configuration"))[configuration page] explains what each property does. The #link(href("usage"))[usage page] covers the commands that read the file.
