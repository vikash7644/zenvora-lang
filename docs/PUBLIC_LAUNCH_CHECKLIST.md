# QORVYNT public launch checklist

This checklist tracks the work required to present QORVYNT Lang responsibly to a global developer audience. It is not a claim that a stable release has shipped.

## Current verified public state

- [x] The GitHub repository is public: https://github.com/vikash7644/zenvora-lang
- [x] The repository contains a Rust-hosted compiler/interpreter, CLI, stack-based VM, examples, tests, and CI workflows.
- [x] The canonical source extension is `.qv`.
- [x] A GitHub Pages site and a browser syntax demo exist.
- [x] Prototype release tags exist; the latest published release must be checked before each announcement.
- [ ] A stable v1.0.0 release is not available yet.
- [ ] The browser playground is not the canonical compiler or QVM; it is explicitly a limited syntax demo.
- [ ] The compiler is not yet Rust-independent/self-hosted.
- [ ] The experimental contract syntax is not a production smart-contract deployment toolchain.
- [ ] The cloud API foundation is not a live public compiler service until a real compiler runtime is deployed and end-to-end tested.

## Launch gates

### 1. Product identity and scope
- [ ] Decide and complete the GitHub repository rename from `zenvora-lang` to `qorvynt-lang` (or another confirmed canonical slug); update all URLs only after the rename.
- [ ] Remove stale Zenvora branding from user-facing pages, editor metadata, package metadata, examples, and docs where it is not required for historical compatibility.
- [ ] Keep chain/network development separate from the language release scope.
- [ ] Publish a concise feature matrix: working, experimental, planned, and not implemented.

### 2. Engineering quality
- [ ] All required workflows pass on the exact release candidate commit; no queued or skipped workflow counts as a pass.
- [ ] Review and resolve open high-priority bugs and security findings.
- [ ] Run formatting, linting, unit/integration tests, examples, fuzzing, and packaged-binary smoke tests.
- [ ] Verify Windows, Linux x86_64/ARM64, and macOS artifacts on supported runners.
- [ ] Test installation and first-run instructions from a clean environment.
- [ ] Verify compiler diagnostics and document known limitations.

### 3. Documentation and developer experience
- [ ] Keep the first-program tutorial executable against the current compiler.
- [ ] Document install, run, format/check, errors, modules, standard library, and platform support.
- [ ] Clearly label the browser page as a limited demo until it invokes the real compiler safely.
- [ ] Publish a compatibility/versioning policy for source syntax and bytecode.
- [ ] Add a security policy and a supported vulnerability-reporting route.

### 4. Release and distribution
- [ ] Choose a release candidate only after all gates above are satisfied.
- [ ] Attach checksums and provenance/build information to release archives.
- [ ] Verify every download asset and CLI command from a clean machine.
- [ ] Do not call a prototype tag v1.0.0 or describe it as production-ready.
- [ ] Publish release notes with implemented features, breaking changes, limitations, and upgrade instructions.

### 5. Website, discovery, and community
- [ ] Deploy the language landing page from the default branch and verify it in a logged-out browser.
- [ ] Verify canonical URLs, favicon, social preview, sitemap, and mobile layout.
- [ ] Add a clear contribution path and issue templates.
- [ ] Publish an announcement only after links, binaries, docs, and status statements are verified.
- [ ] Monitor issues and security reports after launch.

## Release decision

A public repository and prototype releases are already available. The global **stable product launch is pending** until the release gates are complete. Prefer a clearly labelled early-access/prototype announcement over an inaccurate stable-launch claim.
