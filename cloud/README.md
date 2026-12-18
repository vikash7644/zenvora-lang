# QORVYNT Cloud Worker

This directory contains the experimental QORVYNT Cloud API Worker.

## Current architecture

- Worker entry point: worker/index.mjs
- Wrangler configuration: wrangler.toml
- Worker tests: worker/worker.test.mjs
- Optional internal compiler service binding: COMPILER

The Worker currently exposes GET /health, GET /v1/info, and POST /v1/compile. The compile route returns HTTP 503 until a compatible internal compiler service is deployed and bound as COMPILER. A healthy Worker response does not mean compilation is available.

## Local development

Install Wrangler in your development environment using the official Cloudflare instructions, then run the Worker from this directory:

    npx wrangler dev

Use wrangler.toml as the configuration source. A local .dev.vars file is optional only when a future implementation documents local secret variables. The checked-in .dev.vars.example is a safe placeholder template, not a working credential file.

## Deployment safety

1. Review the Worker code and tests.
2. Configure any required provider credentials using the provider's secret manager; do not commit them.
3. Deploy only after the compiler runtime exists and the service binding is configured.
4. Run end-to-end tests against the deployed Worker.
5. Verify CORS origins, request limits, timeout behavior, response limits, monitoring, and abuse controls.

No production Worker URL or compiler service name is published by this repository yet. Do not invent or expose one in documentation.
