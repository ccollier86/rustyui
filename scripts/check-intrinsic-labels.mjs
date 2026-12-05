// Compare the responsive identity row with Chromium's own text advances at two viewport widths.
import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {withBrowserPage} from './browser-fixture.mjs';

/** Read each label's painted box and its unwrapped font advance after a model change. */
function measureIdentity(values) {
  const ctx = document.createElement('canvas').getContext('2d');
  return ['serial', 'title', 'badge'].map((id, index) => {
    const node = document.getElementById(id);
    node.textContent = values[index];
    return node;
  }).map(node => {
    ctx.font = getComputedStyle(node).font;
    const {left, right, width} = node.getBoundingClientRect();
    return {left, right, width, natural: ctx.measureText(node.textContent).width};
  });
}

/** Check natural neighboring labels and the constrained title after updates at wide and narrow widths. */
async function verify(page) {
  await page.goto(pathToFileURL(resolve(process.argv[2])).href);
  for (const width of [220, 360]) {
    await page.setViewportSize({width, height: 64});
    for (const values of [['D1', 'Pump', 'OK'], ['DEV-492', 'W'.repeat(40), 'Online'], ['', '', 'Idle']]) {
      const [serial, title, badge] = await page.evaluate(measureIdentity, values);
      for (const label of [serial, badge]) assert.ok(Math.abs(label.width - label.natural) <= 1);
      assert.equal(title.left, serial.right + 6);
      assert.equal(badge.left, title.right + 6);
      assert.ok(badge.right <= width - 8);
      if (values[1].length > 10) {
        assert.ok(title.width < title.natural);
        assert.equal(badge.right, width - 8);
      } else {
        assert.ok(Math.abs(title.width - title.natural) <= 1);
      }
    }
  }
}
await withBrowserPage(verify);
