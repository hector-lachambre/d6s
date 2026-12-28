import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { resolve, sep } from 'node:path';
import test, { type TestContext } from 'node:test';
import { chromium, type Page } from 'playwright-core';

const base = (process.env.NEXT_PUBLIC_BASE_PATH || '') + '/';
const root = resolve('out');
const url = 'http://127.0.0.1' + base;

async function openBrowser(t: TestContext, reducedMotion: 'reduce' | 'no-preference' = 'reduce') {
  const browser = await chromium.launch({ channel: 'chrome' });
  t.after(() => browser.close());
  const page = await browser.newPage({ reducedMotion });
  page.setDefaultTimeout(8000);
  const errors: string[] = [];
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

  return { page, errors };
}

test('the homepage contours scroll with the content and resize when a section expands', async t => {
  const { page, errors } = await openBrowser(t);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(url);
  await page.locator('#example').evaluate(image => (image as HTMLImageElement).decode());
  const landing = page.locator('.landing');
  const contours = page.locator('canvas.contours').first();
  const waitForDrawing = (minimum: number) => page.waitForFunction(height => {
    return document.querySelector<HTMLCanvasElement>('canvas.contours')!.height > height;
  }, minimum);
  await waitForDrawing(page.viewportSize()!.height);
  assert.deepEqual(await contours.boundingBox(), await landing.boundingBox());

  await page.locator('footer').scrollIntoViewIfNeeded();
  const scrolled = await contours.boundingBox();
  assert.ok(scrolled && scrolled.y < 0);
  assert.deepEqual(scrolled, await landing.boundingBox());

  const before = await contours.evaluate((canvas: HTMLCanvasElement) => canvas.height);
  await page.getByText('Install with Cargo', { exact: true }).click();
  await waitForDrawing(before);
  assert.deepEqual(await contours.boundingBox(), await landing.boundingBox());
  assert.deepEqual(errors, []);
});

test('the exported App Router navigates without a server or a document reload', async t => {
  const { page, errors } = await openBrowser(t);
  await page.goto(url);
  const frames = page.locator('#filmstrip button');
  await frames.first().waitFor({ state: 'attached' });
  await page.evaluate(() => { document.documentElement.dataset.initialDocument = 'true'; });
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
  assert.equal(await page.locator('.topography').count(), 0);
  await page.click('#sections a[href$="/docs/llms/"]');
  await page.waitForSelector('#reference-files');
  assert.match(await page.innerText('.prompt code'), /^Write a d6s architecture diagram/);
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
  assert.ok(await page.evaluate(() => document.documentElement.dataset.initialDocument === 'true'));

  await page.click('#enlarge');
  await page.waitForSelector('#expanded[open] #drawing');
  await page.goBack();
  await page.waitForSelector('#funnel');
  await page.goForward();
  await page.waitForSelector('#demo #drawing');
  assert.equal(await frames.count(), 9);
  const gallery = page.locator('#examples');
  assert.equal(await gallery.locator('#example').getAttribute('src'), base + 'examples/dark/gitflow.svg');
  await gallery.getByRole('button', { name: 'Light theme' }).click();
  assert.equal(await gallery.locator('#export').getAttribute('href'), base + 'examples/gitflow.svg');
  await page.fill('#find-kind', 'classes');
  await page.press('#find-kind', 'Enter');
  await page.click('#raw');
  assert.match(await page.innerText('#example-code'), /# origin: Point/);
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

test('a diagram moves into the editor before the compiler loads, without replacing drafts', async t => {
  const { page, errors } = await openBrowser(t, 'no-preference');
  const compiler = Promise.withResolvers<void>();
  await page.route('**/compiler/d6s_bg.wasm', async route => {
    await compiler.promise;
    await route.fallback();
  });
  await page.goto(url);
  await page.waitForSelector('#filmstrip button', { state: 'attached' });
  await page.evaluate(() => {
    document.addEventListener('animationstart', event => {
      if (event.animationName !== 'redraw') return;
      const root = document.documentElement;
      root.dataset.transfer = event.pseudoElement;
      root.dataset.backdrop = getComputedStyle(root).backgroundColor;
    });
  });
  await page.locator('.intro .primary').click();
  await page.waitForSelector('html[data-transfer="::view-transition-new(film)"]');
  assert.equal(await page.locator('html').getAttribute('data-backdrop'), 'rgb(7, 18, 35)');
  assert.equal(await page.locator('.topography').count(), 0);
  const preview = page.locator('.canvas img');
  await preview.waitFor();
  assert.equal(await preview.getAttribute('src'), base + 'examples/dark/order-processing.svg');
  assert.equal(await page.locator('.preview').getAttribute('aria-busy'), 'true');
  await page.locator('.cm-content').focus();
  await page.keyboard.press('Control+a');
  await page.keyboard.insertText('invalid');
  compiler.resolve();
  await page.locator('.diagnostics').waitFor();
  assert.equal(await page.locator('.compile-state').textContent(), 'Last valid preview');
  assert.equal(await preview.getAttribute('src'), base + 'examples/dark/order-processing.svg');

  await page.locator('header nav a').click();
  await page.waitForSelector('#content h1');
  await page.setViewportSize({ width: 390, height: 844 });
  await page.locator('#menu').click();
  await page.locator('#sections .mobile-playground').click();
  await page.locator('.diagnostics').waitFor();
  assert.equal(await page.locator('.cm-content').innerText(), 'invalid');
  assert.equal(await preview.count(), 0);
  assert.deepEqual(errors, []);
});

test('the exported playground edits, shares and downloads diagrams locally', async t => {
  const { page, errors } = await openBrowser(t);
  const button = (name: string) => page.getByRole('button', { name, exact: true });
  const image = page.locator('.canvas img');
  const ready = () => page.waitForSelector('.compile-state[data-state=ready]');
  async function replace(text: string) {
    await page.locator('.cm-content').focus();
    await page.keyboard.press('Control+a');
    await page.keyboard.insertText(text);
  }

  await page.goto(url + 'docs/kinds/pyramid/');
  await page.locator('figure a[href*="example=registration-funnel"]').first().click();
  await page.locator('.canvas img[src^="blob:"]').waitFor();
  assert.ok(page.url().endsWith('/playground/?example=registration-funnel'));
  assert.equal(await button('Interactive preview').count(), 0);
  assert.equal(await page.locator('iframe.interactive-preview').count(), 0);
  const src = await image.getAttribute('src');
  await replace('architecture "Test"\nservice api\napi -> missing');
  await page.locator('.diagnostics button').click();
  assert.equal(await page.evaluate(() => getSelection()?.toString()), 'missing');
  assert.equal(await image.getAttribute('src'), src);
  await button('Export').click();
  assert.ok(await button('SVG').isDisabled());
  await page.keyboard.press('Escape');
  await replace('architecture "Test"\nser');
  await page.keyboard.press('Control+Space');
  await page.locator('.cm-completionLabel').filter({ hasText: /^service$/ }).click();
  assert.match(await page.locator('.cm-content').innerText(), /service name "Title"/);

  const text = 'pyramid "A & B #1"\nlevel first "Café"\nlevel last "Last"';
  await replace(text);
  await ready();
  await button('Light theme').click();
  await ready();
  await button('Zoom in').click();
  assert.equal(await page.textContent('.zoom-controls output'), '125%');
  await button('Full screen').click();
  assert.ok(await page.locator('.cm-content').isHidden());
  await page.keyboard.press('Escape');
  assert.ok(await page.locator('.cm-content').isVisible());

  for (const [label, extension] of [['PNG', 'png'], ['SVG', 'svg'], ['Source (.d6s)', 'd6s']]) {
    await button('Export').click();
    const download = page.waitForEvent('download');
    await button(label).click();
    const result = await download;
    assert.equal(result.suggestedFilename(), 'registration-funnel.' + extension);
    const bytes = await (await result.createReadStream()).toArray();
    const file = Buffer.concat(bytes);
    if (extension === 'd6s') assert.equal(file.toString(), text);
    if (extension === 'svg') assert.ok(file.toString().includes('A &amp; B #1'));
    if (extension === 'png') assert.equal(file.subarray(1, 4).toString(), 'PNG');
  }

  await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
  await button('Copy share link').click();
  const link = await page.evaluate(() => navigator.clipboard.readText());
  assert.equal(new URLSearchParams(new URL(link).hash.slice(1)).get('code'), text);
  await button('Examples').click();
  await page.fill('.picker input', 'file tree');
  assert.match(await page.locator('.matches').innerText(), /Monorepo layout/);
  await page.fill('.picker input', 'order processing');
  await page.press('.picker input', 'Enter');
  await page.waitForSelector('.editor-pane h2:has-text("order-processing.d6s")');
  await ready();
  await page.locator('iframe.interactive-preview').waitFor();
  await page.reload();
  await page.waitForSelector('.editor-pane h2:has-text("order-processing.d6s")');
  await ready();
  await page.goto(link);
  await page.waitForSelector('.editor-pane h2:has-text("shared.d6s")');
  await ready();
  assert.equal(await button('Light theme').getAttribute('aria-pressed'), 'true');
  await page.setViewportSize({ width: 360, height: 740 });
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 360);
  assert.ok(await image.isVisible());
  assert.ok((await page.locator('.cm-content').innerText()).includes('Café'));

  // A shared diagram must not replace the draft already saved in the receiving tab.
  await replace('invalid');
  await page.locator('.diagnostics').waitFor();
  await page.goto(url + 'playground/?example=registration-funnel');
  await page.waitForSelector('.editor-pane h2:has-text("registration-funnel.d6s")');
  await ready();
  assert.ok((await page.locator('.cm-content').innerText()).includes('Café'));
  await button('Reset to original example').click();
  await ready();
  assert.ok((await page.locator('.cm-content').innerText()).includes('Workshop registrations'));
  await page.keyboard.press('Control+z');
  await ready();
  assert.ok((await page.locator('.cm-content').innerText()).includes('Café'));

  await page.setInputFiles('.editor-pane input[type=file]', {
    name: 'local.d6s', mimeType: 'text/plain', buffer: Buffer.from(text.replace('#1', '#2')),
  });
  await page.waitForSelector('.editor-pane h2:has-text("local.d6s")');
  await ready();
  assert.equal(await page.locator('.drawing-area').getAttribute('data-theme'), 'light');
  await page.setInputFiles('.editor-pane input[type=file]', {
    name: 'another.d6s', mimeType: 'text/plain', buffer: Buffer.from(text.replace('#1', '#3')),
  });
  await page.waitForSelector('.editor-pane h2:has-text("another.d6s")');
  assert.ok((await page.locator('.cm-content').innerText()).includes('#3'));
  await button('Examples').click();
  await page.fill('.picker input', 'local.d6s');
  await page.press('.picker input', 'Enter');
  await page.waitForSelector('.editor-pane h2:has-text("local.d6s")');
  await page.reload();
  await page.waitForSelector('.editor-pane h2:has-text("local.d6s")');
  assert.ok((await page.locator('.cm-content').innerText()).includes('#2'));
  await button('Examples').click();
  await page.fill('.picker input', 'registration-funnel');
  await page.press('.picker input', 'Enter');
  await page.waitForSelector('.editor-pane h2:has-text("registration-funnel.d6s")');
  assert.ok((await page.locator('.cm-content').innerText()).includes('#1'));
  assert.deepEqual(errors, []);
});

test('the playground retries failed downloads and preserves the last valid theme on source errors', async t => {
  const { page } = await openBrowser(t);
  await page.route('**/compiler/d6s_bg.wasm', route => route.abort(), { times: 1 });
  await page.goto(url + 'playground/?example=registration-funnel');
  const retry = page.getByRole('button', { name: /Could not load the compiler.*Retry/ });
  await retry.click();
  await page.locator('.compile-state[data-state=ready]').waitFor();
  await page.locator('.cm-content').focus();
  await page.keyboard.press('Control+a');
  await page.keyboard.insertText('pyramid "Example" [theme: dark]\nlevel a "A"\nlevel b "B"');
  await page.getByRole('button', { name: 'Use theme from source' }).click();
  await page.locator('.compile-state[data-state=ready]').waitFor();
  const drawing = page.locator('.drawing-area');
  assert.equal(await drawing.getAttribute('data-theme'), 'dark');
  await page.getByRole('button', { name: 'Light theme' }).click();
  await page.locator('.drawing-area[data-theme=light]').waitFor();
  await page.locator('.cm-content').focus();
  await page.keyboard.press('Control+a');
  await page.keyboard.insertText('pyramid "Example" [theme: "missing.toml"]\nlevel a "A"\nlevel b "B"');
  await page.getByRole('button', { name: 'Use theme from source' }).click();
  await page.locator('.diagnostics').waitFor();
  assert.equal(await page.locator('.diagnostics button').count(), 0);
  assert.equal(await drawing.getAttribute('data-theme'), 'light');
  assert.ok(await page.locator('.canvas img').isVisible());
});

// Click through the parent document without injecting scripts into the sandboxed SVG.
async function selectElement(page: Page, name: string, label?: string) {
  const target = 'a.pick[aria-label="' + name + '"]';
  const selector = label ?? target;
  await page.waitForFunction(selector =>
    document.querySelector('iframe')?.contentDocument?.querySelector(selector) != null, selector);
  const point = await page.locator('iframe.interactive-preview').evaluate((frame: HTMLIFrameElement, selector) => {
    const box = frame.getBoundingClientRect();
    const node = frame.contentDocument!.querySelector(selector)!.getBoundingClientRect();
    return { x: box.x + node.x + node.width / 2, y: box.y + node.y + node.height / 2 };
  }, selector);
  await page.mouse.click(point.x, point.y);
  await page.waitForFunction(selector =>
    document.querySelector('iframe')?.contentDocument?.querySelector(selector + ':target') != null, target);
}

test('selection preserves the contrast of highlighted shapes and change signs', async t => {
  const { page, errors } = await openBrowser(t);
  await page.goto(url + 'playground/?example=order-processing');
  await page.locator('iframe.interactive-preview').waitFor();
  for (const [name, source, label] of [
    ['Storage', 'architecture "Test"\nstore storage "Storage" [highlight]'],
    ['Added', 'architecture "Test" [delta]\nservice api "Added" [added]'],
    ['Draft → Draft', 'states "Test" [delta]\nstate draft "Draft"\ndraft -> draft "Retry" [added]',
      'a.pick[href^="#d6s-e"] > rect + path[fill="none"]'],
  ]) {
    await page.locator('.cm-content').focus();
    await page.keyboard.press('Control+a');
    await page.keyboard.insertText(source);
    const detail = label ?? 'a[aria-label="' + name + '"] > path[fill="none"]';
    await page.waitForFunction(selector =>
      document.querySelector('iframe')?.contentDocument?.querySelector(selector) != null, detail);
    const stroke = () => page.evaluate(selector =>
      getComputedStyle(document.querySelector('iframe')!.contentDocument!.querySelector(selector)!).stroke, detail);
    const original = await stroke();
    await selectElement(page, name, label);
    assert.equal(await stroke(), original, name);
  }
  assert.deepEqual(errors, []);
});

test('interactive previews select neighbours and export a standalone SVG without scripts', async t => {
  const { page, errors } = await openBrowser(t);
  await page.goto(url + 'playground/?example=order-processing');
  const button = (name: string) => page.getByRole('button', { name, exact: true });
  const toggle = button('Interactive preview');
  const preview = page.locator('iframe.interactive-preview');
  await preview.waitFor();
  assert.equal(await toggle.getAttribute('aria-pressed'), 'true');
  assert.ok(!(await preview.getAttribute('sandbox'))?.includes('allow-scripts'));
  await page.waitForFunction(() => document.querySelector('iframe')?.contentDocument?.querySelector('a.pick') != null);
  await button('Full screen').click();
  await selectElement(page, 'API gateway');
  await page.keyboard.press('Escape');
  await button('Full screen').waitFor();
  await button('Zoom in').click();
  assert.equal(await page.textContent('.zoom-controls output'), '125%');
  const viewport = page.locator('.interactive-viewport');
  assert.ok(await viewport.evaluate(el => el.scrollLeft > 0 && el.scrollTop > 0));
  const position = () => viewport.evaluate(el => [el.scrollLeft, el.scrollTop]);
  const centre = await position();
  await selectElement(page, 'Order service');
  assert.deepEqual(await position(), centre);
  await button('Zoom in').click();
  await viewport.evaluate(el => el.scrollTo(el.scrollWidth, el.scrollHeight));
  await button('Zoom out').click();
  assert.deepEqual(await position(), await viewport.evaluate(el =>
    [el.scrollWidth - el.clientWidth, el.scrollHeight - el.clientHeight]));
  await button('Fit diagram').click();
  assert.equal(await preview.evaluate((frame: HTMLIFrameElement) =>
    frame.contentDocument?.querySelector(':target')?.getAttribute('aria-label')), 'Order service');
  await button('Export').click();
  const plain = page.waitForEvent('download');
  await button('SVG').click();
  const staticFile = await plain;
  assert.equal(staticFile.suggestedFilename(), 'order-processing.svg');
  assert.doesNotMatch(Buffer.concat(await (await staticFile.createReadStream()).toArray()).toString(), /:target|<a /);
  await button('Export').click();
  const download = page.waitForEvent('download');
  await button('Interactive SVG').click();
  const file = await download;
  assert.equal(file.suggestedFilename(), 'order-processing.interactive.svg');
  const svg = Buffer.concat(await (await file.createReadStream()).toArray()).toString();
  assert.match(svg, /:target/);
  assert.doesNotMatch(svg, /<script|\son\w+=|href="javascript:/i);
  await toggle.click();
  await page.locator('.canvas img[src^="blob:"]').waitFor();
  assert.equal(await toggle.getAttribute('aria-pressed'), 'false');
  assert.equal(await preview.count(), 0);
  await button('Examples').click();
  await page.fill('.picker input', 'order-lifecycle');
  await page.press('.picker input', 'Enter');
  await page.waitForSelector('.editor-pane h2:has-text("order-lifecycle.d6s")');
  await page.locator('.canvas img[src^="blob:"]').waitFor();
  assert.equal(await toggle.getAttribute('aria-pressed'), 'false');
  await toggle.click();
  await selectElement(page, 'Draft');
  // Exercise the downloaded document independently of the playground and its sandbox.
  await page.route(url + 'interactive.svg', route => route.fulfill({ contentType: 'image/svg+xml', body: svg }));
  await page.goto(url + 'interactive.svg');
  const node = (name: string) => page.locator('a.pick[aria-label="' + name + '"]');
  const opacity = (name: string) => node(name).evaluate(element => getComputedStyle(element).opacity);
  const clear = page.getByRole('link', { name: 'Clear selection' });
  assert.equal(await clear.count(), 0);
  await page.keyboard.press('Tab');
  assert.ok(await page.locator('a.pick:focus-visible').count());
  await page.locator('a.pick:focus-visible').blur();
  const gateway = node('API gateway');
  await gateway.hover();
  assert.equal(await opacity('Web shop'), '1');
  assert.equal(await opacity('Order service'), '1');
  assert.ok(Number(await opacity('Order events')) < 0.5);
  await gateway.click();
  await page.locator('a:target').waitFor();
  assert.equal(await gateway.evaluate(element => getComputedStyle(element).outlineStyle), 'none');
  assert.equal(await gateway.locator('rect[fill="transparent"]').evaluate(element => getComputedStyle(element).stroke), 'none');
  await node('Order events').hover();
  assert.ok(Number(await opacity('Order events')) < 0.5);
  await node('Order events').focus();
  await page.keyboard.press('Tab');
  assert.equal(await page.locator('a.pick:focus-visible').evaluate(el => getComputedStyle(el).opacity), '1');
  await clear.focus();
  await page.keyboard.press('Enter');
  await page.locator('a:target').waitFor({ state: 'detached' });
  assert.equal(await clear.count(), 0);
  const label = page.getByText('POST /orders', { exact: true });
  await label.hover();
  assert.equal(await opacity('API gateway'), '1');
  assert.equal(await opacity('Order service'), '1');
  assert.ok(Number(await opacity('Web shop')) < 0.5);
  await label.click();
  await clear.waitFor();
  await page.emulateMedia({ media: 'print' });
  assert.equal(await clear.count(), 0);
  assert.equal(await opacity('Web shop'), '1');
  await page.emulateMedia({ media: 'screen' });
  await clear.click();
  await page.locator('a:target').waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
});
