"use strict";
// Thin client for ANIMA Studio: shells out to the local `anima` binary.
// No network, no dependency, the same five calls as the README.
const { spawnSync } = require("node:child_process");

class AnimaError extends Error {}

function findBin() {
  if (process.env.ANIMA_BIN) return process.env.ANIMA_BIN;
  const p = spawnSync("which", ["anima"], { encoding: "utf8" });
  const found = (p.stdout || "").trim();
  if (found) return found;
  throw new Error("anima binary not found: install it or set ANIMA_BIN");
}

class Anima {
  constructor(opts = {}) {
    this.bin = opts.bin || findBin();
    this.vault = opts.vault;
    this.home = opts.home;
    this.timeoutMs = opts.timeoutMs || 60000;
  }

  run(...args) {
    const env = { ...process.env };
    if (this.home) env.ANIMA_HOME = this.home;
    if (this.vault) env.ANIMA_VAULT = this.vault;
    const r = spawnSync(this.bin, args, { encoding: "utf8", env, timeout: this.timeoutMs });
    if (r.status !== 0) {
      throw new AnimaError((r.stderr || r.stdout || "").trim());
    }
    return (r.stdout || "").replace(/\n+$/, "");
  }

  _v() { return this.vault ? ["--vault", this.vault] : []; }

  wake(budget = 500) { return this.run("wake", "--budget", String(budget), ...this._v()); }

  context(question, k) {
    const args = ["contexte", question];
    if (k !== undefined) args.push("--k", String(k));
    return this.run(...args);
  }

  factNew(sujet, texte, opts = {}) {
    const args = ["fait", "new", sujet, texte];
    if (opts.preuve) args.push("--preuve", opts.preuve);
    if (opts.source) args.push("--source", opts.source);
    if (opts.remplace) args.push("--remplace", opts.remplace);
    return this.run(...args);
  }

  why(ref) { return this.run("why", ref); }
  sante() { return this.run("sante", ...this._v()); }
  search(q) { return this.run("search", q); }
}

module.exports = { Anima, AnimaError, findBin };
