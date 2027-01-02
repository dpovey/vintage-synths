// Opens built synths in a browser that nobody sees and hears nothing from: plays a note by key and by mouse, turns a knob, and looks for sound and a picture.
//   PLAYWRIGHT=<folder with playwright-core> node web/test.mjs [chromium|webkit] [picture folder] [ids...]
import {createRequire} from 'module'; import http from 'http'; import fs from 'fs'; import path from 'path';
const playwright = createRequire(path.join(process.env.PLAYWRIGHT ?? process.cwd(), 'x.js'))('playwright-core');
const root = path.join(import.meta.dirname, '../target/web'), [engine = 'chromium', pictures = '', ...ids] = process.argv.slice(2);
const types = {html: 'text/html', js: 'text/javascript', wasm: 'application/wasm', json: 'application/json'};
const server = http.createServer((q, r) => {
  const p = path.join(root, decodeURI(q.url.split('?')[0]).replace(/\/$/, '/index.html'));
  if (!fs.existsSync(p)) { r.writeHead(404); return r.end(); }
  r.writeHead(200, {'content-type': types[p.split('.').pop()] ?? 'text/plain'});
  fs.createReadStream(p).pipe(r);
}).listen(0);
await new Promise(r => server.once('listening', r));
const options = {headless: true};
if (process.env.BROWSER_PATH) options.executablePath = process.env.BROWSER_PATH;
if (engine == 'chromium') options.args = ['--mute-audio', '--autoplay-policy=no-user-gesture-required', '--use-angle=metal', '--enable-gpu'];
const browser = await playwright[engine].launch(options);
// nothing may reach the speakers: whatever goes there goes to a meter and a silent gain instead
const mute = () => {
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (to, ...more) {
    if (!(to instanceof AudioDestinationNode)) return connect.call(this, to, ...more);
    const c = this.context, silent = c.createGain(), meter = globalThis.meter = c.createAnalyser();
    silent.gain.value = 0; meter.fftSize = 8192;
    connect.call(this, meter); connect.call(meter, silent); connect.call(silent, to);
    return to;
  };
  HTMLMediaElement.prototype.play = () => { throw Error('real sound'); };
  globalThis.level = () => { const x = new Float32Array(8192); globalThis.meter?.getFloatTimeDomainData(x); return Math.sqrt(x.reduce((a, b) => a + b * b, 0) / x.length); };
};
// the loudest moment of so many ms, in the page
const loudest = async ms => { let most = 0; for (const t = performance.now(); performance.now() - t < ms;) { most = Math.max(most, level()); await new Promise(r => setTimeout(r, 20)); } return most; };
let bad = 0;
const all = JSON.parse(fs.readFileSync(path.join(root, 'synths.json'))).filter(s => !ids.length || ids.includes(s[0]));
// Poly-S78 with the mouse and with MIDI: each has to be heard, or not
async function by_hand(page, said) {
  const box = await page.locator('canvas').boundingBox(), k = box.width / 1304, at = (x, y) => [box.x + x * k, box.y + y * k];
  const level = async (wait = 350) => { await page.waitForTimeout(wait); return page.evaluate(() => level()); };
  const most = ms => page.evaluate(loudest, ms);
  const midi = (...m) => page.evaluate(m => synth.midi(...m), m), check = (what, ok, ...n) => { if (!ok) said.push(`${what}: ${n.map(x => x.toFixed(4))}`); };
  const drag = async (from, by) => { await page.mouse.move(...at(...from)); await page.mouse.down(); await page.mouse.move(...at(from[0], from[1] + by), {steps: 8}); await page.waitForTimeout(60); await page.mouse.up(); };
  check('silence after the key', await level(2500) < 1e-3, await level(0));
  await page.mouse.move(...at(500, 580)); await page.mouse.down();
  check('a key by mouse', await level() > .01, await level(0));
  await page.mouse.up();
  check('and let go', await level(2500) < 1e-3, await level(0));
  // a click that is over within one picture
  await page.evaluate(([x, y]) => { const e = t => synth.canvas.dispatchEvent(new PointerEvent(t, {clientX: x, clientY: y, pointerId: 1, pointerType: 'mouse', button: 0, bubbles: true})); synth.canvas.setPointerCapture = () => {}; e('pointerdown'); e('pointerup'); }, at(500, 580));
  check('a quick click', await most(400) > 1e-3, await level(0));
  // a computer key that comes up when something else has the keyboard, and one that Cmd hides
  for (const end of [() => page.evaluate(() => document.getElementById('which').focus()), () => page.keyboard.down('Meta')]) {
    await page.evaluate(() => synth.canvas.focus());
    await page.keyboard.down('d');
    check('D', await level() > 1e-3, await level(0));
    await end();
    if (await page.evaluate(() => document.activeElement.id == 'which')) await page.keyboard.up('d');
    check('D is let go', await level(2500) < 1e-3, await level(0));
    await page.keyboard.up('d'); await page.keyboard.up('Meta');
  }
  // the system silences it, as a phone call does: what is played then is lost, and the next key is heard
  await page.evaluate(() => synth.audio.suspend());
  await midi(0x90, 72, 100); await midi(0x90, 74, 100);
  await page.waitForTimeout(100);
  await page.keyboard.down('d');
  check('awake again', await most(600) > 1e-3, await level(0));
  await page.keyboard.up('d');
  check('without the notes played meanwhile', await level(2500) < 1e-3, await level(0));
  // the engine fails, and the next key starts another with the panel's knobs where they were
  await page.evaluate(() => { synth.midi(0xb0, 7, 0); synth.midi(0xb0, 7, 127); synth.midi(0xb0, 7, 0); });
  await level(200);
  await page.evaluate(() => { synth.panel.width(); synth.node.onprocessorerror(); });
  check('it says so', (await page.textContent('#say')).includes('stopped'));
  await page.evaluate(() => synth.canvas.focus());
  await page.keyboard.down('d');
  await page.waitForFunction(() => synth.playing);
  check('another engine is as silent as the volume', await most(600) < 1e-4, await level(0));
  await page.evaluate(() => { for (const v of [30, 60, 90, 102]) synth.midi(0xb0, 7, v); });
  check('and can be turned up', await most(600) > 1e-3, await level(0));
  await page.keyboard.up('d');
  await level(2500);
  midi(0x90, 48, 100);
  const open = await level(900);
  await drag([805, 131], 300);
  const shut = await level();
  check('CUTOFF down', shut < open * .5, open, shut);
  await midi(0xb0, 64, 127); await midi(0x80, 48, 0);
  check('the pedal holds', await level(1500) > shut * .3, await level(0));
  await midi(0xb0, 64, 0);
  await level(2500);
  for (let i = 0; i < 2; i++) { await page.mouse.click(...at(1208, 27)); await page.waitForTimeout(60); } // the first goes to Init
  await midi(0x90, 48, 100);
  check('the next patch', await level() > .001, await level(0));
  // a keyboard's volume slider moves the panel's knob, and through it the engine
  const loud = await level(300);
  for (const v of [102, 60, 20, 0]) { await midi(0xb0, 7, v); await page.waitForTimeout(40); }
  check('volume by MIDI', await level() < loud * .05, loud, await level(0));
  await midi(0x80, 48, 0);
}
// What the halves tell each other besides controls and notes, each heard. Places are in the page, as in its picture.
const others = {
  // a rhythm runs in the engine, without a key; its button starts and stops it. Most need a patch for it: the arrow's first press goes to Init, which has none, and the second to one that has
  drumr80: runs(202, 592, 1176, 75), drumk79: runs(1063, 609), druml82: runs(637, 567, 1173, 150), drumr83: runs(165, 493, 1173, 150), drumr81: runs(165, 645, 1173, 150), drumob80: runs(933, 517, 1176, 396), drumr78: runs(1168, 340), drumk66: runs(1046, 585),
  // a cable: white noise into the filter's cutoff; and one of the sounds that come with the sampler
  monok78: changes(async (page, drag) => drag([1112, 340], [1017, 162])),
  samplef83: changes(async (page, drag) => { await page.mouse.click(875, 157); }),
};
function runs(x, y, ...next) {
  return async (page, said) => {
    const most = ms => page.evaluate(loudest, ms);
    if (next.length) for (let i = 0; i < 2; i++) { await page.mouse.click(...next); await page.waitForTimeout(60); }
    await page.waitForTimeout(1500);
    const before = await most(300);
    await page.mouse.click(x, y);
    const on = await most(2500);
    if (pictures) await page.screenshot({path: path.join(pictures, `${await page.inputValue('select')}-runs.png`)});
    await page.mouse.click(x, y);
    await page.waitForTimeout(2500);
    const after = await most(1500);
    if (!(before < 1e-3 && on > .01 && after < 1e-3)) said.push(`the rhythm: ${before} ${on} ${after}`);
  };
}
function changes(act) {
  return async (page, said) => {
    const drag = async (a, b) => { await page.mouse.move(...a); await page.mouse.down(); await page.mouse.move(...b, {steps: 10}); await page.waitForTimeout(60); await page.mouse.up(); };
    // the sound of a key as levels in dB over frequency
    const sound = async () => {
      await page.waitForTimeout(1500);
      await page.keyboard.down('a'); await page.waitForTimeout(400);
      const x = await page.evaluate(() => { const b = new Float32Array(4096); meter.smoothingTimeConstant = 0; meter.getFloatFrequencyData(b); return [...Array(32)].map((_, i) => Math.max(-90, ...b.subarray(i * 16, i * 16 + 16))); });
      await page.keyboard.up('a');
      return x;
    };
    const apart = (a, b) => a.reduce((n, x, i) => n + Math.abs(x - b[i]), 0) / a.length;
    const [a, b] = [await sound(), await sound()];
    await page.evaluate(() => { const p = synth.node.port, post = p.postMessage.bind(p); globalThis.cells = 0; p.postMessage = (m, t) => { for (let i = 0; i < m.messages.length; i += 4) cells += m.messages[i] >= 8; post(m, t); }; });
    await act(page, drag);
    const c = await sound(), same = apart(a, b), other = apart(a, c), cells = await page.evaluate(() => cells);
    if (!(other > 3 * same + 1 && cells)) said.push(`the change isn't heard: ${same.toFixed(2)} dB, then ${other.toFixed(2)} dB; ${cells} cells`);
    if (pictures) await page.screenshot({path: path.join(pictures, 'changed.png')});
  };
}
// A finger's first tap, where a page may only make sound once the finger is lifted: a context made before that waits.
async function by_finger(page, said) {
  const box = await page.locator('canvas').boundingBox(), k = box.width / 1304;
  await page.evaluate(([x, y]) => {
    let may = false;
    const real = AudioContext.prototype.resume;
    Object.defineProperty(AudioContext.prototype, 'state', {configurable: true, get() { return may ? 'running' : 'suspended'; }});
    AudioContext.prototype.resume = async function () { if (!may) throw Error('not yet'); return real.call(this); };
    synth.canvas.setPointerCapture = () => {};
    const e = t => synth.canvas.dispatchEvent(new PointerEvent(t, {clientX: x, clientY: y, pointerId: 1, pointerType: 'touch', button: 0, bubbles: true}));
    e('pointerdown'); may = true; e('pointerup');
  }, [box.x + 500 * k, box.y + 580 * k]);
  const heard = await page.evaluate(loudest, 1500);
  if (!(heard > 1e-3)) said.push(`a tap: ${heard}`);
}
async function test([id, name]) {
  const context = await browser.newContext({viewport: {width: 1320, height: 700}, deviceScaleFactor: 2}), said = [];
  await context.addInitScript(mute);
  const page = await context.newPage();
  page.on('console', m => { if (m.type() == 'error') said.push(m.text().slice(0, 400)); });
  page.on('pageerror', e => said.push(e.message.slice(0, 400)));
  const got = {};
  try {
    const t = Date.now();
    await page.goto(`http://127.0.0.1:${server.address().port}/?synth=${id}`);
    await page.waitForFunction(() => globalThis.synth?.drawn > 0, null, {timeout: 120000});
    got.opened = Date.now() - t;
    // a MIDI keyboard played before there is sound: none of it may come later
    await page.evaluate(() => { for (let i = 0; i < 50; i++) { synth.midi(0x90, 72, 100); synth.midi(0x80, 72, 0); synth.midi(0x90, 74, 100); } });
    await page.waitForTimeout(50);
    await page.keyboard.down('a');
    await page.waitForFunction(() => globalThis.synth.playing, null, {timeout: 120000});
    // the loudest moment: a drum is soon over
    got.key = await page.evaluate(loudest, 500);
    if (pictures) await page.screenshot({path: path.join(pictures, `${id}.png`)});
    await page.keyboard.up('a');
    got.idle = await page.evaluate(async () => { const n = synth.drawn, t = performance.now(); let long = 0, last = t; while (performance.now() - t < 1000) { await new Promise(requestAnimationFrame); long = Math.max(long, performance.now() - last); last = performance.now(); } return [synth.drawn - n, Math.round(long)]; });
    got.said = await page.textContent('#say');
  } catch (e) { said.push(e.message.split('\n')[0]); }
  if (id == 'polys78' && !said.length) {
    const other = await context.newPage();
    await other.goto(page.url());
    await other.waitForFunction(() => globalThis.synth?.drawn > 0);
    await by_finger(other, said).catch(e => said.push(e.message.split('\n')[0]));
    await other.close();
    await page.bringToFront();
  }
  if (id == 'polys78' && !said.length) await by_hand(page, said).catch(e => said.push(e.message.split('\n')[0]));
  if (others[id] && !said.length) await others[id](page, said).catch(e => said.push(e.message.split('\n')[0]));
  const ok = !said.length && !got.said && got.key > 1e-3;
  if (!ok) bad++;
  console.log(ok ? 'ok  ' : 'FAIL', name, JSON.stringify(got), said.join(' | '));
  await context.close();
}
for (let i = 0; i < all.length; i += 3) await Promise.all(all.slice(i, i + 3).map(test));
await browser.close(); server.close();
process.exit(bad ? 1 : 0);
