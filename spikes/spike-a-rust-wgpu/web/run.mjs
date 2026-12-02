// Spike (a), parte web: executa o harness em WASM + WebGPU no Chrome e no Firefox instalados (puppeteer-core).
// Uso: node run.mjs [chrome|firefox|all] [camadas] [lado] [quadros] [rgba8|rgba16f] [cenario] [mips 0|1]
// Pré-requisito: `build.sh` (gera ./pkg com wasm-bindgen).
import http from 'node:http';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import puppeteer from 'puppeteer-core';

const here = path.dirname(fileURLToPath(import.meta.url));
const which = process.argv[2] || 'all';
const layers = process.argv[3] || '8';
const size = process.argv[4] || '2048';
const frames = process.argv[5] || '300';
const fmt = process.argv[6] || 'rgba8';
const scenario = process.argv[7] || 'pan';
const mips = process.argv[8] || '0';

const BROWSERS = {
  chrome: {
    product: 'chrome',
    path: process.env.CHROME || 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
    args: ['--no-first-run', '--enable-unsafe-webgpu', '--enable-features=Vulkan', '--ignore-gpu-blocklist'],
  },
  firefox: {
    product: 'firefox',
    path: process.env.FIREFOX || 'C:\\Program Files\\Mozilla Firefox\\firefox.exe',
    args: [],
    prefs: { 'dom.webgpu.enabled': true, 'gfx.webgpu.ignore-blocklist': true },
  },
};

const PAGE = `<!doctype html><meta charset="utf-8"><script type="module">
const p = new URLSearchParams(location.search);
window.__info = { ua: navigator.userAgent, gpu: !!navigator.gpu };
try {
  const mod = await import('/pkg/spike_a_harness.js');
  await mod.default();
  window.__out = await mod.run_web(+p.get('layers'), +p.get('size'), +p.get('frames'), p.get('fmt') === 'rgba16f', p.get('scenario'), p.get('mips') === '1');
} catch (e) {
  window.__out = JSON.stringify({ erro: String(e && e.message || e) });
}
</script>`;

function serve() {
  const srv = http.createServer((req, res) => {
    const u = new URL(req.url, 'http://x');
    if (u.pathname === '/page.html') { res.writeHead(200, { 'Content-Type': 'text/html' }); return res.end(PAGE); }
    const f = path.join(here, decodeURIComponent(u.pathname));
    if (f.startsWith(here) && fs.existsSync(f) && fs.statSync(f).isFile()) {
      const type = f.endsWith('.wasm') ? 'application/wasm' : f.endsWith('.js') ? 'text/javascript' : 'application/octet-stream';
      res.writeHead(200, { 'Content-Type': type }); return res.end(fs.readFileSync(f));
    }
    res.writeHead(404); res.end('404');
  });
  return new Promise((r) => srv.listen(0, '127.0.0.1', () => r(srv)));
}

const srv = await serve();
const port = srv.address().port;
const out = {};
for (const name of which === 'all' ? ['chrome', 'firefox'] : [which]) {
  const b = BROWSERS[name];
  const userDir = fs.mkdtempSync(path.join(os.tmpdir(), `spike-a-${name}-`));
  let browser;
  try {
    browser = await puppeteer.launch({ executablePath: b.path, browser: b.product, headless: !process.env.HEADED, userDataDir: userDir, args: b.args, extraPrefsFirefox: b.prefs });
    const page = await browser.newPage();
    const logs = [];
    page.on('console', (m) => logs.push(m.text()));
    page.on('pageerror', (e) => logs.push('pageerror: ' + e.message));
    await page.goto(`http://127.0.0.1:${port}/page.html?layers=${layers}&size=${size}&frames=${frames}&fmt=${fmt}&scenario=${scenario}&mips=${mips}`);
    await page.waitForFunction('window.__out', { timeout: 600000 });
    const info = await page.evaluate('window.__info');
    const res = await page.evaluate('window.__out');
    let parsed; try { parsed = JSON.parse(res); } catch { parsed = { bruto: res }; }
    out[name] = { navegador: info, resultado: parsed, logs: logs.slice(0, 10) };
  } catch (e) {
    out[name] = { erro: String(e && e.message || e) };
  } finally {
    if (browser) await browser.close().catch(() => {});
  }
}
srv.close();
console.log(JSON.stringify(out, null, 2));
