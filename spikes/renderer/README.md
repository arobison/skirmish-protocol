# Renderer spike (#9): three.js vs Bevy

SPIKE ONLY: throwaway code, never merged. Both prototypes draw the same battlefield: the
map comes from `crates/content` (test-field.toml), terrain blocks and models are made-up
placeholders in `scene/`. Distances come from `crates/rules`. Neither changes `crates/rules`.

Needs Rust (with the wasm32 target), `cargo install wasm-bindgen-cli`, and Node 22.

## three.js (TypeScript, WebGPU with automatic WebGL2 fallback)

    cd spikes/renderer/threejs
    npm install
    npm run wasm      # builds the Rust bridge to WebAssembly
    npm run dev       # opens on http://localhost:5173

## Bevy (all Rust)

    cd spikes/renderer/bevy
    cargo build --release --target wasm32-unknown-unknown --features webgpu   # drop --features webgpu for a WebGL2 build
    mkdir -p dist && cp web/index.html dist/
    wasm-bindgen --target web --no-typescript --out-dir dist target/wasm32-unknown-unknown/release/spike-bevy.wasm
    cd dist && python3 -m http.server 8101   # open http://localhost:8101

Controls in both: drag to orbit, right-drag to pan, wheel to zoom, T for top-down, click a
model and hover another to see the edge-to-edge distance from the rules crate.
