// Simulates the iPhone Shortcut: ping, then upload each file (raw body) or send text.
// Usage:
//   node scripts/fake-phone.mjs <baseUrl> <token> <file...>
//   node scripts/fake-phone.mjs <baseUrl> <token> --text "hello"   |   --url "https://apple.com"
import fs from 'node:fs';
import path from 'node:path';
import { Readable } from 'node:stream';

const [base, token, ...rest] = process.argv.slice(2);
if (!base || !token || rest.length === 0) {
  console.error('usage: fake-phone.mjs <baseUrl> <token> <file...> | --text <t> | --url <u>');
  process.exit(2);
}
const auth = { 'X-Transfer-Token': token };

const ping = await fetch(`${base}/ping`, { headers: auth });
const who = await ping.json();
if (ping.status !== 200 || who.app !== 'transfer') {
  console.error('ping failed:', ping.status, who);
  process.exit(1);
}
console.log(`→ ${who.name} (v${who.version})`);

let failed = false;
if (rest[0] === '--text' || rest[0] === '--url') {
  const r = await fetch(`${base}/text`, {
    method: 'POST',
    headers: { ...auth, 'X-Kind': rest[0] === '--url' ? 'url' : 'text' },
    body: rest[1] ?? '',
  });
  const body = await r.json();
  console.log(r.status, body);
  failed = !r.ok;
} else {
  for (const file of rest) {
    const size = fs.statSync(file).size;
    const t0 = Date.now();
    const r = await fetch(`${base}/upload`, {
      method: 'POST',
      headers: { ...auth, 'X-Filename': encodeURIComponent(path.basename(file)), 'Content-Length': String(size) },
      body: Readable.toWeb(fs.createReadStream(file)),
      duplex: 'half',
    });
    const body = await r.json();
    const s = (Date.now() - t0) / 1000;
    console.log(`${r.status} ${JSON.stringify(body)}  ${(size / 1048576).toFixed(1)} MB in ${s.toFixed(1)}s`);
    if (!r.ok) failed = true;
  }
}
process.exit(failed ? 1 : 0);
