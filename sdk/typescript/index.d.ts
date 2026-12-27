export class AnimaError extends Error {}

export interface AnimaOptions {
  bin?: string;
  vault?: string;
  home?: string;
  timeoutMs?: number;
}

export interface FactOptions {
  preuve?: "etabli" | "demontre" | "rapporte" | "conteste" | string;
  source?: string;
  remplace?: string;
}

export function findBin(): string;

export class Anima {
  constructor(opts?: AnimaOptions);
  run(...args: string[]): string;
  wake(budget?: number): string;
  context(question: string, k?: number): string;
  factNew(sujet: string, texte: string, opts?: FactOptions): string;
  why(ref: string): string;
  sante(): string;
  search(q: string): string;
}
