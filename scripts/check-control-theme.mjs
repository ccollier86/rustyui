// Compare the compiled file picker's CSS state, geometry and hit targets in Chromium at two widths.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [preview] = process.argv.slice(2);
assert.ok(preview, 'pass the generated file_picker.html preview');

/** Compare independently selected, focused and disabled rows with native test expectations. */
async function check(page) {
  for (const width of [180, 160]) {
    await page.setViewportSize({width, height:120});
    await page.goto(pathToFileURL(resolve(preview)).href);
    await page.keyboard.press('Tab');
    await page.keyboard.press('Tab');
    const sample = await page.evaluate(() => {
      const [chosen, focused, disabled] = document.querySelectorAll('button');
      const rect = focused.getBoundingClientRect();
      const style = getComputedStyle(focused);
      const pane = focused.parentElement;
      const ringHit = document.elementFromPoint(80,45)?.closest('button');
      pane.scrollTop = 36;
      return {
        focus: focused === document.activeElement && focused.matches(':focus-visible'),
        outline: [style.outlineWidth,style.outlineStyle,style.outlineColor,style.outlineOffset],
        bounds: [rect.x,rect.y,rect.width,rect.height],
        chosen: [getComputedStyle(chosen).borderTopColor,getComputedStyle(chosen.querySelector('span')).color],
        disabled: [disabled.disabled,getComputedStyle(disabled).borderTopColor,getComputedStyle(disabled.querySelector('svg')).color],
        gap: ringHit?.textContent ?? null,
        scrolled: focused.getBoundingClientRect().y,
      };
    });
    assert.deepEqual(sample,{
      focus:true, outline:['2px','solid','rgb(255, 203, 69)','2px'],
      bounds:[18,48,width-36,22], chosen:['rgb(144, 230, 190)','rgb(144, 230, 190)'],
      disabled:[true,'rgb(88, 96, 104)','rgb(128, 136, 144)'], gap:null, scrolled:12,
    });
  }
}
await withBrowserPage(check);
