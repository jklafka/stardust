import { currentUser } from "../_session.js";

const headers = { "Cache-Control": "no-store" };
const error = status => new Response(null, { status, headers });
const limit = 32768;

function valid(data) {
  if (!data || typeof data !== "object" || Array.isArray(data)) return false;
  for (const [key, value] of Object.entries(data)) {
    if (!/^stardust-(game|played|stats|theme|colors|unlocks|ledger|best(-[a-z0-9-]+)?)$/.test(key) ||
        typeof value !== "string") return false;
    if (key.startsWith("stardust-best") && (!/^\d+$/.test(value) || Number(value) > 0xffffffff)) return false;
  }
  const game = JSON.parse(data["stardust-game"]);
  return [1, 2, 3].includes(game.v) && (game.mode === "tetris" || Array.isArray(game.board));
}

export async function onRequest({ request, env }) {
  const write = request.method === "PUT";
  if (!write && request.method !== "GET") return error(405);
  if (write && request.headers.get("Origin") !== new URL(request.url).origin) return error(403);
  const db = env.DB;
  const user = await currentUser(request, db);
  if (!user) return error(401);
  if (!write) {
    const row = await db.prepare(
      "SELECT snapshot, revision FROM saved_games WHERE user_id=?"
    ).bind(user).first();
    return Response.json({
      user, revision: row?.revision ?? 0, data: row ? JSON.parse(row.snapshot) : null,
    }, { headers });
  }

  if (!request.headers.has("Content-Length") || Number(request.headers.get("Content-Length")) > limit) {
    return error(413);
  }
  let body;
  try {
    body = await request.json();
    if (body.user !== user || !Number.isSafeInteger(body.revision) || body.revision < 0 ||
        !valid(body.data)) return error(400);
  } catch {
    return error(400);
  }
  // Compare and write in one statement. A stale device cannot replace a newer save.
  const snapshot = JSON.stringify(body.data);
  const result = body.revision === 0
    ? await db.prepare(`INSERT INTO saved_games(user_id,snapshot) VALUES (?,?)
        ON CONFLICT(user_id) DO NOTHING`).bind(user, snapshot).run()
    : await db.prepare(`UPDATE saved_games SET snapshot=?, revision=revision+1, updated_at=unixepoch()
        WHERE user_id=? AND revision=?`).bind(snapshot, user, body.revision).run();
  if (!result.meta.changes) return error(409);
  return Response.json({ revision: body.revision + 1 }, { headers });
}
