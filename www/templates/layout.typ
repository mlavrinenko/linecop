// The page shell. The landing page is a sales sheet; every other page is a
// page of the manual, with the same masthead and a rail that names the rest
// of the routes.
#import "/templates/tola.typ": wrap-page
#import "/utils/routes.typ": href, routes, site-url
#import "/utils/site.typ": page-nav, rail, rail-toggle, version

#let _nav = (
  ("usage", "Manual"),
  ("install", "Install"),
)

#let _footer-nav = (
  ("usage", "Usage"),
  ("configuration", "Configuration"),
  ("action", "Action"),
  ("changelog", "Changelog"),
)

#let page = wrap-page(
  head: m => {
    let route = m.at("route", default: "index")
    let is-index = route == "index"
    let title = if is-index { "linecop: file size control" } else {
      m.at("title") + " · linecop"
    }
    html.elem("meta", attrs: (charset: "utf-8"))
    html.elem("meta", attrs: (
      name: "viewport",
      content: "width=device-width, initial-scale=1",
    ))
    html.elem("meta", attrs: (name: "color-scheme", content: "light"))
    html.elem("meta", attrs: (name: "theme-color", content: "#e7ebe1"))
    html.elem("title")[#title]
    if m.at("summary", default: none) != none {
      html.elem("meta", attrs: (
        name: "description",
        content: m.at("summary"),
      ))
      html.elem("meta", attrs: (
        property: "og:description",
        content: m.at("summary"),
      ))
    }
    html.elem("meta", attrs: (property: "og:title", content: title))
    html.elem("meta", attrs: (property: "og:type", content: "website"))
    html.elem("meta", attrs: (property: "og:site_name", content: "linecop"))
    html.elem("meta", attrs: (
      property: "og:url",
      content: site-url + routes.at(route),
    ))
    html.elem("link", attrs: (
      "rel": "canonical",
      "href": site-url + routes.at(route),
    ))
    html.elem("link", attrs: (
      "rel": "icon",
      "href": "/assets/images/logo.svg",
      "type": "image/svg+xml",
    ))
    html.elem("link", attrs: (
      "rel": "stylesheet",
      "href": "/assets/styles/site.css",
    ))
  },
  view: (body, m) => {
    let route = m.at("route", default: "index")
    let landing = m.at("layout", default: "doc") == "landing"
    html.elem("a", attrs: (class: "skip-link", href: "#main"))[Skip to content]
    html.elem("div", attrs: (class: "site"))[
      #html.elem("header", attrs: (class: "masthead"))[
        #html.elem("div", attrs: (class: "masthead-inner"))[
          #html.elem("div", attrs: (class: "brand"))[
            #html.elem("a", attrs: (class: "brand-link", href: href("index")))[
              #html.elem("img", attrs: (
                class: "brand-mark",
                src: "/assets/images/logo.svg",
                alt: "",
                width: "32",
                height: "32",
              ))
              #html.elem("span", attrs: (class: "brand-name"))[linecop]
            ]
            #html.elem("span", attrs: (class: "brand-note"))[file size control]
          ]
          #html.elem("nav", attrs: (class: "topnav", "aria-label": "Primary"))[
            #for (key, text) in _nav {
              html.elem("a", attrs: (href: href(key)))[#text]
            }
            #html.elem("a", attrs: (
              href: "https://github.com/mlavrinenko/linecop",
            ))[GitHub]
            #html.elem("span", attrs: (class: "version-tag"))[v#version]
          ]
        ]
      ]
      #html.elem("main", attrs: (
        id: "main",
        class: if landing { "page page--landing" } else { "page page--doc" },
      ))[
        #if landing {
          body
        } else {
          html.elem("div", attrs: (class: "manual-shell"))[
            #rail(route)
            #html.elem("div", attrs: (class: "manual-main"))[
              #html.elem("article", attrs: (class: "prose"))[
                #html.elem("header", attrs: (class: "doc-head"))[
                  #html.elem("h1")[#m.at("title")]
                  #if m.at("summary", default: none) != none {
                    html.elem("p", attrs: (class: "deck"))[#m.at("summary")]
                  }
                  #html.elem("p", attrs: (class: "doc-meta"))[
                    #html.elem("span")[linecop v#version]
                    #html.elem("span")[Manual]
                  ]
                ]
                #rail-toggle(route)
                #show heading.where(level: 1): it => html.elem("h2")[#it.body]
                #show heading.where(level: 2): it => html.elem("h2")[#it.body]
                #show heading.where(level: 3): it => html.elem("h3")[#it.body]
                #body
                #page-nav(route)
              ]
            ]
          ]
        }
      ]
      #html.elem("footer", attrs: (class: "foot"))[
        #html.elem("div", attrs: (class: "foot-inner"))[
          #html.elem("div")[
            #html.elem("a", attrs: (
              class: "foot-brand",
              href: href("index"),
            ))[linecop]
            #html.elem(
              "p",
            )[Patrols your code base to enforce line count limits.]
          ]
          #html.elem("nav", attrs: (
            class: "foot-links",
            "aria-label": "Footer",
          ))[
            #for (key, text) in _footer-nav {
              html.elem("a", attrs: (href: href(key)))[#text]
            }
            #html.elem("a", attrs: (
              href: "https://github.com/mlavrinenko/linecop",
            ))[GitHub]
          ]
        ]
        #html.elem("div", attrs: (class: "foot-bottom"))[
          #html.elem("span")[MIT / linecop v#version]
          #html.elem("span")[Static pages generated from Typst sources]
        ]
      ]
    ]
  },
)
