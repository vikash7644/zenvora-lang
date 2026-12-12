# QORVYNT Security Policy

QORVYNT is an experimental programming-language and local blockchain prototype. It is not currently audited or production-ready. Do not use prototype wallet keys, chain services, or contract execution for real funds or sensitive production workloads.

## Reporting a vulnerability

Please do not publish exploitable vulnerability details, private keys, seed phrases, credentials, or proof-of-concept data containing secrets in public issues or pull requests.

If GitHub Private Vulnerability Reporting is enabled for this repository, use the repository's **Security → Advisories → Report a vulnerability** flow. Otherwise, contact the repository maintainer privately through their GitHub profile and ask for a secure reporting channel. Include the affected commit, component, impact, and a minimal reproduction that contains no real secrets.

There is no guaranteed response or remediation SLA for this experimental project. Please allow time for investigation before public disclosure.

## Current security boundaries

- The compiler HTTP API and local JSON-RPC service are intended for loopback development use and bind to `127.0.0.1` by default.
- The prototype P2P service does not authenticate peers. Do not expose it to untrusted networks or the public internet.
- Development wallet key files contain an unencrypted private seed. Unix key generation requests owner-only file permissions (`0600`), but this is not encryption and does not protect against a compromised account or machine.
- Do not commit wallet key files, private seeds, API tokens, passwords, or production credentials.
- Chain consensus, peer authentication, contract execution, and key management remain experimental and require independent security review before production use.

## Automated repository checks

Pull requests and scheduled runs use RustSec `cargo audit` dependency checks, CodeQL static analysis for Rust, and Gitleaks secret scanning. These checks are defense-in-depth, not a security certification; findings still require review and remediation. Local `.qvk` wallet key files are excluded by `.gitignore`, but developers must verify that no key or credential is staged before committing.

## Safe testing

Use disposable local test data and test keys only. Keep test nodes bound to loopback or an isolated trusted network. Never test against real funds or production infrastructure.
