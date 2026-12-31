"""Typed examples and per-argument inventories for Gallery's code-only interfaces."""

import re

# Rustdoc prints unqualified names in signatures. Resolve them through the
# public SDK rather than requiring a consumer to import GPUI or its internals.
PUBLIC = {
    name: f"kit::{name}"
    for name in [
        "Action",
        "Anchor",
        "AnyElement",
        "AnyView",
        "Bounds",
        "CursorStyle",
        "FocusHandle",
        "Hsla",
        "ImageSource",
        "Keystroke",
        "Pixels",
        "ScrollHandle",
        "SharedUri",
        "Size",
        "StyleRefinement",
        "UniformListScrollHandle",
    ]
}
PUBLIC.update(
    {
        name: f"elegant_ui::component::{name}"
        for name in [
            "BubbleReactions",
            "DescriptionText",
            "InputGroupControl",
            "MarkerIcon",
            "MarkerLoadingStyle",
            "MessageAvatar",
            "MessageHeader",
            "NotificationDelivery",
        ]
    }
)
PUBLIC.update(
    {
        "Text": "kit::component::text::Text",
        "AttachmentActions": "kit::component::attachment::AttachmentActions",
        "AttachmentContent": "kit::component::attachment::AttachmentContent",
        "AttachmentMedia": "kit::component::attachment::AttachmentMedia",
        "EmptyHeader": "kit::component::empty::EmptyHeader",
        "EmptyContent": "kit::component::empty::EmptyContent",
        "Range": "std::ops::Range",
        "RangeInclusive": "std::ops::RangeInclusive",
        "Rc": "std::rc::Rc",
        "UnwindSafe": "std::panic::UnwindSafe",
        "RefUnwindSafe": "std::panic::RefUnwindSafe",
        "Field": "kit::component::form::Field",
        "AlertVariant": "kit::component::alert::AlertVariant",
        "TagVariant": "kit::component::tag::TagVariant",
        "Icon": "kit::component::Icon",
        "RoleOverride": "kit::component::RoleOverride",
        "DialogButtonProps": "kit::component::dialog::DialogButtonProps",
        "DialogContent": "kit::component::dialog::DialogContent",
        "HighlightsMatch": "kit::component::label::HighlightsMatch",
        "ComboboxTriggerContext": "kit::component::combobox::ComboboxTriggerContext",
        "PopupMenu": "kit::component::menu::PopupMenu",
        "SelectIndex": "kit::component::setting::SelectIndex",
        "Input": "kit::component::input::Input",
        "InlineTokenContext": "kit::component::input::InlineTokenContext",
    }
)
for symbol in [
    "DiffAnnotation",
    "DiffDecoration",
    "DiffGutterMarker",
    "DiffSpanHighlight",
]:
    PUBLIC[symbol] = f"kit::component::diff::{symbol}"
for symbol in [
    "MarkdownExtensions",
    "MarkdownNode",
    "MarkdownParseContext",
    "TextViewMotion",
    "TextViewPlugin",
    "TextViewStyle",
]:
    PUBLIC[symbol] = f"kit::component::text::{symbol}"


def parameters(sig):
    """Split only at top-level commas. Preserve tuple types and closures."""
    start = sig.index("(")
    level = 0
    field = start + 1
    params = []
    for i, ch in enumerate(sig[start + 1 :], start + 1):
        if (ch == "," or ch == ")") and not level:
            value = sig[field:i].strip()
            if value and not re.fullmatch(r"(?:&\s*)?(?:mut )?self", value):
                if ":" not in value:
                    raise ValueError(f"Invalid Rustdoc parameter in {sig}: {value}")
                params.append(value.split(":", 1)[0])
            field = i + 1
            if ch == ")":
                return params
        elif ch in "(<[":
            level += 1
        elif ch in ")]>" and sig[i - 1] != "-":
            level -= 1
    raise ValueError(f"Unclosed Rustdoc parameter list in {sig}")


def event_body(ty, name, sig):
    callback = re.search(r"Fn\((.*?)\)", sig)
    args = callback[1].split(",")
    before = {
        ("ListItem", "on_mouse_down"): "kit::MouseButton::Left, ",
        ("Form", "on_submit"): '"Save", ',
    }.get((ty, name), "")
    names = {
        2: "_window, _cx",
        3: "_event, _window, _cx",
        4: "_first, _second, _window, _cx",
    }[len(args)]
    body = f'eprintln!("{ty}.{name}");'
    if ") -> bool" in sig:
        body += " true" if ty == "Dialog" else " false"
    # Use visible feedback in the most common templates. No handler is
    # installed in the preview just because the user opened the Events tab.
    if ty == "Button" and name == "on_click":
        names = "_, w, cx"
        body = 'Toast::new("Saved").show(w, cx);'
    if (ty, name) in {("Select", "on_change"), ("Command", "on_confirm")}:
        names = "key, w, cx"
        body = "Toast::new(key.to_string()).show(w, cx);"
    if name == "on_change" and ty in {
        "Checkbox",
        "Radio",
        "Switch",
        "Toggle",
        "Popover",
        "Collapsible",
    }:
        names = "checked, _, _"
        body = 'eprintln!("Changed to {checked}");'
    return f"control.{name}({before}|{names}| {{ {body} }})"


def wiring(ty, name, kind, sig):
    """Return one compilable SDK-only function for each host integration."""
    if kind == "event":
        return f"pub fn listen(control: {ty}) -> {ty} {{\n    {event_body(ty, name, sig)}\n}}"
    if kind not in {"constructor", "template"}:
        return ""
    examples = {
        (
            "TextView",
            "markdown_block_parser",
        ): "pub fn extend(view: TextView) -> TextView { view.markdown_block_parser(|_node, _context| None) }",
        (
            "TextView",
            "markdown_block_renderer",
        ): 'pub fn extend(view: TextView) -> TextView { view.markdown_block_renderer("callout", |_, _, _| div().child("Note")) }',
        (
            "HoverCard",
            "content",
        ): 'pub fn configure(control: HoverCard) -> HoverCard { control.content(|_, _, _| div().p_2().child("Details")) }',
        (
            "Combobox",
            "render_trigger",
        ): 'pub fn configure(control: Combobox) -> Combobox { control.render_trigger(|_, _, _| div().child("Choose")) }',
        (
            "Notification",
            "id",
        ): "pub fn configure(control: Notification) -> Notification { struct Sync; control.id::<Sync>() }",
        (
            "Notification",
            "id1",
        ): 'pub fn configure(control: Notification) -> Notification { struct Sync; control.id1::<Sync>("account") }',
        (
            "Tooltip",
            "element",
        ): 'pub fn create() -> Tooltip { Tooltip::element(|_, _| div().child("Details")) }',
        (
            "Clipboard",
            "value_fn",
        ): 'pub fn configure(control: Clipboard) -> Clipboard { control.value_fn(|_, _| "Copy this text".into()) }',
        (
            "Dialog",
            "content",
        ): 'pub fn configure(control: Dialog) -> Dialog { control.content(|dialog, _, _| dialog.child("Details")) }',
    }
    if example := examples.get((ty, name)):
        return example
    if name in ("bind", "write_to"):
        sig = sig.replace("Self::Value", f"<{ty} as OnChange>::Value")
    if ty in ("DataTable", "SearchableList") and name == "with_size":
        sig = sig.replace("-> Self", f"-> {ty}<D>")
    if name in ("selected_neighbors", "secondary_selected"):
        sig = (
            sig.replace("_: bool", "selected: bool")
            .replace("_previous: bool", "previous: bool")
            .replace("_next: bool", "next: bool")
        )
    aliases = dict(PUBLIC, Self=ty)
    if ty in ("DataTable", "SearchableList", "TextField"):
        aliases["ListState"] = "SearchableListState"
    if ty == "SearchableList":
        aliases["List"] = "SearchableList"
    if ty in ("ButtonGroup", "Notification", "MessageScroller"):
        aliases["Button"] = "GroupButton"
    if ty == "TabBar":
        aliases["Tab"] = "kit::component::tab::Tab"
    if ty == "StatusPill":
        aliases["Button"] = "kit::base::Button"
    if ty == "TextView":
        aliases["Link"] = "kit::base::text::Link"
    if name == "configure_input" and ty in ("Textarea", "Editor"):
        sig = sig.replace(
            f"FnOnce({ty}) -> {ty}",
            f"FnOnce(kit::component::input::{ty}) -> kit::component::input::{ty}",
        )
    if name == "configure_dialog":
        sig = sig.replace(
            "Fn(Dialog) -> Dialog",
            "Fn(kit::component::dialog::Dialog) -> kit::component::dialog::Dialog",
        )
    sig = sig.replace("_: &mut Window", "window: &mut Window")
    params = parameters(sig)
    receiver = "form" if "control" in params else "control"
    builder = bool(re.search(r"\(\s*(?:mut )?self(?:,|\))", sig))
    method = "configure" if builder else "create"
    sig = re.sub(r"^(?:pub )?fn \w+", f"pub fn {method}", sig)
    if builder:
        sig = re.sub(r"\(\s*(?:mut )?self\b", f"({receiver}: {ty}", sig, count=1)
    if ty in ("DataTable", "SearchableList"):
        if builder:
            sig = sig.replace(f"control: {ty},", f"control: {ty}<D>,")
        constraint = "TableDelegate" if ty == "DataTable" else "ListDelegate"
        sig = sig.replace(f"fn {method}(", f"fn {method}<D: {constraint}>(")
    sig = re.sub(r"\b[A-Z]\w*\b", lambda m: aliases.get(m[0], m[0]), sig)
    sig = sig.replace("( ", "(").replace(", )", ")")
    call = f"{receiver}.{name}" if builder else f"{ty}::{name}"
    sig = sig.removesuffix(",")
    return f"{sig} {{\n    {call}({', '.join(params)})\n}}"


def format_integrations(catalog):
    """Use the same Rust formatting for clipboard code and the code panel."""
    import subprocess
    import textwrap

    functions = {}
    for i, row in enumerate(catalog):
        source = row.rsplit("\t", 1)[1]
        if source != "-":
            functions[i] = source.replace(r"\n", "\n")
    joined = "\n".join(
        f"mod sample_{i} {{\n{code}\n}}" for i, code in functions.items()
    )
    result = subprocess.run(
        [
            "rustfmt",
            "--edition",
            "2024",
            "--config",
            "max_width=88",
            "--emit",
            "stdout",
        ],
        input=joined,
        check=False,
        text=True,
        encoding="utf8",
        capture_output=True,
    )
    if result.returncode:
        raise ValueError(result.stderr)
    formatted = {
        int(i): textwrap.dedent(body).strip()
        for i, body in re.findall(
            r"^mod sample_(\d+) \{\n(.*?)^\}", result.stdout, re.DOTALL | re.MULTILINE
        )
    }
    if functions.keys() != formatted.keys():
        raise ValueError("Incomplete API templates after rustfmt")
    for i, source in formatted.items():
        catalog[i] = catalog[i].rsplit("\t", 1)[0] + "\t" + source.replace("\n", r"\n")
