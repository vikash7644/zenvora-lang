# QORVYNT Release Policy

## Current status

QORVYNT is pre-1.0 software. Existing prototype tags and binaries must not be described as a stable 1.0 release.

## Versioning

Until 1.0, releases are prototypes and may contain breaking changes. Release notes must state the tested commit, supported platforms, implemented features, known limitations, and upgrade considerations.

For a future stable 1.x line, use semantic versioning:
- Patch: compatible bug and security fixes.
- Minor: backward-compatible features.
- Major: breaking language, CLI, bytecode, or API changes.

The maintainers must publish compatibility guarantees for each stable component before claiming SemVer compatibility.

## Release gates

A release candidate should not be published as stable until:
1. Required CI workflows pass on the exact candidate commit.
2. Formatting, linting, unit, integration, conformance, fuzz, and packaged-binary checks have been reviewed.
3. Supported operating-system and architecture artifacts are built and smoke-tested.
4. Installation instructions work from a clean environment.
5. Security findings and high-priority bugs are resolved or explicitly documented.
6. Release archives have checksums and build provenance.
7. Website, documentation, and release notes accurately describe implemented and experimental features.

Queued, skipped, or cancelled checks are not passing checks. A green subset of workflows is not proof that the full release gate passed.

## Publishing

Publish through GitHub Releases with human-readable notes and verified assets. Do not publish secrets, signing private keys, or unreviewed build outputs. Do not merge a release branch or tag a stable version without maintainer approval.
