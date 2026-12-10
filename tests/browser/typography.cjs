const assert = require('node:assert/strict');
const { withBoard } = require('../../scripts/board-view-test.cjs');
const luminance = hex => {
  const c = hex.match(/[a-f\d]{2}/gi).map(v => parseInt(v, 16) / 255).map(v => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
  return .2126 * c[0] + .7152 * c[1] + .0722 * c[2];
};
const contrast = (a, b) => (Math.max(luminance(a), luminance(b)) + .05) / (Math.min(luminance(a), luminance(b)) + .05);
withBoard(async ({ page, orbit, url }) => {
  const title = 'Read this long issue title with an_unbroken_token_' + 'x'.repeat(100);
  orbit('add', title, '--label', 'a-very-long-label-' + 'z'.repeat(14));
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.goto(url);
  await page.getByRole('article', { name: new RegExp('Read this long issue') }).waitFor();
  assert.equal(await page.locator('.card .title').first().evaluate(el => getComputedStyle(el).fontSize), '14px');
  for (const colorScheme of ['light', 'dark']) {
    await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
    const colors = await page.locator(':root').evaluate(el => {
      const c = getComputedStyle(el);
      return Object.fromEntries(['ink', 'ink-2', 'ink-3', 'bg', 'surface', 'surface-2', 'accent', 'accent-soft', 'blocked', 'blocked-soft', 'stale', 'stale-soft', 'human', 'human-soft'].map(k => [k, c.getPropertyValue('--' + k).trim()]));
    });
    for (const ink of ['ink', 'ink-2', 'ink-3']) for (const surface of ['bg', 'surface', 'surface-2']) assert.ok(contrast(colors[ink], colors[surface]) >= 4.5, `${colorScheme} ${ink}/${surface}`);
    for (const tone of ['accent', 'blocked', 'stale', 'human']) assert.ok(contrast(colors[tone], colors[tone + '-soft']) >= 4.5, `${colorScheme} ${tone} badge`);
    assert.ok(contrast(colors.surface, colors.human) >= 4.5, `${colorScheme} human band`);
    for (const surface of ['bg', 'surface', 'surface-2']) assert.ok(contrast(colors.accent, colors[surface]) >= 3, `${colorScheme} focus/${surface}`);
  }
  for (const width of [375, 812, 720]) {
    // 720px is the CSS viewport of a 1440px display at 200% browser zoom.
    await page.setViewportSize({ width, height: width === 812 ? 375 : 812 });
    assert.ok(await page.locator('.card .title').first().evaluate(el => parseFloat(getComputedStyle(el).fontSize)) >= (width <= 760 ? 16 : 14));
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    assert.ok(await page.locator('.card').first().evaluate(el => el.scrollWidth <= el.clientWidth));
  }
  await page.locator('.card .title').first().click();
  await page.getByRole('dialog', { name: title, exact: true }).waitFor();
  assert.ok(await page.locator('#drawer').evaluate(el => el.scrollWidth <= el.clientWidth));
  await page.keyboard.press('Escape');
  await page.getByRole('radio', { name: 'Queue', exact: true }).click();
  assert.equal(await page.locator('.qrow .title').first().evaluate(el => getComputedStyle(el).whiteSpace), 'normal');
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  const touch = await page.context().browser().newContext({ hasTouch: true, viewport: { width: 375, height: 812 } });
  const phone = await touch.newPage();
  await phone.goto(url);
  await phone.getByRole('article', { name: /Read this long issue/ }).waitFor();
  const sizes = await phone.locator('button:visible, select:visible, summary:visible, input:not([type="checkbox"]):visible').evaluateAll(els => els.map(el => ({ name: el.textContent || el.getAttribute('aria-label'), width: el.getBoundingClientRect().width, height: el.getBoundingClientRect().height })));
  assert.deepEqual(sizes.filter(s => s.width < 44 || s.height < 44), []);
  await touch.close();
}).catch(error => { console.error(error); process.exitCode = 1; });
