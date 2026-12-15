const assert = require('node:assert/strict');
const { withBoard } = require('../scripts/board-view-test.cjs');
withBoard(async ({ page, orbit, url }) => {
  const epic = orbit('add', 'Epic anchor', '--type', 'epic');
  orbit('add', 'Loose chore');
  const slice = orbit('add', 'First slice', '--parent', epic.id, '--type', 'task');
  orbit('add', 'Second slice', '--parent', epic.id, '--type', 'task');
  await page.goto(url);
  const epicCard = page.getByRole('article', { name: /Epic anchor/ });
  await epicCard.waitFor();
  // Epics pin to the head of their lane, ahead of loose cards, with same-lane sub-issues spread beneath even with Decks off.
  const laneList = page.locator('.list', { has: epicCard });
  const deck = page.locator('.deck.open', { has: epicCard });
  assert.equal(await deck.count(), 1);
  assert.equal(await laneList.locator('> *').first().locator('.card').first().getAttribute('aria-label'), await epicCard.getAttribute('aria-label'));
  assert.equal(await deck.locator('.deckmember .card').count(), 2);
  // The head chip reports descendant progress, not a status of its own.
  assert.equal(await epicCard.locator('.chip.epicprog').textContent(), '0/2');
  assert.equal(await epicCard.locator('.chip.status').count(), 0);
  assert.equal(await epicCard.locator('.notready').count(), 0);

  // Deck disclosure never competes with opening the Parent's details.
  await page.locator('#viewoptions summary').click();
  await page.getByRole('checkbox', { name: 'Group into decks' }).check();
  await page.keyboard.press('Escape');
  const control = page.locator(`[data-deck="${epic.id}"]`);
  assert.equal(await control.getAttribute('aria-expanded'), 'false');
  assert.equal(await epicCard.locator('> button.deckcount').count(), 1);
  assert.equal(await control.innerText(), '');
  assert.equal(await control.locator('svg').getAttribute('aria-hidden'), 'true');
  assert.match(await control.getAttribute('title'), /Expand deck/);
  const position = await epicCard.evaluate(card => {
    const icon = card.querySelector('.deckcount').getBoundingClientRect(), box = card.getBoundingClientRect();
    const footer = card.querySelector('.cardfooter').getBoundingClientRect();
    return { right: box.right - icon.right, bottom: box.bottom - icon.bottom, contentRight: footer.right - parseFloat(getComputedStyle(card.querySelector('.cardfooter')).paddingRight), iconLeft: icon.left };
  });
  assert(position.right >= 0 && position.right <= 12 && position.bottom >= 0 && position.bottom <= 10);
  assert(position.contentRight <= position.iconLeft, 'Footer content reserves the icon hit area');

  await epicCard.locator('.head .key').click();
  await page.locator('#drawer.open #dtitle').waitFor();
  assert.equal(await page.locator('#dtitle').innerText(), 'Epic anchor');
  assert.equal(await control.getAttribute('aria-expanded'), 'false');
  await page.keyboard.press('Escape');
  await control.click();
  assert.equal(await control.getAttribute('aria-expanded'), 'true');
  assert.match(await control.getAttribute('title'), /Collapse deck/);
  assert.equal(await page.locator('#drawer.open').count(), 0);
  assert(await control.evaluate(el => el === document.activeElement));
  await epicCard.locator('.foot').first().click();
  await page.locator('#drawer.open').waitFor();
  assert.equal(await control.getAttribute('aria-expanded'), 'true');
  await page.keyboard.press('Escape');
  await control.focus();
  await page.keyboard.press('Enter');
  assert.equal(await control.getAttribute('aria-expanded'), 'false');
  assert.equal(await page.locator('#drawer.open').count(), 0);
  await epicCard.focus();
  await page.keyboard.press('Enter');
  await page.locator('#drawer.open').waitFor();
  assert.equal(await control.getAttribute('aria-expanded'), 'false');
  await page.keyboard.press('Escape');
  await epicCard.getByRole('button', { name: /^Move / }).click();
  await page.getByRole('menu').waitFor();
  assert.equal(await control.getAttribute('aria-expanded'), 'false');
  assert.equal(await page.locator('#drawer.open').count(), 0);
  await page.keyboard.press('Escape');
  await control.focus();
  await page.keyboard.press('Space');
  assert.equal(await control.getAttribute('aria-expanded'), 'true');
  await page.setViewportSize({ width: 375, height: 812 });
  const hitArea = await control.boundingBox();
  assert(hitArea.width >= 44 && hitArea.height >= 44);
  await control.click();
  assert.equal(await control.getAttribute('aria-expanded'), 'false');
  assert.equal(await page.locator('#drawer.open').count(), 0);
  await control.click();
  await page.setViewportSize({ width: 1280, height: 720 });
  // Resolving a sub-issue advances the head progress chip.
  orbit('done', slice.id, '--by', 'tester');
  await page.waitForFunction(() => document.querySelector('.card.epic .chip.epicprog')?.textContent === '1/2');
}).catch(error => { console.error(error); process.exitCode = 1; });
