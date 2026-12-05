// Check the seat fixture's logical region coordinates and disabled state in the generated browser preview.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [preview] = process.argv.slice(2);
assert.ok(preview, 'pass the generated seat_map.html preview');

/** Compare sample seat positions at two sizes and hit-test the visible and scrolled-away seats. */
async function verify(page) {
  for (const width of [480, 240]) {
    await page.setViewportSize({ width, height: 160 });
    await page.goto(pathToFileURL(resolve(preview)).href);
    const result = await page.evaluate(() => {
      const floor = document.querySelector('surface');
      const origin = floor.getBoundingClientRect();
      const buttons = [...floor.querySelectorAll('button')];
      const seats = buttons.map(button => {
        const r = button.getBoundingClientRect();
        return [button.textContent.trim(), button.disabled, r.x - origin.x, r.y - origin.y, r.width, r.height];
      });
      const point = [origin.x + 20, origin.y + 28];
      const initialHit = document.elementFromPoint(...point) === buttons[0];
      floor.parentElement.scrollTop = 80;
      return { seats, initialHit, scrolledAway: document.elementFromPoint(...point) !== buttons[0] };
    });
    assert.deepEqual(result, {
      seats: [['A1', false, 8, 18, 76, 42], ['A2', false, 92, 9, 76, 42],
              ['A3', true, 176, 9, 76, 42], ['A4', false, 260, 18, 76, 42]],
      initialHit: true, scrolledAway: true,
    });
  }
}
await withBrowserPage(verify);
