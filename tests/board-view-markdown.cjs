const assert = require('node:assert/strict');
const { withBoard } = require('../scripts/board-view-test.cjs');

withBoard(async ({ page, orbit, url }) => {
  const body = `## Acceptance Criteria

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
  const pane = page.locator('#drawer .md');
  await pane.locator('input[type=checkbox]').first().waitFor();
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
  await check(pane);
  await page.getByRole('button', { name: 'Expand description' }).click();
  await check(page.locator('#dlg .md'));
  await page.setViewportSize({ width: 375, height: 812 });
  assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  console.log('Board Markdown checks passed');
}).catch(error => { console.error(error); process.exitCode = 1; });
