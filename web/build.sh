#!/bin/sh
# Compiles the game and generates web/www/themes and web/www/index.html. web/www is then a complete static site.
# Needs rustup, because Homebrew's own Rust can't target WebAssembly:
#   rustup toolchain install stable --target wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")/.."

# Name both tools explicitly, so a Homebrew rustc earlier on the PATH can't be used.
RUSTC="$(rustup which --toolchain stable rustc)"
export RUSTC
CARGO="$(rustup which --toolchain stable cargo)"
"$CARGO" build --release --locked -p stardust-web --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/stardust_web.wasm web/www/stardust.wasm

# Each theme's facts and sprites, which the page loads only when it needs them. This
# program runs here, not in the page, so it's built for this machine.
rm -rf web/www/themes
"$CARGO" run --quiet --locked -p stardust-web --bin themes -- web/www/themes

# Cloudflare's domain settings let browsers cache .js and .css for 4 hours, but not
# HTML. Giving each release its own asset URLs stops a browser mixing old code with a
# new game file, because the always-fresh page links to the current assets.
version="$(cat web/www/stardust.wasm web/www/app.js web/www/tetris.js web/www/trackpad.js web/www/cloud.js web/www/style.css web/www/manifest.webmanifest web/www/privacy.html web/index.template.html web/www/themes/*.json | cksum | cut -d ' ' -f 1)"
sed "s/__VERSION__/$version/g" web/index.template.html > web/www/index.html
echo "Built web/www (release $version)"
