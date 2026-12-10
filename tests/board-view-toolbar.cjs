const assert = require('node:assert/strict');
const { withBoard } = require('../scripts/board-view-test.cjs');
withBoard(async ({ page, orbit, url }) => {
  orbit('add', 'Toolbar fixture', '--type', 'task');
  await page.setViewportSize({ width: 375, height: 812 });
  await page.goto(url);
  const disclosure = page.getByRole('button', { name: /^Filters/ });
  await disclosure.waitFor();
  assert.equal(await disclosure.getAttribute('aria-expanded'), 'false');
  assert.equal(await page.getByRole('combobox', { name: 'Type', exact: true }).isVisible(), false);
  await disclosure.focus();
  await page.keyboard.press('Enter');
  await page.getByRole('combobox', { name: 'Type', exact: true }).selectOption('task');
  await disclosure.click();
  assert.match(await disclosure.textContent(), /1 active/);
  await disclosure.click();
  assert.equal(await page.getByRole('combobox', { name: 'Type', exact: true }).inputValue(), 'task');
  await disclosure.click();
  await page.getByRole('button', { name: 'Clear filters', exact: true }).first().click();
  assert.doesNotMatch(await disclosure.textContent(), /active/);
  for (const viewport of [{ width: 375, height: 812 }, { width: 812, height: 375 }]) {
    await page.setViewportSize(viewport);
    assert(await page.getByRole('searchbox').isVisible());
    assert(await page.getByRole('radiogroup', { name: 'Layout' }).isVisible());
    const geometry = await page.evaluate(() => ({ width: document.documentElement.scrollWidth, stage: document.querySelector('main').getBoundingClientRect().top }));
    assert(geometry.width <= viewport.width, JSON.stringify(geometry));
    assert(geometry.stage < viewport.height - 80, JSON.stringify(geometry));
  }
}).catch(error => { console.error(error); process.exitCode = 1; });
