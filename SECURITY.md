# Security Policy

## Supported development state

QORVYNT is an actively developed, pre-1.0 project. Do not assume experimental language features, the VM, cloud API, or contract examples are production-ready.

## Reporting a vulnerability

Use GitHub's Private vulnerability reporting feature for this repository when enabled: open the repository's Security tab and choose Report a vulnerability. Do not publish exploit details in a public issue or discussion.

If private reporting is unavailable, contact maintainers through a private channel linked from the repository profile before sharing sensitive details. Do not include credentials, personal data, or live private keys in a report.

Include the affected commit or release, impact, reproduction steps, and a suggested mitigation where possible. Allow maintainers reasonable time to investigate and coordinate a fix before public disclosure.

## Secret handling

- Never commit API keys, passwords, access tokens, private keys, wallet seed phrases, or production environment files.
- Store CI credentials in GitHub Actions repository or environment secrets.
- Store deployed Worker credentials with the hosting provider's secret manager.
- Rotate/revoke any credential that was committed or exposed; deleting the file does not invalidate it.
- Keep public example files limited to variable names and placeholders.

## Scope

Reports are welcome for the compiler, parser, VM, bytecode handling, cloud Worker, release pipeline, and website. This policy does not promise a service-level agreement or bug bounty.
