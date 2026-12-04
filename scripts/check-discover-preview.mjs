// Verify the authored catalog's sampled nested controls and overflow in a real Chromium document.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [preview] = process.argv.slice(2);
assert.ok(preview, 'pass the generated discover.html preview');

/** Check the sampled model and move one shelf while its sibling keeps its position. */
async function verify(page) {
  for (const width of [240, 300]) {
    await page.setViewportSize({width, height: 360});
    await page.goto(pathToFileURL(resolve(preview)).href);
    const result = await page.evaluate(() => {
      const cards = [...document.querySelectorAll('button')];
      const [first, second, favorite] = cards;
      const shelf = first.parentElement;
      const start = favorite.getBoundingClientRect().x;
      shelf.scrollLeft = 20;
      return {
        names: cards.map(card => card.textContent.trim()),
        selected: first.getAttribute('aria-selected'), disabled: second.disabled,
        progress: first.querySelector('[data-fill]').getBoundingClientRect().width,
        scroll: shelf.scrollLeft, first: first.getBoundingClientRect().x,
        siblingMovement: favorite.getBoundingClientRect().x - start,
        query: document.querySelector('[type=search]').value,
        seek: document.querySelector('[type=range]').value,
        emptyHidden: document.querySelector('[data-if=empty]').hidden,
      };
    });
    assert.deepEqual(result, { names:['Northern Lights','Southbound','Northern Lights'],
      selected:'true', disabled:true, progress:64, scroll:20, first:-20, siblingMovement:0,
      query:'', seek:'45', emptyHidden:true });
  }
}
await withBrowserPage(verify);
