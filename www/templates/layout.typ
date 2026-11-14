// The page layout: head metadata, a header with the logo and the main
// navigation, the page body, and a footer. Deliberately plain and semantic;
// the site task owns the visual design, so nothing here is styled.
#import "/templates/tola.typ": wrap-page
#import "/utils/routes.typ": href, site-url

// The pages the header links, in reading order. The rest of the route
// contract is linked from the pages themselves.
#let _nav = (
  ("install", "Install"),
  ("usage", "Usage"),
  ("configuration", "Configuration"),
  ("action", "Action"),
)

#let page = wrap-page(
  head: (m) => {
    html.elem("meta", attrs: (charset: "utf-8"))
    html.elem("meta", attrs: (
      name: "viewport",
      content: "width=device-width, initial-scale=1",
    ))
    html.elem("title")[#m.at("title")]
    if m.at("summary", default: none) != none {
      html.elem("meta", attrs: (
        name: "description",
        content: m.at("summary"),
      ))
    }
    html.elem("link", attrs: (
      rel: "icon",
      href: "/assets/images/logo.svg",
      type: "image/svg+xml",
    ))
  },
  view: (body, m) => [
    #html.elem("header")[
      #html.elem("a", attrs: (href: href("index")))[
        #html.elem("img", attrs: (
          src: "/assets/images/logo.svg",
          alt: "linecop",
          width: "32",
          height: "32",
        ))
      ]
      #html.elem("nav")[
        #for (key, label) in _nav {
          html.elem("a", attrs: (href: href(key)))[#label]
          [ | ]
        }
      ]
    ]
    #html.elem("main")[
      #html.elem("h1")[#m.at("title")]
      // The layout owns the page title, so content headings start one level
      // down.
      #show heading.where(level: 1): it => html.elem("h2")[#it.body]
      #show heading.where(level: 2): it => html.elem("h3")[#it.body]
      #show heading.where(level: 3): it => html.elem("h4")[#it.body]
      #body
    ]
    #html.elem("footer")[
      #link(site-url)[linecop]
      is MIT-licensed. The source lives on
      #link("https://github.com/mlavrinenko/linecop")[GitHub].
    ]
  ],
)
