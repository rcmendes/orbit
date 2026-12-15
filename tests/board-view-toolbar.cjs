const assert = require('node:assert/strict');
const { withBoard } = require('../scripts/board-view-test.cjs');
withBoard(async ({ page, orbit, url }) => {
  orbit('add', 'Toolbar fixture', '--type', 'task');
  await page.setViewportSize({ width: 2312, height: 900 });
  await page.goto(url);
  await page.getByRole('searchbox').waitFor();
  assert.equal(await page.locator('#secondary').isVisible(), false);
  for (const selector of ['#viewoptions summary', '#sort', '#sortorder', '#shortcuts']) {
    assert(await page.locator(selector).isVisible(), `${selector} stays visible with Filters closed`);
    assert(await page.locator(selector).evaluate(el => {
      const control = el.getBoundingClientRect();
      const filters = document.querySelector('#filtertoggle').getBoundingClientRect();
      return Math.abs(control.top + control.height / 2 - filters.top - filters.height / 2) < 1;
    }),
    `${selector} shares the desktop toolbar row`);
  }
  assert.equal(await page.getByRole('checkbox', { name: 'Group into decks' }).isVisible(), false);
  const viewOptions = page.locator('#viewoptions summary');
  await viewOptions.click();
  await page.getByRole('checkbox', { name: 'Group into decks' }).waitFor();
  await page.keyboard.press('Escape');
  assert.equal(await page.getByRole('checkbox', { name: 'Group into decks' }).isVisible(), false);
  assert(await viewOptions.evaluate(el => el === document.activeElement));
  await viewOptions.click();
  await page.getByRole('searchbox').click();
  assert.equal(await page.getByRole('checkbox', { name: 'Group into decks' }).isVisible(), false);
  await viewOptions.click();
  await page.getByRole('checkbox', { name: 'Group into decks' }).focus();
  await page.keyboard.press('Tab');
  assert.equal(await page.getByRole('checkbox', { name: 'Group into decks' }).isVisible(), false, 'tabbing out closes display preferences');
  assert.equal(await page.locator('#sort option[value="default"]').textContent(), 'Board order');
  assert.match(await page.locator('#sortorder option:checked').textContent(), /Priority/);
  await page.getByRole('combobox', { name: 'Sort by', exact: true }).selectOption('title');
  assert.match(await page.locator('#sortorder option[value="asc"]').textContent(), /A–Z/);
  assert.match(await page.locator('#sortorder option[value="desc"]').textContent(), /Z–A/);
  await page.getByRole('button', { name: 'Keyboard shortcuts', exact: true }).click();
  await page.getByRole('heading', { name: 'Keyboard shortcuts', exact: true }).waitFor();
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('#viewoptionshint').isVisible(), false);
  await page.getByRole('radio', { name: 'Queue', exact: true }).click();
  assert(await page.getByText('Available in Columns layout', { exact: true }).isVisible());
  await viewOptions.click();
  for (const selector of ['#collapseempty', '#decks']) assert(await page.locator(selector).isDisabled());
  await viewOptions.click();
  await page.getByRole('radio', { name: 'Columns', exact: true }).click();
  assert.equal(await page.locator('#viewoptionshint').isVisible(), false);
  for (const selector of ['#collapseempty', '#decks']) assert(await page.locator(selector).isEnabled());
  await page.getByRole('button', { name: /^Filters/ }).click();
  const desktop = () => page.evaluate(() => {
    const box = selector => document.querySelector(selector).getBoundingClientRect();
    return { search: box('#query').top, filters: box('#filters select').top,
      summary: box('#summaries').top, header: box('.top').bottom, stage: box('main').top };
  });
  let geometry = await desktop();
  assert(geometry.summary < geometry.header, JSON.stringify(geometry));
  assert(geometry.filters > geometry.search, JSON.stringify(geometry));
  await page.getByText('Counter details', { exact: true }).click();
  const expanded = await desktop();
  assert.equal(expanded.stage, geometry.stage, 'Counter details must not displace the board');
  await page.getByText('Counter details', { exact: true }).click();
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
  for (const viewport of [{ width: 320, height: 812 }, { width: 375, height: 812 }, { width: 761, height: 812 }, { width: 812, height: 375 }]) {
    await page.setViewportSize(viewport);
    for (const selector of ['#viewoptions summary', '#sort', '#sortorder', '#shortcuts']) {
      assert(await page.locator(selector).isVisible(), `${selector} remains visible on narrow screens`);
    }
    assert(await page.getByRole('searchbox').isVisible());
    assert(await page.getByRole('radiogroup', { name: 'Layout' }).isVisible());
    const geometry = await page.evaluate(() => ({ width: document.documentElement.scrollWidth, stage: document.querySelector('main').getBoundingClientRect().top }));
    assert(geometry.width <= viewport.width, JSON.stringify(geometry));
    if (viewport.width === 375) assert(await page.locator('#shortcuts').evaluate(el => {
      const help = el.getBoundingClientRect(), view = document.querySelector('#viewoptions summary').getBoundingClientRect();
      return Math.abs(help.top - view.top) < 1;
    }), 'help shares the View options row on phones');
    assert(geometry.stage < viewport.height - 80, JSON.stringify(geometry));
    await viewOptions.click();
    const panel = await page.locator('.viewpanel').boundingBox();
    assert(panel.x >= 0 && panel.x + panel.width <= viewport.width, `open View options fits ${viewport.width}px: ${JSON.stringify(panel)}`);
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'open preferences do not add page scrolling');
    await page.keyboard.press('Escape');
  }
}).catch(error => { console.error(error); process.exitCode = 1; });
