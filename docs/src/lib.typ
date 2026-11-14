// docs/src/lib.typ — shared helpers for the sources that docs/generate-md.sh
// renders to Markdown with typlite.
//
// A source is plain Typst: no page show rule, no tola import, exactly one
// <linecop-md> block naming its output, and site links resolved through this
// module instead of typed as URLs. This module carries no block, so the
// generator's glob skips it.
//
// A link into the docs site is the one thing a source must never hand-type.
// www/utils/routes.typ owns the route map and the site URL, so a renamed page
// fails the render naming the missing key instead of shipping a dead link.

#import "/www/utils/routes.typ": www-link as _www-link

// One derived fact, read from www/generated/facts.json, which
// www/generate.sh writes from Cargo.toml, action.yml, release.yml and
// routes.json. A missing key fails the render.
#let facts = json("/www/generated/facts.json")
#let fact(key) = {
  if key not in facts {
    panic("unknown docs fact: " + repr(key))
  }
  facts.at(key)
}

// The one `#` (ATX h1) a document needs. typlite maps `=` to `##` with no way
// back, so the title goes through the one HTML element it preserves verbatim.
#let doc-title(body) = html.elem("h1")[#body]

// An absolute link to a docs-site page, by route key. An unknown key fails
// the render in www/utils/routes.typ; pass a body to replace the route text.
#let www-link(route, ..body) = _www-link(route, ..body)

// Inline code, so a source writes #code("--top") and not a raw span.
#let code(body) = raw(body)
