import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const html = readFileSync(new URL("../index.html", import.meta.url), "utf8");
const css = readFileSync(new URL("./winui-splitter.css", import.meta.url), "utf8");
const strictCss = readFileSync(new URL("./winui3-strict.css", import.meta.url), "utf8");
const source = readFileSync(new URL("./app.js", import.meta.url), "utf8");

test("Footer actions are a layout grid row below sidebar + list, list only when maximized", () => {
  // Footers live in main.layout (after the right panel), not inside the
  // list column widened past it over the preview/sidebar.
  const layout = html.slice(html.indexOf('class="layout"'));
  const rightPanelEnd = layout.indexOf('id="results-footer-actions"');
  const mergerFooter = layout.indexOf('id="merger-footer-actions"');
  assert.ok(rightPanelEnd > layout.indexOf('id="merger-workspace"'));
  assert.ok(mergerFooter > rightPanelEnd);
  for (const id of ["export-btn", "remove-merged-btn", "restore-manifest-btn", "clear-btn", "merger-run-btn", "merger-clear-btn"]) {
    const matches = [...html.matchAll(new RegExp('id="' + id + '"', "g"))];
    assert.equal(matches.length, 1, id);
    assert.ok(source.includes('"#' + id + '"'), "existing event binding " + id);
  }
  assert.ok(strictCss.includes('"sidebar content"'));
  assert.ok(strictCss.includes('"footer footer"'));
  assert.ok(strictCss.includes('[data-window-maximized="true"]'));
  assert.ok(strictCss.includes('"sidebar footer"'));
  assert.ok(!strictCss.includes("calc(100% + clamp(185px"));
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
