const assert = require('node:assert/strict');
const { withBoard } = require('../../scripts/board-view-test.cjs');

withBoard(async ({ page, orbit, url }) => {
  const issue = orbit('add', 'Inspect drawer focus');
  await page.setViewportSize({ width: 375, height: 812 });
  await page.goto(url);
  const card = page.getByRole('article', { name: /Inspect.*drawer/ });
  await card.click();
  await page.getByRole('dialog', { name: 'Inspect drawer focus', exact: true }).waitFor({ state: 'visible' });
  const drawer = page.locator('#drawer');
  await drawer.waitFor({ state: 'visible' });
  assert.equal(await drawer.getAttribute('aria-modal'), 'true');
  for (const key of [...Array(18).fill('Tab'), ...Array(18).fill('Shift+Tab')]) {
    await page.keyboard.press(key);
    assert.equal(await drawer.evaluate(el => el.contains(document.activeElement)), true);
  }
  await page.keyboard.press('/');
  assert.equal(await drawer.evaluate(el => el.contains(document.activeElement)), true);
  await page.keyboard.press('?');
  await page.getByRole('heading', { name: 'Keyboard shortcuts' }).waitFor();
  await page.keyboard.press('Escape');
  assert.equal(await drawer.evaluate(el => el.contains(document.activeElement)), true);
  orbit('update', issue.id, '--title', 'Inspect updated drawer');
  await page.getByRole('heading', { name: 'Inspect updated drawer', exact: true }).waitFor();
  assert.equal(await drawer.evaluate(el => el.contains(document.activeElement)), true);
  await page.keyboard.press('Escape');
  assert.equal(await card.evaluate(el => el === document.activeElement), true);
  await card.click();
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.waitForFunction(() => !document.querySelector('.app').inert);
  assert.equal(await page.locator('#drawer').getAttribute('aria-modal'), null);
  await page.setViewportSize({ width: 375, height: 812 });
  await page.waitForFunction(() => document.querySelector('.app').inert);
  orbit('delete', issue.id);
  await page.locator('#drawer.open').waitFor({ state: 'hidden' });
  assert.equal(await page.locator('#stage').evaluate(el => el === document.activeElement), true);
  assert.equal(await page.locator('.app').evaluate(el => el.inert), false);
  orbit('add', 'Queue drawer focus');
  await page.getByRole('radio', { name: 'Queue', exact: true }).click();
  const row = page.getByRole('button', { name: /Queue drawer focus/ });
  await row.click();
  await page.getByRole('dialog', { name: 'Queue drawer focus', exact: true }).waitFor();
  await page.keyboard.press('Escape');
  assert.equal(await row.evaluate(el => el === document.activeElement), true);
}).catch(error => { console.error(error); process.exitCode = 1; });
