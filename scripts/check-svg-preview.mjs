// Compare browser rasterization of the authored SVG to corresponding SDL framebuffer captures.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { withBrowserPage } from './browser-fixture.mjs';

const [folder,toolbar,compass] = process.argv.slice(2);
const {PNG} = createRequire(import.meta.url)(join(resolve(folder),'node_modules/pngjs'));

/** Compare icon-only crops in device pixels, allowing for subpixel differences between rasterizers. */
async function compare(page, name, [x,y,width,height], density) {
  const expected = PNG.sync.read(await page.screenshot());
  const actual = await readFile(join(folder, name+'.rgb'));
  assert.equal(expected.width,96*density);
  assert.equal(actual.length,expected.width*expected.height*3);
  let sum=0, different=0, pixels=0;
  for(let j=y*density;j<(y+height)*density;j++) {
    for(let i=x*density;i<(x+width)*density;i++){
      const offset=j*expected.width+i;
      let max=0;
      for(let c=0;c<3;c++){
        const d=Math.abs(actual[3*offset+c]-expected.data[4*offset+c]);
        sum+=d; max=Math.max(max,d);
      }
      different+=Number(max>48);pixels++;
    }
  }
  const mean=sum/(3*pixels), outliers=different/pixels;
  console.log(name, 'mean channel error',mean.toFixed(2),'fraction over 48',outliers.toFixed(3));
  assert.ok(mean<5 && outliers<0.05, name+' differs from Chromium');
}

/** Check the same ink and geometry at rest, after scrolling, and at both device densities. */
async function verify(page){
  await page.setViewportSize({width:96,height:64});
  await page.goto(pathToFileURL(resolve(toolbar)).href);
  await compare(page,'search',[0,8,24,30],1);
  await page.locator('section').evaluate(el=>{el.scrollTop=14;});
  await compare(page,'search-scrolled',[0,6,24,34],1);
  for(const density of [1,2]){
    const preview=await page.context().browser().newPage({viewport:{width:96,height:64},deviceScaleFactor:density});
    try{
      await preview.goto(pathToFileURL(resolve(compass)).href);
      await compare(preview,'compass-'+density,[0,0,48,48],density);
      await compare(preview,'compass-'+density,[48,0,24,24],density);
      await compare(preview,'compass-'+density,[72,0,24,24],density);
    }finally{await preview.close();}
  }
}
await withBrowserPage(verify);
