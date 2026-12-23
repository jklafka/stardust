// Check schema availability without reading any player data.
export async function onRequestGet({ env }) {
  let ok = false;
  if (env.DB) {
    try {
      await env.DB.prepare("SELECT id FROM users LIMIT 0").all();
      ok = true;
    } catch {
      // Keep database diagnostics out of public responses.
    }
  }
  return Response.json({ ok }, {
    status: ok ? 200 : 503,
    headers: { "Cache-Control": "no-store" },
  });
}
