import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const html = readFileSync(new URL("../index.html", import.meta.url), "utf8");
const css = readFileSync(new URL("./winui-splitter.css", import.meta.url), "utf8");
const strictCss = readFileSync(new URL("./winui3-strict.css", import.meta.url), "utf8");
const source = readFileSync(new URL("./app.js", import.meta.url), "utf8");

test("List-only actions appear below the CC list, not below the preview", () => {
  const results = html.slice(html.indexOf('id="results-state"'));
  const grid = results.indexOf('class="results-grid"');
  const column = results.indexOf('class="results-list-column"');
  const list = results.indexOf('id="resource-list"');
  const footer = results.indexOf('class="footer-actions results-footer-actions');
  const preview = results.indexOf('class="preview-card"');
  assert.ok(grid >= 0 && column > grid && list > column && footer > list && preview > footer);
  const listColumnEnd = results.indexOf("</div>", footer);
  assert.ok(listColumnEnd > footer && results.slice(footer, listColumnEnd).includes('id="export-btn"'));
  for (const id of ["export-btn", "remove-merged-btn", "clear-btn"]) {
    const matches = [...results.matchAll(new RegExp('id="' + id + '"', "g"))];
    assert.equal(matches.length, 1, id);
    assert.ok(matches[0].index > footer && matches[0].index < preview, id);
    assert.ok(source.includes('"#' + id + '"'), "existing event binding " + id);
  }
  if (html.includes('id="restore-manifest-btn"')) {
    const undo = results.indexOf('id="restore-manifest-btn"');
    assert.ok(undo > footer && undo < preview);
    assert.ok(source.includes('"#restore-manifest-btn"'));
  }
});

test("Sidebar runs to the window bottom, social row pinned there", () => {
  // No JS shrinking after load. The sidebar top aligns with the inner
  // list box; its bottom runs to the window bottom (Manager pattern),
  // so the social divider/icons sit at the very bottom, beside the
  // footer buttons, fixed before/after loading in both modes.
  assert.ok(!source.includes("syncSidebarHeight"));
  assert.ok(strictCss.includes("--sidebar-list-top-offset: calc(clamp(18px, 1.5vw, 26px) + 104px)"));
  assert.ok(strictCss.includes(":has(#merger-workspace:not(.hidden))"));
  assert.ok(strictCss.includes("calc(clamp(18px, 1.5vw, 26px) + 54.6px)"));
  assert.ok(strictCss.includes("height: calc(100% - var(--sidebar-list-top-offset)) !important"));
  assert.ok(strictCss.includes("transform: translateY(calc(-1 * var(--sidebar-list-top-offset)))"));
  assert.ok(strictCss.includes("margin-top: auto !important"));
  // Footer never widens under the preview/sidebar.
  assert.ok(!strictCss.includes("calc(100% + clamp(185px"));
  assert.ok(!strictCss.includes("data-window-maximized"));
  assert.ok(!strictCss.includes('"footer footer"'));
  assert.ok(!html.includes('id="results-footer-actions"'));
});

test("Filter and search share a row with selection controls above preview", () => {
  const results = html.slice(html.indexOf('id="results-state"'));
  const actions = results.indexOf('class="results-actions"');
  const grid = results.indexOf('class="results-grid"');
  for (const id of [
    "content-filter-toggle-btn","search-input","select-all-btn","select-none-btn"
  ]) {
    const match = results.indexOf('id="' + id + '"');
    assert.ok(match > actions && match < grid, id);
    assert.equal([...html.matchAll(new RegExp('id="' + id + '"',"g"))].length, 1, id);
    assert.ok(source.includes('"#' + id + '"'), "existing event binding " + id);
  }
  assert.match(css,/\.results-selection-controls\s*\{[\s\S]*?grid-column:2/);
  assert.match(css,/\.results-selection-controls > button,[\s\S]*?\.results-search-input\s*\{[\s\S]*?height:36px/);
  assert.match(css,/\.results-footer-actions\s*\{[\s\S]*?grid-template-columns:repeat\(4/);
});

test("Social pinned Manager-style, preview bottom = list bottom, Remove label short", () => {
  // Manager sidebar padding-bottom 14px, social margin-top:auto.
  assert.ok(strictCss.includes("padding-bottom: 14px !important"));
  // Preview stops at the list-card bottom (43px footer row below it).
  assert.ok(strictCss.includes("height: calc(100% - 43px) !important"));
  // Short visible label in every language, full text stays as tooltip/aria.
  for (const short of ['removeMergedShort: "Remove"', 'removeMergedShort: "Remover"', 'removeMergedShort: "Eliminar"'])
    assert.ok(source.includes(short), short);
  for (const full of ['removeFromMerged: "Remove from Merged"', 'removeFromMerged: "Remover do Mesclado"', 'removeFromMerged: "Eliminar del Fusionado"'])
    assert.ok(source.includes(full), full);
  assert.ok(source.includes('el.removeMergedBtn.title = removalLabel'));
  assert.ok(html.includes('title="Remove from Merged"'));
  // Version marker above the social divider, Manager .build-id pattern.
  assert.ok(html.includes('<span id="build-id" class="build-id"'));
  assert.ok(html.includes('>V2.0.1</span>'));
  assert.ok(strictCss.includes("font: 400 11px/14px var(--fluent-body-font)"));
});

test("Footer buttons share equal columns", () => {
  assert.ok(strictCss.includes("grid-template-columns: repeat(auto-fit, minmax(0, 1fr)) !important"));
});

test("Category column and list spacing match the Packer (David, 2026-12-13)", () => {
  const fluentParity = readFileSync(new URL("./winui-fluent-parity.css", import.meta.url), "utf8");
  // Plain right-aligned category text, no pill.
  assert.ok(source.includes('pill.className = "resource-category"'));
  assert.ok(!source.includes('pill.className = "type-pill"'));
  assert.match(fluentParity, /\.resource-category \{[^}]*text-align: right;[^}]*color: var\(--muted\);[^}]*font-size: \.78rem;[^}]*font-weight: 400;[^}]*background: transparent;/s);
  // Packer spacing: 72px rows + 10px gap = 82px virtual pitch.
  assert.ok(source.includes("const rowHeight = 82;"));
  assert.ok(source.includes("row.style.top = `${index * rowHeight}px`;"));
  assert.ok(source.includes("row.style.height = `${rowHeight - 10}px`;"));
});

function fluentParityCss() {
  return readFileSync(new URL("./winui-fluent-parity.css", import.meta.url), "utf8");
}

test("Progress message sits at the start of the topline, like the Packer (David, 2026-12-13)", () => {
  const html = readFileSync(new URL("../index.html", import.meta.url), "utf8");
  // No state-subtitle class: its old centred empty-state rule
  // (width:100%; text-align:center) pushed the message to the middle.
  assert.ok(html.includes('<span id="busy-message" class="operation-progress-text"'));
  assert.match(fluentParityCss(), /\.operation-progress-text \{[^}]*font-size: \.72rem !important;[^}]*font-weight: 700 !important;[^}]*text-align: left !important;/s);
});
