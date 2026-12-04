// Compare generated native Cue Library hit and paint rectangles with Chromium at fractional widths and track boundaries.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { lstat, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { randomUUID } from 'node:crypto';
import { fileURLToPath, pathToFileURL } from 'node:url';

const sizes = [
  [375, 800], [486, 700], [509, 730], [510, 620], [511, 750], [680, 720], [742, 600],
  [743, 620], [744, 530], [745, 900], [821, 540], [960, 560], [1103, 640], [1517, 901],
];

/** Run the shipped native sizing function and compare every named region with the preview at one size. */
async function compare(page, binary, width, height, count, scroll = 0) {
  await page.setViewportSize({ width, height });
  if (count !== undefined) {
    const moved = await page.locator('main').evaluate((el, pixels) => {
      el.scrollTop = pixels;
      return el.scrollTop;
    }, scroll);
    if (scroll > 0) assert.ok(moved > 0, 'fixture must overflow its viewport');
  }
  const selector = count === undefined ? 'main[id], main [id]' : 'main button';
  const browserRects = await page.locator(selector).evaluateAll(elements =>
    Object.fromEntries(elements.map(element => {
      const { x, y, width, height } = element.getBoundingClientRect();
      const key = element.dataset.previewKey;
      const name = key ? `row-${key}` : element.id || element.dataset.action;
      return [name, [x, y, width, height]];
    }))
  );
  const args = ['--layout', String(width), String(height)];
  if (count !== undefined) args.push(String(count), String(scroll));
  const native = execFileSync(binary, args, { encoding: 'utf8' });
  const rows = native.trim().split('\n').map(line => line.split(' '));
  assert.deepEqual(rows.map(([id]) => id).sort(), Object.keys(browserRects).sort());
  assert.ok(rows.length > 0, 'the fixture must contain named regions');
  let worst = 0;
  for (const [id, ...values] of rows) {
    assert.equal(values.length, 4);
    const error = Math.max(...values.map((value, i) => Math.abs(Number(value) - browserRects[id][i])));
    assert.ok(error <= 1, `${width}×${height} #${id}: native ${values} browser ${browserRects[id]} (${error}px)`);
    worst = Math.max(worst, error);
  }
  return { count: rows.length, worst };
}

/** Adjust the reference collection using the same authored DOM row and stable keys as the native probe. */
async function seedRows(page, count) {
  await page.reload();
  await page.locator('[data-preview-key]').evaluateAll((rows, count) => {
    const prototype = rows[0];
    const parent = prototype.parentElement;
    rows.forEach(row => row.remove());
    for (let i = 1; i <= count; i++) {
      const row = prototype.cloneNode(true);
      row.dataset.previewKey = String(i);
      parent.appendChild(row);
    }
  }, count);
}

/** Run all sizes in one browser, then release its process and the uniquely owned temporary profile directory. */
async function main() {
  const [html, binary] = process.argv.slice(2);
  assert.ok(html && binary, 'usage: node scripts/check-responsive.mjs COMPILED.html NATIVE_EXECUTABLE');
  const managed = existsSync(new URL('../.project-storage.toml', import.meta.url));
  const parent = managed
    ? execFileSync('python3', [fileURLToPath(new URL('./managed_path.py', import.meta.url)), 'scratch'], { encoding: 'utf8' }).trim()
    : tmpdir();
  await mkdir(parent, { recursive: true });
  const folder = await mkdtemp(join(parent, 'layout-compare-'));
  const owner = randomUUID();
  const marker = join(folder, '.rustyui-owner');
  await writeFile(marker, owner, { flag: 'wx' });
  let browser;
  try {
    process.env.TMPDIR = folder;
    const require = createRequire(import.meta.url);
    const { chromium } = require(process.env.RUSTYUI_PLAYWRIGHT || 'playwright');
    browser = await chromium.launch({ executablePath: process.env.RUSTYUI_CHROMIUM });
    const page = await browser.newPage();
    await page.goto(pathToFileURL(resolve(html)).href);
    let rectangles = 0;
    let worst = 0;
    const counts = await page.locator('[data-preview-key]').count() ? [0, 1, 3, 5] : [undefined];
    for (const count of counts) {
      if (count !== undefined) await seedRows(page, count);
      for (const [width, height] of sizes) {
        const result = await compare(page, resolve(binary), width, height, count);
        rectangles += result.count;
        worst = Math.max(worst, result.worst);
      }
    }
    if (counts[0] !== undefined) {
      await seedRows(page, 30);
      for (const [width, height] of [[375, 320], [840, 440]]) {
        for (const pixels of [85, 100000]) {
          const result = await compare(page, resolve(binary), width, height, 30, pixels);
          rectangles += result.count;
          worst = Math.max(worst, result.worst);
        }
      }
    }
    console.log(`${rectangles} matching rectangles across ${sizes.length} base sizes${counts[0] === undefined ? '' : ' and two scroll viewports'}, maximum error ${worst} CSS px`);
  } finally {
    try {
      await browser?.close();
    } finally {
      if (!(await lstat(folder)).isSymbolicLink() && await readFile(marker, 'utf8') === owner) {
        await rm(folder, { recursive: true });
      }
    }
  }
}

await main();
