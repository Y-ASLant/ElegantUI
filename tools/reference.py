"""Create bilingual per-control pages from rustdoc, curated behavior and Gallery."""

import os
import re
import sys
from html import unescape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DOC = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "doc/elegant_ui"
TARGET = ROOT / "docs/components"
EXTERNAL = {
    "Grid": "table/grid",
    "MetricTable": "table",
    "TimePlot": "charts",
    "PlotGrid": "dashboard",
    "FontChooser": "dialogs",
    "Stepper": "controls",
    "ShortcutRecorder": "controls",
}


def examples(filename="GALLERY.md"):
    rows = {}
    text = (ROOT / filename).read_text(encoding="utf-8")
    for name, path, line, desc in re.findall(
        r"\| \[([^\]]+)\]\((gallery/src/\w+\.rs)#L(\d+)\) \| [^|]+ \| (.*?) \|",
        text,
    ):
        definition = (
            (ROOT / path).read_text(encoding="utf-8").splitlines()[int(line) - 1]
        )
        match = re.search(r"fn (\w+)\(", definition)
        if not match:
            raise ValueError(f"stale example link {path}:{line}")
        rows[match[1]] = name, f"{path}#L{line}", desc
    registry = (ROOT / "tests/visual/entries.txt").read_text().splitlines()
    if sorted(rows) != sorted(registry):
        raise ValueError("Gallery index and screenshot registry disagree")
    return rows


def signatures(name):
    for parent in (EXTERNAL.get(name, "component"), "prelude"):
        for kind in ("struct", "enum", "trait", "type"):
            page = DOC / parent / f"{kind}.{name}.html"
            if page.is_file() and page.stat().st_size > 2000:
                text = page.read_text(encoding="utf-8")
                # Rustdoc lists foreign implementors in an unstable order.
                # Only the trait's own methods belong on its reference page.
                boundary = (
                    r'id="(?:foreign-impls|implementors)"'
                    if kind == "trait"
                    else r'id="trait-implementations"'
                )
                impl = re.split(boundary, text, maxsplit=1)[0]
                functions = []
                for header in re.findall(
                    r'<h4 class="code-header">(.*?)</h4>', impl, re.DOTALL
                ):
                    sig = " ".join(unescape(re.sub("<[^>]+>", "", header)).split())
                    # Rustdoc joins the where-clause to the last return-type token.
                    sig = re.sub(r"(?<=[\w>)])where\s", " where ", sig)
                    if sig.startswith("pub ") or (kind == "trait" and "fn " in sig):
                        functions.append(sig)
                return list(dict.fromkeys(functions)), text
    raise ValueError(
        f"missing rustdoc for {name}. Run cargo doc --locked --lib --no-deps"
    )


def component_api(name):
    methods, full = signatures(name)
    traits = [
        t
        for t in (
            "Sizable",
            "Disableable",
            "OnChange",
            "Focusable",
            "Selectable",
            "BindValue",
            "WriteValue",
        )
        if f'id="impl-{t}-for-' in full
    ]
    return methods, traits


def defaults_index():
    rows = {}
    for line in (ROOT / "docs/defaults.md").read_text(encoding="utf-8").splitlines():
        if not line.startswith("| ["):
            continue
        columns = [s.strip() for s in line.strip("|").split("|")]
        link = re.fullmatch(r"\[(\w+)\]\(components/\1\.md\)", columns[0])
        if not link or len(columns) != 5 or not all(columns) or link[1] in rows:
            raise ValueError(f"Invalid or duplicate defaults row: {line}")
        rows[link[1]] = columns[1:]
    return rows


def snippets(catalog_path=None):
    # Format all modules in one rustfmt invocation, keeping a single source
    # for the clipboard, documentation, and external compile check.
    import subprocess

    from test_exports import catalog

    data = catalog(catalog_path)
    examples = {
        f"{lang}_{key}": row[field]
        for key, row in data.items()
        if row["independent"]
        for lang, field in (("zh", "component"), ("en", "english_component"))
    }
    combined = "\n".join(
        f"mod sample_{key} {{\n{code}\n}}" for key, code in examples.items()
    )
    formatted = subprocess.run(
        ["rustfmt", "--edition", "2024", "--emit", "stdout"],
        input=combined,
        text=True,
        encoding="utf-8",
        capture_output=True,
        check=True,
        cwd=ROOT,
    ).stdout
    import textwrap

    result = {
        key: textwrap.dedent(body).strip()
        for key, body in re.findall(
            r"^mod sample_(\w+) \{\n(.*?)^\}", formatted, re.DOTALL | re.MULTILINE
        )
    }
    if set(result) != set(examples):
        raise ValueError("Incomplete Rust formatting of component examples")
    return result


def build(catalog_path=None):
    listing = examples()
    english_listing = examples("GALLERY.en.md")
    if {k: v[1] for k, v in listing.items()} != {
        k: v[1] for k, v in english_listing.items()
    }:
        raise ValueError(
            "Chinese and English Gallery indexes must link to the same examples"
        )
    source_examples = snippets(catalog_path)
    defaults = defaults_index()
    pages = {}
    intro = [
        "# 组件参考 · Component reference",
        "",
        "从名称进入组件页面。示例链接定位到画廊中的真实渲染函数。完整的继承方法和类型定义见本地 Rustdoc。",
        "Open a component for its constructor, callbacks, usage and live demo source. Run \u0060cargo doc --locked --lib --no-deps\u0060 for inherited methods and supporting types.",
        "",
        "[按任务选组件 · Choose by task](../tasks.md)",
        "",
        "[默认尺寸与状态](../defaults.md) · [使用画廊](../gallery-guide.md) · [Gallery guide](../gallery-guide.en.md) · [Kit integration](../kit-guide.en.md)",
        "",
        "| Component | 示例 · Example | 用法 · Usage |",
        "| --- | --- | --- |",
    ]
    data = (ROOT / "docs/components.tsv").read_text(encoding="utf-8")
    for record in sorted(data.splitlines()):
        if not record or record.startswith("#"):
            continue
        name, sample, guidance = record.split("|")
        if name in pages:
            raise ValueError(f"duplicate type {name}")
        label, source, notes = listing[sample]
        title_en, _, description_en = english_listing[sample]
        methods, traits = component_api(name)
        callbacks = [m for m in methods if re.search(r"fn (on_|subscribe)", m)]
        builders = [m for m in methods if m not in callbacks]
        if name not in defaults:
            raise ValueError(f"Missing component in docs/defaults.md: {name}")
        size, enabled, editable, default_note = defaults[name]
        supports_disabled = "Disableable" in traits or any(
            "fn disabled(" in m for m in methods
        )
        supports_readonly = any(re.search(r"fn read_?only\(", m) for m in methods)
        if enabled != ("可用" if supports_disabled else "—") or editable != (
            "可编辑" if supports_readonly else "—"
        ):
            raise ValueError(f"Disabled or read-only API changed: {name}")
        if "Sizable" in traits and size not in {
            "XSmall",
            "Small",
            "Medium",
            "Large",
            "随子项",
        }:
            raise ValueError(f"Missing default size for {name}")
        lines = [
            f"# {name} · {label}",
            "",
            f"\u0060elegant_ui::component::{name}\u0060",
            "",
            "## 使用与默认行为 · Usage and defaults",
            "",
            default_note.rstrip("。") + "。" + notes,
            "",
            guidance,
            "",
            description_en,
            "",
            f"[Gallery · {sample}](../../{source}) · [API](../../API.md) · [Index](README.md)",
            "",
        ]
        if (
            "zh_" + sample not in source_examples
            or "en_" + sample not in source_examples
        ):
            raise ValueError(f"{name}: no independent SDK example for {sample}")
        snippet = source_examples["zh_" + sample]
        snippet_en = source_examples["en_" + sample]
        if not all(
            re.search(rf"\b{re.escape(name)}\b", code) for code in (snippet, snippet_en)
        ):
            raise ValueError(f"{name}: unrelated example {sample}")
        keyed = "pub fn sample_with_id" in snippet
        lines += [
            "## 最小示例 · Example",
            "",
            "单个示例调用 `sample(w, cx)`。循环和可重排列表中使用 `sample_with_id(key, cx)`，传入稳定的业务键。"
            if keyed else "在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。",
            "Use `sample(w, cx)` once or `sample_with_id(key, cx)` with a stable key in a loop or reorderable list."
            if keyed else "Call `sample` in a GPUI view. Give sibling instances unique IDs.",
            "",
            "```rust",
            snippet,
            "```",
            "",
        ]
        if snippet_en != snippet:
            lines += [
                "<details>",
                "<summary>English example</summary>",
                "",
                "```rust",
                snippet_en,
                "```",
                "",
                "</details>",
                "",
            ]
        if traits:
            lines.extend(
                ["Traits · " + " · ".join(f"\u0060{x}\u0060" for x in traits), ""]
            )
        for title, group in [
            ("构造与属性 · Construction and properties", builders),
            ("事件 · Events", callbacks),
        ]:
            if group:
                lines += [
                    f"## {title}",
                    "",
                    "\u0060\u0060\u0060text",
                    *group,
                    "\u0060\u0060\u0060",
                    "",
                ]
        if not methods:
            lines += [
                "详细关联类型和继承方法见 Rustdoc。 See Rustdoc for associated types and trait methods.",
                "",
            ]
        pages[name] = "\n".join(lines)
        intro.append(
            f"| [{name}]({name}.md) | {label} · {title_en} | {default_note}<br>{guidance} |"
        )
    if extra := defaults.keys() - pages.keys():
        raise ValueError(f"Obsolete defaults entries: {sorted(extra)}")
    pages["README"] = "\n".join(intro) + "\n"
    return pages


if __name__ == "__main__":
    pages = build(
        sys.argv[sys.argv.index("--catalog") + 1] if "--catalog" in sys.argv else None
    )
    TARGET.mkdir(exist_ok=True)
    for name, page in pages.items():
        path = TARGET / f"{name}.md"
        if "--check" in sys.argv:
            if not path.exists() or path.read_text(encoding="utf-8") != page:
                raise SystemExit(f"outdated API page: {path}")
        else:
            path.write_text(page, encoding="utf-8", newline="\n")
    print(f"{len(pages) - 1} component pages verified")
