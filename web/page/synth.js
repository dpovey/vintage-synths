// A synth on a page: its panel on a canvas, its engine on the audio thread, and the messages between them.
// by their place on the keyboard, as in the app: A is C, W is C sharp, and so on
const KEYS = 'KeyA KeyW KeyS KeyE KeyD KeyF KeyT KeyG KeyY KeyH KeyU KeyJ KeyK KeyO KeyL KeyP'.split(' ');

// A server may not know the type that compiling on the way needs.
async function compiled(url) {
  const got = await fetch(url);
  if (!got.ok) throw Error(`${url.pathname.split('/').pop()} didn't load (${got.status}).`);
  return got.headers.get('content-type')?.startsWith('application/wasm') ? WebAssembly.compileStreaming(got) : WebAssembly.compile(await got.arrayBuffer());
}

export class Synth {
  // `base`: where the synth's files are
  static async open(canvas, base) {
    const gl = canvas.getContext('webgl2', {alpha: false, antialias: false, depth: false});
    if (!gl) throw Error('This browser has no WebGL 2, which draws the panel.');
    const [bindings, module, face] = await Promise.all([
      import(new URL('panel.js', base)),
      compiled(new URL('engine.wasm', base)),
      compiled(new URL('panel_bg.wasm', base)),
    ]);
    await bindings.default({module_or_path: face});
    return new Synth(canvas, new bindings.Panel(gl), module);
  }
  // `inside`: on a longer page, where the wheel scrolls until the panel is clicked
  constructor(canvas, panel, module) {
    Object.assign(this, {canvas, panel, module, base: 60, held: new Map, inside: false, clicked: false, ends: new AbortController, onstate() {}, drawn: 0});
    this.listen();
    const frame = t => {
      if (this.ends.signal.aborted) return;
      this.guard(() => this.frame(t));
      this.next = requestAnimationFrame(frame);
    };
    this.next = requestAnimationFrame(frame);
  }
  close() {
    this.ends.abort();
    cancelAnimationFrame(this.next);
    this.audio?.close();
    this.audio = null;
    this.playing = false;
    // one that threw is still in use, and can't be freed
    try { this.panel.free(); } catch {}
  }
  // The panel is broken: no note may go on without it.
  stop(e) {
    this.close();
    this.onstate('error', e);
  }

  // A browser gives no sound before a click, a tap or a key, and may silence a page later. So each of them asks again, or starts a new engine if the last failed.
  sound() {
    if (this.ends.signal.aborted) return;
    this.asked = performance.now();
    if (!this.audio) this.start();
    else if (this.audio.state != 'running') this.audio.resume().catch(() => {});
  }
  async start() {
    try { navigator.audioSession.type = 'playback'; } catch {} // or an iPhone's silent switch silences it
    const audio = this.audio = new AudioContext({latencyHint: 'interactive'});
    const on = () => { if (this.playing && audio.state == 'running') this.onstate('on'); };
    audio.onstatechange = () => { this.send(); on(); };
    const fail = e => {
      if (this.audio != audio) return;
      this.audio = null;
      this.playing = false;
      audio.close();
      this.onstate('error', e);
    };
    try {
      if (!audio.audioWorklet) throw 'A browser gives sound only to a page whose address starts with https.';
      await audio.audioWorklet.addModule(new URL('engine.js', import.meta.url));
      if (this.audio != audio) return;
      const node = this.node = new AudioWorkletNode(audio, 'engine', {numberOfInputs: 0, outputChannelCount: [2], processorOptions: {module: this.module}});
      node.onprocessorerror = () => fail('The engine stopped.');
      node.port.onmessage = ({data}) => this.guard(() => {
        if (this.audio != audio) return;
        if (data.ready) { this.playing = true; this.panel.afresh(); this.send(); on(); }
        if (data.report) this.panel.follow(data.report);
        if (data.messages) this.panel.hear(data.messages);
        if (data.error) fail(data.error);
      });
      node.connect(audio.destination);
    } catch (e) { fail(e); }
  }
  // What the panel has for the engine. For two seconds after it was asked for sound, the panel keeps it; without sound, only what still counts later.
  send() {
    if (this.ends.signal.aborted) return;
    if (!this.playing || this.audio.state != 'running') {
      if (!this.audio || performance.now() - this.asked > 2000) this.panel.wait();
      return;
    }
    const messages = this.panel.messages();
    if (messages.length) this.node.port.postMessage({messages}, [messages.buffer]);
  }
  midi(a, b, c = 0) { this.guard(() => { this.panel.midi(a, b, c); this.send(); }); }
  // Whatever breaks the panel ends the sound too: nothing else would let its notes go.
  guard(f) { if (!this.ends.signal.aborted) try { f(); } catch (e) { this.stop(e); } }

  frame(t) {
    const {canvas, panel} = this, scale = Math.min(devicePixelRatio || 1, (matchMedia('(pointer:coarse)').matches ? 3200 : 8192) / canvas.clientWidth); // zoomed in on a phone it would be too big to draw
    const w = Math.round(canvas.clientWidth * scale), h = Math.round(canvas.clientHeight * scale);
    if (!w || !h) return;
    if (canvas.width != w || canvas.height != h) { canvas.width = w; canvas.height = h; }
    if (panel.show(w, h, scale, t / 1e3)) this.drawn++;
    this.send();
  }

  listen() {
    const {canvas, panel} = this, on = (to, what, f, more) => to.addEventListener(what, e => this.guard(() => f(e)), {signal: this.ends.signal, ...more});
    const mods = e => panel.modifiers(e.shiftKey, e.ctrlKey, e.altKey, e.metaKey);
    const at = e => { const r = canvas.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
    on(canvas, 'pointermove', e => { mods(e); panel.moved(...at(e)); });
    on(canvas, 'pointerdown', e => {
      this.clicked = true;
      this.sound();
      canvas.focus({preventScroll: true});
      canvas.setPointerCapture(e.pointerId);
      mods(e); panel.moved(...at(e)); panel.pressed(...at(e), e.button, true);
      e.preventDefault();
    });
    // for a finger, only its end lets a page make sound
    const up = e => { this.sound(); mods(e); panel.pressed(...at(e), Math.max(e.button, 0), false); if (e.pointerType != 'mouse') panel.left(); };
    on(canvas, 'pointerup', up);
    on(canvas, 'pointercancel', up);
    on(canvas, 'pointerleave', () => { this.clicked = false; panel.left(); });
    on(canvas, 'contextmenu', e => e.preventDefault());
    on(canvas, 'wheel', e => {
      if (this.inside && !this.clicked && e.ctrlKey) return; // the page's own zoom
      e.preventDefault();
      // by hand: Safari doesn't scroll the page around a frame that listens
      if (this.inside && !this.clicked) return parent.scrollBy({left: e.deltaX, top: e.deltaY * (e.deltaMode == 1 ? 20 : 1), behavior: 'instant'});
      mods(e); panel.wheel(e.deltaX, e.deltaY, e.deltaMode == 1);
    }, {passive: false});
    on(window, 'keydown', e => this.key(e, true));
    on(window, 'keyup', e => this.key(e, false));
    on(window, 'blur', () => this.release());
    on(document, 'visibilitychange', () => { if (document.hidden) this.release(); });
  }
  key(e, down) {
    const {panel} = this;
    panel.modifiers(e.shiftKey, e.ctrlKey, e.altKey, e.metaKey);
    // whatever has the keyboard now, a note that this key began ends with it; with Cmd down a Mac doesn't tell when others come up
    if (!down) this.up(e.code); else if (e.metaKey) this.release();
    if (e.target != this.canvas && e.target.closest?.('input,select,textarea,button,a')) return;
    if (panel.typing()) {
      panel.key(e.key, down);
      if (down && e.key.length == 1 && !e.ctrlKey && !e.metaKey) panel.typed(e.key);
      e.preventDefault();
      return;
    }
    if (e.key == 'Escape') panel.key(e.key, down);
    if (!down || e.repeat || e.ctrlKey || e.metaKey || e.altKey) return;
    const i = KEYS.indexOf(e.code);
    if (i >= 0 && !this.held.has(e.code)) {
      this.sound();
      this.held.set(e.code, this.base + i);
      this.midi(0x90, this.base + i, 100);
    }
    if (e.code == 'KeyZ') this.base = Math.max(this.base - 12, 24);
    if (e.code == 'KeyX') this.base = Math.min(this.base + 12, 96);
  }
  up(code) {
    if (!this.held.has(code)) return;
    this.midi(0x80, this.held.get(code), 0);
    this.held.delete(code);
  }
  release() { for (const code of [...this.held.keys()]) this.up(code); }

  // Every keyboard that is plugged in, now or later. Gives their number, or nothing in a browser without MIDI.
  async keyboards() {
    if (!navigator.requestMIDIAccess) return;
    const access = await navigator.requestMIDIAccess();
    const hear = () => { for (const i of access.inputs.values()) i.onmidimessage = ({data}) => { if (data[0] < 0xf0 && !this.ends.signal.aborted) this.midi(...data); }; };
    access.onstatechange = hear;
    hear();
    return access.inputs.size;
  }
}
