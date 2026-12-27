# Security policy

## Supported versions

Fixes land on `main`; the only published builds are the tagged releases.

## Reporting a vulnerability

Please do **not** open a public issue for a security report. Use GitHub's private
reporting: **Security → Report a vulnerability**
(<https://github.com/MrFelt0385/anima-studio/security/advisories/new>).

Include what you found, how to reproduce it, and the commit or version. You can expect an
answer within 7 days.

## Scope

ANIMA Studio runs locally and opens no network port. The attack surface is small: parsing
of the vault and of the journal, the MCP server over stdio, the importers (ChatGPT, Claude,
Claude Code exports), and the install script. Secrets are not stored by design; capture
drops anything that looks like a credential.
