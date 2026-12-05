// Verify the Chromium content boxes and sampled labels of two unrelated responsive apps.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [weather, shipping] = process.argv.slice(2);

/** Read each label's text, its complete box and the horizontal space available to its line. */
async function labels(page, file, selector, width) {
  await page.setViewportSize({width, height:80});
  await page.goto(pathToFileURL(resolve(file)).href);
  return page.locator(selector).evaluateAll(nodes => nodes.map(node => {
    const box = node.getBoundingClientRect();
    const css = getComputedStyle(node);
    const left = parseFloat(css.paddingLeft);
    return [node.textContent.trim(), box.y, box.width, box.height,
            box.x + left, box.y + parseFloat(css.paddingTop), box.width - left - parseFloat(css.paddingRight)];
  }));
}

/** Check both compiler paths at two widths, including values filled through a keyed component prop. */
async function verify(page) {
  for (const width of [220, 88]) {
    assert.deepEqual(await labels(page, weather, 'p', width), [
      ['Outside −3 °C', 0, width, 24, 7, 3, width - 16],
      ['Station North pier', 24, width, 11, 6, 26, width - 12],
    ]);
    assert.deepEqual(await labels(page, shipping, 'button', width), [
      ['Ship to Porto', 0, width, 24, 7, 4, width - 14],
      ['Ship to Lyon', 24, width, 24, 7, 28, width - 14],
    ]);
  }
}
await withBrowserPage(verify);
