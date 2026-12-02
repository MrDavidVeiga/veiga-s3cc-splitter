import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (relativePath) => readFileSync(new URL(relativePath, import.meta.url), "utf8");

test("V2.0.0 is the final application version", () => {
  const npm = JSON.parse(read("../package.json"));
  const lock = JSON.parse(read("../package-lock.json"));
  const tauri = JSON.parse(read("../src-tauri/tauri.conf.json"));
  const cargo = read("../src-tauri/Cargo.toml");
  const cargoLock = read("../../Cargo.lock");
  const html = read("../index.html");
  assert.equal(npm.version, "2.0.0");
  assert.equal(lock.version, "2.0.0");
  assert.equal(lock.packages[""].version, "2.0.0");
  assert.equal(tauri.version, "2.0.0");
  assert.match(cargo, /^version = "2\.0\.0"$/m);
  assert.match(cargoLock, /name = "veiga-s3cc-splitter"\r?\nversion = "2\.0\.0"/);
  assert.match(cargoLock, /name = "sims3-cli"\r?\nversion = "2\.0\.0"/);
  assert.match(cargoLock, /name = "sims3-core"\r?\nversion = "2\.0\.0"/);
  assert.match(cargoLock, /name = "sims3-pack"\r?\nversion = "2\.0\.0"/);
  assert.equal((html.match(/<title>([^<]+)<\/title>/) || [])[1], "Veiga's S3CC Splitter V2.0.0");
  assert.equal(tauri.app.windows[0].title, "Veiga's S3CC Splitter V2.0.0");
});

test("V2.0.0 preserves Splitter, Merger, thumbnails and animated progress", () => {
  const html = read("../index.html");
  const app = read("./app.js");
  const css = read("./winui-splitter.css");
  assert.match(html, /id="splitter-workspace"/);
  assert.match(html, /id="merger-workspace"/);
  assert.match(html, /id="merger-run-btn"/);
  assert.match(app, /function renderMergerSources\(/);
  assert.match(app, /function removeSelectionFromMerged\(/);
  assert.match(app, /thumbBase64/);
  assert.match(app, /noPreviewImage/);
  assert.match(css, /#merger-workspace:not\(\.hidden\):has\(#merger-source-list:empty\)/);
  assert.match(css, /splitter-busy-marquee/);
});

