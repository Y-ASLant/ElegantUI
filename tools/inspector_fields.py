"""Shared typed editor definitions for the inspector, clipboard and API inventory."""

import json
import re

# The public key in each example is fixed. Settings for one row must never
# bleed into another row or into the parent component.
CHILDREN = {
    "accordion": ("AccordionItem", ["general", "advanced"]),
    "breadcrumb": ("BreadcrumbItem", ["root", "drafts"]),
    "command": ("CommandItem", ["new", "save"]),
    "form": ("FormField", ["project-name"]),
    "list_view": ("ListItem", ["doc", "design"]),
    "radio": ("RadioGroup", ["choices"]),
}
CHILD_TYPES = {ty for ty, _ in CHILDREN.values()}

# Values in this allowlist are checked by Rust in both the preview and the
# consumer build. Variants carrying host data need a separate editor.
ENUMS = {
    "ChartKind": ("elegant_ui::component::ChartKind", "Bar Line Area Pie Radar"),
    "BubbleVariant": (
        "elegant_ui::component::BubbleVariant",
        "Filled Secondary Muted Tinted Outline Ghost Destructive",
    ),
    "MessageAlignment": ("elegant_ui::component::MessageAlignment", "Start End"),
    "AttachmentStatus": (
        "elegant_ui::component::AttachmentStatus",
        "Pending Uploading Processing Failed Complete",
    ),
    "MarkerAlignment": ("elegant_ui::component::MarkerAlignment", "Start Center End"),
    "MarkerVariant": ("elegant_ui::component::MarkerVariant", "Plain Separator Border"),
    "TabVariant": (
        "elegant_ui::component::TabVariant",
        "Tab Outline Pill Segmented Underline Folder",
    ),
    "NotificationType": (
        "elegant_ui::component::NotificationType",
        "Info Success Warning Error",
    ),
    "DiffHoverHighlight": (
        "kit::component::diff::DiffHoverHighlight",
        "None Line LineNumber Both",
    ),
    "DiffHunkSeparator": (
        "kit::component::diff::DiffHunkSeparator",
        "Metadata LineInfo Simple None",
    ),
    "DiffChangeIndicator": (
        "kit::component::diff::DiffChangeIndicator",
        "Signs Bars None",
    ),
    "ScrollbarMode": (
        "kit::component::scroll::ScrollbarMode",
        "Scrolling Hover Always",
    ),
    "DialogEntrance": (
        "kit::component::dialog::DialogEntrance",
        "SlideDown Fade FadeSlide None",
    ),
    "SelectionFormat": ("kit::component::text::SelectionFormat", "Plain Source"),
    "MouseButton": ("kit::MouseButton", "Left Right Middle"),
    "SidebarCollapsible": (
        "kit::component::sidebar::SidebarCollapsible",
        "Icon Offcanvas None",
    ),
    "InputContentType": (
        "elegant_ui::component::InputContentType",
        "Name GivenName MiddleName FamilyName NamePrefix NameSuffix Nickname JobTitle OrganizationName Location FullStreetAddress StreetAddressLine1 StreetAddressLine2 AddressCity AddressState AddressCityAndState Sublocality CountryName PostalCode TelephoneNumber EmailAddress Url Username Password NewPassword OneTimeCode ShipmentTrackingNumber FlightNumber DateTime Birthdate BirthdateDay BirthdateMonth BirthdateYear CellularEid CellularImei CreditCardNumber CreditCardName CreditCardGivenName CreditCardMiddleName CreditCardFamilyName CreditCardSecurityCode CreditCardExpiration CreditCardExpirationMonth CreditCardExpirationYear CreditCardType",
    ),
}


# Each operation accepts a Rust literal, never a method or expression
# assembled from a user-supplied identifier.
def specialized_editor(name, method, sig):
    if name in CHILD_TYPES and method == "disabled":
        return "bool"
    if (name, method) in {("FormField", "label"), ("FormField", "description")}:
        return "text"
    if name == "Stepper" and method == "step":
        return "count"
    if name == "FormField" and method in {"col_span", "col_start", "col_end"}:
        return "count"
    if name == "DataTable" and method == "scrollbar_visible":
        return "axes"
    if name == "Button" and method == "rounded":
        return "px"
    if name == "Button" and method == "active":
        return "opacity"
    if name == "Form" and method == "label_text_size":
        return "rems"
    if name == "Link" and method == "href":
        return None  # Activating arbitrary URLs is deliberately a host decision.
    if name == "ColorPicker" and method == "featured_colors":
        return "swatches"
    if name == "Notification" and method == "timeout":
        return "timeout"
    if name in ("Button", "Checkbox") and method == "role":
        return "button_role" if name == "Button" else "check_role"
    if method in ("label_fn", "description_fn") and name == "FormField":
        return "slot2"
    if "-> E +" in sig and "impl Fn(" in sig and "-> Self" in sig:
        callback = re.search(r"impl Fn\(([^)]+)\) -> E", sig)
        if callback and method not in {"token", "render_trigger"}:
            arity = len(callback[1].split(","))
            if (
                arity in (2, 3)
                and sig.count("impl Fn(") == 1
                and re.search(r"self, \w+: impl Fn\(", sig)
            ):
                return f"slot{arity}"
    if name == "CommandItem" and method == "keywords":
        return "strings"
    if name == "AutoComplete" and method in {"items", "item"}:
        return "strings" if method == "items" else "text"
    if re.search(r"\(self\) -> ", sig) and method in {
        "items_start",
        "items_center",
        "items_end",
        "separator",
        "rounded_full",
        "mask_toggle",
        "h_full",
        "single",
        "dashed",
        "secondary",
        "markdown_mdx",
        "dot",
    }:
        return "flag"
    if method in (
        "header",
        "footer",
        "body",
        "title_bar",
        "title_bar_actions",
        "left",
        "right",
        "prefix",
        "suffix",
        "avatar",
        "last_empty_space",
        "content",
        "action",
    ) and re.search(r"\(self, \w+: impl IntoElement(?: \+ 'static)?\) ->", sig):
        return "text"
    if method == "collapsible" and name == "Sidebar":
        return "sidebarcollapsible"
    match = re.search(r"\(\s*self, \w+: (\w+),?\s*\) ->", sig)
    if match and match[1] in ENUMS:
        return match[1].lower()
    return None


def enum_definitions(used):
    rows = ["macro_rules! set_enum {"]
    choices = [
        "fn enum_options(kind: &str) -> Option<(&'static str, &'static [&'static str])> {",
        "Some(match kind {",
    ]
    for ty, (path, values) in ENUMS.items():
        if ty.lower() not in used:
            continue
        fields = values.split()
        rows.append(
            f"    ($b:ident,$m:ident,$v:ident,{ty.lower()}) => {{ match $v.as_str() {{"
        )
        rows.extend(f'        "{x}" => $b.$m({path}::{x}),' for x in fields)
        rows.append("        _ => $b, } };")
        choices.append(f'    "{ty.lower()}" => ("{path}", &{json.dumps(fields)}),')
    rows.append("}")
    choices.append("    _ => return None, }) }")
    slots = ["fn child_slots(id: &str) -> &'static [&'static str] { match id {"]
    for key, (_, labels) in CHILDREN.items():
        slots.append(f'    "{key}" => &{json.dumps(labels)},')
    return [*rows, *choices, *slots, "    _ => &[], }}"]
