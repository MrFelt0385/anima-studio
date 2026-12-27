"""Thin Python client for ANIMA Studio.

It shells out to the local `anima` binary — no network, no dependency, no protocol to
invent. Install `anima` first (scripts/install.sh or cargo build --release), then:

    from anima_studio import Anima
    a = Anima(vault="~/vault/Hermes/Memory")
    print(a.wake())
    print(a.context("when did I move to Bordeaux?"))
"""
from __future__ import annotations

import os
import shutil
import subprocess


class AnimaError(RuntimeError):
    """The `anima` binary returned a non-zero exit code (message = its stderr)."""


def find_bin() -> str:
    cand = os.environ.get("ANIMA_BIN", "")
    if cand:
        return cand
    found = shutil.which("anima")
    if found:
        return found
    raise FileNotFoundError("anima binary not found: install it or set ANIMA_BIN")


class Anima:
    def __init__(self, vault: str | None = None, home: str | None = None,
                 bin: str | None = None, timeout: int = 60):
        self.bin = bin or find_bin()
        self.vault = vault
        self.home = home
        self.timeout = timeout

    # -- plumbing ---------------------------------------------------------
    def run(self, *args: str, timeout: int | None = None) -> str:
        env = dict(os.environ)
        if self.home:
            env["ANIMA_HOME"] = self.home
        if self.vault:
            env["ANIMA_VAULT"] = self.vault
        p = subprocess.run([self.bin, *args], capture_output=True, text=True,
                           timeout=timeout or self.timeout, env=env)
        if p.returncode != 0:
            raise AnimaError((p.stderr or p.stdout or "").strip())
        return p.stdout.rstrip("\n")

    def _v(self) -> list[str]:
        return ["--vault", self.vault] if self.vault else []

    # -- the five calls of the README ------------------------------------
    def wake(self, budget: int = 500) -> str:
        """The wake packet: active topics, recent facts, time marks."""
        return self.run("wake", "--budget", str(budget), *self._v())

    def context(self, question: str, k: int | None = None) -> str:
        """The dated reading context for one question (evidence rows + protocol)."""
        args = ["contexte", question]
        if k is not None:
            args += ["--k", str(k)]
        return self.run(*args)

    def fact_new(self, sujet: str, texte: str, preuve: str | None = None,
                 source: str | None = None, remplace: str | None = None) -> str:
        """Write a dated fact in the journal (the arbiter refuses duplicates)."""
        args = ["fait", "new", sujet, texte]
        if preuve:
            args += ["--preuve", preuve]
        if source:
            args += ["--source", source]
        if remplace:
            args += ["--remplace", remplace]
        return self.run(*args)

    def why(self, ref: str) -> str:
        """Why ANIMA believes this: proof level, date, chain."""
        return self.run("why", ref)

    def sante(self) -> str:
        """Memory health: orphans, contested facts, deadlines, inactive topics."""
        return self.run("sante", *self._v())

    # -- the rest of the CLI is one call away ----------------------------
    def search(self, query: str) -> str:
        return self.run("search", query)

    def dossier(self, sujet: str) -> str:
        return self.run("dossier", sujet, "--json")

    def sujets(self) -> str:
        return self.run("sujets", os.path.join(self.vault or ".", "2-Chantiers"), "--json")
