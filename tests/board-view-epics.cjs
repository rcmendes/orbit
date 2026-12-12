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
  // Epics pin to the head of their lane, ahead of loose cards.
  const laneList = page.locator('.list', { has: epicCard });
  assert.equal(await laneList.locator('> *').first().getAttribute('aria-label'), await epicCard.getAttribute('aria-label'));
  // The head chip reports descendant progress, not a status of its own.
  assert.equal(await epicCard.locator('.chip.epicprog').textContent(), '0/2');
  assert.equal(await epicCard.locator('.chip.status').count(), 0);
  assert.equal(await epicCard.locator('.notready').count(), 0);
  // Grouping is governed by the Decks switch alone: off, the epic is a flat pinned card.
  assert.equal(await page.locator('.deck').count(), 0);
  await page.getByRole('button', { name: /^Filters/ }).click();
  await page.locator('#decks').check();
  const deck = page.locator('.deck', { has: epicCard });
  assert.equal(await deck.count(), 1);
  assert.equal(await laneList.locator('> *').first().locator('.card').getAttribute('aria-label'), await epicCard.getAttribute('aria-label'));
  await deck.getByRole('button', { name: /2 more cards, spread/ }).click();
  assert.equal(await deck.locator('.deckmember .card').count(), 2);
  // Resolving a sub-issue advances the head progress chip.
  orbit('done', slice.id, '--by', 'tester');
  await page.waitForFunction(() => document.querySelector('.card.epic .chip.epicprog')?.textContent === '1/2');
}).catch(error => { console.error(error); process.exitCode = 1; });
