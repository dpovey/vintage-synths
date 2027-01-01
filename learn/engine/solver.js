// Solves a circuit of the "how it works" pages, sample by sample: nodal analysis, second-order backward differences, Newton at every step.
// It runs in the page's worker and in node, and has no code from crates/synth-dsp. learn/checks compares it with ngspice.
//
// A netlist is a list of parts {id, t, n: [nets], v}. Ground is 'gnd'. Kinds:
//   R ohms (with `at`, a knob as a resistor), C farads, D diode, V a source to ground (v: a number, or a function of the time)
//   P a pot [top, wiper, bottom] with `at` 0..1 and `taper` 'A' (audio) or 'B'; S a 4066 switch [one side, other side, control], on above 6 V, of 100 ohms or `ron`
//   Q a transistor [collector, base, emitter] (pnp: true); J a junction FET [drain, gate, source] with idss and vp (pch: a P-channel one, with vp below zero all the same)
//   A an op-amp [plus, minus, out] with gbw; G a BA662 [plus, minus, control, out] on a negative supply of `ee`; B its buffer [in, out]
//   K a comparator [plus, minus, out, negative supply] that only pulls down (`edges`: into a capacitor or a diode, so its turning over is a jump); I a Schmitt inverter [in, out] with `high`, `up` and `down` volts
//   N a NAND gate [in, in, out] between ground and `high`, which turns over at `mid` volts; with `xor` an exclusive-or gate
//   L a bucket-brigade line of `stages` [in, clock 1, clock 2, out]: a sample is taken whenever clock 1 rises above clock 2, moves on at every change, and is at the output for half a cycle
//   W a contact [one side, other side], closed or open
// D and Q take `is` and `n` or `beta` and `br` of their own.

export const VT = 0.02585;
export const DIODE = { is: 2.5e-9, n: 1.75 };          // a 1S2473-like silicon switch
export const BJT = { is: 1e-14, beta: 210, br: 4, early: 100 };
const GMIN = 1e-12, POT_END = 10, GBW = 1e6;

/** An audio taper: 15 % in the middle, as pots marked A are. */
export const audio = x => (32.1 ** Math.min(1, Math.max(0, x)) - 1) / 31.1;
const place = p => p.taper === 'A' ? audio(p.at) : p.taper === 'C' ? 1 - audio(1 - p.at) : Math.min(1, Math.max(0, p.at));
/** The share of a pot's track below its wiper. `down`: wired the other way round. */
export const turn = p => p.down ? 1 - place(p) : place(p);

/** A resistor's ohms; with a knob (`at`), those between its end and its wiper. */
export const ohms = p => p.t === 'W' ? (p.closed ? 1 : 1e10) : p.at === undefined ? p.v : p.v * turn(p) + POT_END;

// the slopes of a transistor's currents, worked out anew in every round: arrays of their own would keep the garbage collector busy
const C = new Float64Array(3), B = new Float64Array(3), D = new Float64Array(3), STRAIGHT = [0, 1, 2], TURNED = [2, 1, 0];

const safeExp = x => x < 40 ? Math.exp(x) : Math.exp(40) * (x - 39);
const safeSlope = x => Math.exp(Math.min(x, 40));
function limited(now, old, vt, crit) {
  if (now > crit && Math.abs(now - old) > 2 * vt) {
    if (old > 0) { const a = 1 + (now - old) / vt; return a > 0 ? old + vt * Math.log(a) : crit; }
    return vt * Math.log(now / vt);
  }
  return now;
}

export class Solver {
  /** `h`: seconds a step. */
  constructor(parts, h) {
    this.parts = parts; this.h = h;
    const index = this.index = new Map(), known = this.known = new Map([['gnd', 0]]);
    const sources = this.sources = [];
    for (const p of parts) if (p.t === 'V') { known.set(p.n[0], sources.length + 1); sources.push(p); }
    // how often a net is in something that bends or moves: those are solved last, the rest once
    const hard = new Set(), all = new Set();
    for (const p of parts) for (const n of p.n) if (!known.has(n)) all.add(n);
    const inner = [];
    for (const p of parts) {
      if (p.t === 'A') { inner.push(`${p.id}~`); all.add(`${p.id}~`); }
      if ('DQJAGSBK'.includes(p.t)) for (const n of p.t === 'B' ? [] : p.n) if (!known.has(n)) hard.add(n);
      if (p.t === 'A') hard.add(`${p.id}~`);
    }
    // who touches whom, for an order that fills in little
    const near = new Map([...all].map(n => [n, new Set()]));
    const touch = (a, b) => { if (a !== b && near.has(a) && near.has(b)) { near.get(a).add(b); near.get(b).add(a); } };
    for (const p of parts) { const ns = p.t === 'A' ? [...p.n, `${p.id}~`] : p.n; for (const a of ns) for (const b of ns) touch(a, b); }
    const order = [], left = new Set(all), pick = pool => {
      while (pool.length) {
        pool.sort((a, b) => near.get(a).size - near.get(b).size);
        const n = pool.shift(); order.push(n); left.delete(n);
        const ns = [...near.get(n)]; for (const a of ns) { near.get(a).delete(n); for (const b of ns) touch(a, b); }
      }
    };
    pick([...all].filter(n => !hard.has(n))); this.easy = order.length; pick([...left]);
    order.forEach((n, i) => index.set(n, i));
    const N = this.N = order.length; this.order = order;

    // slots of the matrix: those that parts use, then those that elimination fills in
    const slot = new Map(), at = (i, j) => { const k = i * N + j; let s = slot.get(k); if (s === undefined) slot.set(k, s = slot.size); return s; };
    this.at = at;
    for (let i = 0; i < N; i++) at(i, i);
    const id = n => known.has(n) ? -1 - known.get(n) : index.get(n);   // -1 ground, -2.. sources
    this.id = id;
    this.stamps = [];
    this.bends = []; this.moves = []; this.flips = []; this.gates = []; this.lines = []; this.caps = []; this.fixed = [];
    const conduct = (a, b) => ({ a, b, aa: a >= 0 ? at(a, a) : -1, bb: b >= 0 ? at(b, b) : -1, ab: a >= 0 && b >= 0 ? at(a, b) : -1, ba: a >= 0 && b >= 0 ? at(b, a) : -1 });
    const cell = (i, j) => i >= 0 && j >= 0 ? at(i, j) : -1;
    for (const p of parts) {
      const n = p.n.map(id);
      if (p.t === 'R' || p.t === 'W') this.fixed.push({ ...conduct(n[0], n[1]), p, g: () => 1 / ohms(p) });
      if (p.t === 'P') { this.fixed.push({ ...conduct(n[0], n[1]), p, g: () => 1 / (p.v * (1 - turn(p)) + POT_END) }, { ...conduct(n[1], n[2]), p, g: () => 1 / (p.v * turn(p) + POT_END) }); }
      if (p.t === 'C') this.caps.push({ ...conduct(n[0], n[1]), p, v1: 0, v2: 0 });
      if (p.t === 'S') this.moves.push({ ...conduct(n[0], n[1]), p, on: v => 1e-10 + 1 / (p.ron ?? 100) / (1 + Math.exp(-(v(n[2]) - 6) * 8)) });
      if (p.t === 'K') this.moves.push({ ...conduct(n[2], n[3]), p, on: v => 1e-10 + 2e-2 / (1 + Math.exp(Math.max(-60, Math.min(60, (v(n[0]) - v(n[1])) * 2000)))) });
      if (p.t === 'I') { this.fixed.push({ ...conduct(n[1], -1), g: () => 1e-3 }); this.flips.push({ p, i: n[0], o: n[1], high: true }); }
      if (p.t === 'N') { this.fixed.push({ ...conduct(n[2], -1), g: () => 1e-3 }); this.gates.push({ p, a: n[0], b: n[1], o: n[2] }); }
      if (p.t === 'L') { this.fixed.push({ ...conduct(n[3], -1), g: () => 1e-3 }); this.lines.push({ in: n[0], a: n[1], b: n[2], o: n[3], held: new Float64Array(p.stages + 1), tick: 0, up: false, out: 0, rest: 0 }); }
      if (p.t === 'D') this.bends.push({ k: 'D', ...conduct(n[0], n[1]), p, v: 0 });
      if (p.t === 'Q') this.bends.push({ k: 'Q', p, n, s: n.map(i => n.map(j => cell(i, j))), be: 0, bc: 0 });
      if (p.t === 'J') this.bends.push({ k: 'J', p, n, s: n.map(i => n.map(j => cell(i, j))) });
      if (p.t === 'A') {
        const z = index.get(`${p.id}~`), o = n[2];
        // one pole at GBW, then a buffer of 100 ohms
        this.fixed.push({ ...conduct(z, -1), g: () => 1e-9 }, { ...conduct(o, -1), g: () => 0.01 });
        this.caps.push({ ...conduct(z, -1), p: { v: 1e-9 }, v1: 0, v2: 0 });
        this.fixed.push({ steer: true, out: o, cp: z, cm: -1, g: () => 0.01, op: cell(o, z), om: -1 });
        const gm = 2 * Math.PI * (p.gbw ?? GBW) * 1e-9;
        this.fixed.push({ steer: true, out: z, cp: n[0], cm: n[1], g: () => gm, op: cell(z, n[0]), om: cell(z, n[1]) });
      }
      if (p.t === 'B') { const [i, o] = n; this.fixed.push({ ...conduct(o, -1), g: () => 0.01 }, { steer: true, out: o, cp: i, cm: -1, g: () => 0.01, op: cell(o, i), om: -1 }); }
      if (p.t === 'G') this.bends.push({ k: 'G', p, n, s: [n[2], n[3]].map(i => n.map(j => cell(i, j))), v: 0.6 });
    }
    // elimination as a list of steps; the easy nets first
    const rows = Array.from({ length: N }, (_, i) => new Set([...slot.keys()].filter(k => Math.floor(k / N) === i).map(k => k % N)));
    const steps = [], ends = [];
    this.lower = []; this.upper = [];
    for (let k = 0; k < N; k++) {
      const right = [...rows[k]].filter(j => j > k), below = []; for (let i = k + 1; i < N; i++) if (rows[i].has(k)) below.push(i);
      for (const i of below) for (const j of right) { rows[i].add(j); at(i, j); }
      this.upper.push(right.map(j => [j, at(k, j)])); this.lower.push(below.map(i => [i, at(i, k)]));
      for (const i of below) { steps.push([0, at(i, k), at(k, k), 0]); for (const j of right) steps.push([1, at(i, j), at(i, k), at(k, j)]); }
      ends.push(steps.length);
    }
    this.S = slot.size; this.split = this.easy ? ends[this.easy - 1] : 0;
    this.ops = Int32Array.from(steps.flat());
    this.diag = Int32Array.from({ length: N }, (_, i) => at(i, i));
    const flat = l => { const start = new Int32Array(N + 1), out = []; l.forEach((r, i) => { for (const [j, s] of r) out.push(j, s); start[i + 1] = out.length; }); return [start, Int32Array.from(out)]; };
    [this.Ls, this.Li] = flat(this.lower); [this.Us, this.Ui] = flat(this.upper);
    this.base = new Float64Array(this.S); this.M = new Float64Array(this.S);
    this.easyM = new Float64Array(this.S);
    this.x = new Float64Array(N); this.b0 = new Float64Array(N); this.b = new Float64Array(N); this.y = new Float64Array(N);
    this.src = new Float64Array(sources.length + 1); this.missed = 0; this.t = 0;
    this.order2 = false; this.rebuild(h);
  }
  volts(n) { const i = this.id(n); return i >= 0 ? this.x[i] : this.src[-1 - i]; }
  // everything that stays from step to step. Called again when a value or a knob has changed.
  rebuild(h = this.h, first = !this.order2) {
    this.hh = h; this.a0 = first ? 1 / h : 1.5 / h;
    const m = this.base; m.fill(0);
    for (let i = 0; i < this.N; i++) m[this.diag[i]] = GMIN;
    this.feeds = [];   // what sources push through fixed parts
    const put = (e, g) => {
      if (e.aa >= 0) m[e.aa] += g; if (e.bb >= 0) m[e.bb] += g; if (e.ab >= 0) { m[e.ab] -= g; m[e.ba] -= g; }
      if (e.a >= 0 && e.b < -1) this.feeds.push(e.a, -1 - e.b, g); if (e.b >= 0 && e.a < -1) this.feeds.push(e.b, -1 - e.a, g);
    };
    for (const e of this.fixed) {
      const g = e.g();
      if (!e.steer) { put(e, g); continue; }
      if (e.out < 0) continue;
      if (e.op >= 0) m[e.op] -= g; if (e.om >= 0) m[e.om] += g;
      if (e.cp < -1) this.feeds.push(e.out, -1 - e.cp, g); if (e.cm < -1) this.feeds.push(e.out, -1 - e.cm, -g);
    }
    for (const c of this.caps) { c.g = c.p.v * this.a0; put(c, c.g); }
    this.easyM.set(m); this.run(this.easyM, 0, this.split);
  }
  run(m, from, to) {
    const o = this.ops;
    for (let q = from * 4, e = to * 4; q < e; q += 4) {
      if (o[q]) m[o[q + 1]] -= m[o[q + 2]] * m[o[q + 3]]; else m[o[q + 1]] /= m[o[q + 2]];
    }
  }
  /** One step to the time `t`. */
  step(t, most_rounds = 60) {
    const { x, b0, b, src, sources, M, y, N, easy } = this, vOf = i => i >= 0 ? x[i] : src[-1 - i];
    this.t = t;
    for (let i = 0; i < sources.length; i++) { const v = sources[i].v; src[i + 1] = typeof v === 'function' ? v(t) : v; }
    b0.fill(0);
    for (let i = 0; i < this.feeds.length; i += 3) b0[this.feeds[i]] += src[this.feeds[i + 1]] * this.feeds[i + 2];
    const two = this.order2, k = 1 / this.hh;
    for (const c of this.caps) {
      const i = c.p.v * (two ? (2 * c.v1 - 0.5 * c.v2) * k : c.v1 * k);
      if (c.a >= 0) b0[c.a] += i; if (c.b >= 0) b0[c.b] -= i;
    }
    for (const s of this.moves) s.g = s.on(vOf);   // as it was a step ago
    for (const f of this.flips) { const v = vOf(f.i); if (v > f.p.up) f.high = false; else if (v < f.p.down) f.high = true; if (f.high && f.o >= 0) b0[f.o] += f.p.high * 1e-3; }
    for (const g of this.gates) if (g.o >= 0 && (g.p.xor ? vOf(g.a) > g.p.mid !== vOf(g.b) > g.p.mid : !(vOf(g.a) > g.p.mid && vOf(g.b) > g.p.mid))) b0[g.o] += g.p.high * 1e-3;
    for (const l of this.lines) {
      const up = vOf(l.a) > vOf(l.b), n = l.held.length;
      if (up !== l.up) { l.up = up; l.tick++; l.held[l.tick % n] = up ? vOf(l.in) : l.rest; l.out = l.held[(l.tick + 1) % n]; }
      if (l.o >= 0) b0[l.o] += l.out * 1e-3;
    }
    // the easy nets' share of the right-hand side is the same in every round
    for (let r = 0; r < easy; r++) { const v = b0[r]; if (v !== 0) for (let q = this.Ls[r]; q < this.Ls[r + 1]; q += 2) b0[this.Li[q]] -= this.easyM[this.Li[q + 1]] * v; }
    let round = 0;
    for (; round < most_rounds; round++) {
      M.set(this.easyM); b.set(b0);
      for (const s of this.moves) {
        const g = s.g; if (s.aa >= 0) M[s.aa] += g; if (s.bb >= 0) M[s.bb] += g; if (s.ab >= 0) { M[s.ab] -= g; M[s.ba] -= g; }
        if (s.a >= 0 && s.b < 0) b[s.a] += g * src[-1 - s.b]; if (s.b >= 0 && s.a < 0) b[s.b] += g * src[-1 - s.a];
      }
      let held = false;
      for (const e of this.bends) {
        if (e.k === 'D') {
          const is = e.p.is ?? DIODE.is, nv = (e.p.nn ?? DIODE.n) * VT, now = vOf(e.a) - vOf(e.b), v = limited(now, e.v, nv, is > 1e-7 ? 0.2 : 0.55);
          if (Math.abs(v - now) > 1e-6) held = true; e.v = v;
          const g = is / nv * safeSlope(v / nv) + GMIN, i = is * (safeExp(v / nv) - 1) + GMIN * v - g * v;
          if (e.aa >= 0) M[e.aa] += g; if (e.bb >= 0) M[e.bb] += g; if (e.ab >= 0) { M[e.ab] -= g; M[e.ba] -= g; }
          if (e.a >= 0) b[e.a] -= i - (e.b < 0 ? g * src[-1 - e.b] : 0); if (e.b >= 0) b[e.b] += i + (e.a < 0 ? g * src[-1 - e.a] : 0);
        } else if (e.k === 'Q') {
          const s = e.p.pnp ? -1 : 1, c = e.n[0], bs = e.n[1], em = e.n[2], { is, early } = BJT, beta = e.p.beta ?? BJT.beta, br = e.p.br ?? BJT.br;
          const vb = vOf(bs), nbe = s * (vb - vOf(em)), nbc = s * (vb - vOf(c));
          const be = limited(nbe, e.be, VT, 0.65), bc = limited(nbc, e.bc, VT, 0.65);
          if (Math.abs(be - nbe) > 1e-6 || Math.abs(bc - nbc) > 1e-6) held = true; e.be = be; e.bc = bc;
          const ef = is * (safeExp(be / VT) - 1), er = is * (safeExp(bc / VT) - 1), gf = is / VT * safeSlope(be / VT), gr = is / VT * safeSlope(bc / VT);
          const q = Math.max(0.1, 1 - bc / early), qd = q > 0.1 ? -1 / early : 0;
          const ic = (ef - er) * q - er / br - GMIN * bc, ib = ef / beta + er / br + GMIN * (be + bc);
          const cbe = gf * q, cbc = -gr * q + (ef - er) * qd - gr / br - GMIN, bbe = gf / beta + GMIN, bbc = gr / br + GMIN;
          // currents into collector and base, for the voltages of collector, base, emitter; polarity cancels in the slopes
          const I0 = s * (ic - cbe * be - cbc * bc), I1 = s * (ib - bbe * be - bbc * bc);
          C[0] = -cbc; C[1] = cbe + cbc; C[2] = -cbe; B[0] = -bbc; B[1] = bbe + bbc; B[2] = -bbe;
          for (let j = 0; j < 3; j++) {
            const E = -(C[j] + B[j]), nj = e.n[j], v = nj < 0 ? src[-1 - nj] : 0;
            if (c >= 0) { if (nj >= 0) M[e.s[0][j]] += C[j]; else b[c] -= C[j] * v; }
            if (bs >= 0) { if (nj >= 0) M[e.s[1][j]] += B[j]; else b[bs] -= B[j] * v; }
            if (em >= 0) { if (nj >= 0) M[e.s[2][j]] += E; else b[em] -= E * v; }
          }
          if (c >= 0) b[c] -= I0; if (bs >= 0) b[bs] -= I1; if (em >= 0) b[em] += I0 + I1;
        } else if (e.k === 'J') {
          // the lower of its two ends is the source, whichever that is
          const way = e.p.pch ? -1 : 1, turned = way * vOf(e.n[0]) < way * vOf(e.n[2]), o = turned ? TURNED : STRAIGHT, d = e.n[o[0]], g = e.n[1], s = e.n[o[2]], { idss, vp } = e.p, k2 = idss / (vp * vp), vgs = way * (vOf(g) - vOf(s)), vds = way * (vOf(d) - vOf(s)), on = vgs - vp;
          let i = 0, gm = 0, gd = GMIN;
          if (on > 0) { if (vds < on) { i = k2 * vds * (2 * on - vds); gm = 2 * k2 * vds; gd += 2 * k2 * (on - vds); } else { i = k2 * on * on * (1 + 0.01 * (vds - on)); gm = 2 * k2 * on; gd += 0.01 * k2 * on * on; } }
          D[0] = gd; D[1] = gm; D[2] = -gd - gm; const I = way * (i - gm * vgs - gd * vds + GMIN * vds);
          for (let j = 0; j < 3; j++) {
            const nj = j === 0 ? d : j === 1 ? g : s, v = nj < 0 ? src[-1 - nj] : 0;
            if (d >= 0) { if (nj >= 0) M[e.s[o[0]][o[j]]] += D[j]; else b[d] -= D[j] * v; }
            if (s >= 0) { if (nj >= 0) M[e.s[o[2]][o[j]]] -= D[j]; else b[s] += D[j] * v; }
          }
          if (d >= 0) b[d] -= I; if (s >= 0) b[s] += I;
        } else {
          // BA662: a pair whose current is what flows into the control pin, a mirror's junctions there
          const p = e.n[0], m = e.n[1], q = e.n[2], o = e.n[3], vt2 = 2 * VT, now = vOf(q) - (e.p.ee ?? 0), v = limited(now, e.v, vt2, 1.2); if (Math.abs(v - now) > 1e-6) held = true; e.v = v;
          const is = 1e-14, a = is * (safeExp(v / vt2) - 1), ga = is / vt2 * safeSlope(v / vt2), vd = vOf(p) - vOf(m), th = Math.tanh(vd / vt2), gd = a * (1 - th * th) / vt2;
          if (q >= 0) { M[e.s[0][2]] += ga; b[q] -= a - ga * (v + (e.p.ee ?? 0)); }
          if (o >= 0) {   // a current a * th out of the pin
            const push = a * th - gd * vd - ga * th * (v + (e.p.ee ?? 0)); b[o] += push;
            if (p >= 0) M[e.s[1][0]] -= gd; else b[o] += gd * src[-1 - p];
            if (m >= 0) M[e.s[1][1]] += gd; else b[o] -= gd * src[-1 - m];
            if (q >= 0) M[e.s[1][2]] -= ga * th; else b[o] += ga * th * src[-1 - q];
          }
        }
      }
      this.run(M, this.split, this.ops.length / 4);
      for (let r = easy; r < N; r++) { const v = b[r]; if (v !== 0) for (let q = this.Ls[r]; q < this.Ls[r + 1]; q += 2) b[this.Li[q]] -= M[this.Li[q + 1]] * v; }
      let most = 0;
      for (let r = N - 1; r >= 0; r--) {
        let v = b[r]; for (let q = this.Us[r]; q < this.Us[r + 1]; q += 2) v -= M[this.Ui[q + 1]] * y[this.Ui[q]];
        y[r] = v / M[this.diag[r]];
      }
      for (let r = 0; r < N; r++) { let d = y[r] - x[r]; if (d > 2) d = 2; if (d < -2) d = -2; const a = Math.abs(d); if (a > most) most = a; x[r] += d; }
      if (!Number.isFinite(most)) { x.fill(0); this.missed++; break; }
      if (!held && most < 1e-6) break;
    }
    if (round === most_rounds) this.missed++;
    for (const c of this.caps) { const v = vOf(c.a) - vOf(c.b); c.v2 = c.v1; c.v1 = v; }
    if (!this.order2) { this.order2 = true; this.rebuild(this.hh, false); }
    return round;
  }
  /** A step from `t - h` to `t`, in smaller ones if it doesn't settle, or if a source or a comparator that has `edges` jumps: the second-order step overshoots after a jump, and a capacitor behind a diode would keep that. */
  advance(t, h = this.h, deep = 0) {
    const { caps, bends, flips, lines } = this, kept = (this.kept ??= [])[deep] ??= { x: new Float64Array(this.N), v: new Float64Array(2 * caps.length), b: new Float64Array(2 * bends.length), high: [], lines: lines.map(() => [false, 0, 0]) };
    kept.x.set(this.x); for (let i = 0; i < caps.length; i++) { const c = caps[i]; kept.v[2 * i] = c.v1; kept.v[2 * i + 1] = c.v2; } for (let i = 0; i < flips.length; i++) kept.high[i] = flips[i].high;
    for (let i = 0; i < bends.length; i++) { const e = bends[i]; if (e.k === 'Q') { kept.b[2 * i] = e.be; kept.b[2 * i + 1] = e.bc; } else if (e.k !== 'J') kept.b[2 * i] = e.v; }
    for (let i = 0; i < lines.length; i++) { const l = lines[i], k = kept.lines[i]; k[0] = l.up; k[1] = l.tick; k[2] = l.out; }
    const was = this.missed;
    if (deep || !this.jumps(t)) { this.step(t, deep < 6 ? 25 : 60); if (this.missed === was || deep === 6) return; }
    this.missed = was; this.x.set(kept.x); flips.forEach((f, i) => { f.high = kept.high[i]; }); lines.forEach((l, i) => { [l.up, l.tick, l.out] = kept.lines[i]; }); caps.forEach((c, i) => { c.v1 = kept.v[2 * i]; c.v2 = kept.v[2 * i + 1]; }); bends.forEach((e, i) => { if (e.k === 'Q') { e.be = kept.b[2 * i]; e.bc = kept.b[2 * i + 1]; } else if (e.k !== 'J') e.v = kept.b[2 * i]; });
    for (let i = 1; i <= 8; i++) { this.order2 = false; this.rebuild(h / 8, true); this.advance(t - h + i * h / 8, h / 8, deep + 1); }
    this.order2 = false; this.rebuild(h, true);
  }
  /** Whether a source or a comparator that has `edges` jumps on the way to `t`. */
  jumps(t) {
    const { sources, moves, src, x } = this;
    for (let i = 0; i < sources.length; i++) { const { v } = sources[i]; if (v.edges && Math.abs(v(t) - src[i + 1]) > 0.1) return true; }
    for (const m of moves) if (m.p.edges && m.g && Math.abs(Math.log(m.on(i => i >= 0 ? x[i] : src[-1 - i]) / m.g)) > 2) return true;
    return false;
  }
  /** Lets every capacitor find its rest: steps of growing length, with the sources as at time `t`. */
  settle(t = 0, most = 100) {
    for (let h = 1e-7; h < most; h *= 1.6) { this.order2 = false; this.rebuild(h, true); this.stepOnce(t); }
    this.missed = 0;   // on the way it may miss; at rest it may not
    for (let i = 0; i < 4; i++) { this.order2 = false; this.rebuild(most, true); this.stepOnce(t); }
    for (const c of this.caps) c.v2 = c.v1;
    for (const l of this.lines) { l.rest = l.out = l.in >= 0 ? this.x[l.in] : this.src[-1 - l.in]; l.held.fill(l.rest); }
    this.order2 = false; this.rebuild(this.h, true);
    return this;
  }
  stepOnce(t) { this.order2 = false; const keep = this.rebuild; this.rebuild = () => {}; this.step(t); this.rebuild = keep; }
}

/** The net at a part's pin, written as the notes do: 'Q19.2'. Anything else is a net already. */
export const net = (parts, name) => { const m = name.match(/^(.+)\.(\d)$/), p = m && parts.find(p => p.id === m[1]); return !p ? name : m[2] === '2' && p.outer ? p.outer : p.n[m[2] - 1]; };

/** Runs a netlist from its rest and records `probes`, every `every` steps. `charge`: volts that capacitors have at the start instead, by name. */
export function run(parts, { seconds, h, probes, every = 1, from = 0, settle = true, most = 100, charge = {} }) {
  const s = new Solver(parts, h); if (settle) s.settle(from, most);
  for (const k of s.caps) if (charge[k.p.id] !== undefined) k.v1 = k.v2 = charge[k.p.id];
  if (Object.keys(charge).length) { s.advance(from, h); s.missed = 0; }   // the jump there may miss, like the settling
  const steps = Math.round(seconds / h), n = Math.floor(steps / every), out = probes.map(() => new Float32Array(n)), ids = probes.map(p => s.id(net(parts, p)));
  for (let i = 0; i < n * every; i++) {
    s.advance(from + (i + 1) * h);
    if (s.missed > 500) break;
    if ((i + 1) % every === 0) { const k = (i + 1) / every - 1; for (let j = 0; j < ids.length; j++) out[j][k] = ids[j] >= 0 ? s.x[ids[j]] : s.src[-1 - ids[j]]; }
  }
  return { traces: out, missed: s.missed, solver: s };
}

/** The same netlist for ngspice, to check against. Functions of time must have a `spice` text. */
export function spice(parts, { seconds, h, probes, title = 'check', uic = false }) {
  const o = [`* ${title}`, '.model dio D(IS=2.5e-9 N=1.75)', '.model npn NPN(IS=1e-14 BF=210 BR=4 VAF=100)', '.model pnp PNP(IS=1e-14 BF=210 BR=4 VAF=100)', '.model sw SW(VT=6 VH=0 RON=100 ROFF=1e10)', '.options temp=26.8 tnom=26.8 reltol=1e-4 abstol=1e-12 vntol=1e-7 method=gear maxord=2'];
  const n = x => x === 'gnd' ? '0' : x.replace(/[^A-Za-z0-9]/g, c => ({ '~': 'z', '+': 'p', '-': 'm' }[c] ?? '_')), num = x => x.toExponential(9);
  for (const p of parts) {
    const a = p.n.map(n), id = n(p.id);
    if (p.t === 'R' || p.t === 'W') o.push(`R${id} ${a[0]} ${a[1]} ${num(ohms(p))}`);
    if (p.t === 'P') o.push(`R${id}a ${a[0]} ${a[1]} ${num(p.v * (1 - turn(p)) + POT_END)}`, `R${id}b ${a[1]} ${a[2]} ${num(p.v * turn(p) + POT_END)}`);
    if (p.t === 'C') o.push(`C${id} ${a[0]} ${a[1]} ${num(p.v)}`);
    if (p.t === 'V') o.push(`V${id} ${a[0]} 0 ${typeof p.v === 'function' ? p.v.spice : num(p.v)}`);
    if (p.t === 'D') o.push(...(p.is ? [`.model d${id} D(IS=${p.is} N=${p.nn})`] : []), `D${id} ${a[0]} ${a[1]} ${p.is ? `d${id}` : 'dio'}`);
    if (p.t === 'Q') o.push(...(p.br || p.beta ? [`.model q${id} ${p.pnp ? 'PNP' : 'NPN'}(IS=1e-14 BF=${p.beta ?? BJT.beta} BR=${p.br ?? BJT.br} VAF=100)`] : []), `Q${id} ${a[0]} ${a[1]} ${a[2]} ${p.br || p.beta ? `q${id}` : p.pnp ? 'pnp' : 'npn'}`);
    if (p.t === 'S') o.push(...(p.ron ? [`.model s${id} SW(VT=6 VH=0 RON=${p.ron} ROFF=1e10)`] : []), `S${id} ${a[0]} ${a[1]} ${a[2]} 0 ${p.ron ? `s${id}` : 'sw'}`);
    if (p.t === 'J') o.push(`.model j${id} ${p.pch ? 'PJF' : 'NJF'}(VTO=${p.vp} BETA=${num(p.idss / p.vp ** 2)} LAMBDA=0.01 IS=1e-16)`, `J${id} ${a[0]} ${a[1]} ${a[2]} j${id}`);
    if (p.t === 'A') o.push(`G${id} 0 ${id}z ${a[0]} ${a[1]} ${num(2 * Math.PI * (p.gbw ?? GBW) * 1e-9)}`, `C${id} ${id}z 0 1e-9`, `R${id} ${id}z 0 1e9`, `E${id} ${id}y 0 ${id}z 0 1`, `R${id}o ${id}y ${a[2]} 100`);
    if (p.t === 'B') o.push(`E${id} ${id}y 0 ${a[0]} 0 1`, `R${id}o ${id}y ${a[1]} 100`);
    if (p.t === 'G') o.push(`.model g${id} D(IS=1e-14 N=2)`, `V${id}s ${a[2]} ${id}s 0`, `D${id} ${id}s ${id}e g${id}`, `V${id}e ${id}e 0 ${p.ee ?? 0}`, `B${id} 0 ${a[3]} I=I(V${id}s)*tanh((V(${a[0]})-V(${a[1]}))/${num(2 * VT)})`);
    if (p.t === 'K') o.push(`.model k${id} SW(VT=0 VH=0.0005 RON=50 ROFF=1e10)`, `S${id} ${a[2]} ${a[3]} ${a[1]} ${a[0]} k${id}`);
    if (p.t === 'N') o.push(`B${id} ${id}y 0 V=${p.high}*${p.xor ? `abs(u(V(${a[0]})-${p.mid})-u(V(${a[1]})-${p.mid}))` : `(1-u(V(${a[0]})-${p.mid})*u(V(${a[1]})-${p.mid}))`}`, `R${id}o ${id}y ${a[2]} 1000`);
    if (p.t === 'I') o.push(`.model i${id} SW(VT=${(p.up + p.down) / 2} VH=${(p.up - p.down) / 2} RON=0.01 ROFF=1e9)`, `V${id} ${id}v 0 ${p.high}`, `R${id}a ${id}v ${id}y 100`, `R${id}b ${id}y ${a[1]} 900`, `S${id} ${id}y 0 ${a[0]} 0 i${id}`);
  }
  o.push('.control', `tran ${num(h * 4)} ${num(seconds)} 0 ${num(h)}${uic ? ' uic' : ''}`, 'set wr_singlescale', 'set wr_vecnames', `wrdata OUTFILE ${probes.map(p => `v(${n(net(parts, p))})`).join(' ')}`, 'quit', '.endc', '.end');
  return o.join('\n');
}
