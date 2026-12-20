# Perimeter

[Game design](GAME_DESIGN.md) · [Component catalog](COMPONENT_CATALOG.md) · [Technical architecture](TECHNICAL_ARCHITECTURE.md)

**Phase 2 — First encounter.** Defend Blacksite against a wave of 24 drones. Select **Start wave** or press **Enter**. Keep the red chevrons between the yellow guides until the machine gun lands two hits. Each drone that reaches the base costs 20% core health. Survive the last group with any health remaining to clear the wave.

The wave repeats the same approaches for playtesting. The progress bar counts both kills and breaches. The kill counter tracks successful interceptions. You can aim before starting. Replay restores the core and starting bearing while keeping your zoom.

| Action | Desktop | Touch |
| --- | --- | --- |
| Start, pause, resume or replay | Enter or the browser action button | Tap the wave action button |
| Turn continuously | Hold A/D or left/right arrows | Hold a curved arrow |
| Fine aim | Hold Shift while turning, or drag horizontally | Drag horizontally |
| Zoom | Scroll or use + and − | Pinch |
| Reset aim and zoom | R | Tap Reset |

The base starts at 315° and turns clockwise as the bearing increases. The outer flywheel spins independently. The gun automatically tracks the nearest drone within 14° on either side of the bearing. A drag stops where you release it. After a pinch, lift both fingers before turning again.

The first tuning pass uses 60 simulation ticks per second. Held turns reach 240°/s in 100 ms and brake within 50 ms. Shift limits speed to 60°/s. Tune these in [rotation.rs](src/rotation.rs), gesture sensitivity in [controls.rs](src/controls.rs) and zoom limits in [camera.rs](src/camera.rs). The camera keeps the base centered and fits around the browser controls independently of saved zoom.

Tune the [encounter](src/combat/mod.rs) to change groups, approach speed, tracking and cooldown. The gun uses the catalog’s 12U range, six rounds per second and eight damage. Each drone has 16 HP. The [contact system](src/combat/contact.rs) resolves projectile and core impacts in time order. A last-moment kill wins an exact tie. Enemies currently deal contact damage only. Construction, credits and multi-wave runs come later.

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

## Stress scene

Use `cargo run --locked -- --stress` or add [`?stress`](http://127.0.0.1:4173/?stress) to the browser URL. The seeded scene continuously recycles 500 drones and 2,000 projectiles through the combat collision system. Another 300 rotating part meshes and 200 pickup markers exercise rendering only. The stress scene skips normal spawning, gun targeting, effects and defeat. Reload to repeat from tick zero.

The overlay shows average frame time over roughly half a second and the most recent combat tick and collision pass in milliseconds. The collision time is part of the combat time. Compare the same build profile, zoom and viewport on each run.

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
# Optional full wave with mouse aiming through the authored lanes
PERIMETER_CLEAR=1 node scripts/smoke-web.cjs
```

The test creates a temporary Chrome profile, checks installability, exercises keyboard, wheel, touch drag, pinch and orientation changes, then plays through defeat and retry. It restarts Chrome offline and checks zoom restoration, stress rendering and the missing-WebGPU screen. It writes desktop, portrait and landscape captures under `target/`. Phone-sized browser tests do not measure actual mobile GPU support, touch latency or thermal performance.
