// UI-014. Arrival order is independent of timestamps. Grow on demand and
// overwrite the oldest slot once the buffer fills, even at u32::MAX capacity.
class SampleHistory {
  #samples = [];
  #head = 0;
  #capacity;

  constructor(capacity) {
    this.resize(capacity);
  }

  get capacity() { return this.#capacity; }
  get length() { return this.#samples.length; }

  push(sample) {
    if (!Array.isArray(sample) || sample.length !== 2 ||
        !Number.isFinite(sample[0]) || !Number.isFinite(sample[1]))
      throw Error(t("時刻と値には有限の数値を指定してください。",
        "Use finite numbers for the timestamp and value."));
    const pair = [sample[0], sample[1]];
    if (this.length < this.#capacity) this.#samples.push(pair);
    else {
      this.#samples[this.#head] = pair;
      this.#head = (this.#head + 1) % this.#capacity;
    }
    return this.length;
  }

  resize(capacity) {
    if (!Number.isInteger(capacity) || capacity < 1 || capacity > 4294967295)
      throw Error(t("履歴の容量は1～4294967295の整数で指定してください。",
        "Use an integer capacity from 1 to 4294967295."));
    if (capacity === this.#capacity) return;
    // Repack only the surviving samples. A partially filled buffer always
    // starts at zero, so the next push can append without shifting data.
    if (this.#head || this.length > capacity) {
      const kept = [];
      for (let i = Math.max(0, this.length - capacity); i < this.length; i++)
        kept.push(this.#samples[(this.#head + i) % this.length]);
      this.#samples = kept;
      this.#head = 0;
    }
    this.#capacity = capacity;
  }

  at(index) {
    if (!Number.isInteger(index)) return undefined;
    if (index < 0) index += this.length;
    if (index < 0 || index >= this.length) return undefined;
    return this.#samples[(this.#head + index) % this.length].slice();
  }

  snapshot() {
    return Array.from({length:this.length}, (_, i) => this.at(i));
  }
}
