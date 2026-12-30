// How much of a core each built engine takes with eight keys held, in blocks of 128 as a browser asks for them: node web/cost.mjs [ids...]
import fs from 'fs'; import path from 'path';
const root = path.join(import.meta.dirname, '../target/web'), asked = process.argv.slice(2);
for (const [id, name] of JSON.parse(fs.readFileSync(path.join(root, 'synths.json')))) {
  if (asked.length && !asked.includes(id)) continue;
  const x = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(root, id, 'engine.wasm'))), {}).exports;
  x.start(48000);
  const midi = m => { new Uint32Array(x.memory.buffer, x.messages(), 4).set([1, 0, m[0] | m[1] << 8 | m[2] << 16, 0]); x.hear(1); };
  for (let i = 0; i < 8; i++) midi([0x90, 36 + i * 5, 100]);
  const times = [], n = 48000 * 2 / 128;
  let peak = 0;
  for (let i = -n / 4; i < n; i++) {
    const t = performance.now();
    x.render(128);
    if (i >= 0) times.push(performance.now() - t);
    for (const v of new Float32Array(x.memory.buffer, x.left(), 128)) peak = Math.max(peak, Math.abs(v));
  }
  times.sort((a, b) => a - b);
  const block = 128 / 48, share = t => (t / block * 100).toFixed(1).padStart(5) + ' %';
  console.log(name.padEnd(16), 'mean', share(times.reduce((a, b) => a + b) / times.length), ' 99th', share(times[Math.floor(n * .99)]), ' worst', share(times.at(-1)), ' peak', peak.toFixed(2));
}
