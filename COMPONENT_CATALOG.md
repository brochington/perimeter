# Perimeter component catalog

[Game design document](GAME_DESIGN.md) · [Technical architecture](TECHNICAL_ARCHITECTURE.md) · [Blacksite construction reference](concept-art/09-blacksite-build.png)

This catalog covers the parts players can buy, attach, upgrade and lose during a run. It includes **16 proposed prototype parts** and **37 further candidates**. Starting bases and their built-in equipment are separate from this list.

## Prototype selection

Use these parts to test whether the same construction kit supports a long melee arm, a directional gun platform and a shielded ring. **Bold names** in the detailed tables identify the prototype selection. Starting availability and unlock order are still open.

| Family | Prototype parts | Count |
| --- | --- | ---: |
| Structure | Beam, Long beam, Elbow, T-joint, Cross joint, Reinforced beam | 6 |
| Ranged | Machine gun, Shotgun, Railgun | 3 |
| Melee | Spike, Circular saw | 2 |
| Defense | Armor plate, Arc shield, Reflector | 3 |
| Utility | Motor, Magnet | 2 |
| **Total** | | **16** |

## Construction rules

### Three attachment types

| Attachment | Purpose | Examples |
| --- | --- | --- |
| Structural socket | Connect load-bearing parts and form paths back to the base | Beams, junctions, braces |
| Surface mount | Carry equipment on top of a structural part | Guns, saw assemblies, shield emitters, utility modules |
| Edge mount | Equip an exposed side of a part | Armor plates, spikes, blades |

A single beam can carry a gun on its surface, armor on one edge and spikes on the opposite edge while both end sockets connect to other beams. The three attachment types let players protect and arm a structure without extending it every time.

```text
                   Gun on surface
                         ↓
                  ┌─── Armor ───┐
    End socket  ●═══════[■]═══════●  End socket
                  ▼ ▼ ▼ ▼ ▼ ▼ ▼
                      Spikes
```

- **Mixed footprints.** Large equipment can require several compatible mounts. For example, a heavy cannon could span two aligned surface mounts on neighboring beams. The placement preview should highlight every required mount and the entire footprint.
- **Connectivity.** Every installed part needs a path to the base. Structural sockets can form loops so a second connection can save a branch when the first breaks.
- **No power management for now.** Weapons, shields and utility modules operate without generators, batteries or distribution wiring. A shield's capacity belongs to that shield.
- **Rebuilding.** Players can reposition owned parts for free between waves and keep their upgrades. Selling gives a partial refund. Display any extra support pieces in the price before installation.

### Dimensions and placement

Use standardized dimensions. **1U** is the length of a basic beam measured between its end sockets. The following values are starting points for testing.

| Reference | First pass |
| --- | --- |
| Starting base | About 2U across |
| Basic drone | About 0.5U across |
| Standard weapon | About 1U across |
| Construction rotation | 45° increments where the sockets permit |
| Straight runs | Join beams end to end. Use a joint to turn or branch. |

Check physical clearance separately from mount availability. A gun may fit on a beam yet have its firing lane blocked by a neighboring part. Show that obstruction in the placement preview. A weapon designed to fire over the structure can use an internal mount.

## Reading the catalog

All prices and combat values below are **provisional level-one values**. CR means purchase cost in credits. HP means physical component health. Shield capacity is tracked separately. Rates are attacks per second and ranges use U. An omitted value is undecided.

Each component needs dimensions, compatible attachment points, health, armor, cost, contact damage where applicable, upgrade level, repair cost and unlock requirements. The tables record the values proposed so far. Exact mount layouts, repair prices and unlock requirements still need a balance pass.

## Structural components

| Part | CR | HP | Geometry and purpose |
| --- | ---: | ---: | --- |
| **Beam** | 10 | 60 | 1U straight connector with two end sockets |
| **Long beam** | 16 | 80 | 2U straight connector. Cheaper and less durable than two short beams combined |
| **Elbow** | 10 | 60 | Two sockets forming a 90° turn |
| **T-joint** | 15 | 75 | Three sockets for a straight run with a side branch |
| **Cross joint** | 20 | 90 | Four sockets for two intersecting runs |
| Splitter | 15 | 65 | One stem with two branches angled 45° either side of forward |
| **Reinforced beam** | 30 | 180 | Armored 1U connector for critical links |
| Triangular frame | 40 | 160 | Three-sided brace with a socket at each corner |
| Square frame | 50 | 200 | Hollow square with corner and midpoint sockets |
| Radial hub | 60 | 140 | Eight attachment directions from one hub |
| Rotary joint | 150 | 100 | Spins an attached assembly independently of the main tower |
| Telescopic beam | 80 | 90 | Adjustable reach from 1U to 3U |

**Rotary joint concept.** Give players control over direction, speed and continuous or synchronized rotation. A cross joint carrying several saws could spin on its own while the whole arm sweeps around the base. Before adding this part, decide how to handle moving clearances and connections back to the fixed frame.

## Ranged weapons

Most weapons fire automatically. A fixed weapon fires along its mounted direction, so the player aims by rotating the tower. A tracking weapon can turn within its firing arc. The bomb launcher is a candidate for manual activation.

### Ballistics

| Part | CR | HP | Damage per attack | Rate | Range | Behavior |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| **Machine gun** | 60 | 60 | 8 | 6 | 12U | Limited tracking, moderate projectile speed, can intercept incoming fire |
| Autocannon | 100 | 80 | 35 | 1.5 | 16U | Limited tracking, fast rounds with armor penetration |
| **Shotgun** | 85 | 70 | 8 × 8 | 1.2 | 6U | Fixed, eight pellets dealing 8 each before falloff. Wide spread covers swarms and barrages |
| Minigun | 180 | 90 | 6 | 18 | 14U | Brief spin-up, dense sustained fire, poor penetration |
| **Railgun** | 220 | 75 | 180 | 0.4 | 30U | Fixed, visible charge, penetrates multiple enemies in a line |
| Heavy cannon | 200 | 120 | 120 | 0.6 | 20U | Slow explosive shell, area damage and heavy recoil. Candidate for two mounts |

### Energy

| Part | CR | HP | Behavior |
| --- | ---: | ---: | --- |
| Pulse laser | 100 | 55 | Instant-hit pulses |
| Beam laser | 180 | 70 | Continuous beam dealing 90 damage per second while on target |
| Tesla coil | 160 | 80 | Chains electricity through up to four enemies |
| Plasma thrower | 140 | 75 | Short-range cone with lingering damage |
| Ion cannon | 260 | 90 | Charged blast that temporarily disables enemies |

### Ordnance

| Part | CR | HP | Behavior |
| --- | ---: | ---: | --- |
| Missile launcher | 160 | 80 | Homing explosive missiles that can clear friendly structures |
| Mortar | 130 | 75 | Arcing explosive shells fired over friendly structures |
| Mine dispenser | 110 | 65 | Deploys proximity mines |
| Bomb launcher | 200 | 90 | Manually triggered blast covering a large area |

## Melee weapons

| Part | CR | HP | Behavior |
| --- | ---: | ---: | --- |
| **Spike** | 20 | 80 | Edge-mounted contact damage |
| Blade | 45 | 85 | Covers a 1U edge with a cutting surface |
| **Circular saw** | 100 | 120 | Spins independently, cuts continuously on contact and destroys ordinary projectiles |
| Hammer | 90 | 180 | High impact damage and knockback, with a short delay before hitting the same enemy again |
| Industrial saw | 220 | 240 | Large cutting wheel with a 2U diameter |
| Plasma blade | 180 | 85 | Extended energy edge that destroys projectiles |

### Testing swing speed

Keep rotation responsive regardless of tower mass. Test a bonus to melee damage based on how fast the contact point travels around the base. A saw still cuts under its own power when the tower stops.

```text
Impact damage = base damage × (1 + speed bonus)
```

| Distance from center | 1U | 3U | 5U | 10U | 20U |
| --- | ---: | ---: | ---: | ---: | ---: |
| Example multiplier at standard turn speed | 1.1× | 1.3× | 1.5× | 2.0× | 3.0× |

These examples assume the same turn speed in either direction. At rest the multiplier is 1×. Test a cap and tune the hammer's impact bonus separately from continuous saw damage. The exact cap and reference turn speed are open.

## Defense

### Physical armor

Armor mounts directly to an exposed edge and takes physical damage. Protecting a beam near the base can save every component built beyond it.

| Part | CR | HP | Behavior |
| --- | ---: | ---: | --- |
| **Armor plate** | 30 | 150 | Basic physical protection |
| Heavy armor | 70 | 350 | High durability and damage reduction |
| Angled armor | 55 | 180 | Chance to deflect an incoming shot |
| Reactive armor | 100 | 200 | Counterattacks when struck |
| Ablative armor | 45 | 120 | Absorbs one otherwise devastating hit |

### Shields

For the first pass, basic shields stop hostile shots and let friendly rounds through. Physical enemies can cross a basic shield. The player still needs armor, melee coverage or guns to deal with them.

| Part | CR | Shield HP | Regen HP/s | Coverage and effect |
| --- | ---: | ---: | ---: | --- |
| Personal shield | 70 | 100 | 15 | Protects one component |
| **Arc shield** | 100 | 180 | 20 | Outward-facing 90° arc |
| Wide shield | 160 | 240 | 20 | Outward-facing 150° arc |
| **Reflector** | 200 | 140 | 15 | 60° arc that returns hostile projectiles |
| Bubble shield | 300 | 350 | 25 | Full circle with a 2U radius |
| Barrier emitter | 120 | 200 | 20 | Links two emitters to form a wall |

At zero shield HP the field collapses. Regeneration begins after a short damage-free interval. The emitter has its own physical health and remains vulnerable. Damage to its housing leaves output unchanged until the housing is destroyed.

**Barrier concept.** A pair can bridge a gap between arms. Losing either emitter drops the wall. Test lower durability for longer spans. The listed cost is per emitter. Decide how the pair shares shield capacity.

**Upgrade candidates.** Repel enemies, damage them on contact, reflect projectiles, turn absorbed shots into repairs or release a burst when the field collapses.

## Utility

| Part | CR | Effect |
| --- | ---: | --- |
| **Motor** | 100 | Increases the tower's maximum rotation speed |
| **Magnet** | 70 | Extends collection range around its mounting point, including salvage |
| Repair module | 150 | Gradually restores health to nearby components |
| Targeting computer | 120 | Improves tracking for nearby weapons |
| Amplifier | 180 | Increases damage for adjacent weapons |
| Cooling unit | 100 | Increases fire rate for nearby weapons |
| Scanner | 80 | Reveals additional information about the next wave |
| Salvager | 100 | Improves the value recovered from lost components |
| Drone bay | 250 | Deploys autonomous combat drones |

Try local bonuses that reward careful placement. A magnet reaches pickups by physical distance. A targeting computer could instead reach weapons within two structural connections. A player could group three guns around one computer, then protect the shared junction with armor.

## Damage, detachment and salvage

1. **Damage.** A component with at least 1 HP remains fully functional. Visual wear can signal damage. A damaged gun keeps its fire rate and a damaged motor keeps its speed bonus.
2. **Destruction.** At zero HP, remove the part and its connections. Check the remaining structure for paths to the base. Branches with a surviving path stay attached. Disconnected branches break away.
3. **Salvage.** Lost parts can leave collectible scrap during combat. Sweep a magnet through the debris to recover some of the lost value before it disappears. Basic salvage is available without the advanced Salvager module.
4. **Recovery.** Repair surviving parts and pay to replace lost ones between waves. Collecting scrap recovers value, while a destroyed upgraded weapon still has to be rebuilt.

**Open for testing.** Set the salvage fraction, lifetime, ordinary collection radius and treatment of upgrade costs. Decide what happens when a large weapon loses one required support but retains a path to the base through another. Treat missing support separately from ordinary HP damage.

## Individual upgrades

Upgrade each installed part independently. Test five levels, with a specialization choice at level three and a distinctive ability at level five. Use visible changes such as hardened teeth, a longer barrel or an enlarged emitter to communicate investment. Preserve each component's role as it improves.

| Component | Path A | Path B |
| --- | --- | --- |
| Machine gun | Higher fire rate | Armor-piercing rounds |
| Circular saw | Larger diameter | Greater cutting damage |
| Beam | Reinforcement | Additional sockets |
| Arc shield | Wider coverage | Faster regeneration |
| Railgun | Greater penetration | Explosive impact |
| Missile launcher | Missile swarm | Heavy warhead |
| Armor plate | Greater durability | Retaliation damage |
| Repair module | Faster repair | Wider repair radius |

## First build comparisons

These examples use level-one costs and assume a free connection on the starting base. Compare the choices during play before tuning the prices.

| Assembly | Cost | What to test |
| --- | ---: | --- |
| Long beam + Circular saw | 116 CR | Does extra reach justify risking a saw on a single 80 HP support? |
| Two Beams + Circular saw | 120 CR | Are two separate 60 HP links and an extra mounting location worth 4 CR more? |
| Beam + Machine gun + Armor plate + Spike | 120 CR | Can players read three kinds of attachment on one short beam? |
| Reinforced beam + Arc shield | 130 CR | Can players turn the shield into a barrage while keeping the emitter safe? |
