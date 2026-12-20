# Perimeter technical architecture

[Game design](GAME_DESIGN.md) · [Component catalog](COMPONENT_CATALOG.md) · [Blacksite art direction](concept-art/blacksite.md)

**Status** — [Phase 3 controls and run instructions](README.md). Native and WebGPU builds share a socket workshop, a playable wave with damage and salvage, pause and retry, plus a seeded stress scene. The browser supports touch controls, installation, offline startup and a saved zoom preference. Physical phone verification, sustained performance measurements and wave checkpoints are pending.

## 1. Decisions

| Area | Direction |
| --- | --- |
| Runtime | One Rust and Bevy game compiled to WebAssembly for desktop and mobile browsers. Use native desktop builds for development and profiling. |
| Graphics | WebGPU is required in browsers. Ship a single browser build. No WebGL2 fallback. |
| Display | Prefer landscape and fully support portrait. Allow orientation changes during a run. |
| Simulation | Custom 2D collision detection and arcade movement. Render 3D objects with an orthographic camera. |
| Tower | A graph describes physical connections. Rotating assemblies describe motion. |
| Recovery | Restore interrupted combat at the beginning of the current wave, with the player's completed build intact. |
| Delivery | Installable Progressive Web App (PWA) with offline play once the game files have been cached. |

The first milestone should prove that a real Bevy scene starts, accepts touch input, survives a resize and relaunches offline on a phone. A successful native build alone tells us little about those risks.

## 2. Runtime and project layout

Start with one Rust package on the [Bevy 0.20 release line](https://bevy.org/news/bevy-0-20/). Pin the tested dependency set in `Cargo.lock`. Use a small binary entry point and a library that can assemble either the full game or a headless simulation for tests.

```text
src/
  main.rs          Native and Wasm entry point
  lib.rs           App and plugin assembly
  core/            States, schedules, units, stable IDs, configuration
  input/           Keyboard, pointer and touch mapping to game actions
  tower/           Parts, graph, mounts, rotation and detachment
  construction/    Placement, validation, inventory and undo history
  physics/         2D shapes, spatial indexes and swept queries
  combat/          Targeting, weapons, projectiles, shields and damage
  enemies/         Behavior, spawning, threat budgets and bosses
  progression/     Credits, salvage, experience, research and store
  rendering/       Camera, meshes, materials, effects and quality
  ui/              HUD, construction, research, menus and settings
  audio/           Music, sound cues and mixing
  persistence/     Save schemas, migrations and checkpoint transactions
  platform/        Browser and native implementations of platform services
assets/
  definitions/     RON data for parts, bases, enemies, waves and upgrades
  models/          glTF and GLB meshes
  textures/        Shared material maps and interface art
  shaders/         WGSL or WESL effects
  audio/           Music and effects
  fonts/           Locally packaged fonts
web/
  index.html       Canvas, startup progress and compatibility messages
  bootstrap.js     WebGPU checks, Wasm startup and service worker registration
  styles.css       Viewport, safe areas and canvas gesture policy
  manifest.webmanifest
  sw.js            Offline asset caching and release updates
  icons/           Installation icons
tests/             Headless scenarios, save fixtures and catalog validation
```

Add modules as features arrive. Each subsystem registers its own systems and resources through a Bevy plugin. Keep Rust gameplay independent of browser APIs, render assets and UI widgets.

```text
Keyboard / mouse / touch → actions and build requests
                                    ↓
Part definitions → Bevy simulation and run state ↔ versioned saves
                                    ↓
                     poses, status and combat events
                                    ↓
                     meshes, effects, HUD and audio
```

Rendering reads simulation state. A saw's collision radius and damage come from its definition and upgrades. Its mesh, sparks and animation can change with graphics quality without changing a hit.

## 3. Bevy state and data ownership

### Lifecycle

- **Application** — Loading → Main menu → In run. Permanent research is available from the menu.
- **Run** — Base selection → Construction → Combat → Wave complete → Construction. Base destruction leads to defeat. The wave director can also signal victory if the run has an ending.
- **Pause** — Independent of the run phase. Stop gameplay time while menus, rendering and persistence remain responsive.
- **Panels** — Store, research, inventory, inspection and settings are UI state. Opening a panel should preserve the tower, camera and active selection where appropriate.

### Entities and resources

Use **part** for a physical item in the tower and **component** for a Bevy ECS data type. Each installed part is an entity. Enemies, projectiles and pickups have their own entities. Keep sparks and other purely visual particles outside the gameplay queries.

| Data | Owner |
| --- | --- |
| Catalog ID, stable instance ID, health, armor, level, local pose and collider | Components on a part entity |
| Weapon, targeting, cooldown, shield field, pickup radius | Optional behavior components on the relevant entity |
| Connections and mount reservations | `TowerGraph`, indexed by stable part IDs and local attachment IDs |
| Part definitions and asset references | `PartCatalog`, shared across all instances of a design |
| Run seed, wave, threat budget and spawn progress | `RunState` and `WaveDirector` |
| Credits, XP, skill choices and shop inventory | Run economy and progression resources |
| Permanent unlocks, achievements and settings | Player profile and settings, saved independently of the active run |
| Input actions, collision indexes and render interpolation | Transient runtime data, rebuilt after loading |

Store each fact once. For example, the graph owns attachment occupancy. The builder reads it to highlight a free socket. An ECS entity ID is a runtime lookup, while a saved connection uses stable IDs that survive a reload.

### Catalog pipeline

Use Serde to load typed RON definitions. A definition describes dimensions, attachment geometry, collider shapes, health, purchase cost, weapon or utility parameters, upgrade paths and visual assets. Rust implements reusable behaviors. A placed gun stores its current cooldown, damage taken and specialization separately from the shared definition.

Validate duplicate IDs, missing references, invalid socket geometry, unsupported footprints and cyclic research prerequisites before starting a run. Keep [catalog stats](COMPONENT_CATALOG.md) provisional until the first balance pass. Ship definitions and assets together under a content revision so a restored run can identify the rules it used.

## 4. Tower construction and destruction

### Phase 3 implementation

The [workshop](src/construction/mod.rs) keeps a draft and a separate live layout. Mount coordinates are integers in the tower’s frame. The starter gun reserves local +X. Each installed piece has a stable ID within the layout. Matching opposite socket directions at the same position form structural links. A gun or plate has one supporting part. The editor validates preview and installation against the same layout and computes available credits from the draft. Undo and redo store layout snapshots. Parts share one generated child mesh for rendering. Combat rebuilds that mesh on damage or detachment.

[Construction damage](src/construction/damage.rs) sweeps each drone through assembly space. Substeps limit outer-tip travel to 0.35 mesh units per arc segment. Contact resolution shares the projectile and core time ordering. After a destructive tick a breadth-first traversal finds unsupported parts. Each lost piece yields one scrap pickup worth a third of the catalog price rounded up. Only reentering the workshop after the wave banks that scrap.

The current kit uses single mounts and typed Rust definitions. Multi-mount equipment, data loading, persistent checkpoints and the full economy are future work. The following sections describe the intended architecture as the catalog grows.

### Connectivity and motion are separate

A reinforced ring has two paths around the perimeter. A transform tree alone cannot represent that redundancy. Use an adjacency graph for structural sockets, plus explicit surface and edge mount reservations for attached equipment. Equipment that spans two beams should not silently turn into a structural brace.

Ordinary parts store a local 2D pose relative to one rotating assembly. Turning the base changes the assembly angle and leaves the local layout intact. For a future rotary joint, add a child assembly with its own pivot and angular motion. Keep visual parenting independent of which beam happens to carry an attachment.

### Placement transaction

1. Convert the pointer or touch position through the camera into assembly coordinates.
2. Snap to a compatible structural socket, surface mount or edge mount. Resolve every required mount for large parts.
3. Check phase, unlocks, credits, orientation, clearance, occupancy and a path to the base. Check firing lanes separately so a blocked weapon can be previewed accurately.
4. Use the same validation for preview and purchase. On commit, reserve all mounts, update the graph, spawn or move the part and apply the credit change together. A rejected operation changes nothing.
5. Record enough information to undo the edit and schedule a construction save. Moving an owned part preserves its ID, health and upgrades.

### Destruction transaction

Apply damage to the emitter and its shield field separately. A part remains fully functional down to its final HP. Collect all parts destroyed in a tick, remove their connections, then run one breadth-first traversal from the core. Retain reachable structure, resolve supported equipment, and detach unreachable assemblies. Award salvage drops once per lost part and invalidate affected collision indexes.

**Open rule.** A weapon can lose one of several required supports while another survives. Keep this decision in a single support check so we can test detachment versus continued support. Also resolve how a moving rotary assembly may connect back to a fixed frame before enabling such loops.

## 5. Simulation and collision

Run gameplay in Bevy's `FixedUpdate` at a proposed **60 Hz**. Sample input before the fixed loop. Buffer single actions until consumed once and keep held rotation available across ticks. Interpolate previous and current poses for rendering. Update camera and UI once per displayed frame. See [Bevy's fixed timestep example](https://bevy.org/examples/movement/physics-in-fixed-timestep/).

| Tick order | Work |
| --- | --- |
| 1. Control | Consume actions, turn assemblies and update special abilities |
| 2. Enemies | Spend threat budget, spawn groups and advance enemy movement |
| 3. Fire | Acquire targets, check firing lanes, update cooldowns and emit attacks |
| 4. Contact | Advance projectiles and query swept paths for hits, interception and melee |
| 5. Resolve | Apply shield absorption, damage, destruction and connectivity changes |
| 6. Finish | Resolve rewards, salvage and pickups, then check defeat or wave completion |

Declare system ordering where one step reads another's results. Make newly spawned attacks and destroyed entities visible at the intended schedule boundaries. Process core defeat before granting a wave-clear reward. End a wave only after spawning is finished and remaining threats are cleared.

Use separate seeded random streams for waves, combat and the store. Save their state at the checkpoint. Cosmetic randomness should never change the next enemy group or shop offer.

### First encounter implementation

The [combat plugin](src/combat/mod.rs) uses fixed ticks and authored spawn times. One catalog unit spans two mesh coordinates. The gun scans for the nearest drone inside its bearing arc. Drone and projectile entities keep their previous and current positions. The [collision system](src/combat/contact.rs) indexes drone centers in a spatial hash and expands each projectile query by both radii and the largest drone displacement that tick. It sorts swept circle contacts by impact time and stable spawn IDs. Friendly shots win a tie with the core. A round is spent on its first live target.

The [stress scene](src/combat/stress.rs) derives replacement positions from slot and tick. Its parts and pickups are render proxies until their gameplay systems exist. The overlay samples frame, combat and contact time. Draw-call instrumentation is still planned.

### Custom 2D collision system

| Shape | Uses |
| --- | --- |
| Circle | Core, drones, saws and small projectiles |
| Capsule | Beams, blades and elongated enemies |
| Oriented rectangle | Guns, armor and heavier bodies |
| Arc | Directional shields and reflectors |
| Segment | Lasers and instantaneous attacks |
| Convex polygon | Later enemies or bosses that need more precision |

Use a world-space spatial hash for moving objects. Maintain a second index in each assembly's local coordinates for the rigidly attached parts. Update local entries on construction, destruction and geometry changes. A turn alone leaves the local index valid. Use collision layers to skip irrelevant pairs and deduplicate candidates that occupy several cells.

For fast rounds, query the entire path during the tick. For rotating targets, account for motion of both bodies over the same interval. Transforming both endpoints with only the final tower angle can miss a collision. Bound the sweep, subdivide large angular steps based on tip travel and test the resulting paths. Order contacts by time of impact so a shield can stop a shot before it hits the beam behind it.

Use simple shapes for gameplay even when a mesh has detailed saw teeth. Test holes and gaps explicitly. The tower's outer radius helps frame the camera and position spawns, but it is never a solid collision boundary.

## 6. Rendering, input and mobile layout

Map simulation coordinates to the XZ plane with Y as visual elevation. Use an orthographic 3D camera looking down. Maintain the same world dimensions, attachment positions and firing rules at every zoom and quality level.

- **Blacksite materials.** Start with shared metallic materials, chamfer highlights, restrained yellow emission, red threat markings, one directional light and ambient fill. Keep [Redline](concept-art/07-redline.png) available as a visual alternative.
- **Rendering cost.** Reuse mesh and material handles for repeated beams and guns. Measure batching and draw calls. Use emissive tracers rather than a light per shot. Limit transparent overlap and reduce distant mesh detail.
- **Effects.** Add procedural ground markings, shield ripples, lasers, motion trails, hit flashes and construction previews incrementally. Keep collision and target selection on the CPU.
- **Readability.** Preserve the central spindle, incoming shots and red enemy markings as the camera pulls back. Keep HUD resolution independent of the 3D render scale.

### Shared actions, two layouts

| Interaction | Desktop | Touch |
| --- | --- | --- |
| Rotate | A/D or left/right arrows | Horizontal drag or optional left/right zones |
| Zoom | Wheel | Pinch |
| Special ability | Space or HUD control | Dedicated touch target |
| Build | Click, drag, rotate and confirm | Tap or drag to snap, explicit rotate and confirm controls |

Normalize these inputs into rotation in the range −1 to 1, zoom deltas, one-shot actions and build requests. Give UI controls ownership of their active pointers. When a second finger starts a pinch, cancel any pending placement before zooming. Clear held actions on focus loss.

**Landscape preferred.** Use a side inspector and bottom parts tray. Keep the center open and touch controls near the bottom corners.

**Portrait supported.** Move the inspector into a collapsible bottom sheet. Fit the arena to the unobscured viewport, keep selected sockets above the sheet and put combat controls within thumb reach. Preserve the tower, current phase and selection when the viewport changes. Recalculate safe areas, camera fit and pointer mapping without resetting the run. Allow both orientations in the installed app.

## 7. Browser deployment and PWA

Build for `wasm32-unknown-unknown` with Bevy's [`webgpu` feature](https://docs.rs/bevy/0.20.0/bevy/) and generate the browser bindings with `wasm-bindgen`. Serve the static release over HTTPS. The first version needs no account or application server.

### Launch

1. Show a lightweight HTML loading screen before downloading the game.
2. Check the secure context, `navigator.gpu` and adapter availability. If unavailable, explain that Perimeter requires WebGPU and offer a retry. Avoid downloading the full game on an unsupported device. See [MDN's WebGPU entry point](https://developer.mozilla.org/en-US/docs/Web/API/Navigator/gpu).
3. Start the Wasm build and let Bevy initialize its renderer. A successful preflight cannot guarantee device creation. Handle startup failure with a visible diagnostic and preserve existing saves.
4. Load definitions and the local profile. Offer to continue a valid run. On unrecoverable GPU loss, allow a clean restart using the last committed save.

### Installation, offline use and updates

- Provide a manifest with an app ID, name, scope, start URL, standalone display mode, theme colors and install icons. Offer platform-appropriate installation guidance, including the Share menu on iOS. Keep normal browser play available. See [MDN's PWA installation guide](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Guides/Making_PWAs_installable).
- Generate a release manifest listing the HTML shell, bindings, Wasm, definitions, fonts, models, shaders, textures and audio. Cache all files needed for an entire run, including later waves. Signal **Ready offline** only after the complete release is available and the service worker controls the app.
- Stage updates in a new versioned cache. A failed download leaves the previous release usable. Keep an active session on one revision and activate the update after old clients close. Clean up obsolete game caches on activation. Never clear player saves during cache cleanup. See [MDN's service worker lifecycle](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API/Using_Service_Workers).
- Handle insufficient storage, missing cached files and offline first visits. If the device lacks a complete release, explain what needs a connection. Offer a cache repair when online. Browser storage can be evicted. Request persistence where available and handle denial gracefully. See [MDN's storage guidance](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria).

## 8. Saves and wave recovery

Use a shared persistence interface backed by IndexedDB in browsers and local files in native development. Version the schema and content revision. Keep game files in the service worker cache and player data in separate save records.

| Record | Contents |
| --- | --- |
| Profile | Permanent unlocks, achievements and lifetime progress |
| Settings | Graphics, audio, controls and layout preferences |
| Active run | Phase, wave, chosen base, stable part IDs, poses, connections, mounts, HP, upgrades, inventory, credits, XP, skills, research, shop and random stream states |

### Checkpoint contract

| Moment | Save and restore behavior |
| --- | --- |
| Construction | Debounce saves after committed edits. Restore the latest committed build, purchases and shop state. |
| Start wave | Finish pending edits and commit the complete wave-start snapshot before spawning. Include starting orientation, cooldowns, shield charge and wave plan or seed. |
| Combat | Keep damage, spending, pickups and rewards since wave start in memory. A fresh launch restarts the same wave from its snapshot, before the first enemy spawns. |
| Wave clear | Commit the next construction state and earned profile progress together. Retire the previous checkpoint in the same transaction. |
| Defeat or completed run | Commit eligible permanent progress once and close the active run so it cannot reopen as interrupted combat. |

Serialize writes so an older construction save cannot overwrite a newer wave checkpoint. If a write fails, retain the previous valid save, tell the player and offer a retry. Migrate older formats on a copy and validate IDs and connections before replacing the original.

**Example.** Start wave 12 with 420 CR and two saws. Earn 80 CR and lose a saw. If the browser discards the page, continuing starts wave 12 with 420 CR and both saws. Clearing the wave normally carries the actual damage and earnings forward.

When the page becomes hidden, pause, release held inputs and flush pending construction changes if possible. Preserve the wave-start snapshot. A live tab can resume the paused simulation after player input. A reloaded tab restores the checkpoint. Discard background elapsed time to prevent a burst of catch-up ticks. See [MDN's visibility change guidance](https://developer.mozilla.org/en-US/docs/Web/API/Document/visibilitychange_event).

## 9. Performance and verification

**Targets for profiling, not measured results.** Start with a single-threaded browser simulation. Reuse query buffers, measure allocation pressure and introduce pooling only where it helps.

| Metric | Initial target |
| --- | --- |
| Simulation | 60 ticks per second at every graphics setting |
| Desktop and modern mobile | 60 FPS or better |
| Lower-end supported mobile | 30 FPS while sustaining the simulation |
| First playable download | Under 20 MB compressed, measured separately from the complete offline cache |
| Cold start | Under 10 seconds on a documented test connection |
| Stress scenario | 300 parts, 500 enemies, 2,000 projectiles and 200 pickups together |

| Graphics preset | 3D scale | Shadows and bloom | Particle budget |
| --- | ---: | --- | ---: |
| Low | 65% | Off | 25% |
| Medium | 85% | Limited | 60% |
| High | 100% | Enabled | 100% |

Cap internal pixel count on high-density screens. If needed, reduce render scale, trail detail and antialiasing before sacrificing input responsiveness. Use a seeded stress scene and a developer overlay for frame times, simulation time, collision cost, active counts and draw calls. Measure sustained performance on real phones as well as startup performance.

### Verification matrix

| Test | Pass condition |
| --- | --- |
| Headless tower | Breaking a bridge detaches exactly one branch. Breaking one edge of a loop preserves the alternate path. No duplicate salvage. |
| Headless construction | Invalid overlaps and partial multi-mount reservations leave credits and occupancy unchanged. Undo restores both. |
| Headless combat | A fast saw catches a crossing drone, a shield intercepts before the hull and enemies can pass through real gaps. |
| Simulation timing | The same scripted inputs at 30 and 60 rendered FPS produce equivalent fixed-tick outcomes. Pause advances no combat time. |
| Save round trip | Reload preserves stable connections, upgrades and shop state. Interrupting combat neither duplicates rewards nor carries damage into the checkpoint. |
| Browser compatibility | Test WebGPU initialization on desktop Chrome, Edge, Firefox and Safari plus Android Chrome, iPhone Safari and iPad Safari. Verify a useful failure screen where unsupported. |
| Mobile layout | Rotate the device during construction and combat. Test pinch, safe areas, small sockets, UI input capture and visibility of the intruder in the [late-game reference](concept-art/10-blacksite-wave-24.png). |
| Installed PWA | Cold-launch offline, play through a wave transition, close during combat and recover. Interrupt an update and confirm the old release still works. |

## 10. Implementation sequence

1. **Platform proof.** Native and WebGPU builds, HTTPS preview, responsive canvas, touch input, minimal installable PWA, offline relaunch and an IndexedDB round trip.
2. **First encounter.** Orthographic camera, rotating base, one gun, one enemy, projectiles, collision, damage and a repeatable stress scene.
3. **Construction.** Socket placement, graph validation, branching, destruction, armor, salvage and undo.
4. **Playable loop.** Threat budgets, credits, building between waves, checkpoint recovery and the 16 prototype parts.
5. **Presentation and progression.** Blacksite assets and sound, research, randomized store, component upgrades and permanent unlocks.
6. **Expansion.** Profile larger builds, tune pacing, test updates and migrations, then add more parts and enemies against the same device and simulation tests.
