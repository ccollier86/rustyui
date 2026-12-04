// Compare the browser preview with the wheel, focus and clipping checks in the native Seasons fixture.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [preview] = process.argv.slice(2);
assert.ok(preview, 'pass the compiled season_scroll.html preview');

/** Exercise the bounded season pane with real browser input and read its visible hit edges. */
async function verify(page) {
  await page.setViewportSize({ width: 480, height: 280 });
  await page.goto(pathToFileURL(resolve(preview)).href);
  const seasons = page.locator('#seasons');
  const episode = page.getByRole('button', { name: 'Episode 1' });
  const sibling = await episode.boundingBox();
  const {x, y, height} = await seasons.boundingBox();
  assert.equal(height, 85);
  await page.mouse.move(x + 5, y + 5);
  await page.mouse.wheel(0, 40);
  await page.waitForFunction(() => document.querySelector('#seasons').scrollTop === 40);
  assert.deepEqual(await episode.boundingBox(), sibling);
  assert.equal(await page.locator('main').evaluate(el => el.scrollTop), 0);
  for (let i = 0; i < 4; i++) await page.keyboard.press('Tab');
  const fourth = seasons.getByRole('button', { name: 'Season 4' });
  assert.equal(await fourth.evaluate(el => el === document.activeElement), true);
  const bounds = await fourth.boundingBox();
  assert.equal(bounds.y + bounds.height, y + height);
  assert.equal(await seasons.evaluate(el => el.scrollTop), 51);
  assert.equal(await page.locator('main').evaluate(el => el.scrollTop), 0);
  assert.deepEqual(await episode.boundingBox(), sibling);
  const hits = await page.evaluate(({x, y, height}) => [height - 1, height].map(dy =>
    document.elementFromPoint(x+5, y+dy)?.closest('button')?.textContent ?? null), {x, y, height});
  assert.deepEqual(hits, ['Season 4', null]);
  console.log('Browser matched native wheel (40 px), focus reveal (51 px), stationary sibling/root and half-open hit edge.');
}

await withBrowserPage(verify);
