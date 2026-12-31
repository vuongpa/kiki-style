const root = document.documentElement;
const side = document.querySelector(".side");
const main = document.querySelector("main");
const toc = document.querySelector(".toc");
const themeButton = document.querySelector(".theme-button");
const menuButton = document.querySelector(".menu-button");

window.kikiDark = root.dataset.theme === "dark";
window.kikiModule = WebAssembly.compileStreaming(fetch("pkg/kiki_gallery_bg.wasm"));
window.kikiFonts = Promise.all(
  ["fonts/IBMPlexSans-Regular.ttf", "fonts/IBMPlexSans-SemiBold.ttf", "fonts/MesloWide105-Regular.ttf"].map(async (url) => (await fetch(url)).arrayBuffer()),
);

const data = await (await fetch("data.json")).json();
const pages = new Map(data.groups.flatMap((group) => group.pages.map((page) => [page.id, page])));
let current = null;
let spy = null;

function element(tag, attributes = {}, ...children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) node.setAttribute(name, value);
  node.append(...children);
  return node;
}

function codeBlock(highlighted) {
  const code = element("code");
  code.innerHTML = highlighted;
  return element("pre", {}, code);
}

function demoCard(page, demo) {
  const name = demo.id.split("/")[1];
  const query = new URLSearchParams({ demo: demo.id, h: demo.height, theme: window.kikiDark ? "dark" : "light" });
  if (demo.scroll) query.set("scroll", "1");
  const frame = element("iframe", { src: `demo.html?${query}`, title: `${page.title}: ${demo.title}`, loading: "lazy" });
  frame.style.height = `${demo.height}px`;
  const source = codeBlock(demo.html);
  source.hidden = true;
  const show = element("button", { type: "button", class: "text", "aria-expanded": "false" }, "Show code");
  show.addEventListener("click", () => {
    source.hidden = !source.hidden;
    show.textContent = source.hidden ? "Show code" : "Hide code";
    show.setAttribute("aria-expanded", String(!source.hidden));
  });
  const copy = element("button", { type: "button", class: "text" }, "Copy code");
  copy.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(demo.code);
      copy.textContent = "Copied";
    } catch {
      copy.textContent = "Copy failed";
    }
    setTimeout(() => (copy.textContent = "Copy code"), 1600);
  });
  return element(
    "section",
    { class: "demo", id: `at-${name}` },
    frame,
    element(
      "div",
      { class: "about" },
      element("h3", {}, element("a", { href: `#/${page.id}/${name}` }, demo.title)),
      element("p", {}, demo.description),
    ),
    element("div", { class: "actions" }, element("span", {}, `gallery/demos/${demo.id}.rs`), show, copy),
    source,
  );
}

function apiTable(entry) {
  const rows = entry.rows.map(([name, type, text]) => {
    if (!name && !type) return element("tr", {}, element("td", { colspan: "3" }, text));
    return element(
      "tr",
      {},
      element("td", {}, name ? element("code", {}, name) : ""),
      element("td", {}, type ? element("code", {}, type) : ""),
      element("td", {}, text),
    );
  });
  return [element("h3", {}, element("code", {}, entry.title)), element("div", { class: "table" }, element("table", {}, element("tbody", {}, ...rows)))];
}

function render(page) {
  const parts = [element("h1", {}, page.title), element("p", { class: "summary" }, page.summary)];
  const anchors = [];
  const heading = (anchor, text) => {
    anchors.push([anchor, text]);
    return element("h2", { id: `at-${anchor}` }, text);
  };
  (page.sections || []).forEach((section, index) => {
    parts.push(heading(`section-${index}`, section.title));
    for (const text of section.paragraphs || []) parts.push(element("p", {}, text));
    if (section.list) parts.push(element("ul", {}, ...section.list.map((text) => element("li", {}, text))));
    if (section.html) parts.push(codeBlock(section.html));
  });
  if (page.when) {
    parts.push(heading("when", "When to use"), element("ul", {}, ...page.when.map((text) => element("li", {}, text))));
  }
  if (page.demos) {
    parts.push(heading("examples", "Examples"));
    for (const demo of page.demos) {
      parts.push(demoCard(page, demo));
      anchors.push([demo.id.split("/")[1], demo.title, true]);
    }
  }
  if (page.api) parts.push(heading("api", "API"), ...page.api.flatMap(apiTable));
  main.replaceChildren(...parts);
  toc.replaceChildren(
    ...anchors.map(([anchor, text, nested]) =>
      element("a", { href: `#/${page.id}/${anchor}`, "data-anchor": anchor, class: nested ? "nested" : "" }, text),
    ),
  );
  document.title = `${page.title} - KiKi UI`;
  for (const link of side.querySelectorAll("a")) {
    link.toggleAttribute("aria-current", link.dataset.page === page.id);
  }
  spy?.disconnect();
  spy = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        const anchor = entry.target.id.slice(3);
        for (const link of toc.children) link.classList.toggle("here", link.dataset.anchor === anchor);
      }
    },
    { rootMargin: "-60px 0px -65% 0px" },
  );
  for (const node of main.querySelectorAll("[id^='at-']")) spy.observe(node);
}

function route() {
  const [, id, anchor] = location.hash.split("/");
  const page = pages.get(id) || pages.get("introduction");
  if (current !== page.id) {
    current = page.id;
    render(page);
    window.scrollTo(0, 0);
  }
  if (anchor) document.getElementById(`at-${anchor}`)?.scrollIntoView();
  drawer(false);
}

function drawer(open) {
  document.body.classList.toggle("drawer-open", open);
  menuButton.setAttribute("aria-expanded", String(open));
}

function paintTheme() {
  themeButton.textContent = window.kikiDark ? "Light" : "Dark";
  themeButton.setAttribute("aria-label", window.kikiDark ? "Switch to light theme" : "Switch to dark theme");
}

themeButton.addEventListener("click", () => {
  window.kikiDark = !window.kikiDark;
  root.dataset.theme = window.kikiDark ? "dark" : "light";
  localStorage.setItem("kiki-theme", root.dataset.theme);
  paintTheme();
  for (const frame of main.querySelectorAll("iframe")) frame.contentWindow?.kikiSetTheme?.(window.kikiDark);
});

menuButton.addEventListener("click", () => drawer(!document.body.classList.contains("drawer-open")));
main.addEventListener("click", () => drawer(false));
addEventListener("keydown", (event) => {
  if (event.key === "Escape") drawer(false);
});

for (const group of data.groups) {
  side.append(element("h2", {}, group.title));
  for (const page of group.pages) {
    const title = page.id === "introduction" ? "Introduction" : page.title;
    side.append(element("a", { href: `#/${page.id}`, "data-page": page.id }, title));
  }
}

addEventListener("hashchange", route);
paintTheme();
route();
