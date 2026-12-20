# Perimeter

[Component catalog](COMPONENT_CATALOG.md) · [Technical architecture](TECHNICAL_ARCHITECTURE.md)

**Game design document · Working draft**

Perimeter is a wave-defense roguelite about building a rotating fortress. You start with a single vulnerable point at the center of an infinite arena. By the end of a run, you might be swinging a pair of industrial saws through a swarm, turning a shield into the path of a shot, and trying to catch the one drone that slipped inside your defenses.

**The shape of the tower determines how you play.** Every weapon you install changes what a turn can accomplish. Every beam you extend gives you more reach and more structure to protect.

| Design choice | Working direction |
| --- | --- |
| Platforms | Desktop and mobile browsers, including an installable PWA with offline play after caching |
| Technology | Rust and Bevy with WebGPU required in browsers |
| Orientation | Landscape preferred, portrait supported |
| Recovery | Restart interrupted combat from the beginning of the current wave with the committed build |
| View | Top-down, with 3D objects and gameplay on a 2D plane |
| Controls | Responsive arcade rotation, mostly automatic weapons |
| Construction | Standardized modular parts connected at sockets |
| Run length | Aim for 25–40 minutes, then adjust through playtesting |
| Progression | Permanent unlocks and fresh decisions each run |
| Art direction | Blacksite, with Redline as a fallback |

This document records the current design. **First pass** marks a proposed way to try a mechanic. **Open** marks a decision still to make. Named builds, component examples, mockup prices and wave numbers are illustrative.

![Blacksite mid-game combat with a saw, a gun and a directional shield](concept-art/05-blacksite.png)

## 1. The run

1. **Choose a base.** Its starting sockets, weapons and properties shape your first few decisions.
2. **Fight a wave.** Rotate the base and everything attached to it. Sweep enemies with blades, line up guns and intercept incoming fire.
3. **Earn rewards.** Kills pay credits. Experience drives leveling. Occasional drops may also affect skills.
4. **Regroup.** Inspect damage and the next wave forecast. Repair, rearrange, expand, upgrade individual parts and choose what to unlock.
5. **Start the next wave.** New enemy types and larger attacks put the revised structure to the test. Zoom out as the fortress grows.

The central base is the survival objective. Losing an arm can seriously set a run back. **Destruction of the base ends the run.** Permanent unlocks carry into future attempts.

**First pass.** Try 25 waves with a boss every fifth wave. Offer an endless continuation after the final boss. Start with roughly 30–60 seconds of spawning per ordinary wave and untimed construction breaks. Measure total run length including building and clearing stragglers. The wave count, boss cadence and ending are provisional.

### A decision between waves

The forecast shows drones and gunners. You have enough credits to install a second saw or protect the beam carrying your first one. A second saw lets you hit drones on opposite sides of the base in one sweep. A brace keeps your first saw connected if a gunner shoots through its beam. A shield gives you another option, provided you can turn it into place in time.

## 2. Base selection and rotation

The base stays at the center of the arena. The player turns the base itself. All connected parts inherit that rotation, preserving their positions relative to the base. A gun can track a target locally while the arm carrying it swings around the center.

The opening build should feel small enough that the first attachment makes an obvious difference.

![Blacksite starting flywheel with a single gun and exposed sockets](concept-art/08-blacksite-wave-01.png)

### Starting base concepts

Different bases should offer different construction opportunities from the first wave. These are candidate starting configurations.

| Base | Starting idea | Encourages |
| --- | --- | --- |
| Axis | Four cardinal sockets, a basic turret and balanced health | Experimenting with several weapon types |
| Vector | A forward attachment point and a built-in railgun | Concentrated fire and precise alignment |
| Nexus | Eight sockets, cheaper beams and lower base health | Early expansion and branching |
| Dynamo | Four diagonal sockets, contact damage and faster rotation | Melee attacks and long sweeping arms |
| Bastion | Reinforced mounts, extra health and a regenerating shield | Protecting expensive components |

### Rotation feel

- Accelerate, stop and reverse quickly. A large build should remain easy to control.
- Keep the base turn rate independent of the mass of attached parts.
- Use rotation to make positioning matter. Turning a shield toward a gunner might swing a saw away from an approaching swarm.

**First pass.** Try scaling melee impact with tangential speed. At the same rotation rate, a blade twice as far from the center travels twice as fast. That gives players a reason to extend a fragile arm. Tune the damage curve separately so long arms and continuous spinning do not dominate every encounter.

### Starting controls

| Action | Desktop browser | Mobile browser |
| --- | --- | --- |
| Turn left or right | A/D or arrow keys, Shift for fine aim, horizontal drag | Horizontal drag or hold the curved arrow buttons |
| Zoom | Mouse wheel or + and − | Pinch |
| Reset bearing and zoom | R | Reset button |
| Start, pause, resume or replay the encounter | Enter | Wave action button |
| Trigger a special ability | Space or an on-screen control | Dedicated touch button |
| Select and position parts | Click or drag to a socket | Tap or drag to a socket |

Most combat should be playable with rotation alone. A bomb is a candidate for deliberate manual activation. If a weapon needs a target, test mouse or touch aiming. **Open** — test the placement of ability controls alongside the turn buttons during combat.

## 3. Combat

**Opening encounter.** Wave 01 has 24 inward-moving drones. A single machine gun tracks the closest drone within a 28° arc. Two hits destroy a drone. Five breaches destroy the core. Try holding the arc on one target until the second shot leaves the barrel, then turning toward the next. The encounter uses fixed lanes so that retries test the same sequence.

**Phase 3 playtest.** Use the [workshop controls](README.md#workshop) to compare an exposed arm with an armored one, then build a closed loop and check whether the remaining route keeps it connected. The test budget is 240 CR. The starting gun uses one of four base sockets. The first kit includes all six prototype structures plus armor and a machine gun. The workshop restores the blueprint for repeated tests. Full refunds and banked scrap are temporary playtest rules.

### Weapons and firing lanes

Most weapons fire automatically. Mount direction, tracking range and physical clearance determine whether the weapon can hit something. Fixed weapons make turning useful even when no enemy is close enough to touch the tower.

| Behavior | Example | Player decision |
| --- | --- | --- |
| Fixed | Railgun | Turn the barrel toward a priority target |
| Limited tracking | Turret with a restricted arc | Keep a group inside its firing arc |
| Omnidirectional | Independent point-defense turret | Cover a vulnerable joint or an interior gap |
| Contact | Saw, spike | Sweep the damaging edge through a target |
| Proximity | Electrical coil | Bring enemies within reach |
| Manual | Bomb | Save a limited effect for a dangerous moment |

Use **hybrid firing rules**. Some weapons require a clear lane through the structure. Others can fire over or through friendly components. A raised mount is one way to communicate clearance in the 3D model. The build preview should make blocked shots understandable before purchase.

### Interception and breaches

Players can destroy enemy projectiles. A shield can intercept a shot, a blade can cut it down and a defensive gun can shoot it out of the air. Rotating armor into the line of fire can protect a weaker part at the cost of armor health.

Enemies can enter through gaps and move inside the tower. A hollow ring has a real interior. A drone that gets inside can attack exposed components or reach the base even while the outer weapons are busy.

**First pass.** Try ordinary shots that break on one hit and heavy shells that require several hits. Reflectors could send shots back at enemies. Decide which weapons can intercept each projectile type and how penetration works through playtesting.

## 4. Building and destruction

Construction happens between waves. Players work directly on their tower, with time to examine sockets, compare purchases and redesign damaged sections.

![Blacksite construction view with a saw preview, price and limited next-wave forecast](concept-art/09-blacksite-build.png)

### Construction rules

- Use standardized dimensions and socket locations. A basic beam can define one unit. Longer beams and larger weapons can occupy multiples of that unit.
- Structural sockets connect the frame, surface mounts carry equipment and edge mounts hold armor or cutting parts. A beam can use all three at once.
- Allow rotation before placement. Check clearance and all required mounts, including multiple mounts for large equipment.
- Leave power generation and distribution out of the initial design. Shields manage their own capacity.
- Support connections back into existing branches so players can build loops and braces. Every installed component needs a connected path to the base.
- Let players reposition owned parts for free between waves and retain their individual upgrades. Selling returns a partial refund.
- Upgrade individual components. Two identical guns can receive different investments and develop different roles.

**First pass.** Preview the part, valid attachment point, footprint and total price before installation. Include temporary storage while rearranging, undo and redo, individual repairs and repair-all. Keep construction out of active combat. Test rotation increments and socket compatibility with simple closed shapes before expanding the catalog.

**Future option.** Freeform construction could become a separate mode. The initial mode uses sockets.

### Component families

The [component catalog](COMPONENT_CATALOG.md) lists the 16 proposed prototype parts, additional candidates, mounting rules and provisional stats. The unlock order remains open.

| Family | Examples |
| --- | --- |
| Structure | Beams, elbows, T-joints, crosses, splitters, triangular braces, plates, rings, rotating joints |
| Ranged weapons | Machine guns, shotguns, cannons, railguns, missiles, lasers, flamethrowers, electrical coils |
| Melee | Saws, spikes, powered blades |
| Defense | Armor, directional shields, reflectors, barriers, repair modules |
| Utility | Motors, magnets, cooling, targeting computers, scanners, salvagers |
| Experimental | Independently rotating assemblies, drone bays, gravity wells, time fields, teleporters |

### Damage and recovery

Each component has its own health and stays fully functional until destroyed. A shield can run out of capacity while its emitter is intact. When a part is destroyed, check which surviving parts still have a path to the base. A disconnected branch breaks away. A second connection can save the entire branch.

For example, a saw on a single beam is cheap and reaches far. If the beam breaks, the player loses the saw and its upgrades with it. A brace back to a neighboring arm costs credits and occupies space, but gives the saw another way to stay attached.

Damage should carry an economic cost. A player who loses an expensive arm may have to spend the next break rebuilding while enemies continue to get harder.

Lost parts can leave collectible salvage. Sweeping a magnet through the debris during combat gives players a chance to recover part of their investment. Surviving parts can be repaired. Lost parts must be replaced.

**First pass.** Show visible wear on damaged parts. Tune salvage value and lifetime so a major loss hurts but recovery is possible. Test damaging debris and a paid restore-from-blueprint action later.

## 5. Arena, enemies and waves

The arena extends indefinitely. The player can zoom out to keep the growing structure in view. Maintain a recognizable center and enough space beyond the outer weapons to see approaching threats.

**First pass.** Let cost and survival limit construction without a fixed building radius. Spawn outside the tower's current outer radius with additional approach distance. Test camera framing assistance alongside manual zoom. Check highly asymmetric builds, where one long arm can push the spawn radius far away from the rest of the tower.

![Blacksite late game with a reinforced ring, branching saws and an intruder near the core](concept-art/10-blacksite-wave-24.png)

### Threat budget

Each wave has a budget. Enemy types cost different amounts of that budget. The wave spends it over time on groups of enemies, then ends when spawning is complete and the remaining threats are cleared. This lets a wave spend heavily on a few siege units or send many inexpensive drones.

Introduce enemy types progressively, giving players a chance to learn a behavior before combining it with others. The following roster is a pool to try.

| Enemy | Behavior | Pressure on the build |
| --- | --- | --- |
| Drone or swarm | Heads inward alone or in groups | Sweep coverage and gaps |
| Gunner | Stops at range and fires | Shield positioning and interception |
| Sniper or siege unit | Telegraphs a powerful long-range shot | Timing and concentrated fire |
| Orbiter | Circles while attacking | Tracking and changes in rotation |
| Tank | Advances slowly behind armor | Sustained damage |
| Breacher or leech | Slips inside or attaches to a part | Interior defenses and exposed joints |
| Bomber | Detonates on contact | Standoff distance |
| Splitter or carrier | Produces smaller enemies | Crowd control |

**First pass.** Start with direct approaches, then add ranged attacks, fast flankers, armored units and mixed formations. Use bosses to test skills introduced in earlier waves.

### Scouting

Show basic information about the next wave during construction. For example, the player might see “Drones + Gunners.” Scouting upgrades can reveal more, such as approximate counts, approach directions or special conditions. The exact information revealed at each tier is open.

## 6. Economy and progression

Players navigate an unlock tree and make choices both **across runs** and **within a run**. The aim is to support planned builds while leaving room for unexpected rewards.

| System | Working model |
| --- | --- |
| Credits | Earn money from kills. Spend it on parts, repairs, individual upgrades and store purchases. |
| Experience | Track leveling separately from spending money. The proposed reward for leveling is a skill point. |
| Permanent progression | Expand the available bases, technologies and upgrade paths over multiple runs. |
| Run progression | Choose which available technologies and skills to develop for the current build. |
| Random rewards | Try a rotating store selection and occasional skill-related drops. Exact rewards remain open. |

### First pass for the two trees

**Permanent technology tree.** Let players see paths toward new bases, component families, advanced structures and skill branches. Try lifetime experience and achievements as unlock conditions. For example, destroying projectiles could unlock a point-defense turret for future runs.

**Per-run tree.** Start from a central node and branch outward. Spend level-up points to unlock capabilities or improve the current build. A permanent unlock can make a node available for future runs. Reaching it during a run can make the component purchasable with credits.

| Branch | Example choices |
| --- | --- |
| Ballistics | Fire rate, penetration, multishot, ricochet |
| Energy | Beam duration, chaining, regeneration |
| Mechanical | Rotation speed, impact damage, blade radius |
| Engineering | Construction discounts, structural health, additional sockets |
| Defense | Armor, shields, reflection, repairs |
| Utility | Collection range, experience gain, salvage, store discounts |

Try a few cross-branch unlocks, such as Engineering plus Mechanical for rotating joints, or Energy plus Defense for reflecting shields.

### First pass for the store, drops and upgrades

- Try automatic collection of credits and experience within reach of any part of the tower. Magnets and skills could extend that reach. Check whether rewards from distant kills need a collection sweep at the end of the wave.
- Keep basic construction available through the regular catalog. Offer a small random selection of modifiers, special parts and consumables between waves. Try paid rerolls and the ability to hold an offer for the next wave.
- Let occasional enemy drops contribute to skills. **Open** — test bonus experience, direct skill rewards and temporary effects before deciding how they interact with the store and tree.
- Try five levels per component with a specialization at level three. One machine gun might gain a higher fire rate while another gains armor-piercing rounds. A shield could specialize in coverage or regeneration.

The exact split between research, skills, store rewards and component upgrades is still open. Start with credits and experience before introducing another resource.

## 7. Visual direction and interface

**Blacksite** is the working reference for gameplay and construction. Keep the mood serious and industrial, with the punk influence coming through in the high-contrast markings, condensed lettering and worn surfaces.

- **Structure.** Blackened steel, recessed sockets, sharp machined edges and sparse hazard stripes. Use light and contact shadows to separate parts from the ground.
- **Player.** Keep the circular flywheel and luminous yellow spindle identifiable at every zoom. Use sulfur yellow for friendly energy, placement previews and selection.
- **Threats.** Give enemies angular silhouettes and luminous red chevrons. Keep incoming fire distinct from outgoing shots by shape and motion as well as color.
- **Arena.** Subdued graphite, faint survey crosses and minimal texture. Use a clearer alignment grid during construction.
- **Combat interface.** Keep wave progress, credits, pause, level and experience near the edges. Preserve the arena for aiming and interception. Test how to show core health, damage warnings and manual abilities on small screens.
- **Build interface.** Keep the tower visible alongside the part tray, selection details, price, wave forecast and start control. Provide access to research and the store. Show only the parts included in the quoted placement price.

The [Blacksite art notes](concept-art/blacksite.md) collect the reference frames. Keep [Redline](concept-art/07-redline.png) as the fallback if the darker materials obscure the action. The concepts illustrate mood and layout. They do not establish exact dimensions, stats or final interface behavior.

## 8. Questions for the first playtests

| Question | What to watch |
| --- | --- |
| Does rotating stay interesting? | Players stop, reverse and align specific tools instead of holding one direction for the entire wave. |
| Does shape change play? | A long melee arm, a directional gun platform and a shielded ring lead to different decisions against the same enemies. |
| Is destruction understandable? | Players can predict what will detach, identify why a branch fell off and decide whether to rebuild or adapt. |
| Can a damaged run recover? | Losing a major branch hurts, but a cheaper redesign can still survive the next wave. |
| Does the game read on a phone? | At late-game zoom, players can spot the drone inside the ring, distinguish shots and select the intended socket. |
| Do the progression systems earn their complexity? | Players understand what they keep, what resets and when to spend credits versus level-up points. |
| Does the pacing fit? | A typical run including construction approaches 25–40 minutes without rushing build decisions. |
