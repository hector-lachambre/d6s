import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { resolve, sep } from 'node:path';
import test from 'node:test';
import { chromium } from 'playwright-core';

const base = (process.env.NEXT_PUBLIC_BASE_PATH || '') + '/';
const root = resolve('out');
const url = 'http://127.0.0.1' + base;

test('the exported App Router navigates without a server or a document reload', async t => {
  const browser = await chromium.launch({ channel: 'chrome' });
  t.after(() => browser.close());
  const page = await browser.newPage({ reducedMotion: 'reduce' });
  page.setDefaultTimeout(8000);
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', message => { if (message.type() === 'error') errors.push(message.text()); });

  // Serve exactly the exported files. A missing route must not fall back to the homepage.
  await page.route('http://127.0.0.1/**', async route => {
    const { pathname } = new URL(route.request().url());
    const path = resolve(root, decodeURIComponent(pathname.slice(base.length)), pathname.endsWith('/') ? 'index.html' : '');
    if (!pathname.startsWith(base) || !path.startsWith(root + sep) || !existsSync(path)) {
      errors.push(pathname);
      return route.fulfill({ status: 404 });
    }
    await route.fulfill({ path });
  });

  await page.goto(url);
  const frames = page.locator('#filmstrip button');
  await frames.first().waitFor({ state: 'attached' });
  await page.evaluate(() => { window.initialDocument = true; });
  assert.equal(await frames.count(), 9);
  assert.ok(await page.locator('#demo .diagram-viewport:first-child').isVisible());
  const settings = page.getByLabel('Playback settings and layout scoring');
  await settings.click();
  await page.selectOption('#film-order', 'search');
  assert.ok(await page.locator('#film-order').isHidden());
  assert.ok(await settings.evaluate(button => button === document.activeElement));
  assert.equal(await page.textContent('#layout-count'), '275');
  await page.click('#next-layout');
  assert.equal(await page.textContent('#layout-number'), '002');
  await page.click('#show-code');
  await page.waitForSelector('#source-dialog[open]');
  assert.ok(await page.locator('#source .comment').count() > 0);
  await page.keyboard.press('Escape');
  await page.click('#enlarge');
  await page.waitForSelector('#expanded[open] #drawing');
  await page.keyboard.press('Escape');
  await page.waitForSelector('#demo #drawing');

  await page.click('header nav a[href$="/docs/"]');
  await page.waitForSelector('#content h1');
  await page.click('#sections a[href$="/docs/llms/"]');
  await page.waitForSelector('#reference-files');
  assert.match(await page.textContent('.prompt code'), /^Write a d6s architecture diagram/);
  assert.ok(await page.locator('#content .snippet .comment').count() > 0);
  assert.ok(await page.locator('#content a[href$="/llms.txt"]').isVisible());
  await page.click('#sections a[href$="/docs/cli/"]');
  await page.click('aside a[href$="#check-diagrams-in-ci"]');
  await page.waitForURL(url + 'docs/cli/#check-diagrams-in-ci');
  await page.click('.pagination a:last-child');
  await page.waitForURL(url + 'docs/language/');
  await page.goBack();
  await page.waitForURL(url + 'docs/cli/#check-diagrams-in-ci');
  await page.waitForSelector('#check-diagrams-in-ci');
  await page.keyboard.press('Control+k');
  await page.fill('#finder input', 'funnel');
  await page.click('#results a[href$="/docs/kinds/pyramid/#funnel"]');
  await page.waitForSelector('#funnel');
  assert.equal(page.url(), url + 'docs/kinds/pyramid/#funnel');
  assert.equal(await page.textContent('#sections a[aria-current]'), 'Pyramid and funnel');
  await page.goBack();
  await page.waitForSelector('#check-diagrams-in-ci');
  await page.goForward();
  await page.waitForSelector('#funnel');
  await page.click('header a[aria-label="d6s home"]');
  await frames.first().waitFor({ state: 'attached' });
  assert.equal(await frames.count(), 9);
  assert.ok(await page.evaluate(() => window.initialDocument));

  await page.click('#enlarge');
  await page.waitForSelector('#expanded[open] #drawing');
  await page.goBack();
  await page.waitForSelector('#funnel');
  await page.goForward();
  await page.waitForSelector('#demo #drawing');
  assert.equal(await frames.count(), 9);
  await page.fill('#find-kind', 'classes');
  await page.press('#find-kind', 'Enter');
  await page.click('#raw');
  assert.match(await page.textContent('#example-code'), /# origin: Point/);
  assert.equal(await page.locator('#example-code .keyword').filter({ hasText: /^origin$/ }).count(), 1);
  await page.fill('#find-kind', 'funnel');
  await page.press('#find-kind', 'Enter');
  assert.equal(await page.textContent('#filename'), 'registration-funnel.d6s');
  await page.click('#reference');
  await page.waitForSelector('#funnel');
  await page.reload();
  await page.waitForSelector('#funnel');
  assert.equal(page.url(), url + 'docs/kinds/pyramid/#funnel');
  assert.deepEqual(errors, []);
});
