# QORVYNT Free Cloud Ecosystem

## Goal

Provide a practical, low-cost developer ecosystem around the existing QORVYNT Rust compiler and canonical `.qv` source format. The first milestone is a secure API gateway and repeatable CI—not a claim that a hosted compiler or always-on server already exists.

## Current repository capabilities

- Rust compiler/VM and CLI are built and tested with GitHub Actions.
- GitHub Pages hosts the static website, learning guide, and browser playground.
- GitHub Releases distributes compiler artifacts.
- The Cloudflare Worker API gateway in `cloud/worker/` is a new scaffold. It exposes health and capability metadata endpoints. Compilation intentionally returns HTTP 503 until a separately deployed compiler runtime is connected.

## Proposed free-tier architecture

| Layer | Platform | Responsibility | Important limit |
|---|---|---|---|
| Source and issues | GitHub public repository | Version control, collaboration, issue tracking | Public code; never commit secrets |
| Build and test | GitHub Actions | Rust tests, conformance tests, packaging | Public-repository standard runners are generally free; usage policies can change |
| Website and docs | GitHub Pages | Static docs, tutorial, playground UI | Static hosting; no persistent server process |
| API gateway | Cloudflare Workers Free | Health, metadata, request validation, routing | CPU/request quotas apply; not suitable for compiling large programs |
| Compiler runtime | Future WASM/service runtime | Execute bounded `.qv` compilation | Not deployed yet; must be benchmarked and sandboxed |
| Downloads | GitHub Releases | Versioned CLI binaries and checksums | Release artifacts, not a package registry |
| Telemetry | Opt-in aggregate counters only | Service health and coarse usage | No source-code collection by default |

Free-tier allowances and terms may change. Confirm current provider limits before launch. No always-on VM, public mainnet, GPU server, or guaranteed uptime is included in this design.

## API gateway

Local test:

```sh
cd cloud/worker
node --test worker.test.mjs
```

Routes:

- `GET /health`: liveness response.
- `GET /v1/info`: QORVYNT service metadata and compiler binding status.
- `POST /v1/compile`: validates a small `.qv` source request and forwards it to the optional Cloudflare service binding named `COMPILER`.

The compile route fails closed with HTTP 503 until that binding exists. It does not execute user code in the Worker. Requests are limited to 64 KiB, and browser CORS is restricted to the published GitHub Pages origin and local Wrangler development.

Example request:

```json
{
  "filename": "hello.qv",
  "source": "show \"Hello from QORVYNT\""
}
```

## Reusable Rust library (implemented)

The compiler/VM implementation now lives in `src/lib.rs`; `src/main.rs` is a thin CLI launcher. Existing command-line behavior remains behind the library's `cli_main()` entry point.

External Rust applications can compile and execute source in-process:

```rust
let output = qorvynt::compile_and_run("show \\\"hello\\\"")?;
```

The library returns output lines on success and a compiler/runtime error as `Err(String)`. Existing compiler limits remain in force. The loopback development API is also exposed as `qorvynt::serve_compiler_api(port)`; it is not a public cloud server.

An integration test in `tests/library_api.rs` exercises the public API from outside the crate. GitHub Actions must pass before treating the extraction as validated.

**Important boundary:** the main `qorvynt` crate is a native reusable Rust library, not yet a WASM build. It still includes native networking, filesystem, chain, and signing modules.

The repository also contains a separate dependency-free `qorvynt-qvm-core` crate under `qvm-core/`. A new CI gate checks that isolated VM library against `wasm32-unknown-unknown`. That is useful progress toward a browser runtime, but it is not the full QORVYNT compiler: it does not parse/compile `.qv` source, and its experimental QVM-core binary format is not the existing Bytecode v2 format. A portable lexer/parser/compiler adapter, compatible artifact bridge, JS-facing API, and browser-level integration tests remain required.

Do not bind the public Cloudflare Worker to the local API or claim browser compilation is available until those pieces pass end-to-end tests.

## Compiler runtime compatibility gate

The existing Rust HTTP API is a **local development server**, not a Cloudflare service-binding target. It binds to `127.0.0.1`, uses `std::net::TcpListener`, and is started by the native CLI. A Cloudflare Worker service binding cannot reach a process running on a developer's phone or computer, and the current binary is not a Worker module.

Before connecting `COMPILER`, one of these runtime paths must be implemented and tested:

1. **WASM Worker runtime:** extract the language compiler/VM from the CLI into a reusable Rust library, audit target-specific dependencies (including `getrandom` and Ed25519 signing), compile for a supported WASM target, and expose a bounded Fetch-compatible handler. Keep filesystem, process, chain-node, and signing-key operations out of untrusted playground execution.
2. **Separately hosted sandbox service:** package the compiler behind a network API in a provider-supported isolated runtime, then connect it using a supported authenticated service-to-service route. This is not currently deployed and may exceed free-tier limits.

The Worker proxy path `/v1/compile` forwards to the internal `/compile-run` contract. Any runtime adapter must accept JSON `{ source, filename }` and return the compiler's JSON response. Add end-to-end tests against the actual adapter before enabling the binding.

**Do not configure a fake binding or point the public playground at the loopback API.** Until the runtime gate is passed, HTTP 503 from the cloud compile endpoint is the expected safe behavior.

## Deployment plan

1. Merge the gateway scaffold after CI passes.
2. Create a Cloudflare account and configure Wrangler locally or through a protected GitHub Actions environment. Do not place API tokens in source files.
3. Deploy the gateway with no compiler binding first; verify `/health` and `/v1/info`.
4. Build a separately sandboxed compiler runtime. Prefer a WASM build only after the compiler's dependencies and filesystem/process assumptions are audited.
5. Connect the runtime through a Cloudflare service binding, then add timeouts, per-request memory/CPU limits, abuse controls, and integration tests.
6. Point the browser playground at the API only after end-to-end tests pass.
7. Publish the API URL and operational limitations in the website.

## Security and privacy requirements

- Never accept or store wallet private keys, GitHub tokens, Cloudflare tokens, or other secrets through the playground.
- Do not persist submitted source code or compile output by default.
- Enforce request-size limits, strict origin allowlists, timeouts, rate limits, and runtime isolation.
- Treat compiler output and errors as untrusted text in the browser.
- Keep deployment credentials in provider-managed secrets or protected GitHub Actions secrets.
- Do not describe the service as production-ready or always available until external monitoring and security review exist.

## Not included in the first free-cloud milestone

- Dedicated always-on virtual machines.
- GPU acceleration or large AI model hosting.
- Guaranteed free public RPC capacity.
- Mainnet hosting or blockchain validator infrastructure.
- User accounts, source-code storage, or paid plans.

These require separate architecture, budget, and security decisions.
