#!/bin/zsh
# Builds synths for the browser into target/web: web/build.sh polys78 drumr80. Without a name: all of them. See web/README.md.
set -euo pipefail
cd "${0:A:h}/.."
all=(${(f)"$(sed -nE 's/^([a-z0-9]+) = \["dep:.*/\1/p' web/engine/Cargo.toml)"})
ids=(${@:-$all})
for id in $ids; do (( ${all[(Ie)$id]} )) || { echo "no synth is called $id: $all"; exit 1; }; done
for id in $ids; do grep -q "return $id::APART" web/engine/src/which.rs || { echo "web/engine/src/which.rs lacks $id"; exit 1; }; done
T=wasm32-unknown-unknown
[[ -d "$(rustc --print sysroot)/lib/rustlib/$T/lib" ]] || { echo "first: rustup target add $T"; exit 1; }
# the tool must be of the library's version
want=$(awk '/^name = "wasm-bindgen"$/{getline; gsub(/[^0-9.]/,""); print}' Cargo.lock)
bind=target/tools/bin/wasm-bindgen
[[ "$($bind --version 2>/dev/null)" == *" $want" ]] || cargo install wasm-bindgen-cli --version $want --locked --root target/tools --target-dir target/tools-build -j 6
B=${WEB_TARGET:-target}   # another folder lets a second build run beside this one
export RUSTFLAGS='-C target-feature=+simd128'
mkdir -p target/web
cp web/page/* target/web/
for id in $ids; do
  cargo build --release -j ${SYNTH_CORES:-6} --target-dir $B --target $T -p web-engine -p web-panel --features web-engine/$id,web-panel/$id
  mkdir -p target/web/$id
  cp $B/$T/release/web_engine.wasm target/web/$id/engine.wasm
  $bind --target web --no-typescript --out-dir target/web/$id --out-name panel $B/$T/release/web_panel.wasm
  echo "$id: $(( $(gzip -c target/web/$id/engine.wasm | wc -c) / 1024 )) KB engine, $(( $(gzip -c target/web/$id/panel_bg.wasm | wc -c) / 1024 )) KB panel, compressed"
done
web/list.sh
