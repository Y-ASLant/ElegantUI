"""Audit Kit's public module paths and document the flattened Fluent alternatives."""
import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from check_api import BUILD, ROOT, rustdoc

REPORT = ROOT / "docs/kit-parity.md"
ALIASES = {
    "input::Input": "TextField", "input::OtpInput": "OtpInput",
    "kbd::Kbd": "Keycaps", "button::Button": "Button",
    "button::DropdownButton": "DropdownButton", "table::Table": "DataTable",
}


class Surface:
    def __init__(self, doc):
        self.index = doc["index"]
        self.paths = doc["paths"]
        self.root = doc["root"]
        self.version = doc["crate_version"]

    def item(self, key):
        return self.index.get(str(key), {})

    def path(self, key):
        return self.paths.get(str(key), {})

    def exports(self, module, seen=()):
        """Follow public re-exports, including globs through private modules."""
        if module in seen:
            return {}
        direct, globs = {}, {}
        for child in self.item(module)["inner"]["module"]["items"]:
            item = self.item(child)
            if item["visibility"] != "public":
                continue
            use = item["inner"].get("use")
            if not use:
                direct[item["name"]] = child
            elif use["is_glob"]:
                if self.item(use["id"]):
                    globs.update(self.exports(use["id"], (*seen, module)))
            elif use["id"] is not None:
                direct[use["name"]] = use["id"]
        return globs | direct

    def members(self, key):
        inner = self.item(key).get("inner", {})
        methods, traits = set(), set()
        data = next(iter(inner.values()), {})
        if not isinstance(data, dict):
            return methods, traits
        for impl_id in data.get("impls", []):
            impl = self.item(impl_id)["inner"]["impl"]
            if impl["trait"]:
                if not impl["is_synthetic"] and impl["blanket_impl"] is None:
                    traits.add(impl["trait"]["path"].split("::")[-1])
                continue
            for child in impl["items"]:
                item = self.item(child)
                if item["visibility"] == "public" and "function" in item["inner"]:
                    methods.add(item["name"])
        if "trait" in inner:
            for child in data["items"]:
                item = self.item(child)
                if "function" in item["inner"]:
                    methods.add(item["name"])
        return methods, traits


def modules(kit, ui):
    flat = ui.exports(ui.exports(ui.root)["component"])
    result = {}
    for name, key in kit.exports(kit.root).items():
        source = kit.path(key)
        if source.get("kind") != "module":
            continue
        target = ui.path(flat.get(name))
        if target.get("kind") != "module" or target["path"] != source["path"]:
            raise ValueError(f"component::{name} must re-export {'::'.join(source['path'])}")
        result[name] = key
    if not result:
        raise ValueError("rustdoc returned no public Kit modules")
    return result, flat


def names(items):
    return " ".join(f"`{s}`" for s in sorted(items)) or "—"


def report(kit, ui):
    native, flat = modules(kit, ui)
    rows, details = [], []
    for module, key in sorted(native.items()):
        exports = kit.exports(key) if kit.item(key) else {}
        rows.append(f"| [`{module}`](#{module}) | {names(exports) if exports else '上游外部模块'} |")
        details.extend([f"## {module}", "", f"原生路径 `elegant_ui::component::{module}`。", ""])
        members = []
        for name, item in sorted(exports.items()):
            methods, traits = kit.members(item)
            if not methods and not ({"Render", "RenderOnce", "IntoElement"} & traits):
                continue
            short = ALIASES.get(f"{module}::{name}", name)
            alias = flat.get(short)
            same = alias is not None and ui.path(alias).get("path") == kit.path(item).get("path")
            events = {m for m in methods if m.startswith("on_")}
            if same:
                summary = f"`{short}` 原类型"
            elif alias is not None and ui.path(alias).get("kind") == kit.path(item).get("kind"):
                local, _ = ui.members(alias)
                summary = f"`{short}` 独立封装。原生独有方法名 {names(methods-local)}。封装独有方法名 {names(local-methods)}"
            else:
                summary = "使用模块路径"
            members.append(f"| `{name}` | {names(methods-events)} | {names(events)} | {summary} |")
        if members:
            details.extend(["| 类型或 trait | 公开方法 | 事件入口 | 扁平入口对照 |",
                            "| --- | --- | --- | --- |", *members, ""])
        else:
            details.extend(["可用导出见上表，外部依赖的实现请查阅原模块。", ""])
    intro = ["# GPUI Kit 组件接口对照", "",
             f"从 Windows 默认构建的 gpui-component {kit.version} 与 ElegantUI {ui.version} Rustdoc 生成。共核对 {len(native)} 个公开模块的来源路径。", "",
             "表中的原生类型保留 Kit 的属性、委托、键盘和事件实现。子模块、外部类型与扩展 trait 通过对应模块访问。方法表统计组件包内类型的公开固有方法及 trait 声明，单列 on_ 回调。不同签名、别名和等价行为需要单独验证，名称差集只用于导航。", "",
             "交互契约及测试说明见 [GPUI_KIT.md](../GPUI_KIT.md)。使用 `python -B tools/kit_parity.py` 更新，追加 `--check` 只做校验。", "",
             "| 模块 | 直接公开的名称 |", "| --- | --- |"]
    return "\n".join([*intro, *rows, "", *details])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    BUILD.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=BUILD) as temp:
        def surface(package):
            path = Path(temp) / f"{package}.json"
            rustdoc(ROOT, "default", path, package, compare_kit=True)
            return Surface(json.loads(path.read_bytes()))

        result = report(surface("gpui-component"), surface("elegant-ui"))
    if args.check:
        if REPORT.read_text(encoding="utf-8") != result:
            raise SystemExit("Kit interface report changed. Run python -B tools/kit_parity.py and review the diff.")
    else:
        REPORT.write_text(result, encoding="utf-8", newline="\n")
    print(result.splitlines()[2])


if __name__ == "__main__":
    main()
