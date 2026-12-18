import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import test from "node:test";
import { onRequestGet } from "../functions/api/health.js";

function migrate(db) {
  for (const file of readdirSync("migrations").filter(f => f.endsWith(".sql")).sort()) {
    db.exec(readFileSync("migrations/" + file, "utf8"));
  }
}

test("health requires a bound, migrated database", async (t) => {
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  for (const env of [{}, { DB: db }]) {
    const response = await onRequestGet({ env });
    assert.equal(response.status, 503);
    assert.deepEqual(await response.json(), { ok: false });
  }
  migrate(db);
  const response = await onRequestGet({ env: { DB: db } });
  assert.equal(response.status, 200);
  assert.equal(response.headers.get("Cache-Control"), "no-store");
  assert.deepEqual(await response.json(), { ok: true });
});

test("account records are unique, scoped and deleted together", (t) => {
  const db = new DatabaseSync(":memory:");
  t.after(() => db.close());
  migrate(db);
  db.exec(`
    INSERT INTO users(id) VALUES ('a'), ('b');
    INSERT INTO identities VALUES ('google','123','a');
    INSERT INTO sessions VALUES ('hash','a',123456);
    INSERT INTO saved_games(user_id,snapshot) VALUES ('a','{"v":3}');
    INSERT INTO best_scores VALUES ('a','small',32), ('a','large',64), ('b','small',8);
  `);
  for (const sql of [
    "INSERT INTO identities VALUES ('google','123','b')",
    "INSERT INTO best_scores VALUES ('a','small',99)",
    "INSERT INTO saved_games(user_id,snapshot) VALUES ('a','{}')",
  ]) assert.throws(() => db.exec(sql), /UNIQUE/);
  db.exec("DELETE FROM users WHERE id='a'");
  for (const table of ["identities", "sessions", "saved_games", "best_scores"]) {
    assert.equal(db.prepare(`SELECT * FROM ${table} WHERE user_id='a'`).get(), undefined);
  }
  assert.equal(db.prepare("SELECT score FROM best_scores WHERE user_id='b'").get().score, 8);
});
