// The frozen route contract of the docs site: one key per page, one path per
// key. www/routes.json is the single copy, and the site pages and the root
// Markdown sources both resolve links through this module, so a key survives
// a redesign. Renaming one means updating every source that links it.
#let routes = json("../routes.json")

// The public site URL, read from www/tola.toml so the deployed address and the
// links into it cannot drift.
#let site-url = toml("../tola.toml").site.info.url.trim("/", at: end)

// The URL path GitHub Pages serves the site under ("/linecop"), which every
// in-site link carries. Tola prefixes assets on its own; page links it leaves
// alone.
#let _url-path(url) = {
  let parts = url.split("://").last().split("/")
  if parts.len() < 2 { "" } else { "/" + parts.slice(1).join("/") }
}
#let prefix = _url-path(site-url)

// An in-site href for a route, prefix included. Unknown keys fail the render.
#let href(route) = {
  let path = prefix + routes.at(route)
  if path.ends-with("/") { path } else { path + "/" }
}

// An absolute URL for a route, for absolute links and Markdown copies.
#let url(route) = site-url + routes.at(route)

// An absolute link into the site, named by route. An unknown key fails the
// render instead of shipping a dead link.
#let www-link(route, ..body) = {
  let target = url(route)
  let pos = body.pos()
  link(target, if pos.len() > 0 { pos.at(0) } else { route })
}
