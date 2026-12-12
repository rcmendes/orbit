// Single browser check example: NODE_PATH=<playwright node_modules> node tests/board-view-toolbar.cjs
const { execFileSync, spawn } = require('node:child_process');
const { mkdtempSync, rmSync } = require('node:fs');
const { tmpdir } = require('node:os');
const { resolve, join } = require('node:path');
const { createInterface } = require('node:readline');
const { chromium } = require('playwright');

exports.withBoard = async (check) => {
  const anchor = mkdtempSync(join(tmpdir(), 'orbit-browser-'));
  const binary = resolve(process.env.ORBIT_BIN || 'target/debug/orbit');
  const orbit = (...args) => {
    const result = JSON.parse(execFileSync(binary, [...args, '--json'], { cwd: anchor, encoding: 'utf8' }));
    if (!result.ok) throw new Error(JSON.stringify(result.error));
    return result.data;
  };
  let server, browser;
  try {
    execFileSync('git', ['init', '-q', anchor]);
    execFileSync('git', ['-C', anchor, 'config', 'user.name', 'Browser test']);
    execFileSync('git', ['-C', anchor, 'config', 'user.email', 'browser@example.test']);
    orbit('init', '--agents', 'none', '--slug', 'browser');
    server = spawn(binary, ['board', 'view', '--no-open', '--port', '0', '--by', 'tester'], { cwd: anchor, stdio: ['ignore', 'pipe', 'pipe'] });
    const url = await new Promise((done, fail) => {
      const timeout = setTimeout(() => fail(new Error('Board server startup timed out')), 30000);
      const lines = createInterface({ input: server.stdout });
      lines.once('line', line => { clearTimeout(timeout); lines.close(); done(line.replace(/^orbit board view: /, '')); });
      server.once('error', error => { clearTimeout(timeout); fail(error); });
      server.once('exit', code => { clearTimeout(timeout); fail(new Error(`Board server exited: ${code}`)); });
    });
    browser = await chromium.launch({ executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE || undefined });
    const page = await browser.newPage();
    page.setDefaultTimeout(10000);
    await check({ page, orbit, anchor, url });
  } finally {
    if (browser) await browser.close();
    if (server && server.exitCode === null) {
      const exited = new Promise(done => server.once('exit', done));
      server.kill();
      await exited;
    }
    rmSync(anchor, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
  }
};
