const assert = require('node:assert/strict');
const { withBoard } = require('../scripts/board-view-test.cjs');

withBoard(async ({ page, orbit, url }) => {
  const zulu = orbit('add', 'Zulu work');
  const alpha = orbit('add', 'alpha work');
  await page.goto(url);
  await page.getByRole("article", { name: /Zulu work/ }).waitFor();
  const sort = page.getByRole('combobox', { name: 'Sort by', exact: true });
  await sort.selectOption('title');
  assert.deepEqual(await page.locator('[data-drop="ready"] .card .title').allTextContents(), ['alpha work', 'Zulu work']);
  assert.equal(new URL(page.url()).searchParams.get('sort'), 'title');
  const direction = page.getByRole('combobox', { name: 'Sort order', exact: true });
  await direction.selectOption('desc');
  assert.deepEqual(await page.locator('[data-drop="ready"] .card .title').allTextContents(), ['Zulu work', 'alpha work']);
  assert.equal(new URL(page.url()).searchParams.get('order'), 'desc');
  await direction.selectOption('asc');
  const tied = orbit('add', 'Alpha work');
  const missing = orbit('add', 'Missing dates');
  let otherBoard = false, updatedZulu = false, numberedKeys = false, boardId;
  await page.route('**/api/snapshot', async route => {
    const response = await route.fetch();
    if (response.status() === 304) { await route.fulfill({ response }); return; }
    const data = await response.json();
    if (otherBoard) data.board_id += '/other-board';
    boardId = data.board_id;
    data.priorities = ['low', 'high', 'medium'];
    const values = {
      [zulu.id]: ['2020-01-01T00:00:00Z', '2022-01-01T00:00:00Z', 'low'],
      [alpha.id]: ['2021-01-01T00:00:00Z', '2023-01-01T00:00:00Z', 'high'],
      [tied.id]: ['2021-01-01T00:00:00Z', '2023-01-01T00:00:00Z', 'medium'],
      [missing.id]: [null, null, 'low'],
    };
    for (const i of data.issues) {
      if (numberedKeys) i.key = { [zulu.id]: 'ISSUES-10', [alpha.id]: 'ISSUES-2', [tied.id]: 'ISSUES-12', [missing.id]: 'ISSUES-1' }[i.id] || i.key;
      if (values[i.id]) [i.created_at, i.updated_at, i.priority] = values[i.id];
      if (updatedZulu && i.id === zulu.id) i.updated_at = "2030-01-01T00:00:00Z";
      i.column = "ready";
    }
    await route.fulfill({ response, json: data });
  });
  await page.reload();
  await page.getByRole('article', { name: /Missing dates/ }).waitFor();
  const order = () => page.locator('[data-drop="ready"] .card .title').allTextContents();
  for (const [choice, orderValue, expected] of [
    ['created', 'asc', ['Zulu work', 'alpha work', 'Alpha work', 'Missing dates']],
    ['created', 'desc', ['alpha work', 'Alpha work', 'Zulu work', 'Missing dates']],
    ['updated', 'asc', ['Zulu work', 'alpha work', 'Alpha work', 'Missing dates']],
    ['updated', 'desc', ['alpha work', 'Alpha work', 'Zulu work', 'Missing dates']],
    ['priority', 'asc', ['Zulu work', 'Missing dates', 'alpha work', 'Alpha work']],
    ['priority', 'desc', ['Alpha work', 'alpha work', 'Zulu work', 'Missing dates']],
    ['default', 'asc', ['alpha work', 'Alpha work', 'Zulu work', 'Missing dates']],
    ['default', 'desc', ['Zulu work', 'Missing dates', 'Alpha work', 'alpha work']],
    ['title', 'asc', ['alpha work', 'Alpha work', 'Missing dates', 'Zulu work']],
    ['title', 'desc', ['Zulu work', 'Missing dates', 'alpha work', 'Alpha work']],
  ]) {
    await sort.selectOption(choice);
    await direction.selectOption(orderValue);
    assert.deepEqual(await order(), expected, `${choice} ${orderValue}`);
  }
  numberedKeys = true;
  await page.reload();
  await page.getByRole('article', { name: /Missing dates/ }).waitFor();
  await sort.selectOption('key');
  await direction.selectOption('asc');
  assert.deepEqual(await order(), ['Missing dates', 'alpha work', 'Zulu work', 'Alpha work'], 'Issue keys use numeric ascending order');
  await page.reload();
  await page.getByRole('article', { name: /Missing dates/ }).waitFor();
  assert.equal(await sort.inputValue(), 'key', 'Issue key sort restores from the URL');
  await direction.selectOption('desc');
  assert.deepEqual(await order(), ['Alpha work', 'Zulu work', 'alpha work', 'Missing dates'], 'Issue keys descend numerically');
  await page.reload();
  await page.getByRole('article', { name: /Missing dates/ }).waitFor();
  assert.equal(await direction.inputValue(), 'desc', 'direction restores from the URL');
  await direction.selectOption('asc');
  numberedKeys = false;
  const epic = orbit('add', 'zz Parent', '--type', 'epic');
  orbit('add', 'B child', '--parent', epic.id);
  orbit('add', 'a child', '--parent', epic.id);
  await page.reload();
  await page.getByRole('article', { name: /zz Parent/ }).waitFor();
  await sort.selectOption('title');
  assert.deepEqual(await order(), ['alpha work', 'Alpha work', 'Missing dates', 'Zulu work', 'zz Parent', 'a child', 'B child'], 'explicit sort positions the Parent group by its Parent');
  await sort.selectOption('default');
  assert.equal((await order())[0], 'zz Parent', 'Default retains Epic precedence');
  await page.locator('#viewoptions summary').click();
  await page.getByRole('checkbox', { name: 'Group into decks' }).check();
  await page.keyboard.press('Escape');
  await sort.selectOption('title');
  assert.deepEqual(await order(), ['alpha work', 'Alpha work', 'Missing dates', 'Zulu work', 'zz Parent'], 'closed Deck takes its Parent position');
  await page.locator(`[data-deck="${epic.id}"]`).click();
  assert.deepEqual(await order(), ['alpha work', 'Alpha work', 'Missing dates', 'Zulu work', 'zz Parent', 'a child', 'B child']);
  await page.reload();
  await page.getByRole('article', { name: /zz Parent/ }).waitFor();
  assert.equal(await sort.inputValue(), 'title', 'reload restores URL sort');
  await page.goto(url);
  await page.getByRole('article', { name: /zz Parent/ }).waitFor();
  assert.equal(await sort.inputValue(), 'title', 'absent URL sort uses the saved Board preference');
  const explicit = new URL(url); explicit.searchParams.set('sort', 'oldest');
  await page.goto(explicit.href);
  await page.getByRole('article', { name: /zz Parent/ }).waitFor();
  assert.equal(await sort.inputValue(), 'created', 'explicit URL overrides saved preference');
  explicit.searchParams.set('sort', 'bogus');
  await page.goto(explicit.href);
  await page.getByRole('article', { name: /zz Parent/ }).waitFor();
  assert.equal(await sort.inputValue(), 'default', 'invalid URL sort uses Default');
  await sort.selectOption('title');
  await direction.selectOption('desc');
  await sort.selectOption('created');
  await page.goBack();
  assert.equal(await sort.inputValue(), 'title', 'Back restores sort');
  await page.goForward();
  assert.equal(await sort.inputValue(), 'created', 'Forward restores sort');
  await page.getByRole('radio', { name: 'Queue', exact: true }).click();
  assert(await sort.isDisabled());
  assert(await direction.isDisabled());
  assert.equal(await sort.inputValue(), 'created');
  const queueIds = await page.locator('.qrow').evaluateAll(rows => rows.map(r => r.dataset.id));
  const queueUrl = new URL(page.url()); queueUrl.searchParams.set('sort', 'title');
  await page.goto(queueUrl.href);
  await page.locator('.qrow').first().waitFor();
  assert.deepEqual(await page.locator('.qrow').evaluateAll(rows => rows.map(r => r.dataset.id)), queueIds, 'Queue ignores the Columns sort');
  await page.getByRole('radio', { name: 'Columns', exact: true }).click();
  assert(await sort.isEnabled());
  assert(await direction.isEnabled());
  assert.equal(await sort.inputValue(), 'title');
  otherBoard = true;
  await page.goto(url);
  await page.getByRole('article', { name: /zz Parent/ }).waitFor();
  assert.equal(await sort.inputValue(), 'default', 'another Board does not inherit the preference');
  otherBoard = false;
  await page.goto(url);
  await page.getByRole('article', { name: /zz Parent/ }).waitFor();
  assert.equal(await sort.inputValue(), 'created', 'URL navigation does not overwrite the saved choice');
  await page.locator('#viewoptions summary').click();
  await page.getByRole('checkbox', { name: 'Group into decks' }).uncheck();
  await page.keyboard.press('Escape');
  await sort.selectOption('updated');
  await direction.selectOption('desc');
  assert.equal((await order())[0], 'zz Parent');
  updatedZulu = true;
  orbit('update', zulu.id, '--title', 'Zulu refreshed');
  await page.locator('[data-drop="ready"] .card').first().filter({ hasText: 'Zulu refreshed' }).waitFor();
  assert.equal((await order())[0], 'Zulu refreshed', 'live refresh applies the selected sort');
  const parent = orbit('add', 'Y Parent', '--type', 'task');
  orbit('add', 'A independent child', '--parent', parent.id);
  await page.reload();
  await page.getByRole('article', { name: /Y Parent/ }).waitFor();
  await sort.selectOption('title');
  await direction.selectOption('asc');
  assert.equal((await order())[0], 'A independent child', 'ordinary children stay flat with Decks off');
  await page.locator('#viewoptions summary').click();
  await page.getByRole('checkbox', { name: 'Group into decks' }).check();
  await page.keyboard.press('Escape');
  assert.equal(await page.getByRole('article', { name: /A independent child/ }).count(), 0);
  await page.locator(`[data-deck="${parent.id}"]`).click();
  const grouped = await order();
  assert.equal(grouped[grouped.indexOf('Y Parent') + 1], 'A independent child', 'ordinary Parent groups follow the selected sort');
  const legacy = new URL(url);
  for (const [choice, expectedDirection] of [['newest', 'desc'], ['oldest', 'asc'], ['updated', 'desc']]) {
    legacy.search = `?sort=${choice}`;
    await page.goto(legacy.href);
    await page.getByRole('article', { name: /Y Parent/ }).waitFor();
    assert.equal(await sort.inputValue(), choice === 'updated' ? 'updated' : 'created');
    assert.equal(await direction.inputValue(), expectedDirection, `legacy ${choice} link retains its meaning`);
  }
  legacy.search = '?sort=created&order=invalid';
  await page.goto(legacy.href);
  await page.getByRole('article', { name: /Y Parent/ }).waitFor();
  assert.equal(await direction.inputValue(), 'desc', 'invalid date direction falls back to newest first');
  await page.evaluate(board => localStorage.setItem(`orbit.sort:${board}`, 'oldest'), boardId);
  await page.goto(url);
  await page.getByRole('article', { name: /Y Parent/ }).waitFor();
  assert.equal(await sort.inputValue(), 'created', 'legacy saved field migrates');
  assert.equal(await direction.inputValue(), 'asc', 'legacy saved direction migrates');
  await direction.selectOption('desc');
  await page.goto(url);
  await page.getByRole('article', { name: /Y Parent/ }).waitFor();
  assert.equal(await direction.inputValue(), 'desc', 'saved direction persists without a URL override');
  for (const viewport of [{ width: 1440, height: 900 }, { width: 375, height: 812 }]) {
    await page.setViewportSize(viewport);
    assert(await sort.isVisible());
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  }
  const touch = await page.context().browser().newPage({ hasTouch: true, isMobile: true, viewport: { width: 375, height: 812 } });
  try {
    await touch.goto(url);
    await touch.getByRole('article', { name: /Zulu refreshed/ }).waitFor();
    const control = touch.getByRole('combobox', { name: 'Sort by', exact: true });
    assert.equal(await control.evaluate(el => getComputedStyle(el).fontSize), '16px', 'touch select avoids small-text zoom');
    assert(await control.evaluate(el => el.getBoundingClientRect().height >= 44));
    const orderControl = touch.getByRole('combobox', { name: 'Sort order', exact: true });
    assert.equal(await orderControl.evaluate(el => getComputedStyle(el).fontSize), '16px');
    assert(await orderControl.evaluate(el => el.getBoundingClientRect().height >= 44));
    assert(await touch.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  } finally { await touch.close(); }
  console.log('Board sorting browser checks passed');
}).catch(error => { console.error(error); process.exitCode = 1; });
