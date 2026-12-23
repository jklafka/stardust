# Web backend

The game still runs from static files alone. Only requests under `/api/*`
can invoke Pages Functions. Opening Account checks the current session. Guest gameplay needs no API calls.

## Local development

Run these commands from the repository root with Node 24 or newer.
The tests use SQLite in memory and need no Cloudflare account.

```sh
npm ci --ignore-scripts
node --test tests/backend.mjs
./web/build.sh
npx wrangler@4.164.0 d1 migrations apply DB --local --config wrangler.local.jsonc
npx wrangler@4.164.0 pages dev web/www --d1 DB=stardust-local --port 8788 --compatibility-date 2026-01-01
```

Confirm the migration when prompted. Both commands use the same local
database under `.wrangler/state`. The config file is only for local migrations.
Reapply migrations after pulling new SQL files.

Visit http://localhost:8788/ to play. In another shell run
`curl -i http://localhost:8788/api/health`. Expect HTTP 200 and
`{"ok":true}`. An absent DB binding, missing users table or failed query
returns HTTP 503 and `{"ok":false}`. This checks database readiness only.
No login credentials are needed.

## Cloudflare Pages

The existing Pages project keeps its dashboard build settings. Deploying
the code alone leaves the health endpoint unavailable until D1 is set up.
The game continues to work independently.

1. Create separate D1 databases named `stardust-db-preview` and `stardust-db`.
2. In the Stardust Pages project, bind `DB` to the preview database for
   Preview and the production database for Production. Never expose
   production data to preview branches.
3. For each environment, copy `wrangler.local.jsonc` to
   `.wrangler/preview.jsonc` or `.wrangler/production.jsonc` respectively.
   Replace the database name and ID with the corresponding D1 values.
   Set `migrations_dir` inside the database entry to `../migrations`
   relative to that config. Keep these files local.
4. Review pending migrations and verify the target before applying.
   Start with preview and redeploy the preview after binding changes.

```sh
npx wrangler@4.164.0 d1 migrations list DB --remote --config .wrangler/preview.jsonc
npx wrangler@4.164.0 d1 migrations apply DB --remote --config .wrangler/preview.jsonc
```

Verify `/api/health` on the preview URL. Repeat with the production config
when ready to release, then check the production endpoint after deployment.
CI and Pages builds do not apply remote migrations. Add new numbered SQL
files for schema changes and keep previously applied files intact.

## Google sign-in

Register the exact callback path `/api/auth/callback` at
`https://stardust.jklafka.cloud` and `http://localhost:8788`.
Set `GOOGLE_CLIENT_ID` as a Production variable and `GOOGLE_CLIENT_SECRET`
as a Production secret. Leave Preview unconfigured. For local testing use
a development client in the ignored `.dev.vars` file. Never put credentials
under web/www. Keep the host allowlist in the auth handler in sync with
the callback URLs. Pages installs the locked backend dependency before
building Functions. The static game still builds with just Rust.

Only the Google subject is retained. Random session tokens expire in 30 days.
D1 stores their SHA-256 hashes. Login, logout and deletion use same-origin POST.
Deleting an account cascades through all linked records. Device saves remain local.

## Cloud saves

After sign-in, players can import their guest game or choose a cloud save.
Guests retain the original localStorage keys. A linked device keeps its own
account snapshot and pending changes locally. Sign-out returns to guest play.
The cloud snapshot contains only game storage keys, including best scores,
unlocks and preferences. A single revision keeps these values together.
Tetris saves its board selection and best score, as it does for guests.

GET /api/save reads the current account snapshot. PUT requires the same
origin, account and current revision. A conflict returns 409 and pauses
uploads until the player chooses a save. Changes upload after 30 seconds,
when opening Account or when leaving the page. Background uploads are
best effort. A failed upload stays queued for retry on the device.
