"""Regression cases for the registry archive (also run by the release CI job)."""
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from check_package import check_archive_files, check_document_links, required_files
from release import check_package_metadata, check_release_files


class ReleaseTests(unittest.TestCase):
    def test_lean_archive_keeps_all_rust_sources_but_no_private_build_material(self):
        sources = {"src/lib.rs", "tests/extra/case.rs", "examples/minimal.rs",
                   "resources/locales/fr.json", "resources/arrow.svg"}
        excluded = {"gallery/src/panel.rs", "gallery/Cargo.toml", "tests/visual/entries.txt", "GALLERY.md", "docs/components/Select.md", "tests/visual/sheet.png",
                    "tools/script.py", "target/report.log"}
        files = required_files(sources | excluded)
        self.assertTrue(sources <= files)
        self.assertTrue(files.isdisjoint(excluded))
        check_archive_files(files, sources)
        for path in excluded:
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "Unexpected"):
                check_archive_files(files | {path}, sources)
        for path in sources | {"LICENSE", "NOTICE.md", "CRATE.md", "src/renderer/d3d11/shaders.hlsl"}:
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "Missing"):
                check_archive_files(files - {path}, sources)

    def test_links_use_archive_spelling_and_resolve_from_their_document(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs").mkdir()
            (root / "API.md").write_text("## 使用与迁移\n", encoding="utf-8")
            readme = root / "docs/README.md"
            readme.write_text("[API](../API.md#使用与迁移)\n[external](https://example.org/)\n"
                              "```rust\n[text](ignore.md)\n```\n", encoding="utf-8")
            check_document_links(root)
            for link in ["../api.md", "../API.md#old", "../API.md#L12", "../tools/release.py"]:
                with self.subTest(link=link):
                    readme.write_text(f"[bad]({link})", encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "README.md:1"):
                        check_document_links(root)

    def test_kit_guide_targets_gallery_entries_even_when_old_lines_still_exist(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "gallery/src/controls.rs"
            source.parent.mkdir(parents=True)
            source.write_text("// new introduction\nfn export() {}\n", encoding="utf-8")
            current = "[Export](gallery/src/controls.rs#L2)\n"
            (root / "GALLERY.md").write_text(current, encoding="utf-8")
            guide = root / "GPUI_KIT.md"
            guide.write_text(current, encoding="utf-8")
            check_document_links(root)
            guide.write_text(current.replace("#L2", "#L1"), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "GPUI_KIT.md:1"):
                check_document_links(root)

    def test_release_version_is_consistent_in_both_languages(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            package = {
                "version": "0.1.0", "readme": "CRATE.md", "description": "Demo",
                "documentation": "https://docs.rs/elegant-ui", "repository": "https://example.org/project",
            }
            (root / "CHANGELOG.md").write_text("## 0.1.0（未发布）\n", encoding="utf-8")
            for name in ["README.md", "README.en.md", "CRATE.md"]:
                (root / name).write_text('cargo add elegant-ui@0.1.0\nelegant-ui = "0.1.0"', encoding="utf-8")
            check_release_files(root, package)
            (root / "README.en.md").write_text("old", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "README.en.md"):
                check_release_files(root, package)
            with self.assertRaisesRegex(ValueError, "CRATE.md"):
                check_package_metadata(root, dict(package, version="0.2.0"))
            (root / "CHANGELOG.md").write_text("## 0.0.1", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "CHANGELOG"):
                check_release_files(root, package)
            with self.assertRaisesRegex(ValueError, "repository"):
                check_release_files(root, dict(package, repository=""))


if __name__ == "__main__":
    unittest.main()
