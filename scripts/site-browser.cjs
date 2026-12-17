// Run with Playwright available through NODE_PATH, like the Board browser checks.
const assert = require('node:assert/strict');
const { spawn } = require('node:child_process');
const { createInterface } = require('node:readline');
const { resolve } = require('node:path');
const { mkdirSync } = require('node:fs');
const { chromium } = require('playwright');

(async () => {
  const server = spawn('python3', ['-u', '-m', 'http.server', '0', '--bind', '127.0.0.1', '--directory', resolve(__dirname, '../site')], { stdio: ['ignore', 'pipe', 'ignore'] });
  let browser;
  try {
    const port = await new Promise((done, fail) => {
      const timer = setTimeout(() => fail(Error('Site server startup timed out')), 10000);
      const lines = createInterface({ input: server.stdout });
      lines.once('line', line => { clearTimeout(timer); lines.close(); done(/port (\d+)/.exec(line)[1]); });
      server.once('error', error => { clearTimeout(timer); fail(error); });
      server.once('exit', code => { clearTimeout(timer); fail(Error(`Site server exited: ${code}`)); });
    });
    const url = `http://127.0.0.1:${port}/`;
    browser = await chromium.launch({ executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE || undefined });
    const page = await browser.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    page.on('response', response => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
    await page.emulateMedia({ reducedMotion: 'reduce', colorScheme: 'dark' });
    await page.goto(url);
    assert.equal(await page.locator('#board-image').getAttribute('loading'), 'lazy');
    assert.equal(await page.locator('#board-image').getAttribute('src'), 'dashboard.png', 'initial screenshots stay light independently of system theme');
    await page.getByRole('button', { name: 'Queue', exact: true }).click();
    await page.getByLabel('Preview theme').selectOption('dark');
    assert.equal(await page.locator('#board-image').getAttribute('src'), 'queue-dark.png');
    const enlarge = page.getByRole('link', { name: 'Enlarge preview', exact: true });
    assert.match(await enlarge.getAttribute('href'), /queue-dark.png$/);
    await enlarge.click();
    const dialog = page.getByRole('dialog');
    assert(await dialog.isVisible());
    assert.match(await page.locator('#viewer-image').getAttribute('src'), /queue-dark.png$/);
    for (let n = 0; n < 5; n++) {
      await page.keyboard.press('Tab');
      assert(await dialog.evaluate(el => el.contains(document.activeElement)), 'native dialog contains keyboard focus');
    }
    await page.keyboard.press('Escape');
    assert.equal(await dialog.isVisible(), false);
    assert(await enlarge.evaluate(el => el === document.activeElement), 'Escape restores the invoking link');
    await enlarge.click();
    await page.getByRole('button', { name: 'Close', exact: true }).click();
    assert(await enlarge.evaluate(el => el === document.activeElement));
    await page.getByRole('button', { name: 'Columns', exact: true }).click();
    assert.equal(await page.locator('#board-image').getAttribute('src'), 'dashboard-dark.png');
    await page.getByLabel('Preview theme').selectOption('light');
    assert.equal(await page.locator('#board-image').getAttribute('src'), 'dashboard.png');
    await page.getByRole('link', { name: 'Inspect the filters', exact: true }).click();
    assert.match(await page.locator('#viewer-image').getAttribute('src'), /filters.png$/);
    await page.keyboard.press('Escape');
    const video = page.locator('video');
    assert(await video.evaluate(el => el.paused && !el.autoplay && !el.loop && el.controls && el.preload === 'none'));
    await video.evaluate(el => el.play());
    await page.waitForFunction(() => document.querySelector('video').currentTime > 0);
    await video.evaluate(el => el.pause());
    assert(await video.evaluate(el => el.paused && el.videoWidth === 1096 && el.duration >= 8.9 && el.duration <= 9.1));
    await video.evaluate(el => { el.currentTime = el.duration - .2; return el.play(); });
    await page.waitForFunction(() => document.querySelector('video').ended);
    await video.evaluate(el => { el.currentTime = 0; return el.play(); });
    assert(await video.evaluate(el => !el.ended && !el.paused), 'native controls can replay the recording');
    await video.evaluate(el => el.pause());
    mkdirSync('target/site-review', { recursive: true });
    for (const colorScheme of ['light', 'dark']) {
      await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
      for (const [width, height] of [[1440, 900], [375, 812], [812, 375]]) {
        await page.setViewportSize({ width, height });
        await page.locator('#board').evaluate(el => el.scrollIntoView({ block: 'start' }));
        assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), `no overflow at ${width}`);
        await page.screenshot({ path: `target/site-review/${colorScheme}-${width}.png` });
        await page.locator('.product-details').evaluate(el => el.scrollIntoView({ block: 'start' }));
        await page.screenshot({ path: `target/site-review/details-${colorScheme}-${width}.png` });
      }
    }
    const touch = await browser.newPage({ hasTouch: true, isMobile: true, viewport: { width: 375, height: 812 } });
    await touch.goto(url);
    for (const selector of ['[data-view="columns"]', '[data-view="queue"]', '#preview-theme']) {
      assert(await touch.locator(selector).evaluate(el => el.getBoundingClientRect().height >= 44));
    }
    await touch.close();
    const plain = await browser.newPage({ javaScriptEnabled: false });
    await plain.goto(url);
    assert(await plain.getByRole('link', { name: 'View Queue screenshot' }).isVisible());
    assert.equal(await plain.locator('#preview-controls').isVisible(), false);
    assert.equal(await plain.locator('#board-enlarge').getAttribute('href'), 'dashboard.png');
    await plain.close();
    assert.deepEqual(errors, []);
    console.log('Landing page browser checks passed: views, themes, enlargement, keyboard, playback, responsive layouts, and no-JS fallback');
  } finally {
    if (browser) await browser.close();
    if (server.pid && server.exitCode === null) {
      const exited = new Promise(done => server.once('exit', done));
      server.kill();
      await exited;
    }
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
