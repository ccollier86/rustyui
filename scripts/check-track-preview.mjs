// Verify browser layout, independent row disclosures and kit controls in the track browser previews.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [catalog, album] = process.argv.slice(2);
assert.ok(catalog && album, 'pass the compiled catalog.html and album.html previews');

/** Compare the preview's native-fixture row geometry and exercise its pointer and keyboard controls. */
async function verify(page) {
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.setViewportSize({ width: 820, height: 560 });
  await page.goto(pathToFileURL(resolve(catalog)).href);
  const rows = page.locator('article');
  assert.equal(await rows.count(), 3);
  for (let i = 0; i < 3; i++) {
    const rect = await rows.nth(i).boundingBox();
    assert.equal(rect.y, 100 + 82 * i);
    assert.equal(rect.height, 82);
  }
  const details = rows.nth(1).getByRole('button', { name: 'Details' });
  const note = rows.nth(1).locator('p').last();
  assert.equal(await note.isVisible(), false);
  await details.click();
  assert.equal(await note.isVisible(), true);
  assert.equal(await rows.first().locator('p').last().isVisible(), false);
  await details.press('Space');
  assert.equal(await note.isVisible(), false);
  assert.equal(await rows.first().locator('svg rect').count(), 5);

  await page.goto(pathToFileURL(resolve(album)).href);
  const next = page.getByRole('button', { name: 'Next album' });
  assert.equal(await next.count(), 0);
  await page.getByRole('button', { name: 'Album actions' }).click();
  assert.equal(await next.count(), 1);
  assert.deepEqual(errors, []);
  console.log('Track Browser preview geometry, row flags, keyboard activation, icon and menu passed.');
}
await withBrowserPage(verify);
