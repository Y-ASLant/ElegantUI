"""Build searchable, offline ElegantUI snapshots from a checkout or source archive."""
import argparse
from collections import Counter
import hashlib
from html import escape
import json
from pathlib import Path
import posixpath
import re
import subprocess
import tomllib
from urllib.parse import quote, unquote, urlsplit

from markdown_it import MarkdownIt
from pygments import highlight
from pygments.formatters import HtmlFormatter
from pygments.lexers import get_lexer_by_name

ROOT = Path(__file__).resolve().parents[1]
UI = Path(__file__).parent / "docs"
FORMATTER = HtmlFormatter(nowrap=True)
LEXERS = {name: get_lexer_by_name(name) for name in ("rust", "sh", "powershell", "toml", "json")}
MARKER = "<!-- ElegantUI offline reference -->"
TEXT_FILES = {".rs", ".py", ".ps1", ".tsv", ".txt", ".toml", ".json", ".lock",
              ".yml", ".yaml", ".md", ".js", ".css", ".html"}


def code(text, language, _attrs):
    lexer = LEXERS.get(language)
    return highlight(text, lexer, FORMATTER) if lexer else escape(text)


def slug(heading):
    return re.sub(r"[^\w -]", "", heading.lower()).strip().replace(" ", "-")


def resolve(page, link):
    url = urlsplit(link)
    if url.scheme or url.netloc:
        if url.scheme not in {"https", "http", "mailto"}:
            raise ValueError(f"Unsupported link in {page}: {link}")
        return None
    raw = unquote(url.path)
    path = posixpath.normpath(posixpath.join(posixpath.dirname(page), raw)) if raw else page
    if path.startswith(("/", "../")) or "\\" in path or ":" in path or path == "..":
        raise ValueError(f"Outside the snapshot: {link}")
    return path, unquote(url.fragment)


def plain(token):
    return "".join(child.content if child.type not in ("softbreak", "hardbreak") else " "
                   for child in token.children or [])


def render_page(page, text, links):
    parser = MarkdownIt("commonmark", {"html": False, "highlight": code}).enable("table")
    def inline_text(tokens, index, _options, _env):
        return escape(tokens[index].content, quote=False).replace("&lt;br&gt;", "<br>")
    parser.renderer.rules["text"] = inline_text
    tokens = parser.parse(text)
    headings, sections, occurrences = [], [], Counter()
    title = Path(page).stem
    section = ["", title, []]
    for i, token in enumerate(tokens):
        if token.type == "heading_open":
            item = tokens[i + 1]
            caption = plain(item)
            key = slug(item.content) or "heading"
            suffix = occurrences[key]
            occurrences[key] += 1
            anchor = f"{key}-{suffix}" if suffix else key
            token.attrSet("id", "h-" + anchor)
            level = int(token.tag[1:])
            headings.append([level, anchor, caption])
            if level == 1 and len(headings) == 1:
                title = caption
            if section[2]:
                sections.append(section)
            section = [anchor, caption, []]
        elif token.type in ("code_block", "fence"):
            section[2].append(token.content)
        elif token.type == "inline":
            section[2].append(plain(token))
            for child in token.children:
                if child.type != "link_open":
                    continue
                raw = child.attrGet("href")
                target = resolve(page, raw)
                if target is None:
                    child.attrSet("rel", "noreferrer noopener")
                    child.attrSet("target", "_blank")
                    continue
                path, fragment = target
                links.add((page, path, fragment))
                child.attrSet("href", "#/" + quote(path) + ("#" + quote(fragment) if fragment else ""))
    sections.append(section)
    markup = parser.renderer.render(tokens, parser.options, {})
    # The only hand-written tags in the reference are line breaks and the
    # English example disclosure. Keep all other raw HTML escaped.
    markup = re.sub(r"<p>&lt;details&gt;\s*&lt;summary&gt;([^<]*)&lt;/summary&gt;</p>",
                    r"<details><summary>\1</summary>", markup)
    markup = markup.replace("<p>&lt;/details&gt;</p>", "</details>")
    markup = markup.replace("<table>", '<div class="table-scroll" tabindex="0"><table>')
    markup = markup.replace("</table>", "</table></div>")
    index = [[key, caption, " ".join(" ".join(parts).split())] for key, caption, parts in sections]
    return {"title": title, "html": markup, "headings": headings, "sections": index}


def sources_for(root, pages, links):
    sources, folders = {}, set()
    for origin, path, fragment in sorted(links):
        if path in pages:
            if fragment and not any(h[1] == fragment for h in pages[path]["headings"]):
                raise ValueError(f"{origin}: unresolved heading {path}#{fragment}")
            continue
        file = (root / path).resolve()
        if not file.is_relative_to(root) or not file.exists():
            raise ValueError(f"{origin}: missing local source {path}")
        if file.is_dir():
            folders.add(path)
            continue
        if file.suffix not in TEXT_FILES and not file.name.startswith("LICENSE"):
            raise ValueError(f"{origin}: unsupported local source {path}")
        if path not in sources:
            sources[path] = file.read_text(encoding="utf-8-sig")
        if fragment:
            span = re.fullmatch(r"L(\d+)(?:-L(\d+))?", fragment)
            if not span or not (1 <= int(span[1]) <= int(span[2] or span[1]) <= len(sources[path].splitlines())):
                raise ValueError(f"{origin}: unresolved line {path}#{fragment}")
    # Folder links show the files in this snapshot and a directory listing.
    for folder in sorted(folders):
        children = sorted((root / folder).iterdir())
        sources[folder] = "\n".join(p.name + ("/" if p.is_dir() else "") for p in children
                                    if not p.name.startswith(".") and p.name != "target")
    return sources, sorted(folders)


def checkout(root):
    def git(*args):
        return subprocess.run(["git", "-C", str(root), *args], check=True, text=True,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.strip()
    try:
        if Path(git("rev-parse", "--show-toplevel")).resolve() == root:
            return git("rev-parse", "HEAD"), bool(git("status", "--porcelain"))
    except (FileNotFoundError, subprocess.CalledProcessError):
        pass
    return "archive", None


def json_for_html(obj):
    return json.dumps(obj, separators=(",", ":"), ensure_ascii=False).replace("<", "\\u003c")


def build(root):
    root = root.resolve()
    manifest = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    version = manifest["version"]
    if manifest["name"] != "elegant-ui" or not re.fullmatch(r"[0-9][0-9A-Za-z.+-]*", version):
        raise ValueError("Expected an ElegantUI checkout with a valid package version")
    paths = sorted([*root.glob("*.md"), *(root / "docs").rglob("*.md")])
    pages, links = {}, set()
    for file in paths:
        if not file.resolve().is_relative_to(root):
            raise ValueError(f"Document outside checkout: {file}")
        page = file.relative_to(root).as_posix()
        pages[page] = render_page(page, file.read_text(encoding="utf-8-sig"), links)
    sources, folders = sources_for(root, pages, links)
    components = sorted(p for p in pages if p.startswith("docs/components/") and not p.endswith("/README.md"))
    revision, dirty = checkout(root)
    changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8-sig")
    record = tomllib.loads((ROOT / "tools/published.toml").read_text(encoding="utf-8"))
    published = (not dirty and record["version"] == version and record["revision"] == revision)
    meta = {"version": version, "revision": revision, "dirty": dirty,
            "published": record["published"] if published else None,
            "unreleased": not published and bool(re.search(r"^##\s+" + re.escape(version) + r".*(?:未发布|Unreleased)",
                                           changelog, re.I | re.M)),
            "components": len(components), "pages": len(pages)}
    data = {"pages": pages, "sources": sources, "components": components, "folders": folders}
    markup = (UI / "index.html").read_text(encoding="utf-8")
    markup = markup.replace("@@STYLE@@", (UI / "reader.css").read_text(encoding="utf-8"))
    markup = markup.replace("@@SCRIPT@@", (UI / "reader.js").read_text(encoding="utf-8"))
    payload = json_for_html(data)
    digest = hashlib.sha256((markup + payload + json_for_html(meta)).encode()).hexdigest()[:10]
    meta["key"] = f"{version}-{revision[:10]}{'-dirty' if dirty else ''}-{digest}"
    markup = markup.replace("@@META@@", json_for_html(meta)).replace("@@DATA@@", payload)
    return meta, MARKER + "\n" + markup


def write_library(output, meta, html):
    output.mkdir(parents=True, exist_ok=True)
    listing = output / "index.html"
    if listing.exists() and not listing.read_text(encoding="utf-8").startswith(MARKER):
        raise FileExistsError(f"Refusing to replace unrelated {listing}")
    snapshot = output / meta["key"]
    if snapshot.is_symlink() or listing.is_symlink():
        raise FileExistsError("Use a library directory without symlinked output paths")
    if not snapshot.exists():
        snapshot.mkdir()
        (snapshot / "index.html").write_text(html, encoding="utf-8")
        (snapshot / "snapshot.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
    elif (snapshot / "index.html").read_text(encoding="utf-8") != html:
        raise FileExistsError(f"Snapshot changed on disk: {snapshot}")
    entries = []
    for record in sorted(output.glob("*/snapshot.json"), key=lambda p: p.stat().st_mtime_ns, reverse=True):
        row = json.loads(record.read_text(encoding="utf-8"))
        if record.parent.name != row.get("key") or not (record.parent / "index.html").is_file():
            continue
        state = " · 未发布" if row["unreleased"] else ""
        if row.get("published"):
            state = " · 已发布 " + escape(row["published"][:10])
        if row["dirty"]:
            state += " · 含未提交修改"
        entries.append(
            f'<li><a href="./{quote(row["key"])}/index.html"><b>ElegantUI {escape(row["version"])}</b>'
            f'{state}<br><small>{escape(row["revision"][:12])} · {int(row["pages"])} 页 · '
            f'{int(row["components"])} 个组件 · {escape(row["key"][-10:])}</small></a></li>')
    listing.write_text(MARKER + """
<!doctype html><html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ElegantUI · 版本 / Versions</title>
<style>body{margin:9vh auto;max-width:660px;padding:0 22px;color:#202938;font:16px/1.7 system-ui,sans-serif}
h1{letter-spacing:-.04em}ul{padding:0;list-style:none}a{display:block;border-top:1px solid #d8dfe8;
padding:17px 0;color:#065fb3;text-decoration:none}a:hover b{text-decoration:underline}
small{color:#57677b;font-size:14px}</style><h1>ElegantUI 文档</h1>
<p>选择版本与提交 · Choose a version and revision</p><ul>"""
                       + "\n".join(entries) + "</ul></html>\n", encoding="utf-8")
    return snapshot / "index.html"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=ROOT)
    parser.add_argument("--output", type=Path, default=ROOT / "target/docs")
    parser.add_argument("--check", action="store_true", help="validate without writing files")
    args = parser.parse_args()
    meta, html = build(args.source)
    print(f"{meta['key']} · {meta['pages']} pages · {meta['components']} components")
    if not args.check:
        print(write_library(args.output.resolve(), meta, html))


if __name__ == "__main__":
    main()
