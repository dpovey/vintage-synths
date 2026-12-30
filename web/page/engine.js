// The audio thread: plays the synth's engine and tells the page what it shows.
const EVERY = .016; // seconds between reports

class Engine extends AudioWorkletProcessor {
  constructor({processorOptions: {module}}) {
    super();
    this.at = 0;
    this.on = true;
    try {
      this.x = new WebAssembly.Instance(module, {}).exports;
      if (!this.x.start(sampleRate)) throw Error(`no synth plays at ${sampleRate} Hz`);
      this.port.onmessage = ({data}) => this.hear(data);
      this.port.postMessage({ready: true});
    } catch (e) { this.fail(e); }
  }
  fail(e) { this.on = false; this.port.postMessage({error: String(e)}); }
  // the memory's views end when it grows
  floats(at, n) { return new Float32Array(this.x.memory.buffer, at, n); }
  words(at, n) { return new Uint32Array(this.x.memory.buffer, at, n); }
  hear({messages}) {
    if (!this.on) return;
    try {
      const x = this.x;
      const most = 4 * x.most_messages();
      for (let i = 0; i < messages.length; i += most) {
        const some = messages.subarray(i, i + most);
        this.words(x.messages(), most).set(some);
        x.hear(some.length / 4);
      }
    } catch (e) { this.fail(e); }
  }
  process(_, [out]) {
    if (!this.on) return false;
    try {
      const x = this.x, n = out[0].length;
      x.render(n);
      out[0].set(this.floats(x.left(), n));
      if (out[1]) out[1].set(this.floats(x.right(), n));
      if (currentTime >= this.at) {
        this.at = currentTime + EVERY;
        const report = this.words(x.report(), x.report_length()).slice();
        this.port.postMessage({report}, [report.buffer]);
        for (let n; (n = x.tell());) {
          const messages = this.words(x.messages(), 4 * n).slice();
          this.port.postMessage({messages}, [messages.buffer]);
        }
      }
    } catch (e) { this.fail(e); }
    return this.on;
  }
}
registerProcessor('engine', Engine);
