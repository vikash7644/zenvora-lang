import test from "node:test";
import assert from "node:assert/strict";
import worker from "./index.mjs";

const env = {};
const request = (path, options = {}) => new Request(`https://api.example.test${path}`, options);

test("health endpoint reports the API healthy", async () => {
  const response = await worker.fetch(request("/health"), env);
  assert.equal(response.status, 200);
  assert.deepEqual(await response.json(), { ok: true, service: "qorvynt-cloud-api", status: "healthy" });
});

test("info endpoint identifies .qv as the source extension", async () => {
  const response = await worker.fetch(request("/v1/info"), env);
  const body = await response.json();
  assert.equal(response.status, 200);
  assert.equal(body.sourceExtension, ".qv");
  assert.equal(body.compilerExecution, "not-configured");
});

test("compile rejects invalid JSON and empty source", async () => {
  const invalidJson = await worker.fetch(request("/v1/compile", { method: "POST", body: "{" }), env);
  assert.equal(invalidJson.status, 400);
  const empty = await worker.fetch(request("/v1/compile", {
    method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ source: "" }),
  }), env);
  assert.equal(empty.status, 400);
});

test("compile rejects oversized bodies even without a content-length header", async () => {
  const body = JSON.stringify({ source: "x".repeat(65 * 1024) });
  const stream = new ReadableStream({
    start(controller) {
      controller.enqueue(new TextEncoder().encode(body));
      controller.close();
    },
  });
  const response = await worker.fetch(request("/v1/compile", {
    method: "POST", body: stream, duplex: "half",
  }), env);
  assert.equal(response.status, 413);
  assert.equal((await response.json()).error, "source_too_large");
});

test("compile rejects oversized source and unsafe filenames", async () => {
  const large = await worker.fetch(request("/v1/compile", {
    method: "POST", headers: { "content-type": "application/json" },
    body: JSON.stringify({ source: "x".repeat(65 * 1024) }),
  }), env);
  assert.equal(large.status, 413);
  for (const filename of ["program.zv", "../hello.qv", "folder/hello.qv", "folder\\\\hello.qv"]) {
    const response = await worker.fetch(request("/v1/compile", {
      method: "POST", headers: { "content-type": "application/json" },
      body: JSON.stringify({ source: "show 1", filename }),
    }), env);
    assert.equal(response.status, 400, filename);
  }
});

test("compile fails closed until a compiler service binding is configured", async () => {
  const response = await worker.fetch(request("/v1/compile", {
    method: "POST", headers: { "content-type": "application/json" },
    body: JSON.stringify({ source: 'show "hello"', filename: "hello.qv" }),
  }), env);
  assert.equal(response.status, 503);
  assert.equal((await response.json()).error, "compiler_unavailable");
});

test("configured compiler service receives validated .qv source", async () => {
  let forwarded;
  let upstreamPath;
  const compilerEnv = {
    COMPILER: {
      async fetch(req) {
        upstreamPath = new URL(req.url).pathname;
        forwarded = await req.json();
        return Response.json({ ok: true, output: "hello", lines: ["hello"] });
      },
    },
  };
  const response = await worker.fetch(request("/v1/compile", {
    method: "POST", headers: { "content-type": "application/json" },
    body: JSON.stringify({ source: 'show "hello"', filename: "hello.qv" }),
  }), compilerEnv);
  assert.equal(response.status, 200);
  assert.equal(upstreamPath, "/compile-run");
  assert.deepEqual(forwarded, { source: 'show "hello"', filename: "hello.qv" });
  assert.deepEqual(await response.json(), { ok: true, output: "hello", lines: ["hello"] });
});


test("compiler responses are capped at 256 KiB", async () => {
  const compilerEnv = {
    COMPILER: {
      async fetch() {
        const stream = new ReadableStream({
          start(controller) {
            controller.enqueue(new Uint8Array(257 * 1024));
            controller.close();
          },
        });
        return new Response(stream, { headers: { "content-type": "application/json" } });
      },
    },
  };
  const response = await worker.fetch(request("/v1/compile", {
    method: "POST", headers: { "content-type": "application/json" },
    body: JSON.stringify({ source: "show 1", filename: "hello.qv" }),
  }), compilerEnv);
  assert.equal(response.status, 502);
  assert.equal((await response.json()).error, "compiler_response_too_large");
});

test("compiler binding failures return a sanitized 502 response", async () => {
  const compilerEnv = {
    COMPILER: {
      async fetch() {
        throw new Error("internal host, token, or stack details must not leak");
      },
    },
  };
  const response = await worker.fetch(request("/v1/compile", {
    method: "POST", headers: { "content-type": "application/json" },
    body: JSON.stringify({ source: "show 1", filename: "hello.qv" }),
  }), compilerEnv);
  assert.equal(response.status, 502);
  const body = await response.json();
  assert.equal(body.error, "compiler_upstream_failed");
  assert.equal(JSON.stringify(body).includes("internal host"), false);
});

test("CORS is limited to the published GitHub Pages origin", async () => {
  const allowed = await worker.fetch(request("/health", { headers: { origin: "https://vikash7644.github.io" } }), env);
  assert.equal(allowed.headers.get("access-control-allow-origin"), "https://vikash7644.github.io");
  const denied = await worker.fetch(request("/health", { headers: { origin: "https://attacker.example" } }), env);
  assert.equal(denied.headers.get("access-control-allow-origin"), null);
});

test("unknown routes return 404", async () => {
  const response = await worker.fetch(request("/unknown"), env);
  assert.equal(response.status, 404);
});
