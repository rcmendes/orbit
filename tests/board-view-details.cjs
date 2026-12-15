const assert = require('node:assert/strict');
const { withBoard } = require('../scripts/board-view-test.cjs');

withBoard(async ({ page, orbit, url }) => {
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  const body = 'Initial context with **important scope**.\n\nA second introductory paragraph.\n\n## User stories\n\n- As a reviewer, I can inspect the complete specification.\n\n## Acceptance criteria\n\n- [ ] Keep the board position.\n';
  const issue = orbit('add', 'Details fixture', '--body', body);
  for (let n = 1; n <= 5; n++) orbit('comment', 'add', issue.id, '--body', `Comment ${n}`, '--by', 'tester');
  const child = orbit('add', 'Child fixture', '--parent', issue.id, '--body', 'Child context.');
  const doneChild = orbit('add', 'Completed child', '--parent', issue.id);
  orbit('done', doneChild.id, '--by', 'tester');
  const activeChild = orbit('add', 'Active child', '--parent', issue.id);
  orbit('assign', activeChild.id, '--to', 'tester');
  const canceledChild = orbit('add', 'Canceled child', '--parent', issue.id);
  orbit('cancel', canceledChild.id, '--by', 'tester');
  const linked = orbit('add', 'Related fixture', '--body', 'Related context.');
  orbit('link', 'add', issue.id, '--to', linked.id);
  let fail = true;
  await page.route('**/api/show/**', route => fail ? route.fulfill({ status: 503, body: '{}' }) : route.continue());
  const target = new URL(url); target.searchParams.set('issue', issue.id);
  await page.goto(target.href);
  const pane = page.locator('#drawer'), modal = page.locator('#issue');
  async function closeIssue(action = () => modal.getByRole('button', { name: 'Close issue' }).click()) {
    await modal.evaluate(el => { window.issueCloseObserved = false; el.addEventListener('close', () => { window.issueCloseObserved = true; }, { once: true }); });
    await action();
    await page.waitForFunction(() => window.issueCloseObserved);
  }
  await pane.getByRole('button', { name: 'Retry', exact: true }).waitFor();
  fail = false;
  await pane.getByRole('button', { name: 'Retry', exact: true }).click();
  await pane.getByRole('button', { name: 'See more' }).waitFor();
  assert.match(await pane.locator('.overview').innerText(), /A second introductory paragraph/);
  assert.doesNotMatch(await pane.innerText(), /As a reviewer|Acceptance criteria|Comment 1/);
  assert.equal(await pane.locator('.overview strong').innerText(), 'important scope');
  assert.equal(await pane.getByRole('button', { name: 'Move…', exact: true }).count(), 1);
  assert.equal(await pane.getByRole('heading', { name: 'Move', exact: true }).count(), 0);
  await page.screenshot({ path: '/private/tmp/orbit237-preview-light.png' });
  await pane.getByRole('button', { name: 'See more' }).click();
  await modal.locator('.md input[type=checkbox]').waitFor();
  await page.screenshot({ path: '/private/tmp/orbit237-expanded-light.png' });
  assert.equal(await modal.locator('.comment').count(), 5);
  for (const [id, category] of [[child.id, 'todo'], [doneChild.id, 'done'], [activeChild.id, 'active'], [canceledChild.id, 'canceled']]) {
    const glyph = modal.locator(`[data-act="sub-${id}"] svg.sub-status`);
    assert.equal(await glyph.getAttribute('data-status'), category);
    assert.equal(await glyph.getAttribute('aria-hidden'), 'true');
    assert.equal(await glyph.locator('path').count(), category === 'todo' ? 0 : 1);
    assert(await modal.locator(`[data-act="sub-${id}"] small`).innerText());
  }
  assert.match(await modal.innerText(), /As a reviewer/);
  assert.match(await modal.locator('.issuerail').innerText(), /Properties|Related fixture/);
  await modal.evaluate(el => el.scrollTop = 400);
  const close = await modal.getByRole('button', { name: 'Close issue' }).boundingBox();
  assert(close.y >= 0 && close.y < 100, 'Header actions remain visible');
  await modal.getByRole('button', { name: 'Move…', exact: true }).click();
  await modal.getByRole('menu').waitFor();
  await page.keyboard.press('Escape');
  assert(await modal.evaluate(el => el.open), 'Escape closes the menu first');
  await closeIssue(() => page.keyboard.press('Escape'));
  await page.waitForFunction(() => !document.querySelector('#issue').open);
  assert(await pane.getByRole('button', { name: 'See more' }).evaluate(el => document.activeElement === el));
  await pane.getByRole('button', { name: /^Comments/ }).click();
  assert(await modal.locator('#issue-comments').evaluate(el => el === document.activeElement));
  await closeIssue();
  await pane.getByRole('button', { name: /^Sub-issues/ }).click();
  await modal.locator(`[data-act="sub-${child.id}"]`).click();
  await modal.getByRole('heading', { name: 'Child fixture', exact: true }).waitFor();
  await modal.locator('.md').waitFor();
  await closeIssue(() => page.keyboard.press('Escape'));
  await pane.getByRole('button', { name: 'Close', exact: true }).click();
  await page.getByRole('radio', { name: 'Queue' }).click();
  await page.locator(`.qopen[data-open="${issue.id}"]`).click();
  const queue = page.locator('.qdetail');
  await queue.getByRole('button', { name: 'See more' }).click();
  await modal.locator('.comment').first().waitFor();
  // Polling must preserve the expanded issue and restore focus to a replaced Queue opener.
  await page.waitForResponse(r => new URL(r.url()).pathname === '/api/snapshot');
  orbit('comment', 'add', issue.id, '--body', 'Live comment', '--by', 'tester');
  await page.waitForFunction(() => document.querySelectorAll('#issue .comment').length === 6);
  await closeIssue();
  await page.waitForFunction(() => document.activeElement === document.querySelector('.qdetail [data-act="expand-issue"]'));
  assert(await queue.getByRole('button', { name: 'See more' }).evaluate(el => document.activeElement === el));
  await queue.getByRole('button', { name: 'See more' }).click();
  await page.setViewportSize({ width: 375, height: 812 });
  await closeIssue();
  assert(await pane.evaluate(el => el.classList.contains('open')));
  await pane.getByRole('button', { name: 'See more' }).click();
  await page.setViewportSize({ width: 1280, height: 800 });
  await closeIssue();
  assert(!await pane.evaluate(el => el.classList.contains('open')));
  assert(!await page.locator('.app').evaluate(el => el.inert));
  for (const colorScheme of ['light', 'dark']) {
    await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
    await page.setViewportSize({ width: 375, height: 812 });
    await page.locator(`.qopen[data-open="${issue.id}"]`).click();
    await pane.getByRole('button', { name: 'See more' }).click();
    await modal.getByRole('button', { name: 'Move…', exact: true }).click();
    await modal.getByRole('menu').waitFor();
    assert(await modal.getByRole('menu').evaluate(el => el.contains(document.activeElement)));
    await page.keyboard.press('Escape');
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    assert(await modal.evaluate(el => el.scrollWidth <= el.clientWidth));
    await closeIssue(() => page.keyboard.press('Escape'));
    assert(await pane.getByRole('button', { name: 'See more' }).evaluate(el => document.activeElement === el));
    await page.keyboard.press('Escape');
    await page.setViewportSize({ width: 1280, height: 800 });
  }
  // Exercise a confirmation on top of the Issue modal, then let the guarded write run.
  await page.route('**/api/move', route => route.request().postDataJSON().confirmed ? route.continue() : route.fulfill({
    status: 409, contentType: 'application/json', body: JSON.stringify({ error: { code: 'CONFIRM_REQUIRED',
      confirm: { title: 'Confirm test move', body: 'Move the related issue into progress.', ok: 'Move issue' } } })
  }));
  await page.locator(`.qopen[data-open="${linked.id}"]`).click();
  await queue.getByRole('button', { name: 'See more' }).click();
  await modal.getByRole('button', { name: 'Move…', exact: true }).click();
  await modal.getByRole('menuitem', { name: /Move to In progress/i }).click();
  await page.locator('#dlg[open] .btn.primary').click();
  await page.waitForFunction(() => document.querySelector('#issue .issueprops')?.textContent.includes('In progress'));
  assert.match(await modal.locator('.toast').innerText(), /./, 'Write feedback is visible in the top layer');
  assert.doesNotMatch(await modal.locator('.toast').innerText(), /null/);
  assert.equal(orbit('show', linked.id).status, 'in_progress');
  orbit('checkpoint', linked.id, '--by', 'tester', '--progress', 'Layout implemented.', '--next', 'Review keyboard access.', '--blocker', 'Awaiting review.');
  await modal.getByText('Layout implemented.', { exact: true }).waitFor();
  assert.match(await modal.locator('.attention').innerText(), /Awaiting review/);
  await closeIssue();
  await page.locator(`.qopen[data-open="${issue.id}"]`).click();
  await page.screenshot({ path: '/private/tmp/orbit237-preview-dark.png' });
  await queue.getByRole('button', { name: 'See more' }).click();
  await page.screenshot({ path: '/private/tmp/orbit237-expanded-dark.png' });
  const summaries = await page.evaluate(() => [
    overviewEl('First block.\n\nSecond block.').innerText,
    overviewEl('## User stories\n\nHidden story.').innerText,
    overviewEl('```md\n## User stories\n```\n\nIntro text.\n\n## User stories\n\nHidden story.').innerText,
    overviewEl('Longword '.repeat(200)).innerText,
    overviewEl('Word\t'.repeat(201)).innerText,
    overviewEl('Word '.repeat(150) + '\n\n' + 'Word '.repeat(100) + '\n\n## User stories').innerText
  ]);
  assert.equal(summaries[0], 'First block.');
  assert.doesNotMatch(summaries[1], /Hidden story/);
  assert.match(summaries[2], /Intro text/);
  assert.doesNotMatch(summaries[2], /Hidden story/);
  assert.equal(summaries[3].trim().split(/\s+/).length, 200);
  assert(!summaries[3].endsWith('…'));
  for (const summary of summaries.slice(4)) {
    assert.equal(summary.trim().split(/\s+/).length, 200);
    assert(summary.endsWith('…'));
  }
  assert.deepEqual(errors, []);
  console.log('Board preview and expanded issue checks passed');
}).catch(error => { console.error(error); process.exitCode = 1; });
