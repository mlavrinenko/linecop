// Shared helpers for the docs/src/*.typ sources. A source is plain Typst with
// no page show rule and no tola import, carries a <linecop-md> block naming
// its Markdown output, and is rendered by docs/generate-md.sh. A source links
// into the site by importing www-link from /www/utils/routes.typ rather than
// typing a URL, so a renamed page fails the render instead of shipping a 404.
