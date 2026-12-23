// Photographs the sets in rooms.js:  node render.mjs <output folder> [names]
// Needs playwright-core (found from the folder it runs in) and Microsoft Edge or Chrome.
import { createServer } from 'http';
import { readFileSync, writeFileSync, mkdirSync } from 'fs';
import { createRequire } from 'module';
import { dirname, join } from 'path';
import { fileURLToPath } from 'url';

const { chromium } = createRequire(join(process.cwd(), 'x.js'))('playwright-core');
const here = dirname(fileURLToPath(import.meta.url));
const vendor = join(here, '../../../public/vendor/three');
const [out, ...only] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const server = createServer((q, r) => {
  const p = q.url.split('?')[0];
  if (p === '/') { r.setHeader('content-type', 'text/html'); return r.end('<body><script type="module" src="/rooms.js"></script>'); }
  try {
    r.setHeader('content-type', 'text/javascript');
    r.end(readFileSync(p.startsWith('/three/') ? join(vendor, p.slice(7).replace(/\.\./g, '')) : join(here, 'rooms.js')));
  } catch { r.statusCode = 404; r.end(); }
}).listen(0, '127.0.0.1');
await new Promise((ok) => server.once('listening', ok));
const browser = await chromium.launch({ channel: 'msedge', headless: true, args: ['--use-angle=d3d11', '--ignore-gpu-blocklist'] });
const page = await browser.newPage();
page.on('console', (m) => m.type() === 'error' && console.log(m.text().slice(0, 300)));
page.on('pageerror', (e) => console.log(String(e).slice(0, 300)));
await page.goto(`http://127.0.0.1:${server.address().port}/`);
await page.waitForFunction('window.ready', null, { timeout: 20000 });
for (const name of only.length ? only : await page.evaluate('names')) {
  const shots = await page.evaluate((n) => window.draw(n), name);
  shots.forEach((s, i) => writeFileSync(join(out, `${name}-${['lit', 'id', 'normal'][i]}.png`), Buffer.from(s.split(',')[1], 'base64')));
  console.log(name);
}
await browser.close();
server.close();
