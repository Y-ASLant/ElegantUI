"""Optional local end-to-end test. Requires Playwright and a Chromium browser."""
import argparse
from pathlib import Path
import tempfile

from playwright.sync_api import expect, sync_playwright

from build_docs import ROOT, build, write_library


def check(browser, start):
    context = browser.new_context(offline=True, viewport={"width": 1380, "height": 870})
    # Avoid writing to the system clipboard even when running on a desktop.
    context.add_init_script("""
        Object.defineProperty(navigator, 'clipboard', {
            value: {writeText: async text => { window.copied = text; }}
        });
    """)
    page = context.new_page()
    page.set_default_timeout(5000)
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("request", lambda req: errors.append(req.url) if req.url.startswith(("http:", "https:")) else None)
    page.goto(start.resolve().as_uri())
    expect(page.locator("#article h1").first).to_have_text("ElegantUI")
    page.keyboard.press("Control+k")
    box = page.locator("#query")
    expect(box).to_be_focused()
    box.fill("按钮")
    expect(page.locator("#result-0 span")).to_have_text("Button · 按钮")
    page.keyboard.press("ArrowDown")
    expect(box).to_have_attribute("aria-activedescendant", "result-1")
    page.keyboard.press("ArrowUp")
    page.keyboard.press("Enter")
    expect(page.locator("#article h1")).to_have_text("Button · 按钮")
    expect(page.locator("#article details")).not_to_have_attribute("open", "")
    page.locator(".copy").first.click()
    assert "Button::new" in page.evaluate("window.copied")
    page.locator("#language-button").click()
    expect(page.locator("#article details")).to_have_attribute("open", "")
    page.keyboard.press("/")
    box.fill("Button::on_click()")
    expect(page.locator("#result-0 span")).to_contain_text("Button · 按钮")
    page.keyboard.press("Enter")
    expect(page.locator("#toc a[aria-current]")).to_have_text("Events")
    page.locator("article a", has_text="Gallery · button").click()
    expect(page.locator(".source .target")).to_be_in_viewport()
    assert "fn " in page.locator(".source .target").first.text_content()
    page.go_back()
    expect(page.locator("#article h1")).to_have_text("Button · 按钮")
    page.locator("#open-search").click()
    box.fill("版本变更")
    expect(page.locator("#result-0 span")).to_contain_text("变更记录")
    box.fill("平台支持")
    expect(page.locator("#result-0")).to_have_attribute("href", "#/docs/quality-baseline.md")
    box.fill("没有此项zzz")
    expect(page.locator(".match")).to_have_count(0)
    page.keyboard.press("Escape")
    expect(page.locator("#finder")).not_to_be_visible()
    expect(page.locator("#open-search")).to_be_focused()
    page.set_viewport_size({"width": 390, "height": 844})
    page.emulate_media(color_scheme="light", reduced_motion="reduce")
    page.locator("#contrast").click()
    expect(page.locator("html")).to_have_attribute("data-mode", "dark")
    page.locator("#nav-open").click()
    page.locator('#drawer [data-path="docs/maintenance.md"]').click()
    expect(page.locator("#drawer")).not_to_be_visible()
    expect(page.locator("#article h1")).to_contain_text("Versions and feedback")
    page.keyboard.press("Control+k")
    box.fill("PagedResource")
    expect(page.locator(".match span").first).to_contain_text("分页数据源")
    page.keyboard.press("Enter")
    expect(page.locator("#article h1").first).to_contain_text("接口")
    for width in (320, 390, 780, 1024, 1380):
        page.set_viewport_size({"width": width, "height": 800})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), width
    for width in (360, 1280):
        page.set_viewport_size({"width": width, "height": 810})
        issues = page.evaluate("""() => {
            const issues = [];
            for (const [path, doc] of Object.entries(pages)) {
                history.replaceState(null, "", url(path));
                navigate(false);
                if (!article.querySelector("h1") || document.documentElement.scrollWidth > innerWidth
                    || doc.headings.some(h => !document.getElementById("h-" + h[1]))) {
                    issues.push(path);
                }
            }
            return issues;
        }""")
        assert not issues, (width, issues)
    page.locator("#versions").click()
    expect(page.locator("li a").first).to_be_visible()
    page.locator("li a").first.click()
    expect(page.locator("#nav a[aria-current]")).to_be_visible()
    assert not errors, errors
    print("Browser OK: offline search, source, copy, languages, keyboard, theme, versions and widths.")
    context.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--browser", type=Path, help="path to an existing Edge or Chromium executable")
    parser.add_argument("--snapshot", type=Path, help="existing snapshot index.html for verification")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="elegant-docs-") as tmp, sync_playwright() as playwright:
        start = args.snapshot or write_library(Path(tmp), *build(ROOT))
        browser = playwright.chromium.launch(headless=True, executable_path=args.browser)
        try:
            check(browser, start)
        finally:
            browser.close()


if __name__ == "__main__":
    main()
