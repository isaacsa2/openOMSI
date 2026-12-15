# AI traffic: OMSI 2 rules and openOMSI rules

The AI traffic is being brought back to OMSI 2's behaviour as its base. openOMSI's own rules
come back on top of that base one by one, each behind a switch. This file is the ledger
for that work. It lists what OMSI 2 does (read from Omsi.exe) and what openOMSI does today
(`crates/omsi-sim/src/ai_traffic`). For every rule it records whether the two agree,
differ, or the rule is openOMSI's own.

Addresses are given for the build they were read from:
- **2.2.032** — the build these notes come from.
- **2.3.004** — the build the older notes in the code cite.

The two builds share the logic, but their addresses differ.

## OMSI 2: how an AI vehicle drives

Sources: Omsi.exe 2.2.032. Method names and field offsets come from its Delphi RTTI.

### The parts

| Part | Where (2.2.032) | What it does |
|---|---|---|
| `TRoadVehicleInst.CalculatePath` | 0x7df1f8 | Moves the vehicle along its path. Sets the AI's speed. |
| `TRoadVehicleInst.CalculatePAI` | 0x7d9398 | The driver: state machine, target speed, lateral target, horn, indicators. |
| `TTrafficPathManager.GetStreetConditions` | 0x716a4c | Looks ahead along the paths. Returns the target speed, the free distance and what limits it. |
| `TRoadVehicleInst.CalcAICheckBoxes` | 0x7dd31c | The boxes in front of the vehicle that other vehicles are checked against. |
| `SetNewPath` / `SwitchPath` / `CheckPath` | 0x71dd78 / 0x71ef1c / 0x7207c8 | Choosing the next path at the end of one; turn indicator. |
| `TPathGroup.RefreshBlockings` | 0x710fbc | Paths blocked by a light, and `[blockpath]` blockings under lights. |
| `TPathSegment.CalcCrossing` | 0x7129bc | Where two paths of a junction cross. Computed once. |

### Movement

- An ordinary AI vehicle has **no longitudinal physics**. Its speed is set to the target
  speed (`veloc = v_soll / 3.6`).
- Only when physics is on for the vehicle does it integrate force over mass. The
  acceleration is then clamped to ±9.81 × grip.
- The vehicle moves **along its path**, and its place is the path position.
- Sideways it has an offset `x` from the path. The offset moves towards the target
  `x_soll`: the lane centre, the stop's kerb side, or the lane being changed into.
- The vehicle never leaves its path's band. It cannot cut a corner, and it cannot be
  pushed off.

### The driver (`CalculatePAI`)

**States** (byte +0x625):
- 0 — idle;
- 1 — standing at a stop or waiting for the timetable;
- 2 — driving.

**Braking.** The decel `a` is the vehicle's braking capped by friction:
9.81 × grip × load factor.

**Look-ahead distance** = v²/a + v·1 s (v in m/s).

**Lateral acceleration accepted in a bend** = min(0.3 × 9.81 × grip, 1.5) m/s².

**Target speed:**
```
v_soll = min(v_street, 3.6 · sqrt(2 · a · max(free − 1 m, 0)))
if nothing limits it (kolltype 0): v_soll ≥ 5 km/h
```
The vehicle can always stop 1 m short of what is ahead. `v_street` comes from
`GetStreetConditions`: the limit, bends, lights, junctions and vehicles ahead.

**Bend cap:** v ≤ max(200/|k|, 10) km/h, but never below the minimum speed.

**Standing and starting** (hysteresis, flag +0x217):
- It stops when free < 2 m with something ahead, or when v_soll < 1.5 km/h.
- It starts again only when free > 3 m **and** v_soll > 4 km/h.

**Horn.** It honks when all of these hold:
- v > 10 km/h;
- free / look-ahead < 0.3;
- the vehicle's `allowhupen` is set;
- at least 1 s has passed since its last honk.

**Lateral target:**
- The lane centre, plus the offset for the side the indicator says (left max / right max).
- It is held inside the path's band.
- While the vehicle is more than 0.5 m off its target, its speed ratio is held to
  ≤ 0.9 or ≥ 1.1.

**Search range** by AI type:

| Type | Range |
|---|---|
| Car | 500 m |
| Type 1 | 20 m |
| Bus | 1500 m |
| Type 3 | 5000 m |
| Flagged vehicle | 1000 m |

### What stops a vehicle (`GetStreetConditions`)

These are OMSI's own debug texts for why an AI vehicle stopped (`Debug_AIData`):

| Text | Meaning |
|---|---|
| "Kollision mit Fahrzeug Nr. N" | A vehicle ahead (by the check boxes) |
| "Pfad ist von Gegenverkehr reserviert" | The path is reserved by oncoming traffic (a turn across it waits) |
| "… darf nicht betreten werden!" | The path is blocked: a red light, or a blocking |
| "… darf nicht reserviert werden!" | Its crossing could not be reserved |
| " - Blockade!" | Blocked |
| "Automatischer Spurwechsel - 1/2" | Automatic lane change to the parallel path |
| "Einsatzfahrzeug" / "vor Einsatzfahrzeug m = " | Emergency vehicle |
| "keine Folgespline" | No path follows |
| "unbegrenzt" | Nothing limits it |

### Right of way

**Data.** Right of way comes from the map's data:
- `[rule] priority` on the paths;
- the crossings of a junction's paths (`crossing_min`/`max`);
- reservations of those crossings;
- light phases (`blockiert`: red 1, otherwise 0/3/4);
- under a light, `[blockpath]` blockings conditioned on the indicator of the vehicle that
  holds the blocking path.

**Order** (2.3.004, FUN_00716970):
1. `TrafficPriority`;
2. a path already reserved or taken;
3. `[rule] priority`;
4. straight on before a turn.

**Open question.** `traffic/lane.rs` says `[blockpath]` never had an effect. In 2.2.032,
`RefreshBlockings` walks the group's `reservierungen` (TPathGroup+0x14) against its
`pathblockings`. Whether that list is ever filled is not proven yet.

## openOMSI today: rules OMSI 2 does not have

Each rule gets a switch. The **OMSI base** column is the switch's setting in the OMSI base.

| Rule | Where | OMSI 2 | OMSI base |
|---|---|---|---|
| Body as a bicycle model with pure pursuit; the planner follows the body | `ai_motion`, `body_link` | Moves on its path with a lateral offset | off: on its path |
| Keeping out of scenery boxes and meshes | `scenery` | No | off |
| Following by the jerk-limited IDM alone (`soft_follow`) | `AiState::command` | Speed that stops 1 m short of the free distance, the gap stretched by the lead's speed (`omsi_speed`) | off: OMSI's cap |
| Passing on the other half of the road | `lateral::plan_pass` | No | off |
| Going round something standing, on the other half | `lateral::plan_bypass` | Only a change to the parallel path | lane beside only |
| Swerving round a car at the kerb | `lateral::set_in_lane` (`kerb_swerve`) | No | off |
| Lane changes of the driver's own choosing | `lateral::discretionary_change` | "Automatischer Spurwechsel" (parallel path) | on (check the conditions) |
| Courtesy: letting others out or in | `junctions/courtesy` | No | off |
| Letting a bus out of its stop by changing lane (`OMSI_AI_YIELD_OUT_CHANGE`) | `lateral` | No | off |
| Waits-for graph and deadlock breaking | `deadlock` | No | on (safety net, change nothing else) |
| Giving up after standing too long | `tick::gives_up` | Vehicles out of range are removed | on |
| Emergency vehicles: making way, corridor | `emergency` | Vehicles in front drive on as if they had priority; nobody pulls over | off: OMSI's behaviour |
| Horn when cut off | `horn` | OMSI's condition (silent in 2.3.004) | on |
| Accidents and first aid | `accident` | Yes (manual 2.11) | on |
| Blind spot monitor for scripts | `blind_spot` | No (adds only script variables) | on |
| Timetable bus berths and queueing at stops | `berths`, `bus_service` | One bus per stop | check |
| Stop signs: come to a halt | `traffic/stop_signs` | No | off |
| Zip merging | `planning::zip_waiting` | No | off |
| Fixed simulation step | `fixed_step` | Frame-based | on (determinism, LAN) |
| Footprint grid | `foot_grid` | — | on (speed only) |
| LAN mirroring | `mirror`, `accident` | — | on |

## Order of work

1. **Movement.** The AI vehicle moves on its path with OMSI's lateral offset. This is for
   kerbs, corners and pushing into the bus.
2. **Target speed** by OMSI's law:
   - stopping 1 m short;
   - the stop and start hysteresis;
   - the bend cap.

   This is for tailgating and running into the bus.
3. **Right of way and lights** as OMSI reads them from the map:
   - the priority order;
   - reservations;
   - light blocking;
   - blockings, once the open question is settled.
4. The switches above, with their defaults. Then openOMSI's rules come back one at a time,
   reviewed against the base.
