"use strict";

const $ = (selector) => document.querySelector(selector);
const meta = JSON.parse($("#metadata").textContent);
const { pages, sources, components, folders } = JSON.parse($("#documents").textContent);
const article = $("#article");
const nav = $("#nav");
const query = $("#query");
const finder = $("#finder");
const drawer = $("#drawer");
const media = matchMedia("(prefers-color-scheme: dark)");
const narrow = matchMedia("(max-width: 820px)");
const pairs = ["README.md", "GALLERY.md", "docs/kit-guide.md", "docs/gallery-guide.md"];
const groups = [
  ["开始使用", "Start here", [
    ["README.md", "快速开始", "Quick start"],
    ["docs/tasks.md", "按任务选组件", "Choose by task"],
    ["docs/components/README.md", "组件索引", "Component index"],
    ["docs/gallery-guide.md", "使用画廊", "Using the Gallery"],
    ["GALLERY.md", "示例索引", "Examples"],
  ]],
  ["开发指南", "Guides", [
    ["API.md", "API 指南", "API guide"],
    ["DESIGN.md", "设计规范", "Design"],
    ["docs/defaults.md", "默认行为", "Defaults"],
    ["docs/accessibility.md", "键盘与无障碍", "Accessibility"],
    ["docs/kit-guide.md", "接入 GPUI Kit", "GPUI Kit"],
    ["PERFORMANCE.md", "性能与资源", "Performance"],
  ]],
  ["版本与支持", "Releases and support", [
    ["CHANGELOG.md", "版本变更", "Changelog"],
    ["docs/release-review.md", "候选评审", "Release review"],
    ["docs/quality-baseline.md", "平台支持", "Platform support"],
    ["docs/maintenance.md", "反馈与维护", "Feedback"],
    ["CONTRIBUTING.md", "参与贡献", "Contributing"],
  ]],
  ["组件参考", "Components", [
    ...components.map(path => [path, pages[path].title, pages[path].title.split(" · ")[0]]),
  ]],
];

function stored(key, value) {
  try {
    if (value !== undefined) localStorage.setItem("elegant-" + key, value);
    return localStorage.getItem("elegant-" + key);
  } catch { return null; }
}
let english = new URLSearchParams(location.search).get("lang") === "en" || stored("lang") === "en";
let currentPath, scrollLinks = [];
const t = (zh, en) => english ? en : zh;
const normalize = value => value.normalize("NFKC").toLowerCase().replace(/::/g, " ").replace(/\s+/g, " ").trim();
const url = (path, anchor = "") => "#/" + path.split("/").map(encodeURIComponent).join("/") + (anchor ? "#" + encodeURIComponent(anchor) : "");
const home = () => english && pages["README.en.md"] ? "README.en.md" : "README.md";
const element = (tag, text = "", className = "") => {
  const node = document.createElement(tag);
  node.textContent = text;
  if (className) node.className = className;
  return node;
};
function anchor(path, caption, fragment = "") {
  const a = element("a", caption);
  a.href = url(path, fragment);
  return a;
}
function icon(name) {
  const el = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  const use = document.createElementNS(el.namespaceURI, "use");
  el.setAttribute("aria-hidden", "true");
  use.setAttribute("href", "#" + name);
  el.append(use);
  return el;
}
function label(node, text) {
  node.setAttribute("aria-label", text);
  node.title = text;
}
function setMode(mode) {
  const dark = mode ? mode === "dark" : media.matches;
  document.documentElement.dataset.mode = dark ? "dark" : "light";
  $("#contrast").replaceChildren(icon(dark ? "sun" : "moon"));
  label($("#contrast"), dark ? t("切换到浅色", "Use light theme") : t("切换到深色", "Use dark theme"));
}
function equivalent(path) {
  const canonical = path.replace(/\.en\.md$/, ".md");
  if (pairs.includes(canonical)) {
    const preferred = english ? canonical.replace(/\.md$/, ".en.md") : canonical;
    if (pages[preferred]) return preferred;
  }
  return path;
}

function navigation() {
  const links = new Set();
  nav.replaceChildren();
  nav.setAttribute("aria-label", t("文档目录", "Documentation"));
  const sections = [...groups];
  groups.forEach(([, , rows]) => rows.forEach(([path]) => links.add(path)));
  const remaining = Object.keys(pages).filter(path => !links.has(path.replace(/\.en\.md$/, ".md")));
  sections.push(["更多资料", "More resources", remaining.map(path => [path, pages[path].title, path.replace(/^docs\/|\.md$/g, "")])]);
  for (const [zh, en, rows] of sections) {
    const section = element("section");
    const h = element("div", t(zh, en), "nav-title");
    if (en === "Components") h.append(element("span", String(components.length)));
    section.append(h);
    for (const [key, cn, us] of rows) {
      const path = equivalent(key);
      if (!pages[path]) continue;
      const [name, extra] = t(cn, us).split(" · ");
      const a = anchor(path, name);
      a.dataset.path = path;
      a.dataset.group = t(zh, en);
      if (extra && components.includes(key)) a.append(element("small", extra));
      section.append(a);
    }
    if (section.childElementCount > 1) nav.append(section);
  }
}

function strings() {
  document.documentElement.lang = english ? "en" : "zh-CN";
  $(".brand").href = url(home());
  $("#versions span").textContent = "v" + meta.version;
  const state = meta.published ? t("已发布", "Published")
    : meta.dirty ? t("本地修改", "Local changes") : meta.unreleased ? t("未发布", "Unreleased") : "";
  if (state) $("#versions span").append(element("small", " · " + state));
  label($("#versions"), t("选择版本和提交", "Choose version and revision") + " · " + meta.revision.slice(0, 10));
  const prompt = t("搜索文档、组件和方法", "Search docs, components and methods");
  $("#open-search span").textContent = prompt;
  $("#search-label").textContent = prompt;
  $("#open-search kbd").textContent = navigator.platform.includes("Mac") ? "⌘ K" : "Ctrl K";
  label($("#open-search"), prompt);
  label($("#nav-open"), t("展开目录", "Open navigation"));
  $("#language-button span").textContent = t("English", "中文");
  label($("#language-button"), t("English navigation and examples", "切换为中文导航与示例"));
  $("#skip").textContent = t("跳到正文", "Skip to content");
  $("#contents-label").textContent = t("本页目录", "On this page");
  $("#toc").setAttribute("aria-label", $("#contents-label").textContent);
  query.placeholder = prompt;
  $("#hint").textContent = t("↑ ↓ 选择　Enter 打开　Esc 关闭", "↑ ↓ Select　Enter Open　Esc Close");
  document.querySelectorAll(".dismiss").forEach(button => label(button, t("关闭", "Close")));
  setMode(stored("mode"));
  navigation();
}

function showSource(path, fragment) {
  article.append(element("h1", path.split("/").pop()));
  article.append(element("p", path));
  if (folders.includes(path)) {
    const list = element("ul");
    for (const file of Object.keys(sources).filter(p => p.startsWith(path + "/"))) {
      const item = element("li");
      item.append(anchor(file, file));
      list.append(item);
    }
    article.append(list);
  }
  const range = /^L(\d+)(?:-L(\d+))?$/.exec(fragment);
  const code = element("pre", "", "source");
  code.tabIndex = 0;
  const lines = sources[path].split("\n");
  lines.forEach((text, i) => {
    const line = element("span", text || " ");
    line.dataset.line = i + 1;
    if (range && i + 1 >= +range[1] && i + 1 <= +(range[2] || range[1])) line.className = "target";
    code.append(line);
  });
  article.append(code);
}

function addCopyButtons() {
  for (const code of article.querySelectorAll("pre > code")) {
    const block = code.parentNode;
    block.tabIndex = 0;
    const frame = element("div", "", "code-wrap");
    const button = element("button", "", "copy");
    button.append(icon("copy"));
    label(button, t("复制代码", "Copy code"));
    button.onclick = async () => {
      let success = true;
      try { await navigator.clipboard.writeText(code.textContent); }
      catch {
        const range = new Range();
        range.selectNodeContents(code);
        const selection = window.getSelection();
        selection.removeAllRanges();
        selection.addRange(range);
        success = false;
      }
      const status = success ? t("已复制", "Copied") : t("已选中，请手动复制", "Selected for manual copy");
      $("#notice").textContent = status;
      button.replaceChildren(success ? icon("check") : document.createTextNode(status));
      button.classList.add("done");
      setTimeout(() => {
        button.replaceChildren(icon("copy"));
        button.classList.remove("done");
        $("#notice").textContent = "";
      }, 1700);
    };
    block.replaceWith(frame);
    frame.append(block, button);
  }
}

function markSection() {
  let active;
  for (const pair of scrollLinks) {
    if (pair.heading.getBoundingClientRect().top > 120) break;
    active = pair;
  }
  if (window.scrollY > 0 && window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 2) {
    active = scrollLinks.at(-1);
  }
  for (const pair of scrollLinks) {
    if (pair === active) pair.link.setAttribute("aria-current", "location");
    else pair.link.removeAttribute("aria-current");
  }
}

function navigate(moveFocus = true) {
  let [path, fragment = ""] = location.hash.slice(2).split("#");
  try { path = decodeURIComponent(path); fragment = decodeURIComponent(fragment); }
  catch { path = ""; fragment = ""; }
  path ||= home();
  if (/\.en\.md$/.test(path) && !english || pairs.includes(path) && english) {
    english = !english;
    stored("lang", english ? "en" : "zh");
    strings();
  }
  currentPath = path;
  const page = Object.hasOwn(pages, path) ? pages[path] : null;
  const isSource = Object.hasOwn(sources, path);
  const title = page?.title || (isSource ? path : t("找不到页面", "Page not found"));
  document.title = (title === "ElegantUI" ? t("快速开始", "Quick start") : title) + " · ElegantUI " + meta.version;
  for (const a of nav.querySelectorAll("a")) {
    if (a.dataset.path === path) a.setAttribute("aria-current", "page");
    else a.removeAttribute("aria-current");
  }
  const active = nav.querySelector("[aria-current]");
  const group = active?.dataset.group || t("源文件", "Source");
  $("#trail").replaceChildren(anchor(home(), t("文档", "Docs")), element("span", "/"), element("span", group));
  article.replaceChildren();
  if (page) {
    article.lang = /\.en\.md$/.test(path) ? "en" : "zh-CN";
    // Only locally rendered Markdown goes through innerHTML. Source, URL and
    // search strings always go through textContent.
    article.innerHTML = page.html;
    if (meta.published && ["README.md", "README.en.md", "CHANGELOG.md"].includes(path)) {
      const note = element("blockquote", t(
        "本提交的包已在 crates.io 发布。下方保留上传前的原始说明。",
        "The package from this commit is on crates.io. These are the original pre-upload notes."
      ));
      article.querySelector("h1")?.after(note);
    }
    for (const details of article.querySelectorAll("details")) {
      details.lang = "en";
      details.open = english;
    }
    addCopyButtons();
  } else if (isSource) {
    article.lang = "en";
    showSource(path, fragment);
  } else {
    article.append(element("h1", title), anchor(home(), t("回到快速开始", "Back to quick start")));
  }
  const toc = $("#toc");
  toc.replaceChildren();
  scrollLinks = [];
  for (const [level, id, caption] of page?.headings || []) {
    if (level !== 2 && level !== 3) continue;
    const parts = caption.split(" · ");
    const text = parts.length === 2 && /[a-zA-Z]/.test(parts[1]) && /[\u3400-\u9fff]/.test(parts[0])
      ? t(parts[0], parts[1]) : caption;
    const a = anchor(path, text, id);
    if (level === 3) a.className = "sub";
    toc.append(a);
    scrollLinks.push({link: a, heading: document.getElementById("h-" + id)});
  }
  $("#contents").hidden = !scrollLinks.length;
  const revision = ["ElegantUI " + meta.version, meta.revision.slice(0, 12)];
  if (meta.published) revision.push(meta.published.slice(0, 10));
  if (meta.unreleased) revision.push(t("未发布", "Unreleased"));
  if (meta.dirty) revision.push(t("含未提交改动", "Local changes"));
  $("#revision").replaceChildren(document.createTextNode(revision.join(" · ") + "　"), anchor("CHANGELOG.md", t("变更记录", "Changelog")));
  const target = page ? document.getElementById("h-" + fragment) : article.querySelector(".target");
  if (moveFocus) article.focus({preventScroll: true});
  if (fragment && target) target.scrollIntoView({block: isSource ? "center" : "start"});
  else window.scrollTo(0, 0);
  if (active && !narrow.matches) {
    const rail = $("#rail");
    if (active.offsetTop < rail.scrollTop || active.offsetTop + active.offsetHeight > rail.scrollTop + rail.clientHeight) {
      rail.scrollTop = active.offsetTop - rail.clientHeight / 2;
    }
  }
  markSection();
}

const navNames = new Map(groups.flatMap(([, , rows]) =>
  rows.map(([path, cn, en]) => [path, cn + " " + en])));
const index = Object.entries(pages).flatMap(([path, page]) => {
  const title = normalize(page.title);
  const names = navNames.get(path.replace(/\.en\.md$/, ".md")) || "";
  const terms = normalize([page.title, names, path.split("/").pop().replace(/\.md$/, "")].join(" "));
  return page.sections.map(([id, heading, text], order) => ({
    path, title, order, id, heading, text, section: normalize(heading),
    body: normalize(text), terms, component: components.includes(path)
  }));
});

function search(value) {
  const key = normalize(value).replace(/\(\)$/, "").trim();
  if (!key) return index.filter(row => !row.order && [
    "README.md", "docs/tasks.md", "docs/components/README.md", "API.md",
    "docs/quality-baseline.md", "docs/maintenance.md"
  ].map(equivalent).includes(row.path));
  const tokens = key.split(" ");
  const best = new Map();
  for (const row of index) {
    let score = 0;
    for (const term of tokens) {
      if (row.title === term || row.title.split(" · ").includes(term)) score += 150;
      else if (row.terms.startsWith(term)) score += 90;
      else if (row.terms.includes(term)) score += 60;
      else if (row.section.includes(term)) score += 38;
      else if (row.body.includes("pub fn " + term + "(") || row.body.includes("pub fn " + term + "<")) score += 48;
      else if (row.body.includes(term)) score += 10;
      else { score = 0; break; }
    }
    if (!score) continue;
    // For a symbol mentioned by several guides, prefer its API contract
    // over a citation in a benchmark or historical review.
    if (row.path === "API.md") score += 8;
    if (row.component) score += 4;
    if (row.path === equivalent(row.path)) score += 2;
    if (!row.order) score += 1;
    if (row.body.includes(key)) score += 2;
    if (best.get(row.path)?.score >= score) continue;
    const match = Math.max(...tokens.map(term => row.body.indexOf(term)));
    const start = Math.max(0, match - 24);
    const excerpt = (start ? "…" : "") + row.text.slice(start, start + 130);
    best.set(row.path, {...row, score, excerpt});
  }
  return Array.from(best.values()).sort((a, b) => b.score - a.score || a.title.length - b.title.length);
}

let selected = -1;
function highlight(index) {
  const options = $("#matches").children;
  if (selected >= 0) options[selected]?.setAttribute("aria-selected", "false");
  if (!options.length) {
    selected = -1;
    query.removeAttribute("aria-activedescendant");
    return;
  }
  selected = (index + options.length) % options.length;
  const option = options[selected];
  option.setAttribute("aria-selected", "true");
  query.setAttribute("aria-activedescendant", option.id);
  option.scrollIntoView({block: "nearest"});
}
function results() {
  const items = search(query.value);
  const count = Math.min(30, items.length);
  const matches = $("#matches");
  matches.replaceChildren();
  $("#result-info").textContent = !normalize(query.value) ? t("常用页面", "Quick links")
    : count ? t("显示 " + count + " / " + items.length + " 页", "Showing " + count + " of " + items.length + " pages")
    : t("没有匹配项。试试组件名或方法名。", "No results. Try a component or method name.");
  for (const [i, row] of items.slice(0, count).entries()) {
    const a = anchor(row.path, "", row.order ? row.id : "");
    a.className = "match";
    a.id = "result-" + i;
    a.setAttribute("role", "option");
    a.tabIndex = -1;
    const title = pages[row.path].title;
    a.append(element("span", row.order ? title + " / " + row.heading : title),
             element("small", row.excerpt || row.path), icon("inside"));
    a.addEventListener("pointermove", () => { if (i !== selected) highlight(i); });
    matches.append(a);
  }
  selected = -1;
  matches.scrollTop = 0;
  highlight(0);
}

function openSearch() {
  if (drawer.open) drawer.close();
  if (finder.open) return;
  query.value = "";
  finder.showModal();
  results();
  query.focus();
}

$("#skip").onclick = event => { event.preventDefault(); article.focus(); article.scrollIntoView(); };
$("#open-search").onclick = openSearch;
$("#nav-open").onclick = () => {
  drawer.append(nav);
  drawer.showModal();
  const active = nav.querySelector("[aria-current]");
  active?.scrollIntoView({block: "nearest"});
};
drawer.onclose = () => $("#rail").append(nav);
narrow.addEventListener("change", () => { if (!narrow.matches) drawer.close(); });
for (const dialog of [drawer, finder]) {
  dialog.querySelector(".dismiss").onclick = () => dialog.close();
  dialog.addEventListener("click", event => {
    if (event.target === dialog) {
      const rect = dialog.getBoundingClientRect();
      if (event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom) dialog.close();
    }
  });
}
query.addEventListener("input", results);
query.addEventListener("keydown", event => {
  if (event.isComposing || event.keyCode === 229) return;
  if (event.key === "ArrowDown" || event.key === "ArrowUp") {
    event.preventDefault();
    highlight(selected + (event.key === "ArrowDown" ? 1 : -1));
  } else if (event.key === "Enter") {
    event.preventDefault();
    $("#matches").children[selected]?.click();
  } else if (event.key === "Escape") {
    event.preventDefault();
    finder.close();
  }
});
document.addEventListener("keydown", event => {
  if (event.isComposing || event.keyCode === 229 || finder.open) return;
  if (((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") ||
      (event.key === "/" && !event.ctrlKey && !event.altKey && !event.metaKey && !event.target.closest("input,textarea"))) {
    event.preventDefault();
    openSearch();
  }
});
document.addEventListener("click", event => {
  const a = event.target.closest('a[href^="#/"]');
  if (!a || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  if (finder.open) finder.close();
  if (drawer.open) drawer.close();
  if (a.hash === location.hash) {
    event.preventDefault();
    navigate();
  }
});
$("#language-button").onclick = () => {
  english = !english;
  stored("lang", english ? "en" : "zh");
  strings();
  const next = equivalent(currentPath);
  if (next === currentPath) navigate(false);
  else location.hash = url(next);
};
$("#contrast").onclick = () => {
  const mode = document.documentElement.dataset.mode === "dark" ? "light" : "dark";
  stored("mode", mode);
  setMode(mode);
};
media.addEventListener("change", () => { if (!stored("mode")) setMode(null); });
window.addEventListener("hashchange", () => navigate());
window.addEventListener("scroll", markSection, {passive: true});
strings();
navigate(false);
