#!/usr/bin/env python3
"""Normalize and verify the built site.

Tola 0.7.1 takes the path from `[site.info].url` as the deployment prefix, then
joins that prefix to the sitemap address a second time. It also strips the
trailing slash from rendered page links. Both disagree with the route map and
the canonical URLs.

`--fix` rewrites the built output to the declared addresses and labels every
table cell from its header for the stacked mobile layout. Every run then
asserts that each sitemap entry has a built page, that every table cell has its
label, that headings never skip a level, that no page link uses a bare route
path, and that every internal link answers 200 from a local server. Run it
after `tola build` from `docs::build` and `docs::check`.
"""

from __future__ import annotations

import argparse
import functools
import html
import http.client
import http.server
import json
import re
import sys
import threading
import tomllib
from pathlib import Path
from urllib.parse import urlparse

SITE_CHECK = Path(__file__).resolve()
WWW = SITE_CHECK.parent
PUBLIC = WWW / "public"
CONFIG = WWW / "tola.toml"
ROUTES = WWW / "routes.json"
ATTRIBUTE = re.compile(r'(?:href|src)="([^"]+)"')
SITEMAP_LOC = re.compile(r"<loc>([^<]+)</loc>")
HEADING = re.compile(r"<h([1-6])\b")
TABLE = re.compile(r"<table\b[^>]*>.*?</table>", re.DOTALL)
TABLE_HEAD = re.compile(r"<thead\b[^>]*>.*?</thead>", re.DOTALL)
TABLE_HEADER = re.compile(r"<th\b[^>]*>(.*?)</th>", re.DOTALL)
TABLE_ROW = re.compile(r"<tr\b[^>]*>(.*?)</tr>", re.DOTALL)
TABLE_CELL = re.compile(r"<td\b([^>]*)>")


def load_site() -> tuple[str, str, str]:
    config = tomllib.loads(CONFIG.read_text(encoding="utf-8"))
    site_url = config["site"]["info"]["url"].rstrip("/")
    parsed = urlparse(site_url)
    if not parsed.scheme or not parsed.netloc:
        raise SystemExit(f"site-check: {site_url} is not an absolute URL")
    origin = f"{parsed.scheme}://{parsed.netloc}"
    prefix = parsed.path.rstrip("/")
    return origin, prefix, site_url


def load_routes() -> dict[str, str]:
    return json.loads(ROUTES.read_text(encoding="utf-8"))


def output_root(prefix: str) -> Path:
    return PUBLIC / prefix.lstrip("/")


def bare_links(prefix: str, routes: dict[str, str]) -> set[str]:
    return {prefix + path.rstrip("/") for path in routes.values()}


def normalize_html(text: str, prefix: str, routes: dict[str, str]) -> str:
    replacements = [(f'href="{prefix}"', f'href="{prefix}/"')]
    for path in routes.values():
        if path != "/":
            replacements.append(
                (f'href="{prefix}{path.rstrip("/")}"', f'href="{prefix}{path}"')
            )
    for old, new in replacements:
        text = text.replace(old, new)
    return text


def cell_text(value: str) -> str:
    return html.unescape(re.sub(r"<[^>]+>", "", value)).strip()


def label_table(block: str) -> str:
    head = TABLE_HEAD.search(block)
    if head is None:
        return block
    headers = [cell_text(value) for value in TABLE_HEADER.findall(head.group(0))]
    if not headers:
        return block
    body = block[head.end() :]

    def label_row(match: re.Match[str]) -> str:
        index = 0

        def label_cell(match_cell: re.Match[str]) -> str:
            nonlocal index
            attributes = match_cell.group(1)
            header = headers[index % len(headers)]
            index += 1
            if "data-label=" in attributes:
                return match_cell.group(0)
            return f'<td data-label="{html.escape(header, quote=True)}"{attributes}>'

        return TABLE_CELL.sub(label_cell, match.group(0))

    return block[: head.end()] + TABLE_ROW.sub(label_row, body)


def label_tables(text: str) -> str:
    return TABLE.sub(lambda match: label_table(match.group(0)), text)


def fix(prefix: str, site_url: str, routes: dict[str, str]) -> None:
    root = output_root(prefix)
    sitemap = root / "sitemap.xml"
    text = sitemap.read_text(encoding="utf-8")
    sitemap.write_text(
        text.replace(f"<loc>{site_url}{prefix}", f"<loc>{site_url}"),
        encoding="utf-8",
    )
    for page in root.rglob("*.html"):
        text = normalize_html(page.read_text(encoding="utf-8"), prefix, routes)
        page.write_text(label_tables(text), encoding="utf-8")


def check_sitemap(prefix: str, site_url: str) -> list[str]:
    sitemap = output_root(prefix) / "sitemap.xml"
    text = sitemap.read_text(encoding="utf-8")
    if f"<loc>{site_url}{prefix}" in text:
        raise AssertionError("sitemap still repeats the deployment prefix")
    locs = SITEMAP_LOC.findall(text)
    if not locs:
        raise AssertionError("sitemap has no entries")
    for loc in locs:
        parsed = urlparse(loc)
        if not parsed.path.startswith(prefix + "/"):
            raise AssertionError(f"sitemap entry {loc} is outside {prefix}/")
        target = PUBLIC / parsed.path.lstrip("/")
        if parsed.path.endswith("/"):
            target = target / "index.html"
        if not target.is_file():
            raise AssertionError(f"sitemap entry {loc} has no page at {target}")
        target.resolve().relative_to(PUBLIC.resolve())
    return locs


def check_headings(prefix: str) -> None:
    for page in output_root(prefix).rglob("*.html"):
        levels = [int(level) for level in HEADING.findall(page.read_text(encoding="utf-8"))]
        if not levels:
            raise AssertionError(f"{page}: no headings")
        if levels[0] != 1:
            raise AssertionError(f"{page}: first heading is h{levels[0]}")
        for previous, current in zip(levels, levels[1:]):
            if current > previous + 1:
                raise AssertionError(
                    f"{page}: heading order jumps from h{previous} to h{current}"
                )


def check_tables(prefix: str) -> None:
    for page in output_root(prefix).rglob("*.html"):
        for table in TABLE.findall(page.read_text(encoding="utf-8")):
            head = TABLE_HEAD.search(table)
            if head is None:
                continue
            headers = TABLE_HEADER.findall(head.group(0))
            if not headers:
                continue
            body = table[head.end() :]
            for row in TABLE_ROW.findall(body):
                cells = TABLE_CELL.findall(row)
                if len(cells) != len(headers):
                    raise AssertionError(
                        f"{page}: table row has {len(cells)} cells for "
                        f"{len(headers)} headers"
                    )
                for attributes in cells:
                    if "data-label=" not in attributes:
                        raise AssertionError(f"{page}: a table cell has no mobile label")


def internal_attributes(prefix: str) -> list[tuple[Path, str]]:
    found: list[tuple[Path, str]] = []
    for page in output_root(prefix).rglob("*.html"):
        text = page.read_text(encoding="utf-8")
        for value in ATTRIBUTE.findall(text):
            if value == prefix or value.startswith(prefix + "/"):
                found.append((page, value))
    return found


def check_attributes(prefix: str, routes: dict[str, str]) -> set[str]:
    bare = bare_links(prefix, routes)
    paths: set[str] = set()
    for page, value in internal_attributes(prefix):
        path = urlparse(value).path
        if path in bare:
            raise AssertionError(f"{page}: link {value} lacks the trailing slash")
        paths.add(path)
    return paths


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format: str, *args: object) -> None:
        pass


def check_status(prefix: str, paths: set[str]) -> None:
    handler = functools.partial(QuietHandler, directory=str(PUBLIC))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    port = server.server_address[1]
    try:
        for path in sorted(paths):
            connection = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
            connection.request("GET", path)
            status = connection.getresponse().status
            connection.close()
            if status != 200:
                raise AssertionError(f"{path} answered {status}, want 200")
    finally:
        server.shutdown()
        thread.join()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--fix", action="store_true", help="rewrite known Tola output quirks")
    args = parser.parse_args()

    origin, prefix, site_url = load_site()
    routes = load_routes()
    if args.fix:
        fix(prefix, site_url, routes)

    locs = check_sitemap(prefix, site_url)
    check_headings(prefix)
    check_tables(prefix)
    paths = check_attributes(prefix, routes)
    paths.update(urlparse(loc).path for loc in locs)
    paths.update(prefix + path for path in routes.values())
    paths.add(prefix + "/sitemap.xml")
    check_status(prefix, paths)
    print(
        f"site: {origin}{prefix}/, {len(locs)} sitemap URLs, "
        f"{len(paths)} direct links checked"
    )
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except AssertionError as error:
        print(f"site-check: {error}", file=sys.stderr)
        sys.exit(1)
