const assert = require('node:assert/strict');
const { withBoard } = require('./board-view-test.cjs');

withBoard(async ({ page, orbit, url }) => {
  await page.goto(url);
  await page.getByRole('heading', { name: 'All caught up', exact: true }).waitFor();
  assert.match(await page.locator('#stage').innerText(), /0 completed recently/);
  assert.equal(await page.getByRole('button', { name: 'View completed', exact: true }).count(), 0);

  await page.getByRole('radio', { name: 'Queue', exact: true }).click();
  await page.getByRole('heading', { name: 'All caught up', exact: true }).waitFor();
  assert.match(await page.locator('#stage').innerText(), /0 completed recently/);
  await page.getByRole('radio', { name: 'Columns', exact: true }).click();

  const issue = orbit('add', 'Finished example');
  orbit('done', issue.id, '--by', 'tester');
  await page.reload();
  await page.getByRole('button', { name: 'View completed', exact: true }).waitFor();
  assert.match(await page.locator('#stage').innerText(), /1 completed recently/);
  await page.getByRole('button', { name: 'View completed', exact: true }).click();
  await page.getByRole('article', { name: /Finished example/ }).waitFor();
  assert.equal(await page.getByRole('radio', { name: 'Columns', exact: true }).getAttribute('aria-checked'), 'true');

  await page.getByRole('searchbox', { name: 'Filter', exact: true }).fill('unmatched');
  await page.getByRole('heading', { name: 'No Issues match these filters.', exact: true }).waitFor();
  assert.equal(await page.getByRole('heading', { name: 'All caught up', exact: true }).count(), 0);
  await page.getByRole('button', { name: 'Clear filters', exact: true }).first().click();
  await page.getByRole('radio', { name: 'Queue', exact: true }).click();
  const freshQueue = new URL(url); freshQueue.search = '?layout=queue';
  await page.goto(freshQueue.href);
  await page.getByRole('button', { name: 'View completed', exact: true }).waitFor();
  await page.getByRole('button', { name: 'View completed', exact: true }).click();
  await page.getByRole('button', { name: /Finished example/ }).first().waitFor();
  assert.equal(await page.getByRole('radio', { name: 'Queue', exact: true }).getAttribute('aria-checked'), 'true');
  await page.getByRole('searchbox', { name: 'Filter', exact: true }).fill('unmatched');
  await page.getByRole('heading', { name: 'No Issues match these filters.', exact: true }).waitFor();
  await page.getByRole('searchbox', { name: 'Filter', exact: true }).fill('');
  orbit('add', 'Open example');
  await page.reload();
  await page.getByRole('button', { name: /Open example/ }).first().waitFor();
  assert.equal(await page.getByRole('heading', { name: 'All caught up', exact: true }).count(), 0);
  await page.getByRole('searchbox', { name: 'Filter', exact: true }).fill('unmatched');
  await page.getByRole('heading', { name: 'No Issues match these filters.', exact: true }).waitFor();
  console.log('Board empty-state browser checks passed');
}).catch((error) => { console.error(error); process.exitCode = 1; });
