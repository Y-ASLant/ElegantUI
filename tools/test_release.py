"""Regression cases for the registry archive (also run by the release CI job)."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from check_package import check_document_links
from release import check_release_files


class ReleaseTests(unittest.TestCase):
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
            source = root / "examples/gallery/controls.rs"
            source.parent.mkdir(parents=True)
            source.write_text("// new introduction\nfn export() {}\n", encoding="utf-8")
            current = "[Export](examples/gallery/controls.rs#L2)\n"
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
            package = dict(version="0.1.0", description="Demo", documentation="https://docs.rs/elegant-ui",
                           repository="https://example.org/project")
            (root / "CHANGELOG.md").write_text("## 0.1.0（未发布）\n", encoding="utf-8")
            for name in ["README.md", "README.en.md"]:
                (root / name).write_text('cargo add elegant-ui@0.1.0\nelegant-ui = "0.1.0"', encoding="utf-8")
            check_release_files(root, package)
            (root / "README.en.md").write_text("old", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "README.en.md"):
                check_release_files(root, package)
            with self.assertRaisesRegex(ValueError, "CHANGELOG"):
                check_release_files(root, dict(package, version="0.2.0"))
            with self.assertRaisesRegex(ValueError, "repository"):
                check_release_files(root, dict(package, repository=""))


if __name__ == "__main__":
    unittest.main()
