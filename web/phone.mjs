// The page on a phone that nobody hears: PLAYWRIGHT=<folder with playwright-core> node web/phone.mjs <folder with the page> [picture folder] [ids...]
import {createRequire} from 'module'; import http from 'http'; import fs from 'fs'; import path from 'path';
const {webkit, devices} = createRequire(path.join(process.env.PLAYWRIGHT ?? process.cwd(), 'x.js'))('playwright-core');
const [root, pictures = '', ...ids] = process.argv.slice(2);
const server = http.createServer((q, r) => {
  const p = path.join(root, decodeURI(q.url.split('?')[0]).replace(/\/$/, '/index.html'));
  if (!fs.existsSync(p)) { r.writeHead(404); return r.end(); }
  // no type for .wasm: the page must do without
  r.writeHead(200, {'content-type': {html: 'text/html', js: 'text/javascript', json: 'application/json'}[p.split('.').pop()] ?? 'application/octet-stream'});
  fs.createReadStream(p).pipe(r);
}).listen(0);
await new Promise(r => server.once('listening', r));
const mute = () => {
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (to, ...more) {
    if (!(to instanceof AudioDestinationNode)) return connect.call(this, to, ...more);
    const c = this.context, silent = c.createGain(), meter = globalThis.meter = c.createAnalyser();
    silent.gain.value = 0; meter.fftSize = 8192;
    connect.call(this, meter); connect.call(meter, silent); connect.call(silent, to);
    return to;
  };
  globalThis.loudest = async ms => { let most = 0; const x = new Float32Array(8192); for (const t = performance.now(); performance.now() - t < ms;) { globalThis.meter?.getFloatTimeDomainData(x); most = Math.max(most, Math.sqrt(x.reduce((a, b) => a + b * b, 0) / x.length)); await new Promise(r => setTimeout(r, 20)); } return most; };
};
const browser = await webkit.launch();
let bad = 0;
async function test(id, device) {
  const context = await browser.newContext({...devices[device]}), said = [];
  await context.addInitScript(mute);
  const page = await context.newPage();
  page.on('pageerror', e => said.push(e.message.slice(0, 200)));
  const check = (what, ok, ...n) => { if (!ok) said.push(`${what}: ${n}`); };
  try {
    await page.goto(`http://127.0.0.1:${server.address().port}/#${id}`);
    await page.waitForFunction(() => globalThis.synth?.drawn > 0, null, {timeout: 120000});
    if (id == 'polys78') await page.tap('#place'); else await page.tap('#start');
    await page.waitForFunction(() => synth.playing && synth.audio.state == 'running', null, {timeout: 120000});
    check('Tap to play goes', !await page.isVisible('#start'));
    if (pictures) await page.screenshot({path: path.join(pictures, `phone-${id}-${device.includes('land') ? 'wide' : 'tall'}.png`)});
    // fingers, as events: two keys at once, then one slides on
    const touch = (what, pointerId, sel) => page.evaluate(([what, pointerId, sel]) => {
      const e = document.querySelector(sel), r = e.getBoundingClientRect();
      const keys = document.getElementById('keys');
      keys.setPointerCapture = () => {};
      keys.dispatchEvent(new PointerEvent(what, {pointerId, pointerType: 'touch', clientX: r.left + r.width / 2, clientY: r.bottom - 8, bubbles: true}));
    }, [what, pointerId, sel]);
    const lit = () => page.locator('#keys i.on').count();
    await touch('pointerdown', 5, '#keys i:nth-child(1)');
    const heard = await page.evaluate(() => loudest(400));
    check('a key', heard > 1e-3, heard);
    await touch('pointerdown', 6, '#keys i:nth-child(5)');
    check('two keys', await lit() == 2, await lit());
    await touch('pointermove', 6, '#keys i:nth-child(8)');
    check('a slide', await lit() == 2 && await page.locator('#keys i:nth-child(8).on').count() == 1);
    await touch('pointerup', 5, '#keys i:nth-child(1)'); await touch('pointerup', 6, '#keys i:nth-child(8)');
    check('all up', await lit() == 0, await lit());
    for (let i = 0; i < 3; i++) await page.tap('#higher');
    check('no key above 127', await page.evaluate(() => Math.max(...[...document.querySelectorAll('#keys i')].map(k => +k.dataset.note))) < 128);
    const wide = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
    check('nothing sticks out', wide <= 0, wide);
    const kept = await page.evaluate(() => ['header', '#place', '#keys'].every(s => !document.querySelector(s).dispatchEvent(new Event('gesturestart', {bubbles: true, cancelable: true}))));
    check('the page itself does not zoom', kept);
  } catch (e) { said.push(e.message.split('\n')[0]); }
  if (said.length) bad++;
  console.log(said.length ? 'FAIL' : 'ok  ', id, device, said.join(' | '));
  await context.close();
}
const all = JSON.parse(fs.readFileSync(path.join(root, 'synths.json'))).map(s => s[0]).filter(s => !ids.length || ids.includes(s));
for (let i = 0; i < all.length; i += 3) await Promise.all(all.slice(i, i + 3).flatMap(id => ['iPhone 14', ...ids.length || id == 'polys78' ? ['iPhone 14 landscape'] : []].map(d => test(id, d))));
await browser.close(); server.close();
process.exit(bad ? 1 : 0);
