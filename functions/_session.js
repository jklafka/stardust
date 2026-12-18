export function read(request, name) {
  const cookies = (request.headers.get("Cookie") || "").split(/;\s*/);
  return cookies.find(c => c.startsWith(name + "="))?.slice(name.length + 1);
}

export async function digest(value) {
  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(value));
  return btoa(String.fromCharCode(...new Uint8Array(hash)));
}

export async function currentUser(request, db) {
  const token = read(request, "__Host-stardust");
  if (!token) return null;
  const row = await db.prepare(
    "SELECT user_id FROM sessions WHERE token_hash=? AND expires_at > unixepoch()"
  ).bind(await digest(token)).first();
  return row?.user_id ?? null;
}
