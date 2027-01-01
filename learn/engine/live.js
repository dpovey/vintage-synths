// Plays a circuit while its parts change. A Voice works the same on the browser's sound thread, in the page and in node.
import { Solver } from './solver.js';

/** One step of `h`, with a Schmitt inverter's flip put where in the step its threshold was crossed: at the step's end, notes would come out flat. Gives that place as a share of the step, or -1. For circuits with one inverter. */
export function timed(s, h, t = 0) {
  const f = s.flips[0]; if (!f) { s.step(t); return -1; }
  const x0 = s.held ??= new Float64Array(s.N), volts = f.i, was = s.x[volts], keep = s.caps.map(c => [c.v1, c.v2]); x0.set(s.x); s.step(t);
  const now = s.x[volts]; if (f.high ? now <= f.p.up : now >= f.p.down) return -1;
  const part = Math.min(1, Math.max(0, ((f.high ? f.p.up : f.p.down) - was) / (now - was))); s.x.set(x0); s.caps.forEach((c, i) => { [c.v1, c.v2] = keep[i]; });
  const go = d => { s.order2 = false; s.rebuild(Math.max(1e-9, d * h), true); s.step(t); };
  go(part); f.high = !f.high; go(1 - part); s.order2 = false; s.rebuild(h, true); return part;
}
/** The faster it flips, the more steps a sample. */
export const fineness = hz => Math.min(12, Math.max(1, Math.ceil(hz / 400)));

/** A source that swings: volts `amp` either side of `mid`, or the volts of `wave`, one round of it. Written as data, because functions can't be sent to the sound thread. `from`: how much of a round it is ahead. */
export const swing = (v, from = 0) => v?.wave ? t => { const n = v.wave.length, x = (t * v.hz + from) % 1 * n, i = Math.floor(x), a = v.wave[i]; return a + (v.wave[(i + 1) % n] - a) * (x - i); } : v?.hz ? t => v.mid + v.amp * Math.sin(2 * Math.PI * (v.hz * t + from)) : v;

export class Voice {
  /** job: {parts, out: a net, full: volts that are full level, probes: nets to show, fine, state: where to go on from, steer: {base, octaves}}. With `steer`, `out` doesn't sound itself: it moves a tone from `base` hertz by `octaves` for each volt. `mean`: each sample is the mean of its steps, for a circuit with sharp corners. */
  constructor(job, rate) {
    this.job = job; this.rate = rate; this.parts = job.parts.map(p => ({ ...p })); this.fine = job.fine ?? 1; this.every = Math.max(1, Math.round(rate / 1000));
    for (const p of this.parts) if (p.t === 'V') { p.hz = p.v?.hz ?? 0; p.from = 0; p.v = swing(p.v); }
    this.s = new Solver(this.parts, 1 / rate / this.fine); if (job.settle) this.s.settle(0, 10);
    this.t = this.n = this.turn = 0; this.feed = []; this.held = this.low = this.s.volts(job.out); if (job.state) this.resume(job.state);
  }
  /** What has to be known to go on from here: the capacitors' volts, whether the inverter is up, and what is held closed for how much longer. */
  get state() { return { caps: this.s.caps.map(c => c.v1), high: this.s.flips[0]?.high, hold: this.due && Object.fromEntries(Object.keys(this.due.closed).map(k => [k, this.due.t - this.t])) }; }
  resume({ caps, high, hold }) { this.s.caps.forEach((c, i) => { c.v1 = c.v2 = caps[i]; }); for (const f of this.s.flips) { f.high = high; if (f.i >= 0) this.s.x[f.i] = caps[0]; } this.set({ hold }); }
  /** Changes values, knobs, contacts or steps: {values: {R1: 1000}, at: {P1: 0.3}, closed: {W1: true}, fine}. `hold`: contacts to close for some seconds, {W1: 0.04}. */
  set({ values = {}, at = {}, closed = {}, hold, fine }) {
    if (hold) { this.due = { closed: Object.fromEntries(Object.keys(hold).map(k => [k, false])), t: this.t + Math.max(...Object.values(hold)) }; for (const k in hold) closed = { ...closed, [k]: true }; }
    for (const p of this.parts) { if (p.id in values) p.v = p.t === 'V' ? this.tuned(p, values[p.id]) : values[p.id]; if (p.id in at) p.at = at[p.id]; if (p.id in closed) p.closed = closed[p.id]; }
    if (fine) this.fine = fine; this.s.order2 = false; this.s.rebuild(1 / this.rate / this.fine, true);
  }
  /** A source that is set to another frequency goes on from where it is in its round: a jump would click. */
  tuned(p, v) { const hz = v?.hz ?? 0; if (hz !== p.hz) p.from = ((p.from + (p.hz - hz) * this.t) % 1 + 1) % 1; p.hz = hz; return swing(v, p.from); }
  fill(y) {
    const { s, job, rate, fine } = this, h = 1 / rate / fine, a = 2 * Math.PI * 12 / rate, full = job.full ?? 1;
    for (let i = 0; i < y.length; i++) {
      if (this.due && this.t >= this.due.t - h / 2) { const x = this.due; this.due = null; this.set(x); }
      const was = s.volts(job.out); let part = -1, sum = 0; for (let k = 0; k < fine; k++) { this.t += h; const p = timed(s, h, this.t); if (p >= 0) part = (k + p) / fine; if (job.mean) sum += s.volts(job.out); }
      const now = job.mean ? sum / fine : s.volts(job.out);
      if (job.steer) { this.turn = (this.turn + job.steer.base * 2 ** (job.steer.octaves * now) / rate) % 1; let v = 0; for (let k = 1; k < 7; k++) v += Math.sin(2 * Math.PI * k * this.turn) / k; y[i] = v * 0.55; }
      else {
        let v = this.held, next = now; if (part >= 0) { const d = now - was; v += d * (1 - part) ** 2 / 2; next -= d * part * part / 2; }   // a flip's edge, rounded off over the samples beside it
        this.held = next; this.low += (v - this.low) * a; y[i] = (v - this.low) / full;
      }
      if (this.n++ % this.every === 0) for (const p of job.probes) this.feed.push(s.volts(p));
    }
  }
  take() { const f = this.feed; this.feed = []; return f; }
}

if (typeof registerProcessor === 'function') registerProcessor('circuit', class extends AudioWorkletProcessor {
  constructor(o) { super(); this.voice = new Voice(o.processorOptions, sampleRate); this.on = true; this.port.onmessage = e => { if (e.data === 'end') this.on = false; else this.voice.set(e.data); }; }
  process(_, [[y]]) { this.voice.fill(y); if (this.voice.feed.length >= 16 * this.voice.job.probes.length) this.port.postMessage(this.voice.take()); return this.on; }
});
