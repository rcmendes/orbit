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
  // One line per overview block: a detached element's innerText has no block breaks.
  const summaries = await page.evaluate(() => {
    const txt = el => [...el.children].map(c => c.textContent.trim()).join('\n');
    return [
      overviewEl('First block.\n\nSecond block.\n\n## Next\n\nHidden.'),
      overviewEl('## What to build\n\nBuild it.\n\n## Acceptance criteria\n\n- [ ] Hidden.'),
      overviewEl('```md\n## Fenced\n```\n\nIntro text.\n\n## Next\n\nHidden.'),
      overviewEl('## Problem\n\nWhy.\n\n## Solution\n\nHow.\n\n## User Stories\n\nHidden.', ['Solution', '2. problem:', 'Missing']),
      overviewEl('## Problem\n\nWhy.\n\n## Solution\n\nHow.', ['Missing']),
      overviewEl('Lead.\n\n## Solution\n\nHow.', ['Solution']),
      overviewEl('Longword '.repeat(200)),
      overviewEl('Word\t'.repeat(201)),
      overviewEl('## A\n\n' + 'Word '.repeat(150) + '\n\n## B\n\n' + 'Word '.repeat(100), ['A', 'B']),
      overviewEl('## Only heading'),
      overviewEl('Body.', 'not-a-list')
    ].map(txt);
  });
  const words = text => text.split('\n').filter(line => line.length > 1).join(' ').trim().split(/\s+/).length;
  assert.equal(summaries[0], 'First block.\nSecond block.');
  assert.equal(summaries[1], 'Build it.');
  assert.match(summaries[2], /Intro text/);
  assert.doesNotMatch(summaries[2], /Hidden/);
  assert.equal(summaries[3], 'Solution\nHow.\nProblem\nWhy.');
  assert.equal(summaries[4], 'Why.');
  assert.equal(summaries[5], 'How.');
  assert.equal(words(summaries[6]), 200);
  assert(!summaries[6].endsWith('…'));
  assert.equal(words(summaries[7]), 200);
  assert(summaries[7].endsWith('…'));
  assert.equal(words(summaries[8]), 200);
  assert(summaries[8].startsWith('A\n') && summaries[8].includes('\nB\n') && summaries[8].endsWith('…'));
  assert.match(summaries[9], /Open the issue/);
  assert.equal(summaries[10], 'Body.');
  assert.deepEqual(errors, []);
  console.log('Board preview and expanded issue checks passed');
}).catch(error => { console.error(error); process.exitCode = 1; });
