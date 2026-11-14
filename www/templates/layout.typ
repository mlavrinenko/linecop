// The page shell. The landing page is a sales sheet; every other page is a
// page of the manual, with the same masthead and a rail that names the rest
// of the routes.
#import "/templates/tola.typ": wrap-page
#import "/utils/routes.typ": href, prefix, routes, site-url
#import "/utils/site.typ": (
  author, copyright, manual-menu, page-nav, rail, rail-toggle, version,
)

// Bootstrap Pagefind's search UI. `docs::build` runs pagefind over the built
// site, so the UI bundle and the index land in www/public/linecop/pagefind/
// under the /linecop prefix, outside tola's asset validator — which is why the
// stylesheet and script are injected at runtime rather than linked here. Once
// the bundle loads, mount PagefindUI into the masthead #search box and treat
// the results drawer as a popup: an outside click or Escape closes it, and
// focusing the input reopens it. The index stores root-relative URLs and
// Pagefind resolves them against the deployment prefix. `tola serve` has no
// index, so search only works in a built site.
#let _search-init = (
  "(function(){var p='"
    + prefix
    + "/pagefind/';"
    + "var l=document.createElement('link');l.rel='stylesheet';l.href=p+'pagefind-ui.css';document.head.appendChild(l);"
    + "var s=document.createElement('script');s.src=p+'pagefind-ui.js';s.onload=function(){var init=function(){"
    + "new PagefindUI({element:'#search',showSubResults:true,showImages:false,bundlePath:p});"
    + "var box=document.getElementById('search');if(!box)return;"
    + "document.addEventListener('click',function(e){if(!box.contains(e.target)){box.classList.add('search--closed');}});"
    + "box.addEventListener('focusin',function(){box.classList.remove('search--closed');});"
    + "document.addEventListener('keydown',function(e){if(e.key==='Escape'){box.classList.add('search--closed');box.blur&&box.blur();}});"
    + "};if(document.readyState!=='loading'){init();}else{document.addEventListener('DOMContentLoaded',init);}};document.head.appendChild(s);}());"
)

#let page = wrap-page(
  head: m => {
    let route = m.at("route", default: "index")
    let is-index = route == "index"
    let title = if is-index { "linecop: finds files over their limits" } else {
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
    if is-index {
      html.elem("script", attrs: (
        src: "/assets/scripts/landing.js",
        defer: "defer",
      ))[]
    }
    html.script(_search-init)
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
            #html.elem("span", attrs: (class: "brand-note"))[
              finds files over their limits
            ]
          ]
          // Pagefind mounts its input here; the results drawer floats as a popup.
          #html.elem("div", attrs: (class: "search", id: "search"))
          #html.elem("nav", attrs: (class: "topnav", "aria-label": "Primary"))[
            #manual-menu(route)
            #html.elem("a", attrs: (href: href("install")))[Install]
            #html.elem("a", attrs: (
              href: "https://github.com/mlavrinenko/linecop",
            ))[GitHub]
            #html.elem("span", attrs: (class: "version-tag"))[v#version]
          ]
        ]
      ]
      // data-pagefind-body scopes the search index to page content only, so
      // the masthead and footer never leak into results.
      #html.elem("main", attrs: (
        id: "main",
        class: if landing { "page page--landing" } else { "page page--doc" },
        "data-pagefind-body": "",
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
          #html.elem("p")[© #author · #copyright]
        ]
      ]
    ]
  },
)
