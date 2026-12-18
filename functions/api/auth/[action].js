import { begin, finish } from "../../_google.js";

const lifetime = 30 * 86400;
const headers = { "Cache-Control": "no-store", "Referrer-Policy": "no-referrer" };
const session = "__Host-stardust";
const flow = "__Host-stardust-flow";

function cookie(name, value, seconds) {
  return `${name}=${value}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age=${seconds}`;
}

function read(request, name) {
  const cookies = (request.headers.get("Cookie") || "").split(/;\s*/);
  return cookies.find(c => c.startsWith(name + "="))?.slice(name.length + 1);
}

function redirect(location, ...cookies) {
  const result = new Headers({ ...headers, Location: location });
  for (const value of cookies) result.append("Set-Cookie", value);
  return new Response(null, { status: 303, headers: result });
}

async function digest(value) {
  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(value));
  return btoa(String.fromCharCode(...new Uint8Array(hash)));
}

async function createSession(db, subject, previous) {
  const id = crypto.randomUUID();
  const token = crypto.randomUUID() + crypto.randomUUID();
  // D1 batches are transactional. A repeat sign-in reuses the existing user.
  await db.batch([
    db.prepare("DELETE FROM sessions WHERE expires_at <= unixepoch()"),
    db.prepare("DELETE FROM sessions WHERE token_hash = ?").bind(previous),
    db.prepare(`INSERT INTO users(id) SELECT ? WHERE NOT EXISTS
      (SELECT 1 FROM identities WHERE provider='google' AND subject=?)`).bind(id, subject),
    db.prepare(`INSERT INTO identities(provider, subject, user_id)
      SELECT 'google', ?, id FROM users WHERE id=?`).bind(subject, id),
    db.prepare(`INSERT INTO sessions(token_hash, user_id, expires_at)
      SELECT ?, user_id, unixepoch() + ? FROM identities
      WHERE provider='google' AND subject=?`).bind(await digest(token), lifetime, subject),
  ]);
  return cookie(session, token, lifetime);
}

export async function onRequest({ env, request, params: { action } }) {
  const url = new URL(request.url);
  const callback = action === "callback";
  const enabled = Boolean(env.DB && env.GOOGLE_CLIENT_ID && env.GOOGLE_CLIENT_SECRET &&
    ["https://stardust.jklafka.cloud", "http://localhost:8788"].includes(url.origin));
  const fail = status => new Response(null, { status, headers });
  const result = (signedIn, clear = false) => {
    const response = Response.json({ enabled, signedIn }, { headers });
    if (clear) response.headers.append("Set-Cookie", cookie(session, "", 0));
    return response;
  };
  if (!["login", "callback", "session", "logout", "delete"].includes(action)) return fail(404);
  const write = action !== "session" && !callback;
  if (request.method !== (write ? "POST" : "GET")) return fail(405);
  if (write && request.headers.get("Origin") !== url.origin) return fail(403);
  const token = read(request, session);
  const expired = cookie(flow, "", 0);
  try {
    if (action === "login") {
      if (!enabled) return fail(503);
      const { location, transaction } = await begin(env, url);
      return redirect(location, cookie(flow, transaction, 600));
    }
    const hash = await digest(token || "");
    if (callback) {
      if (!enabled) return fail(503);
      const subject = await finish(env, url, read(request, flow));
      return redirect("/?login=success", expired, await createSession(env.DB, subject, hash));
    }
    if (!token) return action === "delete" ? fail(401) : result(false);
    if (action === "session") {
      const row = await env.DB.prepare(
        "SELECT 1 FROM sessions WHERE token_hash=? AND expires_at > unixepoch()"
      ).bind(hash).first();
      return result(Boolean(row), !row);
    }
    if (action === "logout") {
      await env.DB.prepare("DELETE FROM sessions WHERE token_hash=?").bind(hash).run();
    } else {
      const deleted = await env.DB.prepare(`DELETE FROM users WHERE id IN
        (SELECT user_id FROM sessions WHERE token_hash=? AND expires_at > unixepoch())`
      ).bind(hash).run();
      if (!deleted.meta.changes) return fail(401);
    }
    return result(false, true);
  } catch {
    // OAuth errors can contain codes and provider responses.
    return callback ? redirect("/?login=failed", expired) : fail(503);
  }
}
