# QORVYNT Cloud API Reference

## Status

The Cloud Worker is an API foundation, not yet a generally available hosted compiler. The current Worker requires a compiler service binding named COMPILER. Without it, POST /v1/compile returns HTTP 503 with compiler_unavailable. Do not advertise remote compilation as operational until the compiler runtime is deployed and end-to-end tested.

## Base URL

Use the deployed Worker URL supplied by project maintainers. No production base URL is specified in this repository yet.

## Endpoints

### GET /health

Returns a small health response indicating that the Worker process is responding. This does not prove that a compiler runtime is connected.

### GET /v1/info

Returns service metadata, API version, canonical source extension (.qv), compiler binding status, and the known endpoint list.

### POST /v1/compile

Accepts UTF-8 JSON:

    {
      "source": "print(\"Hello, QORVYNT!\")",
      "filename": "hello.qv"
    }

- source is required and must be a non-empty string.
- filename is optional. When supplied, it must be a simple filename ending in .qv; path separators are rejected.
- Request body and source are limited to 64 KiB.
- The Worker forwards source to the configured internal compiler service.
- The upstream request timeout is 10 seconds.
- The upstream response is limited to 256 KiB.
- If the compiler service is not configured, the endpoint returns HTTP 503.
- Invalid JSON or source metadata returns HTTP 400; oversized input returns HTTP 413; upstream failures or oversized upstream responses return HTTP 502.

The successful response schema is owned by the compiler runtime and is not frozen as a stable public contract yet.

## CORS

The current Worker allows the configured GitHub Pages origin and local Wrangler development origins. Update the allowlist deliberately when the official website hostname changes. CORS is not authentication and must not be treated as an access-control boundary.

## Authentication and secrets

The current API foundation does not define a public client API-key scheme. Do not put provider tokens or private credentials in browser JavaScript, website files, query strings, or example requests. Configure deployment secrets in the hosting provider and keep CI credentials in GitHub Actions Secrets.

## Stability

The API is experimental and may change before a 1.0 release. Rate limiting, abuse controls, stable error schemas, authentication, observability, and a production compiler runtime must be reviewed before public launch.
