// Check Chromium's sticky bounds, hit clip, artwork and line-clamp layout at the native fixture offsets.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [preview] = process.argv.slice(2);
assert.ok(preview, 'pass the generated tv_details.html preview');

/** Compare the same window sizes, scroll positions and hit edges exercised by the SDL tests. */
async function verify(page) {
  for (const width of [400, 320]) {
    await page.setViewportSize({width, height:200});
    await page.goto(pathToFileURL(resolve(preview)).href);
    const data = await page.evaluate(() => {
      const main = document.querySelector('main');
      const aside = main.querySelector('aside');
      const art = main.querySelector('img');
      const overview = main.querySelector('.overview');
      const box = el => {const {x,y,width,height}=el.getBoundingClientRect(); return [x,y,width,height];};
      main.scrollTop=100;
      const pinned=box(aside);
      aside.scrollTop=32;
      const hits=[9,72].map(y=>document.elementFromPoint(5,y)?.closest('button')?.textContent.trim() ?? null);
      main.scrollTop=350;
      return {pinned,departing:box(aside)[1],hits,art:box(art).slice(2),fit:getComputedStyle(art).objectFit,
        height:box(overview)[3],clamp:getComputedStyle(overview).webkitLineClamp};
    });
    assert.deepEqual(data,{pinned:[0,8,100,64],departing:-30,hits:['Season 4',null],
      art:[64,48],fit:'cover',height:24,clamp:'2'});
  }
  console.log('Chromium matched the native TV fixture at 400 and 320 px.');
}
await withBrowserPage(verify);
