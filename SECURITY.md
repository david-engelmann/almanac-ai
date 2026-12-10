# Security Policy

## Supported Versions

Security fixes land on the `0.1.x` release line.

## Security Model

`almanac-core` performs zero network I/O and zero filesystem access. `almanac-cli` presents publisher bearer tokens strictly from the environment (`ALMANAC_TOKEN` or `--token-env`) and sends them only to the target MCP endpoint, never to third-party metadata or OAuth endpoints. Remote artifact and attestation fetches enforce public-address SSRF guards.

## Reporting a Vulnerability

Do not open a public issue for a suspected security vulnerability. Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/david-engelmann/almanac-ai/security/advisories/new) with a minimal synthetic catalog or fixture, the affected version, and reproduction steps.
