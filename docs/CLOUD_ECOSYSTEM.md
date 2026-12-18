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
