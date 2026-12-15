const assert = require('node:assert/strict');
const { withBoard } = require('../scripts/board-view-test.cjs');

withBoard(async ({ page, orbit, url }) => {
  const ready = orbit('add', 'Agent work');
  orbit('add', 'Human work', '--label', 'ready-for-human');
  const triage = orbit('add', 'Triage before more work', '--label', 'needs-triage');
  const assigned = orbit('add', 'Assigned work');
  orbit('claim', assigned.id, '--by', 'worker-with-a-long-name');
  const parent = orbit('add', 'Parent awaits descendants', '--type', 'epic');
  orbit('add', 'Unfinished descendant', '--parent', parent.id);
  const closed = [];
  for (let n = 0; n < 53; n++) {
    const issue = orbit('add', `Completed fixture ${n}`);
    orbit('done', issue.id, '--by', 'tester');
    closed.push(issue);
  }
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(url);
  await page.getByRole('button', { name: '2 Ready for agents', exact: true }).waitFor();
  assert(await page.getByRole('button', { name: '1 Ready for a human', exact: true }).isVisible());
  assert.match(await page.locator('[data-drop="ready"] header').innerText(), /4 total/);
  assert.match(await page.locator('[data-drop="ready"] .readiness').innerText(), /2 ready for agents · 1 ready for a human/);
  assert.equal(await page.locator('#secondary').isVisible(), false);
  assert(await page.locator('#stage').evaluate(el => el.getBoundingClientRect().top < 130));
  await page.getByRole('button', { name: /^Filters/ }).click();
  await page.locator('#viewoptions summary').click();
  await page.getByRole('checkbox', { name: 'Collapse empty lanes', exact: true }).check();
  await page.keyboard.press('Escape');
  assert(await page.locator('[data-drop="backlog"]').evaluate(el => el.classList.contains('collapsed')));
  assert.equal(await page.locator('[data-drop="backlog"]').getAttribute('data-drop'), 'backlog');
  await page.getByRole('button', { name: 'Backlog, 0 Issues, show', exact: true }).click();
  assert(await page.getByRole('button', { name: 'Hide Backlog lane', exact: true }).evaluate(el => document.activeElement === el));
  await page.getByRole('button', { name: 'Hide Backlog lane', exact: true }).click();
  await page.reload();
  await page.getByRole('button', { name: 'Backlog, 0 Issues, show', exact: true }).waitFor();
  await page.getByRole('radio', { name: 'Queue', exact: true }).click();
  assert.match(await page.locator('.qsec h2').first().innerText(), /Needs attention/);
  assert.equal(await page.locator('.qsec').first().locator('.qrow').count(), 1);
  assert.match(await page.locator('.qsec').first().innerText(), /Triage before more work/);
  assert.equal(await page.locator('#completedrows .qrow').count(), 0);
  await page.getByRole('button', { name: 'Show 53 completed Issues', exact: true }).click();
  assert.equal(await page.locator('#completedrows .qrow').count(), 50);
  const loadMore = page.getByRole('button', { name: 'Load 3 more completed Issues (50 of 53 shown)', exact: true });
  await loadMore.focus();
  orbit('add', 'Polling preserves history controls');
  await page.getByRole('button', { name: /Polling preserves history controls/ }).first().waitFor();
  assert(await loadMore.evaluate(el => document.activeElement === el), 'polling retains history-control focus');
  await page.getByRole('button', { name: 'Load 3 more completed Issues (50 of 53 shown)', exact: true }).click();
  assert.equal(await page.locator('#completedrows .qrow').count(), 53);
  assert(await page.locator('#completedrows .qopen').nth(50).evaluate(el => document.activeElement === el));
  await page.keyboard.press('ArrowDown');
  assert(await page.locator('#completedrows .qopen').nth(51).evaluate(el => document.activeElement === el));
  const linked = new URL(page.url());
  await page.reload();
  await page.locator(`.qopen[data-open="${linked.searchParams.get('issue')}"]`).waitFor();
  assert.equal(await page.locator('#completedrows .qrow').count(), 53, 'deep selection reveals its page');
  await page.getByRole('button', { name: 'Hide completed history', exact: true }).click();
  assert.equal(await page.locator('#completedrows .qrow').count(), 0);
  assert(await page.getByRole('button', { name: 'Show 53 completed Issues', exact: true }).evaluate(el => document.activeElement === el));
  await page.getByRole('searchbox').fill('Completed fixture 0');
  await page.locator('#completedrows .qrow').first().waitFor();
  assert.equal(await page.locator('#completedrows .qrow').count(), 1, 'search reveals completed matches');
  await page.getByRole('searchbox').fill('');
  await page.setViewportSize({ width: 375, height: 812 });
  const who = page.locator(`.qrow[data-id="${assigned.id}"] .who`);
  assert(await who.isVisible());
  assert.match(await who.innerText(), /worker-with-a-long-name/);
  assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await page.getByRole('button', { name: '1 Needs attention', exact: true }).click();
  assert.equal(await page.locator('.qrow').count(), 1);
  assert.match(await page.locator('.qrow').innerText(), /Triage before more work/);

  // Completed-only CTA must bring its destination inside the viewport, in either layout.
  await page.route('**/api/snapshot', async route => {
    const response = await route.fetch();
    const data = await response.json();
    data.issues = data.issues.filter(i => i.column === 'done');
    await route.fulfill({ response, json: data, headers: { ...response.headers(), etag: 'closed-only' } });
  });
  for (const layout of ['columns', 'queue']) {
    const fresh = new URL(url); fresh.search = `?layout=${layout}`;
    await page.goto(fresh.href);
    await page.getByRole('button', { name: 'View completed', exact: true }).click();
    const target = page.locator(layout === 'columns' ? '[data-drop="done"] .card' : '#completedrows .qopen').first();
    assert(await target.evaluate(el => {
      const r = el.getBoundingClientRect();
      return r.left >= 0 && r.right <= innerWidth && r.top >= 0 && r.top < innerHeight;
    }), `${layout} completed work is in the viewport`);
  }
  console.log('Populated board priority and history checks passed');
}).catch(error => { console.error(error); process.exitCode = 1; });
