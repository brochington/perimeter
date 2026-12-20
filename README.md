# Perimeter

[Game design](GAME_DESIGN.md) · [Component catalog](COMPONENT_CATALOG.md) · [Technical architecture](TECHNICAL_ARCHITECTURE.md)

**Phase 0 — Blacksite inspection scene.** The same Rust and Bevy 0.20.1 app renders a procedural flywheel, rotating blade assembly, starter gun and bearing dial on desktop and in WebAssembly. The browser adds a small HTML overlay, an installable PWA and offline caching. Combat and construction come later.

| Action | Desktop | Touch |
| --- | --- | --- |
| Turn | A/D, left/right arrows, or drag horizontally | Drag horizontally |
| Zoom | Scroll | Pinch |
| Reset view | R | Pinch back to the desired scale |

## Native

Install Rust via rustup and the native build tools for your OS. On macOS this includes Xcode Command Line Tools. The project toolchain file selects Rust 1.99.0 and the Wasm target. Run these commands from the project root.

```sh
cargo run --locked
```

## Browser

Use Python 3.9+ and the wasm-bindgen CLI matching the Rust dependency. Run the install command once per checkout. The helper uses the local executable in `.tools/bin` or a matching one on PATH.

```sh
cargo install --locked --root .tools wasm-bindgen-cli --version 0.2.130 --bin wasm-bindgen
./scripts/build-web.py
./scripts/serve.py
```

Open [the local preview](http://127.0.0.1:4173/) in a WebGPU-capable browser. The loopback server can run without a certificate. The server exposes only `dist/` and stops on Ctrl+C. The preview has no WebGL fallback.

The build script stages the compiled module, bindings and files from `web/`, hashes the release and generates a matching service worker. Rebuild after editing Rust or web files. When updating a cached build, load the page online, close all tabs and installed windows for this origin, then reopen it to activate the waiting update. Use a fresh browser profile for an uncached run.

### HTTPS and phones

Serve `dist/` over HTTPS with the correct MIME types for Wasm, JS and the web manifest. Enable gzip or Brotli on the host for the Wasm download. For a phone on a trusted LAN, use an address reachable from the phone and a certificate valid for that address and trusted by the device. Keep certificate keys outside `dist/`.

```sh
./scripts/serve.py --host "$LAN_IP" --port 8443 --cert .certs/lan.pem --key .certs/lan-key.pem
```

Use the HTTPS URL printed by the server. Wait for **Ready offline**. Install through the browser's install action when offered, or use **Share → Add to Home Screen** on iOS. Open the installed app online once and check its offline indicator before disconnecting. Installation and storage availability depend on the browser and device.

The app stores only the zoom preference in IndexedDB. Assets live separately in a versioned service worker cache. No login or backend is needed. Wave checkpoints are planned for a later phase.

## Verification

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked --example smoke
```

The native smoke test briefly opens the window, captures `target/native.png`, checks the spindle pixel and exits. It requires a working GPU and desktop session.

With the preview server running, use Node.js, npm and local Google Chrome for the optional automated browser check.

```sh
npm install --prefix target/browser-tests --ignore-scripts --no-audit --no-fund playwright-core@1.66.1
node scripts/smoke-web.cjs
```

The test creates a temporary Chrome profile, checks installability, exercises keyboard, wheel, touch drag, pinch and orientation changes, then restarts Chrome offline and checks zoom restoration and the missing-WebGPU screen. It writes desktop, portrait and landscape captures under `target/`. Phone-sized browser tests do not measure actual mobile GPU support, touch latency or thermal performance.
