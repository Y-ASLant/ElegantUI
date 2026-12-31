"""Offline reference regressions. Run directly from the repository root."""
import json
from pathlib import Path
import tempfile
import unittest

from build_docs import ROOT, build, json_for_html, render_page, resolve, sources_for, write_library


class DocsTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.meta, cls.html = build(ROOT)
        cls.data = json.loads(cls.html.split('id="documents">', 1)[1].split("</script>", 1)[0])

    def test_current_reference_and_tasks_are_indexed(self):
        data = self.data
        api = {line.split("|")[0] for line in (ROOT / "docs/components.tsv").read_text(encoding="utf-8").splitlines()
               if line and not line.startswith("#")}
        self.assertEqual({Path(key).stem for key in data["components"]}, api)
        self.assertEqual(self.meta["components"], len(api))
        for page in ("README.md", "README.en.md", "API.md", "CHANGELOG.md", "docs/tasks.md",
                     "docs/maintenance.md", "docs/quality-baseline.md", "docs/components/Button.md"):
            self.assertTrue(data["pages"][page]["sections"], page)
        button = data["pages"]["docs/components/Button.md"]
        self.assertIn("<details><summary>English example</summary>", button["html"])
        self.assertIn("on_click", str(button["sections"]))
        self.assertIn("tools/acceptance/inventory.rs", data["sources"])
        self.assertIn(".github/ISSUE_TEMPLATE/bug_report.yml", data["sources"])
        self.assertNotIn("<script src=", self.html)
        self.assertNotIn("@@STYLE@@", self.html)
        self.assertNotIn("@@SCRIPT@@", self.html)

    def test_source_and_markdown_are_data(self):
        payload = "</script><img src=x onerror=alert(1)>"
        self.assertNotIn("<", json_for_html({"code": payload}))
        self.assertEqual(json.loads(json_for_html(payload)), payload)
        page = render_page("README.md", "# Intro\n" + payload + "\n\n~~~text\n<br>\n~~~\n", set())
        self.assertNotIn("<img", page["html"])
        self.assertIn("&lt;br&gt;", page["html"])
        for link in ("../../secrets.txt", "%2e%2e/private.rs", "file:///tmp/file", "//outside/page"):
            with self.assertRaises(ValueError):
                resolve("README.md", link)

    def test_section_ids_and_line_ranges_are_checked(self):
        links = set()
        page = render_page("a.md", "# A\n## Next\n## Next\n[more](#next-1)", links)
        self.assertEqual([h[1] for h in page["headings"]], ["a", "next", "next-1"])
        self.assertIn('href="#/a.md#next-1"', page["html"])
        sources_for(ROOT, {"a.md": page}, links)
        for path, target in [("a.md", "absent"), ("Cargo.toml", "L9-L7"), ("Cargo.toml", "L0")]:
            with self.assertRaises(ValueError):
                sources_for(ROOT, {"a.md": page}, {("a.md", path, target)})

    def test_snapshots_coexist_and_never_replace_an_unrelated_index(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp)
            listing = base / "index.html"
            listing.write_text("local app", encoding="utf-8")
            with self.assertRaises(FileExistsError):
                write_library(base, self.meta, self.html)
            self.assertEqual(listing.read_text(encoding="utf-8"), "local app")
            library = base / "library"
            first = write_library(library, self.meta, self.html)
            write_library(library, self.meta, self.html)
            second = dict(self.meta, key="previous", revision="old")
            write_library(library, second, "<p>Other checkout</p>")
            self.assertEqual(first.read_text(encoding="utf-8"), self.html)
            self.assertEqual((library / "index.html").read_text(encoding="utf-8").count("<li>"), 2)
            with self.assertRaises(FileExistsError):
                write_library(library, self.meta, "changed")


if __name__ == "__main__":
    unittest.main()
