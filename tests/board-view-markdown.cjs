const assert = require('node:assert/strict');
const { withBoard } = require('../scripts/board-view-test.cjs');

withBoard(async ({ page, orbit, url }) => {
  const body = `## Problem Statement

Make section headings readable.

## User Stories

### Reviewer story

Keep the heading hierarchy.

## Acceptance Criteria

- [ ] Pending **bold** and *italic*
- [x] Complete with ~~obsolete~~ text
  - [X] Nested complete
  - Ordinary child
- [ ] Read \`[x]\` literally

3. Third
4. Fourth

| Feature | State |
| :--- | ---: |
| Checklist | **Done** |
| Escaped \\| pipe | Pending |

> **Quoted** text
> - Quoted list

__Strong__ and _emphasis_ and snake_case_name and [**safe link**](https://example.com).

<script>window.markdownInjected = true</script>
[unsafe](javascript:alert(1))

\`\`\`js
- [ ] code, not a checkbox
\`\`\`
`;
  const issue = orbit('add', 'Markdown fixture', '--body', body);
  const target = new URL(url); target.searchParams.set('issue', issue.id);
  await page.goto(target.href);
  await page.getByRole('button', { name: 'See more' }).click();
  async function check(md) {
    assert.equal(await md.locator('input[type=checkbox]').count(), 4);
    assert.equal(await md.locator('input:checked').count(), 2);
    assert.equal(await md.locator('input:enabled').count(), 0);
    assert.equal(await md.locator('li li').count(), 2);
    assert.equal(await md.locator('ol').getAttribute('start'), '3');
    assert.equal(await md.locator('th').count(), 2);
    assert.equal(await md.locator('td').count(), 4);
    assert.match(await md.locator('tbody').innerText(), /Escaped \| pipe/);
    assert.equal(await md.locator('td strong').innerText(), 'Done');
    assert.equal(await md.locator('del').innerText(), 'obsolete');
    assert.equal(await md.locator('blockquote strong').innerText(), 'Quoted');
    assert.equal(await md.locator('blockquote li').innerText(), 'Quoted list');
    assert.equal(await md.locator('a strong').innerText(), 'safe link');
    assert.equal(await md.locator('a').count(), 1);
    assert.equal(await md.locator('script').count(), 0);
    assert.match(await md.innerText(), /snake_case_name/);
    assert.match(await md.locator('pre code').innerText(), /- \[ \] code/);
    assert.equal(await page.evaluate(() => window.markdownInjected), undefined);
  }
  await page.locator('#issue .md input[type=checkbox]').first().waitFor();
  await check(page.locator('#issue .md'));
  for (const colorScheme of ['light', 'dark']) {
    await page.emulateMedia({ colorScheme });
    const styles = await page.locator('#issue .md').evaluate(md => {
      const heading = text => [...md.querySelectorAll('h3,h4,h5,h6')].find(el => el.textContent === text);
      const pick = el => { const s = getComputedStyle(el); return { size: parseFloat(s.fontSize), color: s.color, weight: s.fontWeight }; };
      return { problem: pick(heading('Problem Statement')), stories: pick(heading('User Stories')), story: pick(heading('Reviewer story')), body: pick(md.querySelector('p')) };
    });
    assert.deepEqual(styles.problem, styles.stories, 'Peer sections have identical typography');
    assert(styles.problem.size > styles.story.size && styles.story.size > styles.body.size);
    assert.equal(styles.problem.weight, '600');
  }
  await page.setViewportSize({ width: 375, height: 812 });
  assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  console.log('Board Markdown checks passed');
}).catch(error => { console.error(error); process.exitCode = 1; });
