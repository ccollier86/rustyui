// Run a browser check in an owned scratch directory and release its profile and processes.
import { execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { existsSync } from 'node:fs';
import { lstat, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

/** Open a Chromium page in project scratch, run the supplied check, and clean up on every exit. */
export async function withBrowserPage(check) {
  const managed = existsSync(new URL('../.project-storage.toml', import.meta.url));
  const parent = managed
    ? execFileSync('python3', [fileURLToPath(new URL('./managed_path.py', import.meta.url)), 'scratch'], { encoding: 'utf8' }).trim()
    : tmpdir();
  await mkdir(parent, { recursive: true });
  const folder = await mkdtemp(join(parent, 'layout-compare-'));
  const owner = randomUUID();
  const marker = join(folder, '.rustyui-owner');
  const previous = process.env.TMPDIR;
  let browser;
  try {
    await writeFile(marker, owner, { flag: 'wx' });
    process.env.TMPDIR = folder;
    const { chromium } = createRequire(import.meta.url)(process.env.RUSTYUI_PLAYWRIGHT || 'playwright');
    browser = await chromium.launch({ executablePath: process.env.RUSTYUI_CHROMIUM });
    await check(await browser.newPage());
  } finally {
    try {
      await browser?.close();
    } finally {
      if (previous === undefined) delete process.env.TMPDIR;
      else process.env.TMPDIR = previous;
      if (!(await lstat(folder)).isSymbolicLink() && await readFile(marker, 'utf8') === owner) {
        await rm(folder, { recursive: true });
      }
    }
  }
}
