// Check the browser's natural line count and capped intrinsic action width at native fixture sizes.
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [preview]=process.argv.slice(2);
/** Check ordinary browser layout and pointer and keyboard ownership as the same article text reflows. */
async function verify(page) {
  await page.goto(pathToFileURL(resolve(preview)).href);
  for(const [width,text,lines] of [[300,'A new report',1],[124,'The northern railway',2],[300,'The northern railway',1],[132,'The northern railway',2],[132,'',0]]){
    await page.setViewportSize({width,height:150});
    const result=await page.evaluate(text=>{
      const heading=document.querySelector('h1'),button=document.querySelector('button');
      heading.textContent=text;button.textContent='Read the full article';button.focus();
      const h=heading.getBoundingClientRect(),b=button.getBoundingClientRect();
      return [h.height,b.y,b.width,document.activeElement===button,document.elementFromPoint(b.right-1,b.top+3)===button,document.elementFromPoint(b.right,b.top+3)===button];
    },text);
    assert.deepEqual(result,[16*lines,12+16*lines,88,true,true,false]);
  }
}
await withBrowserPage(verify);
