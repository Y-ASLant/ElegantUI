"""Build the inspector catalog from the SDK reference and checked Rust snippets."""

import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

from inspector_contracts import format_integrations, parameters, wiring
from inspector_fields import CHILD_TYPES, CHILDREN, enum_definitions, specialized_editor
from reference import component_api, defaults_index, signatures

ROOT = Path(__file__).resolve().parents[1]
DIR = ROOT / "examples/gallery/inspector"

BASIC = {
    "Button": "button sizes small loading_button tones disabled icon_buttons",
    "Switch": "switch toggle",
    "Checkbox": "checkbox",
    "Radio": "radio",
    "Progress": "progress",
    "ProgressCircle": "progress_circle",
    "Badge": "badge",
    "Tag": "tag",
    "Alert": "alert",
    "StatusPill": "pill status",
    "Avatar": "avatar",
    "Label": "label",
    "Link": "link",
    "Rating": "rating",
    "Spinner": "loading",
    "Keycaps": "keycaps keys_inline",
    "Empty": "empty_state",
    "Skeleton": "skeleton",
    "TextField": "input input_event",
    "SearchField": "search_field",
    "Select": "select keyed",
}
ALIASES = {
    "dialog": "window_dialog",
    "date_range": "date",
    "tabs": "tab_bar",
    "fold": "collapsible",
    "side_nav": "side_menu",
    "format_select": "select",
    "review_popover": "popover",
    "interval_input": "input",
    "sync_switch": "switch",
    "vertical_slider": "slider",
    "wrap_order": "reorder",
    "secret": "input",
    "tooltip": "rich_tooltip",
    "modal": "window_dialog",
    "sheet": "side_sheet",
    "window_sheet": "side_sheet",
    "divider": "resizable",
    "flyout": "menu",
    "action_notice": "notification",
    "toolbar": "toolbar_group",
    "dense": "plot",
    "captions": "core_grid",
    "steps": "plot",
    "hatching": "plot",
    "rescale": "plot",
    "readout": "plot",
    "legend": "plot",
    "vitals": "plot",
    "multiple": "large_grid",
    "filters": "large_grid",
    "groups": "large_grid",
    "tree": "large_grid",
    "heat_cells": "resize",
    "pinned": "large_grid",
    "column_manager": "large_grid",
    "export_rows": "large_grid",
    "resize": "large_grid",
    "compact": "select",
    "overridden": "select",
    "relisted": "select",
    "action_toast": "toast",
    "multi_hint": "rich_tooltip",
    "tabbed_menu": "menu",
    "submenu": "menu",
    "context_menu": "menu",
    "scrim": "window_dialog",
}
# Methods already represented by ordinary controls or owned by preview state.
QUICK = {
    "Button": "label variant loading icon corner_radius accent preview_state",
    "Select": "item item_disabled items selected label placeholder search_placeholder cleanable menu_width menu_max_h variable_item_height",
    "Switch": "label checked show_label",
    "Checkbox": "label checked",
    "Radio": "label checked",
    "Progress": "label value indeterminate variant",
    "ProgressCircle": "value loading",
    "Badge": "count variant",
    "Tag": "label variant outline",
    "Alert": "variant banner",
    "StatusPill": "variant",
    "Avatar": "name",
    "Link": "label",
    "Label": "masked",
    "Rating": "value",
    "Spinner": "running",
    "Skeleton": "lines loading",
    "Empty": "title",
    "TextField": "placeholder invalid readonly",
    "SearchField": "placeholder readonly",
}
TEXT = [
    "accessibility_id",
    "accessibility_label",
    "aria_label",
    "author",
    "description",
    "detail",
    "empty_text",
    "error",
    "href",
    "label",
    "menu_accessibility_label",
    "name",
    "placeholder",
    "search_placeholder",
    "secondary",
    "shortcut",
    "title",
    "title_prefix",
    "tooltip",
    "unit",
    "value",
    "message",
    "with_jump_button_label",
]
EXCLUDE = {
    "Button": {"selected"},
    "Link": {"href"},
    "Pagination": {"current_page"},
    "Toggle": {"checked"},
}


def classify(name, method, sig, active):
    if method in QUICK.get(name, "").split():
        return "quick"
    if active and (special := specialized_editor(name, method, sig)):
        return special
    if method in ("with_size", "disabled") and active:
        return "quick"
    if not active or method in EXCLUDE.get(name, set()):
        return "template"
    returned = {
        "SearchableList": "List<D>",
        "DataTable": "DataTable<D>",
        "FormField": "Field",
    }.get(name, name)
    if not re.search(r"-> (Self|" + re.escape(returned) + r")$", sig):
        return "template"
    if re.search(r"\(self\) ->", sig) and method in {
        "outline",
        "vertical",
        "horizontal",
        "reverse",
        "compact",
        "centered",
        "segmented",
        "pill",
        "once",
        "assertive",
        "sheet",
        "underline",
        "folder",
    }:
        return "flag"
    m = re.search(r"\(\s*(?:mut )?self, \w+: (.+?)\s*,?\s*\) ->", sig)
    if not m:
        return "template"
    t = m[1]
    if t == "bool":
        return "bool"
    if name == "StatusBar" and method in {"left", "right"}:
        return "text"
    if (
        t
        in (
            "impl Into<SharedString>",
            "impl Into<String>",
            "impl IntoElement",
            "impl IntoElement + 'static",
        )
        and method in TEXT
    ):
        return "text"
    if method in {"icon", "loading_icon", "check_icon"} and t in (
        "&str",
        "impl Into<SharedString>",
    ):
        return "icon"
    if t in (
        "Pixels",
        "impl Into<Pixels>",
        "impl Into<Length>",
        "impl Into<DefiniteLength>",
    ):
        return "px"
    if t in ("usize", "isize", "Duration", "f32") and method not in (
        "value",
        "current_page",
        "step",
    ):
        return {
            "usize": "count",
            "isize": "index",
            "Duration": "delay",
            "f32": "fraction",
        }[t]
    if t in ("Hsla", "impl Into<Hsla>"):
        return "color"
    if t == "impl Into<Anchor>":
        return "anchor"
    if t in ("Tone", "Status", "Placement", "Axis", "Side", "Anchor", "ToastKind"):
        return t.lower()
    return "template"


def build():
    entries = (
        (ROOT / "tests/visual/entries.txt").read_text(encoding="utf8").splitlines()
    )
    modules = (DIR / "samples.rs").read_text(encoding="utf8")
    paths = re.findall(r'include_str!\("(samples/\w+\.rs)"\)', modules)
    if {DIR / path for path in paths} != set((DIR / "samples").glob("*.rs")):
        raise ValueError("Register every standalone sample module in samples.rs")
    samples = "\n".join((DIR / path).read_text(encoding="utf8") for path in paths)
    functions = dict(
        re.findall(r"pub\(in super::super\) fn (\w+)\((.*?\n\})", samples, re.DOTALL)
    )
    if unknown := functions.keys() - set(entries):
        raise ValueError(f"Missing Gallery entries for {sorted(unknown)}")
    names = defaultdict(list)
    for row in (ROOT / "docs/components.tsv").read_text(encoding="utf8").splitlines():
        if not row or row.startswith("#"):
            continue
        name, entry, _ = row.split("|")
        names[entry].append(name)
    for name, ids in BASIC.items():
        for entry in ids.split():
            if name not in names[entry]:
                names[entry].insert(0, name)
    for k, base in ALIASES.items():
        if not names[k]:
            names[k] = names[base]
    names["date_range"] = ["DatePicker"]
    names["heat_cells"] = ["Grid"]
    mapping = {i: i for i in functions}
    for k, base in ALIASES.items():
        if base in functions and k not in functions:
            mapping[k] = base
    if "resize" in functions:
        mapping["heat_cells"] = "resize"
    configurable = set(BASIC) | CHILD_TYPES
    for key, (child, slots) in CHILDREN.items():
        if names[key][1:] != [child]:
            raise ValueError(f"{key}: no unique child target for {child}")
        if key != "radio" and any(
            f".nested(props, {i})" not in functions[key] for i in range(len(slots))
        ):
            raise ValueError(f"{key}: missing child builder")
    for fn, body in functions.items():
        if ".configured(props)" in body or "props.configurator::" in body:
            if not names[fn]:
                raise ValueError(f"No SDK type for {fn}")
            configurable.add(names[fn][0])
    catalog = []
    editors = []
    summary = []
    totals = Counter()
    omitted = []
    shortcuts = []
    argument_counts = Counter()
    typed_count = 0
    extension = {
        name: signatures(name)[0]
        for name in (
            "Sizable",
            "Disableable",
            "Focusable",
            "Selectable",
            "BindValue",
            "WriteValue",
            "OnChange",
        )
    }
    for name in sorted({n for ns in names.values() for n in ns}):
        sigs, traits = component_api(name)
        inherited = {}
        for trait in traits:
            for method_sig in extension[trait]:
                key = re.search(r"fn (\w+)", method_sig)[1]
                # Rustdoc displays the upstream Size in trait signatures. The
                # public prelude aliases it as ControlSize to avoid GPUI Size.
                method_sig = method_sig.replace("Into<Size>", "Into<ControlSize>")
                if not any(re.search(rf"\bfn {key}\b", s) for s in sigs):
                    sigs.append(method_sig)
                    inherited[key] = trait
        handlers = {}
        counts = Counter()
        seen = set()
        for sig in sigs:
            method = re.search(r"fn (\w+)", sig)[1]
            if method in seen:
                continue
            seen.add(method)
            kind = classify(name, method, sig, name in configurable)
            if inherited.get(method) == "Sizable" and method != "with_size":
                kind = "alias"
            elif inherited.get(method) == "Selectable":
                kind = "runtime" if "&self" in sig else "template"
            elif method.startswith(("on_", "subscribe")):
                kind = "event"
            elif kind == "template":
                if not re.search(r"\(\s*(?:&\s*)?(?:mut )?self\b", sig) and (
                    "-> Self" in sig or method in {"new", "state"}
                ):
                    kind = "constructor"
                elif re.search(r"\(\s*&(?:mut )?self\b", sig) or method in {
                    "show",
                    "show_at",
                    "measure",
                    "build",
                }:
                    kind = "runtime"
            fields = parameters(sig)
            code = wiring(name, method, kind, sig)
            if code:
                typed_count += 1
            catalog.append(
                "\t".join(
                    [
                        name,
                        method,
                        kind,
                        sig,
                        # The panel lists argument names separately only for constructors.
                        ",".join(fields) if kind == "constructor" else "",
                        inherited.get(method, ""),
                        code.replace("\n", r"\n") or "-",
                    ]
                )
            )
            argument_counts[kind] += len(fields)
            if kind == "alias":
                shortcuts.append(method)
            if kind not in {
                "quick",
                "alias",
                "event",
                "template",
                "constructor",
                "runtime",
            }:
                handlers[method] = kind
            counts[kind] += 1
        if name in configurable:
            size = "size" if "Sizable" in traits else "fixed"
            disabled = (
                "disable"
                if "Disableable" in traits or "disabled" in seen
                else "enabled"
            )
            ops = ", ".join(f"{m}: {k}" for m, k in handlers.items())
            generic = {
                "DataTable": "<TableDelegate>",
                "SearchableList": "<ListDelegate>",
            }.get(name, "")
            if name in CHILD_TYPES:
                editors.append(f"configure_item!({name}, [{ops}]);")
            else:
                editors.append(
                    f"configure!({name}{generic}, {size}, {disabled}, [{ops}]);"
                )
        count = sum(counts.values())
        template = counts["template"] + counts["event"] + counts["constructor"]
        panel = count - template - counts["runtime"] - counts["alias"]
        by_kind = defaultdict(list)
        for line in catalog[-count:]:
            row = line.split("\t")
            if row[0] == name and row[2] in (
                "event",
                "constructor",
                "template",
                "runtime",
            ):
                by_kind[row[2]].append(f"`{row[1]}`")
        if by_kind:
            omitted.append(
                "| ["
                + name
                + "](components/"
                + name
                + ".md) | "
                + " | ".join(
                    "、".join(by_kind.get(k, [])) or "—"
                    for k in ("constructor", "template", "event", "runtime")
                )
                + " |"
            )
        totals.update(counts)
        rate = f"{panel / count:.0%}" if count else "—"
        summary.append(
            f"| [{name}](components/{name}.md) | {count} | {panel} | {rate} | {counts['alias']} | {template} | {counts['runtime']} |"
        )
    format_integrations(catalog)
    generated = [
        "// Generated by tools/inspector.py. Do not hand edit.",
        *enum_definitions(totals),
        *editors,
        "",
        "fn types_for(id: &str) -> &'static [&'static str] { match id {",
    ]
    for key in entries:
        if names[key]:
            values = ", ".join(f'"{n}"' for n in names[key])
            generated.append(f'    "{key}" => &[{values}],')
    generated += [
        "    _ => &[],",
        "}}",
        "fn sample_name(id: &str) -> Option<&'static str> { match id {",
    ]
    generated += [
        f'    "{key}" => Some("{value}"),' for key, value in sorted(mapping.items())
    ]
    generated += [
        "    _ => None,",
        "}}",
        "fn live_sample(id: &str, w: &mut Window, cx: &mut Context<View>, props: &Props) -> Option<AnyElement> {",
        "    Some(match sample_name(id)? {",
    ]
    generated += [
        f'        "{key}" => samples::{key}(w,cx,props).into_any_element(),'
        for key in functions
    ]
    generated += ["        _ => return None,", "    })", "}"]
    import json

    captions = {}
    for row in (
        (ROOT / "tools/inspector-names.tsv").read_text(encoding="utf8").splitlines()
    ):
        key, zh, en = row.split("\t")
        if (
            not zh.strip()
            or not en.strip()
            or key in captions
            or re.search("[一-鿿]", en)
        ):
            raise ValueError(f"Invalid or duplicate API caption: {key}")
        captions[key] = (zh, en)
    if mismatch := set(captions) ^ {line.split("\t")[1] for line in catalog}:
        raise ValueError(f"Update bilingual API captions for {sorted(mismatch)}")
    generated += [
        "fn property_title(key: &'static str, english: bool) -> &'static str {",
        "let (zh,en)=match key {",
    ]
    for key, (zh, en) in captions.items():
        generated.append(
            f'    "{key}" => ({json.dumps(zh, ensure_ascii=False)}, {json.dumps(en, ensure_ascii=False)}),'
        )
    generated += ["    _ => return key,", "}; if english { en } else { zh }", "}", ""]
    help_by_name = {
        name: note
        for name, _, note in (
            line.split("|")
            for line in (ROOT / "docs/components.tsv")
            .read_text(encoding="utf8")
            .splitlines()
            if line and not line.startswith("#")
        )
    }
    generated += [
        "fn guidance(name: &str, english: bool) -> &'static str { match name {"
    ]
    for name, (size, enabled, editable, note) in sorted(defaults_index().items()):
        hint = (
            f"默认尺寸 {size} · {note}" if size not in ("—", "内容", "随子项") else note
        )
        en = json.dumps(help_by_name[name], ensure_ascii=False)
        generated.append(
            f'    "{name}" => if english {{ {en} }} else {{ {json.dumps(hint, ensure_ascii=False)} }},'
        )
    generated += ['    _ => "可参阅原始示例与 Rustdoc",', "}}"]
    count = sum(totals.values())
    code = totals["constructor"] + totals["event"] + totals["template"]
    panel = count - code - totals["runtime"] - totals["alias"]
    report = [
        "# Gallery 参数覆盖清单",
        "",
        (
            f"按 Rustdoc 核对 {len(summary)} 个公开类型，登记 {count:,} 个方法。面板可配置 {panel} 个，"
            f"{len(shortcuts)} 个是同一尺寸编辑器的快捷写法，{code} 个由代码接入，{totals['runtime']} 个为运行时调用。"
        ),
        "",
        (
            "面板占比以该类型全部登记方法为分母，包含常用属性、选项编辑和专用状态预览。"
            "预览状态不会写入组件代码。可视化配置包含组合子项和文本插槽。复杂渲染、状态实体、泛型和回调通过 Rust 接入。"
            "查询、绘制、提交等运行时操作由宿主调用。"
        ),
        "",
        f"按签名共登记 {sum(argument_counts.values()):,} 个具名参数（不含接收者），构造与回调单独归类。{typed_count} 个代码接口提供可复制的 Rust 函数，均在独立项目编译。",
        "",
        "| 组件 | 已登记 | 面板 | 面板占比 | 尺寸简写 | 代码接入 | 运行时 |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
        *summary,
    ]
    report += [
        "",
        "## 通过宿主接入的参数",
        "",
        "构造参数由应用决定 ID、实体和数据来源。自定义插槽、泛型和外部状态需要 Rust 类型。事件通过回调连接业务，面板不会执行输入的 Rust。运行时方法用于查询、绘制或提交。下表列出没有直接参数编辑器的入口，方法签名、参数名和所属特征见文末清单。",
        "",
        "| 组件 | 构造 | 组合与宿主状态 | 回调 | 运行时 |",
        "| --- | --- | --- | --- | --- |",
        *omitted,
        "",
        "## 核对方式",
        "",
        "接口签名和组件参考页均取自 Rustdoc，扩展入口包含 Sizable、Disableable、Selectable、Focusable、OnChange、BindValue 和 WriteValue。以方法名为单位统计，支持同一方法的全部参数组合需另做行为验证。逐项状态见 [methods.tsv](../examples/gallery/inspector/methods.tsv)。",
        "",
        "修改公开构建方法后，先运行 `mise docs`，再执行 `python -B -X utf8 tools/inspector.py`。CI 同时校验 Rustdoc、目录、预览构建调用与独立示例。",
    ]
    return {
        DIR / "catalog.rs": generated,
        DIR / "methods.tsv": catalog,
        ROOT / "docs/inspector-coverage.md": report,
    }


if __name__ == "__main__":
    for path, lines in build().items():
        data = "\n".join(lines) + "\n"
        if "--check" in sys.argv:
            if not path.exists() or path.read_text(encoding="utf8") != data:
                raise SystemExit(f"Outdated inspector catalog: {path}")
        else:
            path.write_text(data, encoding="utf8", newline="\n")
        print(path.name, len(lines))
