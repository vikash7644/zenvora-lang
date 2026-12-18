const ALLOWED_ORIGINS = new Set([
  "https://vikash7644.github.io",
  "http://localhost:8787",
  "http://127.0.0.1:8787",
]);
const MAX_REQUEST_BYTES = 64 * 1024;
const MAX_RESPONSE_BYTES = 256 * 1024;
const COMPILER_TIMEOUT_MS = 10_000;

function json(body, status = 200, headers = {}) {
  return new Response(JSON.stringify(body, null, 2), {
    status,
    headers: { "content-type": "application/json; charset=utf-8", "cache-control": "no-store", ...headers },
  });
}

function corsHeaders(origin) {
  if (!origin || !ALLOWED_ORIGINS.has(origin)) return {};
  return {
    "access-control-allow-origin": origin,
    "access-control-allow-methods": "GET, POST, OPTIONS",
    "access-control-allow-headers": "content-type",
    "access-control-max-age": "86400",
    vary: "Origin",
  };
}

async function readJsonLimited(request) {
  if (!request.body) return { error: "invalid_json" };
  const reader = request.body.getReader();
  const chunks = [];
  let total = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      total += value.byteLength;
      if (total > MAX_REQUEST_BYTES) {
        await reader.cancel();
        return { error: "source_too_large" };
      }
      chunks.push(value);
    }
  } finally {
    reader.releaseLock();
  }

  const bytes = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    bytes.set(chunk, offset);
    offset += chunk.byteLength;
  }
  try {
    return { payload: JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes)) };
  } catch {
    return { error: "invalid_json" };
  }
}

async function readResponseLimited(response) {
  if (!response.body) return { body: new Uint8Array() };
  const reader = response.body.getReader();
  const chunks = [];
  let total = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      total += value.byteLength;
      if (total > MAX_RESPONSE_BYTES) {
        await reader.cancel();
        return { error: "response_too_large" };
      }
      chunks.push(value);
    }
  } finally {
    reader.releaseLock();
  }
  const body = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) { body.set(chunk, offset); offset += chunk.byteLength; }
  return { body };
}
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const origin = request.headers.get("origin") || "";
    const cors = corsHeaders(origin);

    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: cors });
    }

    if (url.pathname === "/health" && request.method === "GET") {
      return json({ ok: true, service: "qorvynt-cloud-api", status: "healthy" }, 200, cors);
    }

    if (url.pathname === "/v1/info" && request.method === "GET") {
      return json({
        name: "QORVYNT",
        service: "cloud-api",
        apiVersion: "v1",
        sourceExtension: ".qv",
        compilerExecution: env.COMPILER ? "connected" : "not-configured",
        endpoints: ["/health", "/v1/info", "/v1/compile"],
      }, 200, cors);
    }

    if (url.pathname === "/v1/compile" && request.method === "POST") {
      const declaredLength = Number(request.headers.get("content-length") || 0);
      if (declaredLength > MAX_REQUEST_BYTES) {
        return json({ error: "source_too_large", message: "Maximum request size is 64 KiB." }, 413, cors);
      }

      const parsed = await readJsonLimited(request);
      if (parsed.error === "source_too_large") {
        return json({ error: "source_too_large", message: "Maximum request size is 64 KiB." }, 413, cors);
      }
      if (parsed.error) {
        return json({ error: "invalid_json", message: "Send a valid UTF-8 JSON request body." }, 400, cors);
      }
      const payload = parsed.payload;

      if (!payload || typeof payload.source !== "string" || payload.source.length === 0) {
        return json({ error: "invalid_source", message: "The source field must be a non-empty string." }, 400, cors);
      }
      if (new TextEncoder().encode(payload.source).byteLength > MAX_REQUEST_BYTES) {
        return json({ error: "source_too_large", message: "Maximum source size is 64 KiB." }, 413, cors);
      }
      if (payload.filename !== undefined &&
          (typeof payload.filename !== "string" || !payload.filename.endsWith(".qv") ||
           payload.filename.includes("/") || payload.filename.includes("\\"))) {
        return json({ error: "invalid_filename", message: "Use a simple .qv source filename." }, 400, cors);
      }

      if (!env.COMPILER || typeof env.COMPILER.fetch !== "function") {
        return json({
          error: "compiler_unavailable",
          message: "The QORVYNT compiler runtime is not connected yet. No source was executed.",
        }, 503, cors);
      }

      let upstream;
      try {
        upstream = await env.COMPILER.fetch(new Request("https://compiler.internal/compile-run", {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ source: payload.source, filename: payload.filename || "playground.qv" }),
          signal: AbortSignal.timeout(COMPILER_TIMEOUT_MS),
        }));
      } catch {
        return json({
          error: "compiler_upstream_failed",
          message: "The compiler runtime could not process this request. Try again later.",
        }, 502, cors);
      }

      const limited = await readResponseLimited(upstream);
      if (limited.error === "response_too_large") {
        return json({ error: "compiler_response_too_large", message: "The compiler runtime returned a response larger than the 256 KiB limit." }, 502, cors);
      }

      const headers = new Headers(upstream.headers);
      for (const header of [
        "connection", "keep-alive", "proxy-authenticate", "proxy-authorization",
        "te", "trailer", "transfer-encoding", "upgrade", "content-length",
      ]) headers.delete(header);
      for (const [key, value] of Object.entries(cors)) headers.set(key, value);
      headers.set("cache-control", "no-store");
      return new Response(limited.body, { status: upstream.status, headers });
    }

    if (url.pathname === "/v1/compile") {
      return json({ error: "method_not_allowed", message: "Use POST for compilation." }, 405, cors);
    }

    return json({ error: "not_found", message: "Unknown QORVYNT API endpoint." }, 404, cors);
  },
};
