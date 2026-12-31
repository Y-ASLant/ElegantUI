"""Negative controls for the API and control-state gates."""
import json
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import check_api as api
import kit_parity
import kit_catalog


class PolicyTests(unittest.TestCase):
    def test_registry_revision_is_checked_alongside_the_pin_and_base(self):
        pinned, current, previous, base = [ch * 40 for ch in "abcd"]
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "tools").mkdir()
            (root / api.BASELINE).write_text(pinned, encoding="utf-8")
            (root / api.PUBLISHED).write_text(f'revision = "{current}"', encoding="utf-8")

            def git(*args):
                if args[0] == "ls-tree" and args[-1] == api.PUBLISHED:
                    return api.PUBLISHED.encode()
                if args == ("show", f"{base}:{api.PUBLISHED}"):
                    return f'revision = "{previous}"'.encode()
                return b""

            with patch.object(api, "ROOT", root), patch.object(api, "git", git), \
                    patch.object(api, "revision", lambda sha, **_: sha):
                self.assertEqual(api.baselines(None), [pinned, current])
                self.assertEqual(api.baselines(base), [pinned, current, base, previous])

    def test_only_known_pins_can_use_a_public_mirror_baseline(self):
        original, mirror = next(iter(api.MIRROR_BASELINES.items()))
        history = {original, mirror}

        def ancestry(command, **kwargs):
            self.assertEqual(command[:3], ["git", "merge-base", "--is-ancestor"])
            self.assertEqual(command[-1], "HEAD")
            return subprocess.CompletedProcess(command, int(command[3] not in history))

        with patch.object(api.subprocess, "run", side_effect=ancestry):
            self.assertEqual(api.revision(original, pinned=True), original)
            history.remove(original)
            self.assertEqual(api.revision(original, pinned=True), mirror)
            with self.assertRaisesRegex(ValueError, "Missing API baseline"):
                api.revision(original)
            with self.assertRaisesRegex(ValueError, "Missing API baseline"):
                api.revision("a" * 40, pinned=True)
            history.clear()
            with self.assertRaisesRegex(ValueError, "Missing API baseline"):
                api.revision(original, pinned=True)

    def test_catalog_rejects_lost_topics_invalid_imports_and_missing_demos(self):
        rows = [{"topic": "Calendar", "native": "component::calendar::Calendar",
                 "entry": "component::Calendar", "usage": "docs/kit-guide.md", "example": "calendar"}]
        kit_catalog.validate(rows, {"calendar"})
        with self.assertRaisesRegex(ValueError, "AlertDialog"):
            kit_catalog.check_topics(rows, ["AlertDialog", "Calendar"])
        with self.assertRaisesRegex(ValueError, "duplicate"):
            kit_catalog.check_topics(rows + rows)
        with self.assertRaisesRegex(ValueError, "missing example"):
            kit_catalog.validate(rows, set())
        with self.assertRaisesRegex(ValueError, "invalid entry"):
            kit_catalog.validate([dict(rows[0], entry="component::")], {"calendar"})

    def test_changed_kit_callback_signature_is_reported(self):
        before = {"Button::on_click": {"click"}, "Select::label": {"old"}}
        after = {"Button::on_click": {"key"}, "Select::disabled": {"new"}}
        self.assertEqual(api.kit_changes(before, after), {
            "added": ["Select::disabled"], "removed": ["Select::label"], "changed": ["Button::on_click"],
        })

    def test_kit_methods_and_flat_entries_cannot_silently_disappear(self):
        compare = kit_parity.compare_methods
        self.assertEqual(compare("x", {"disabled", "on_click"}, {"on_click"}, {"Disableable"}),
                         "`Disableable::disabled`")
        with self.assertRaisesRegex(ValueError, "disabled"):
            compare("x", {"disabled"}, set(), {"Sizable"})
        with self.assertRaisesRegex(ValueError, "on_click"):
            compare("x", {"on_click"}, {"on_change"}, set())
        with self.assertRaisesRegex(ValueError, "input::Input"):
            kit_parity.check_mappings(kit_parity.REQUIRED - {"input::Input"})

        with self.assertRaisesRegex(ValueError, "NotRegistered"):
            kit_parity.check_references({"NotRegistered"})

    def test_module_name_alone_does_not_prove_kit_identity(self):
        def module(name, children):
            return {"name": name, "visibility": "public", "inner": {"module": {"items": children}}}

        native = {"kind": "module", "path": ["gpui_component", "button"]}
        kit = kit_parity.Surface({
            "root": 0, "crate_version": "1", "paths": {"1": native},
            "index": {"0": module("gpui_component", [1]), "1": module("button", [])},
        })
        ui = kit_parity.Surface({
            "root": 0, "crate_version": "1", "paths": {"2": native},
            "index": {"0": module("elegant_ui", [1]), "1": module("component", [2]),
                      "2": {"visibility": "public", "inner": {"use": {
                          "id": 2, "name": "button", "is_glob": False}}}},
        })
        self.assertEqual(kit_parity.modules(kit, ui)[0], {"button": 1})
        ui.paths["2"] = {"kind": "module", "path": ["other", "button"]}
        with self.assertRaisesRegex(ValueError, "must re-export"):
            kit_parity.modules(kit, ui)

    def test_new_disableable_control_needs_a_real_fixture(self):
        impl = {"trait": {"path": "Disableable"}, "for": {"resolved_path": {"path": "NewControl"}}}
        doc = {"index": {"1": {"crate_id": 0, "inner": {"impl": impl}}}}
        with self.assertRaisesRegex(ValueError, "NewControl needs disabled coverage"):
            api.check_disabled(doc)

    def test_states_cannot_disappear_from_both_the_code_and_the_plan(self):
        old = "button control busy disabled\nlink control long"
        api.check_retained(old, old + " disabled")
        for new in ("button control busy disabled", "button control busy\nlink control long"):
            with self.assertRaisesRegex(ValueError, "Lost state coverage"):
                api.check_retained(old, new)

    def test_deprecated_members_require_a_version_and_a_migration_note(self):
        item = {"crate_id": 0, "name": "legacy"}
        doc = {"crate_version": "0.1.1", "index": {"1": item}}
        for since, note in [(None, "use new"), ("0.1.0", " "), ("0.2.0", "use new")]:
            item["deprecation"] = {"since": since, "note": note}
            with self.assertRaises(ValueError):
                api.check_deprecations(doc)
        item["deprecation"] = {"since": "0.1.1", "note": "use new"}
        api.check_deprecations(doc)

    def test_removed_or_no_longer_default_features_are_rejected(self):
        old = {"package": {"name": "ui", "version": "0.1.0"},
               "features": {"default": ["syntax"], "syntax": [], "extra": []}}
        for features in ({"default": [], "syntax": [], "extra": []}, {"default": ["syntax"], "syntax": []}):
            new = {**old, "features": features}
            with self.assertRaisesRegex(ValueError, "Removed public features"):
                api.check_manifest(old, new)

    def test_only_the_unreleased_host_is_outside_the_sdk(self):
        old = {"package": {"name": "elegant-ui", "version": "0.1.0"},
               "features": {"default": [], "models": [], "showcase": ["models", "dep:sysinfo"]}}
        new = {**old, "features": {"default": [], "models": []}}
        api.check_manifest(old, new)
        self.assertEqual(set(api.sdk_features(old)), {"default", "models"})
        with self.assertRaisesRegex(ValueError, "models"):
            api.check_manifest(old, {**new, "features": {"default": []}})
        released = {"name": "elegant-ui", "version": "0.1.1"}
        with self.assertRaisesRegex(ValueError, "showcase"):
            api.check_manifest({**old, "package": released}, {**new, "package": released})

    def test_compiled_api_changes(self):
        binary = api.checker()
        self.assertIsNotNone(binary)
        with TemporaryDirectory() as temp:
            root = Path(temp)

            def build(name, source):
                out = root / name
                out.mkdir()
                subprocess.run(["rustdoc", "--edition=2024", "--crate-name", "probe", "-",
                                "-Z", "unstable-options", "--output-format", "json", "-o", out],
                               input=source, text=True, check=True,
                               env={**os.environ, "RUSTC_BOOTSTRAP": "probe"})
                return out / "probe.json"

            # The native Field must remain accepted. A different conversion
            # target, an extra constraint, or a changed return value still fails.
            def form_signature(name, param, output="Self"):
                source = ("pub mod form { pub mod field { pub struct Field; } } "
                          "use form::field::Field; pub struct Form; impl Form { "
                          f"pub fn child(self, field: {param}) -> {output} {{ loop {{}} }} }}")
                doc = json.loads(build(name, source).read_bytes())
                signature, = api.signatures(doc)["probe::Form::child"]
                return signature.replace("probe::form::field::Field", "gpui_component::form::field::Field")

            old_field = form_signature("native_field", "Field")
            widened = form_signature("wider", "impl Into<Field>")
            self.assertTrue(api.accepts_native_field(old_field, widened))
            self.assertFalse(api.accepts_native_field(widened, old_field))
            for name, param, output in [
                ("wrong_target", "impl Into<u32>", "Self"),
                ("extra_bound", "impl Into<Field> + Send", "Self"),
                ("lost_builder", "impl Into<Field>", "bool"),
            ]:
                self.assertFalse(api.accepts_native_field(old_field, form_signature(name, param, output)))
            old_iter = form_signature("items", "impl IntoIterator<Item = Field>")
            new_iter = form_signature("wider_items", "impl IntoIterator<Item = impl Into<Field>>")
            self.assertTrue(api.accepts_native_field(old_iter, new_iter))

            original = """pub fn select(_: bool) {} pub enum Mode { A } pub trait Widget {}
                pub struct Button { pub visible: bool }
                impl Button { pub fn on_change(self, f: impl Fn(&u32)) {} }
                pub trait Value { type Item; }
                impl Value for Button { type Item = u16; }"""
            baseline = build("old", original)
            api.compare(binary, baseline, build("add", original + " pub fn extra() {}"))
            wrapped = "pub mod component { mod old {" + original + "} pub use old::{Button, Value}; }"
            moved = wrapped.replace("old", "new")
            public = build("old_module", wrapped)
            api.compare(binary, public, build("moved_module", moved))
            with self.assertRaisesRegex(ValueError, "on_change"):
                api.check_signatures(json.loads(public.read_bytes()), json.loads(
                    build("moved_callback", moved.replace("&u32", "&u64")).read_bytes()))
            for name, source in [
                ("signature", original.replace("bool", "usize")),
                ("callback", original.replace("&u32", "&u64")),
                ("event", original.replace("u16", "u32")),
                ("field", original.replace("visible: bool", "visible: i32")),
                ("remove", original.replace("pub fn select(_: bool) {}", "")),
                ("exhaustive", original.replace(" A ", " A, B ")),
                ("required", original.replace("Widget {}", "Widget { fn required(&self); }")),
            ]:
                with self.subTest(name=name):
                    new = build(name, source)
                    with self.assertRaises((subprocess.CalledProcessError, ValueError)):
                        api.compare(binary, baseline, new)


if __name__ == "__main__":
    unittest.main()
