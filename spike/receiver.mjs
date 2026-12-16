// Throwaway phone-test receiver (plan Task S). Not production code.
// Run: node spike/receiver.mjs   → listens on 0.0.0.0:8765, saves to spike/inbox/
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { fileURLToPath } from 'node:url';

const PORT = 8765;
const inbox = path.join(path.dirname(fileURLToPath(import.meta.url)), 'inbox');
fs.mkdirSync(inbox, { recursive: true });

const mb = (n) => (n / 1048576).toFixed(1) + ' MB';
const json = (res, code, obj) => {
  res.writeHead(code, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify(obj));
};

http.createServer((req, res) => {
  const url = new URL(req.url, 'http://x');
  console.log(`\n→ ${req.method} ${req.url} from ${req.socket.remoteAddress}`);
  console.log('  headers:', JSON.stringify({
    'content-length': req.headers['content-length'],
    'content-type': req.headers['content-type'],
    'x-filename': req.headers['x-filename'],
  }));

  if (url.searchParams.get('fail') === '1') {
    req.resume();
    return json(res, 401, { error: 'test error: wrong pairing code' });
  }
  if (req.method === 'GET') return json(res, 200, { app: 'transfer-spike', name: os.hostname() });
  if (req.method !== 'POST') return json(res, 405, { error: 'POST only' });

  const raw = req.headers['x-filename'] ? decodeURIComponent(req.headers['x-filename']) : `file-${Date.now()}`;
  const name = path.basename(raw.replace(/\\/g, '/')).replace(/[<>:"|?*\x00-\x1f]/g, '_') || `file-${Date.now()}`;
  const dest = path.join(inbox, `${Date.now()}-${name}`);
  const out = fs.createWriteStream(dest);
  const start = Date.now();
  let bytes = 0, last = 0;

  const tick = setInterval(() => {
    const s = (Date.now() - start) / 1000;
    console.log(`  ${s.toFixed(0)}s  ${mb(bytes)}  (+${mb(bytes - last)}/s)`);
    last = bytes;
  }, 1000);

  req.on('data', (c) => { bytes += c.length; });
  req.pipe(out);
  req.on('aborted', () => console.log(`  ✗ ABORTED by phone after ${mb(bytes)}`));
  req.on('close', () => clearInterval(tick));
  out.on('finish', () => {
    const s = (Date.now() - start) / 1000;
    if (req.readableAborted || req.aborted) {
      fs.rmSync(dest, { force: true });
      return;
    }
    console.log(`  ✓ saved ${name}  ${mb(bytes)} in ${s.toFixed(1)}s  (${mb(bytes / Math.max(s, 0.001))}/s)`);
    json(res, 201, { saved: name, bytes, seconds: s });
  });
}).listen(PORT, '0.0.0.0', () => {
  const ips = Object.entries(os.networkInterfaces())
    .flatMap(([n, a]) => a.filter((x) => x.family === 'IPv4' && !x.internal).map((x) => `${x.address}  (${n})`));
  console.log(`Spike receiver on port ${PORT}. Saving to ${inbox}`);
  console.log('Reachable at:\n  ' + ips.map((i) => `http://${i.split(' ')[0]}:${PORT}   ${i.split('  ')[1]}`).join('\n  '));
  console.log(`  http://${os.hostname()}.local:${PORT}`);
});
