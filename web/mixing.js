// Mixes everything that is heard, in the browser's own thread for sound.
// How much of a new parcel is unpacked with each 128 samples. All at once would be heard.
const WORDS = 8192;

class Mixing extends AudioWorkletProcessor {
  constructor({ processorOptions: { module } }) {
    super();
    this.run = new WebAssembly.Instance(module).exports;
    this.run.start(sampleRate);
    this.parcels = [];
    this.at = -1;
    this.port.onmessage = ({ data }) => {
      const { run } = this;
      if (data.set) run.set(this.write(data.set));
      else if (data.play) run.play(this.write(data.play));
      else if ("score" in data) run.score(data.score);
      else if ("forget" in data) run.forget(data.forget);
      else this.parcels.push(data);
    };
  }

  write(words) {
    const at = this.run.room(words.length);
    new Uint32Array(this.run.memory.buffer, at, words.length).set(new Uint32Array(words.buffer, words.byteOffset, words.length));
    return words.length;
  }

  unpack({ what, head, body }) {
    if (this.at < 0) {
      this.at = this.run.unpack(this.write(head)) ? 0 : body.length;
      return;
    }
    const words = body.subarray(this.at, this.at + WORDS);
    this.at += words.length;
    if (words.length) this.run.add(this.write(words));
    if (this.at < body.length) return;
    this.parcels.shift();
    this.at = -1;
    this.port.postMessage(what);
  }

  process(_, [[left, right]]) {
    if (this.parcels.length) this.unpack(this.parcels[0]);
    const at = this.run.mix(left.length), { buffer } = this.run.memory;
    left.set(new Float32Array(buffer, at, left.length));
    right?.set(new Float32Array(buffer, at + 4 * left.length, left.length));
    return true;
  }
}
registerProcessor("mixing", Mixing);
