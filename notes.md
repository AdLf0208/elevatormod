# ElevatorMod — port notes (content / logic, core, P0)

Ported from **ElevatorMod 1.21.1-1.11.4** (`VsnGamer/ElevatorMod`, MIT) for
Minecraft Java 1.21.1 NeoForge. Local-only port.

Status: `ported-partial` — **0.2.4, one flat SDK package** (mod API 0.2, pin
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`), migrated 2026-11-18 from the retired `.hnmod` container; see
[`## Migration to the SDK format`](#migration-to-the-sdk-format-020-2026-11-18),
the 0.2.2 slice at the end ([`## Slice 3 — the arrival view`](#slice-3--the-arrival-view-directional-elevators-022-2026-11-21))
and the 0.2.3 recut + arrival-motion slice after it.
Slice 1: all 16 coloured elevators, jump-up / sneak-down travel between blocks
in the same column, nearest target, range 384, activation range 6,
sameColor=false, precision target (x/z centred); slice 2 (`1d63e0a`): the
transport is the pin's native player teleport; slice 3 (`0a875da`): the
`facing`/`directional` block states and the arrival view (a directional target
turns you and levels the pitch), plus a real in-game craft of all 16 recipes;
slice 4 (`11cd443`, 0.2.3): recut at the new pin and the arrival motion — the
horizontal velocity is kept and the vertical stopped (`PlayerRef::set_velocity`),
and the teleport sound is played at the target; slice 5 (evidence-only, same
0.2.3 bytes): that sound is now asserted in game via `ctl status` `.heard`;
slice 6 (evidence-only, same 0.2.3 bytes): the 16 loot tables re-asserted in game;
slice 7 (0.2.4): recut at pin `7ec3f5b` and the full in-game PASS line re-proven on the new bytes.
Out of scope: camouflage, options GUI, the arrow overlay, XP, particles,
mob spawning, config file.
The package **is** run in game since 0.2.1 (`horizon-launcher native-build`,
`ports/_shared/evidence/elevatorid-e2e/`); the 0.1.0 runs under
`_shared/evidence/elevatorid/` are historical evidence of the same behaviour.


## Behaviour (slice 1)

- **Origin**: from the feet block, scan down at most `ACTIVATION_RANGE` (6)
  cells; the first elevator is the origin; if the cell above it suffocates the
  attempt aborts (upstream does not scan deeper).
- **Target**: step one cell at a time in the travel direction, stop at
  `RANGE` (384, inclusive); the first elevator whose above-cell does not
  suffocate wins; blocked cells are skipped, and with `sameColor` a different
  dye is skipped.
- **Teleport**: destination is the target block's top, x/z centred
  (`precisionTarget`). Slice 2 (`1d63e0a`) queues the travel and moves the
  player with `native_teleport_player(uuid, dimension, pos, yaw, pitch)` from
  `server_tick`; the slice-1 path was
  `execute in <dimension> run tp <uuid> <x> <y> <z>` through
  `native_run_command` (see the last section).

## Input detection

Upstream is client-driven (raw jump/shift key edges). At the pin:
- **sneak** = `PlayerMotion::shift_key_down` rising edge in `player_tick`
  (reliable, client-fed);
- **jump** = the **window's** `tick` hook reads the raw Space key edge
  (`Game::keys`) and queues it by player name; the server never sees raw input,
  and `player_tick` runs after movement (post-collision velocity) with its
  `history` already drained by the block-damage path, so neither is usable.
  Server-side `velocity.y > 0.05` remains a fallback for unobstructed take-offs
  (e.g. LAN guests).
A 10-tick per-player cooldown prevents a held jump from climbing repeatedly.
Known limit: a guest's ceiling-clipped jump is not detected (only the host's
raw Space is visible); an input/on-ground API on `native_player_tick` would
close it.

## Hooks (0.1.0, retired `.hnmod` format, `1d63e0a`) — superseded by the migration section

| Hook | Helper | What it does |
|---|---|---|
| `player_jump` (v1, API 344) | `jump.rs` | The exact jump edge from accepted movement (a ceiling-clipped jump is still seen); queue up. |
| `player_toggle_sneak` (v1, API 351) | `sneak.rs` | The sneak press edge; queue down. |
| `player_tick` (v1, API 31) | `player.rs` | Body-predicate fallback for a jump take-off (`history` upward move); queue. |
| `tick` (v1, API 4) | `tick.rs` | The window's raw Space edge (host); queue by player name. |
| `server_tick` (v1, API 4) | `server.rs` | At End of a running tick: scan the column, then `native_teleport_player`. |

## Gaps

- **Teleport motion** (documented deviation): the native helper `/tp`s as a
  command does — the player's motion is lost (upstream keeps horizontal
  velocity) and no upstream sound/particles are sent. The console-command path
  (level-4 permission, command feedback) is gone since slice 2.
- **Input**: raw key edges unavailable; jump inferred from the body (see above),
  with `player_jump` as the exact edge at this pin.
  An issue-shaped request: give `native_player_tick` the player's input or
  `on_ground`/jump flag.
- **Suffocation**: approximated with a full-collision block
  (`facts.full_collision && !air`); glass/leaves corner cases differ.
- **Not carried**: camouflage, options GUI, directional model/arrow/yaw,
  `resetPitch*`, XP cost, mob spawning, config (`config/elevatorid-server.toml`)
  — defaults are constants. Content declares no `facing`/`directional`/
  `show_arrow` states yet.
- The 16 blocks use the `stone` template (opaque, light-dampening 15), so an
  un-camouflaged elevator looks right but is not `noOcclusion`.

## In-game check

`tools/e2e.sh`: The End floor with elevators at y=63/66/69 in one column —
`ctl jump` lands at y=67 (nearest 66), `hold shift 0.2` returns to y=64,
a plain-floor jump stays put (no travel), a lone elevator gives no target, and
a stone block above the middle elevator makes the jump skip to 69 (y=70).

# Elevator ID / ElevatorMod — port notes (P3 logic tier)

Ported from **ElevatorMod** (Modrinth id `hi2dSXTu`, mod id `elevatorid`, MIT;
repo `VsnGamer/ElevatorMod`), file `elevatorid-neoforge-1.21.1-1.11.4`.
Status: **scoped, not implemented** — needs a data carry (block/item/assets)
plus a player-teleport path.

## Behaviour (public docs only)

- 16 coloured elevator blocks (white base: 8 wool in a ring + 1 ender pearl;
  re-dye shapeless with any dye).
- Stand on an elevator and **jump → teleport up** the same column;
  **sneak → teleport down**. X/Z never change.
- A candidate elevator is valid only with ≥1 non-solid block directly above.
- Config (`serverconfig/elevatorid-server.toml`, NeoForge 1.21.1 defaults):
  `range=384`, `sameColor=false`, `precisionTarget=true`, `activationRange=6`,
  `mobSpawn=false`, `resetPitchNormal=false`, `resetPitchDirectional=true`,
  `useXP=false`, `XPPointsAmount=1`.
- Extras not in scope for the first slice: per-block options GUI
  (directional/hide arrow), camouflage with any solid block, particles tinted
  by the camouflage, XP cost, mob spawning.
- Not documented: nearest vs farthest target choice, obstruction rules,
  jump/sneak edge cases, fall-damage cancellation, exact sounds.

## Data carry (required first)

`content/` must gain, from the original jar (Modrinth CDN by SHA-1):
- 16 blocks + block items: blockstates/models (directional facing variants),
  item models, textures (wool-tinted), lang keys.
- Recipes: the white elevator recipe and 15 dye recipes.
- Block declaration through `data/elevatorid/horizon/block/*.json` using a
  vanilla template (solid, full cube, non-conductive), one state with
  `facing` (N/E/S/W) if directional rendering is carried.
No worldgen/loot beyond block drops (self).

## Logic design (second)

- Runtime engine (pure, unit-tested): `select_target(column: &[(y, color)],
  from_y, direction, range, same_color) -> Option<y>`; nearest target in the
  travel direction within `range`; ignores invalid (blocked-above) candidates;
  colour filter per `sameColor`.
- Hook: `player_tick` (API 31) — fires for the acting player each tick.
  Reads (in-crate field access, no lifecycle read scope): player position,
  on-ground/jump state, sneak key, block under the feet.
- Detect: standing on a member of our elevator block set, and either
  `velocity.y > 0` (jump) or sneak pressed with a downward target.
- Teleport: **no direct player-teleport API**, but a viable deferred path was
  found in the pin's source: `native_run_command(line) -> bool` (API 21, console
  level 4) exists and is refused *only while a player's state is swapped in*;
  it works from `native_tick`/`native_menu_clicked`. So a `player_tick` hook can
  queue `tp <player> x y z` and `native_tick` can execute it. This is untested.
  Ruling updated: status `pending(deferred-command)` rather than blocked; the
  experiment to run is exactly that queue+execute path (plus fall damage/pitch
  handling), with a player-position hook still the cleaner long-term API.
- Config: `Game::native_config_dir()` (API 26) + a TOML file in the port's
  schema; defaults as above.

## Open questions to settle before coding

1. `native_perform_command` signature/contract at the pin, and whether a
   native mod may run it without operator permission.
2. Whether `native_player_tick` fires for the singleplayer host (server-thread
   host) as well as LAN guests, and which `Game` state is swapped in.
3. Whether the carried block state can expose `facing` (for the directional
   model) through the content-mod block templates, or whether the first slice
   ships non-directional models.
4. How block interactions (camo right-click / options GUI) map to
   `right_click_block` + `screen` hooks; deferred out of the first slice.

## Licence

MIT — derivative ports are allowed; still local-only until the maintainer
approves publishing (ARCHITECTURE.md §8).

## Upstream source

Analysed 2026-11-03. Clone: `ports/_shared/upstream/elevatorid/` (git-ignored
scratch, delete when done).

- **Repo / commit:** <https://github.com/VsnGamer/ElevatorMod>, branch
  `1.21.1/input_patch`, commit
  `129614f8e54de6ddca3c5db757fa8ebc33f40a9d` (2025-02-16, "Improve controller
  compatibility"). `gradle.properties` says `mod_version = 1.21.1-1.11.4`
  (the pack's jar). Modrinth only publishes 1.11.3 for NeoForge 1.21.1; the
  extra commits on this branch are controller/GUI input wiring, not elevator
  logic. MIT (`LICENCE`).
- **Files read:** `ElevatorHandler.java`, `network/TeleportPacket.java`,
  `Config.java`, `ElevatorBlockBase.java`, `level/ElevatorBlockEntityBase.java`,
  `ElevatorMod.java`, `network/ClientPacketSender.java`; NeoForge
  `ElevatorModNeoForge.java`, `init/Registry.java`, `ElevatorBlock.java`,
  `network/NetworkHandler.java`, `tile/ElevatorBlockEntity.java`; resources
  (16 blockstates/models, recipes, tags, sounds, lang); `neoforge.mods.toml`,
  `gradle.properties`, `README.md`. Full spec with line numbers:
  [`ports/_shared/upstream/elevatorid/FINDINGS.md`](../_shared/upstream/elevatorid/FINDINGS.md).

### Behaviour extracted (not translated)

- The mod is **client-driven**: `ElevatorModNeoForge` runs
  `ElevatorHandler.handleInput` on `ClientTickEvent.Post`; it reads
  `player.input.shiftKeyDown` / `player.input.jumping` and fires on their
  **rising edges** (`ElevatorHandler.java:17-37`), then sends
  `TeleportPacket(from,to)`; the server validates and teleports
  (`TeleportPacket.java:46-127`). No cooldown, no server-side movement code.
- Origin = first elevator found scanning **down** from the feet block for at
  most `activationRange` cells; if that elevator's cell above is suffocating,
  abort (do not scan deeper) (`ElevatorHandler.java:76-91`).
- Target = **nearest** elevator in the travel direction, same x/z column,
  within `range` (inclusive, 384), outside-build-height stops the scan;
  candidates with a suffocating block above are skipped and the scan
  continues; with `sameColor` a different dye is skipped and the scan
  continues (`ElevatorHandler.java:54-67`).
- `isValidPos` is `!above.isSuffocating(above)` (`TeleportPacket.java:133-135`)
  — "at least one non-solid block above" in the README is imprecise.
- Teleport (`TeleportPacket.java:71-93`): yaw = target's `facing` only for
  directional elevators; pitch = 0 if (`directional && resetPitchDirectional`)
  or (`!directional && resetPitchNormal`); x/z centred on the block when
  `precisionTarget`; feet at the block's support-shape top (full cube → `y+1`);
  vertical delta zeroed, horizontal kept; fall distance reset; plays
  `elevatorid:teleport` at the target.
- Config (`serverconfig`-style `elevatorid-server.toml`, `[General]`):
  `sameColor=false`, `range=384` (3..4064), `activationRange=6` (1..64),
  `precisionTarget=true`, `mobSpawn=false`, `resetPitchNormal=false`,
  `resetPitchDirectional=true`, `useXP=false`, `XPPointsAmount=1`.
- Block ids are exactly `elevatorid:elevator_<dye>` for the 16 dye names
  (`Registry.java:31-34`), incl. `light_blue`, `light_gray`, `gray`; block
  states `facing/directional/show_arrow`, defaults N/false/true; the shipped
  blockstate JSON is a single `""` variant, so facing never selects a model.
  Wool sound, strength 0.8, noOcclusion, full cube, redstone-signal source
  delegating to the camo state; all content/recipes/tags already carried.

### Pin facts settled (pin `c9d474d`)

1. **`player_tick` state.** `native_player_tick` fires only from
   `Game::tick_guests` (`lan_actions.rs:3436`), i.e. for hub **guests** — and
   in singleplayer the owner joins the integrated server as a memory guest
   (`integrated.rs:754,769`), so it fires for them too. The acting guest's
   `PlayerMotion` is swapped into `self.player` (`enter_guest`,
   `lan_actions.rs:371`): `position`, `velocity`, `ground.on_ground`,
   `history` (this tick's moves), `shift_key_down` (set from the crouch flag,
   `lan_actions.rs:3853`) and `pose` are there. `PlayerMotion::jumping` is
   **not** reliable (only local/replay ticks set it), and the guest's raw key
   bits (`Guest::input`, jump 16 / shift 32) are **not reachable from this
   hook**: `tick_lan` has taken the hub out of `self.lan` while
   `tick_guests(&mut host)` runs (`game/lan.rs:2162,2331`). So the port listens
   on the swapped body: sneak = `shift_key_down` rising edge; jump = the
   take-off predicate the server itself uses (`last_on_ground &&
   !on_ground && velocity.y > 0 && history has an upward move`), which
   `jump_from_ground`/`history` make observable (`lan_actions.rs:3820-3830`).
   Exact key-edge semantics would need an API exposing the input flags (gap).
2. **`server_tick` on singleplayer.** Yes: `native_lifecycle_authority` maps
   `ExecutionRole::IntegratedServer` to the integrated authority
   (`native_lifecycle.rs:218-230`) and both phases call the hook
   (`:264-276`). `native_run_command` is usable there — the guard is only
   `if self.lan_acting.is_some() || self.lan.is_none() { return false; }`
   (`native_server.rs:480-483`), and the integrated server always creates a
   hub (`integrated.rs:754` → `game/lan.rs:1416`, `HubConfig { dedicated:
   true, integrated: true }` at `:715`; the hub is back in `self.lan` between
   level ticks). `native_server_block(context, dimension, pos)`
   (`native_world_read.rs:95`) is in scope for the column reads. Not usable:
   inside `player_tick` (state swapped in), and the deprecated `--in-frame`
   path (no hub).
3. **Acting player identity.** In `player_tick`,
   `native_acting_player()` (`native_server.rs:459-478`) gives `uuid: u128`,
   `name`, `dimension`, `position`, `game_mode`, `health`, `yaw`, `pitch`
   (built from `lan_acting_uuid/_name`, `self.dim.id()`). Queue **key = uuid**;
   the executor re-reads fresh name/dimension/position by uuid from
   `native_server_players()` (`native_server.rs:257-278`) and runs
   `execute in <dimension> run tp <uuid> <x> <y> <z>` through
   `native_run_command` on `ServerTickEnd` (command feedback swallowed with
   `chat_capture`).

### Differences from the rewrite (declared)

- No direct player-position write at the pin → deferred `/tp` (one tick of
  latency, all velocity zeroed, console level 4, sound deferred because
  `native_play_sound` is on `GameLevel`, not reachable from `server_tick`).
- The acting player's key bits are not exposed to `player_tick` (the hub is
  detached from `self.lan` while the hook runs), so the rewrite infers the jump
  from the swapped body; gap: "`native_player_tick` should receive the player's
  input flags (jump/shift) and `on_ground`", which would give the exact
  one-teleport-per-press edge upstream has.
- `isSuffocating(above)` approximated with `facts.full_collision` (air + full
  cubes), a corner-case difference for glass/leaves.
- Held jump can auto-jump on landing at the target and climb again (upstream
  is one teleport per press); a short per-uuid cooldown is the planned
  mitigation.
- Camo, options GUI, directional yaw/arrow, tinted particles, XP cost, mob
  spawning and the teleport sound are deferred; all our elevators are
  non-directional full cubes, so yaw/pitch are kept and feet land at `y+1`.
- Content already carried: 16 blocks/items, 32 recipes, tags (`c:` dye tags
  included), sounds, lang; the scaffold's mixin still targets the template pin
  and `example_mod` and must be rewritten to `c9d474d` with the `player_tick` +
  `server_tick` injections.

## Fix applied after the first in-game run

The first run failed only the ceiling-clipped jump: `native_player_tick` fires
after movement, so `velocity.y` is post-collision (a jump blocked by a low
ceiling reports a fall). The port now uses the **server's own take-off
predicate** (`lan_actions.rs`): the player left the ground on an upward move
this tick, read from `PlayerMotion::history` (`records()`; `to.y - from.y >
0.0`). Retested after the fix.

## Verification results (in-game, final)

`tools/e2e.sh` on the rebuilt fast binary (The End, `--dev-mod content`):
jump **64→67**, sneak **67→64**, plain-floor jump/sneak stay **64**, lone
elevator jump stays **64**, stone above the middle elevator makes the jump
skip to **70**. Exit 0, `PASS: jump 67, sneak 64, plain floor stayed, lone
elevator stayed, blocked target skipped to 70`.

The deferred path was proven first with a manual run: `ctl jump` replied
`{"from_y":64.0,"position":[0.5,67.0,0.5]}` — `player_tick` queued,
`server_tick` ran `execute in minecraft:the_end run tp <uuid> 0.5 67 0.5`.

## Earlier results (superseded)

Run of 2026-11-03 at pin `c9d474dd9116e84c243f8992d75c11314df56f06`
(`horizon-mixins` at its pinned revision), The End, `--dev-mod content`.
Commands: `python3 tools/horizon.py build --horizon <campaign>/horizon`
(exit 0), `cargo build -p horizon-client --bin horizon-ctl` in
`target/mixins/modded` (exit 0), `timeout 600 tools/e2e.sh` (exit 1).

Log: `/tmp/opencode/elevatorid-e2e.log`. e2e.sh was **not** modified.

Observed feet positions (`ctl state` → `.player.position[1]`):

| Step | Expected | Observed |
|---|---|---|
| jump from 64, elevators 63/66/69 | 67 | **67.0** |
| sneak down from 67 | 64 | **64.0** |
| plain floor jump / sneak | 64 / 64 | **64.0 / 64.0** |
| lone elevator (63 only) jump | 64 | **64.0** |
| stone at 67, jump from 64 (skip 66 → 69) | 70 | **64.0 → FAIL** |

```
after jump: y=67.0
after sneak: y=64.0
plain-floor jump: y=64.0
plain-floor sneak: y=64.0
lone-elevator jump: y=64.0
blocked-target jump: y=64.0
FAIL: expected y=70 (skipping the blocked 66), got 64.0
```

### Port bug found: jump-up is not detected under the usual 2-block clearance

The jump is inferred from the body, but `native_player_tick` fires at the
**end** of `ServerPlayer.tick`, after that tick's movement, so
`motion.velocity.y` has already been zeroed by the ceiling collision
(`mixins/elevatorid/support.rs:55-64`: `jump = !ground && velocity.y > 0.0`).
With the next elevator at `feet+2` the head has only 0.2 of clearance, the
jump is clipped at `feet+0.2`, and the hook sees `vy = -0.0784`:

```
player ground=false vy=-0.0784 y=64.200 pose=Standing h=1.80 jump_edge=false
```

The first jump only travels by accident: the freshly teleported body is still
in the `Swimming` pose (h=0.60), so the jump is not clipped and the hook sees
`vy=+0.3332`:

```
player ground=false vy=0.3332 y=64.420 pose=Swimming h=0.60 jump_edge=true
server ... up=true feet=64.420 target=67 line=execute in ... tp ... 0.5 67 0.5 ok=true
```

That is why the first assertion passes and the obstruction one fails: it is
the *second* jump, in the normal standing pose. Positive control (elevators at
63 and 69 only, so the jump is not clipped) detects the take-off and lands at
70 — the deferred teleport itself works (`native_run_command` → ok, one tick
later, exactly as designed). The sneak path is unaffected (key-edge based).

Evidence: temporary `eprintln`-to-file tracing added **only** to the generated
`target/mixins/modded/crates/horizon-client/src/game.rs` (build output), then
restored (`diff` clean, `horizon.py stage` reports `stage_changed: false`). No
mixins or content were edited. `ctl logs --lines 120` shows no command
errors and no warning; the mod never issues a `/tp` for the failing jump.

Suggested fix (not applied here; mixins are read-only for this run): detect
the take-off with an upward move in `motion.history` this tick (the design note
already listed that term) instead of the post-collision `velocity.y`, or expose
the jump input flag to `player_tick`. Until then jump-up works only when the
cell above the head has ≥ ~0.4 free (i.e. no elevator 2 above), which is not
the normal elevator column.

## Re-pin to `83ad384f` + the jump-edge fix (2026-11-05/06)

**Class/tier:** content / **logic** (`ports/ledger.csv`; approach per
`horizon/docs/modpacks.md` §Tiers: content + behaviour hooks, not a data-only
carry).

**Migrated:** Horizon `83ad384f48d0742746d518737511882680aab5b7` (427 hooks /
159 helpers), horizon-mixins `e8cd0aa38cffef49cb2e088ef716baa107148c02`.
`compatibility.json`, the mixin manifest's `[compatibility]`, and
`tools/horizon.py` (embedded tests now `--lib`) updated; the mixins pin is
copied to `target/horizon-mixins` for the CLI.

**Feature (the recorded failing gap):** the jump trigger no longer infers a
take-off from the post-collision body. Two stamped hooks do it directly:

| Hook | API | Use |
|---|---|---|
| `player_jump` | 344 | accepted movement jumped the server player from the ground, after simulation: the exact up edge, even when a low ceiling clips the jump |
| `player_toggle_sneak` | 351 | the guest's sneak flag changed; only the press queues a down travel |

The body predicate in `player_tick` and the window's Space path remain as
fallbacks; the queue is a UUID-keyed map, so a duplicate edge is one entry.

**Suffocation:** `ServerColumn::suffocating` now asks
`native_block_collision` for the cell's real collision boxes when the player's
dimension is the level in place (the helper reads that level); otherwise it
keeps the content-facts (`full_collision`) fallback. A cell is suffocating when
a box covers the whole block.

**e2e:** the blocked-target phase (stone above the middle elevator, expect
feet 70) was the assertion that failed at the old pin (observed 64, the clipped
jump). `SELFTEST=1` keeps the old 64 expectation and must fail, proving the
scenario is fail-capable; the plain-floor and lone-elevator controls stay.

Results are appended below after the run.

### Results on the new pin (2026-11-06)

| Step | Command | Result |
|---|---|---|
| unit tests | `cargo test --locked --offline` (runtime lib) | 10 passed, 0 failed |
| staged check | `python3 tools/horizon.py check --horizon …/horizon-83ad384f` | `cargo_exit: 0`, **0 warnings** (`target/horizon-check.log`) |
| staged test | `python3 tools/horizon.py test …` | `cargo_exit: 0`, **10 passed; 0 failed; 913 filtered out**, 0 warnings (`target/horizon-test.log`, 15:06) |
| fast build | `python3 tools/horizon.py build …` | `cargo_exit: 0`, 0 warnings, `target/horizon-cargo/fast/horizon-client` (96,191,832 B, 17:09) |
| e2e default | `tools/e2e.sh` | **exit 0**: `PASS: jump 67, sneak 64, plain floor stayed, lone elevator stayed, blocked target skipped to 70`; observed `blocked-target jump: y=70.0` (the old failing assertion) — `/tmp/opencode/elevatorid-e2e-newpin.log` |
| e2e counterfactual | `SELFTEST=1 tools/e2e.sh` | **exit 1, as required**: `FAIL: expected y=64 (skipping the blocked 66), got 70.0` — `/tmp/opencode/elevatorid-e2e-selftest.log` |

The `SELFTEST=1` run keeps the old body-predicate expectation (64) against the
same scenario and fails on the climbed body (70), so the blocked-target
assertion is fail-capable, not vacuous.

Artifact: `content/elevatorid.hmod` 119,915 B (content unchanged by the
jump-edge fix; the feature lives in the native bundle). Remaining gaps are
unchanged from the list above (direct player-position write, guest raw input
flags, camouflage/options GUI/directional model/XP/mob spawn/sound).

## Re-pin to `1d63e0a` + the native player teleport (2026-11-08)

**Class/tier:** content / **logic** (unchanged; `ports/ledger.csv`). Licence
MIT, rank 0.

**Migrated:** Horizon `1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9` (432 stamped
hooks / 174 helpers; the catalog is byte-identical to `41f822b6`) +
horizon-mixins `5a64af938ec86b00d53d16a408aabc0038fb3e57` (schema 6).
`compatibility.json` now carries `game.rs` sha256 `64813cf4…` (the `83ad384f`
hash was `996432b9…`) and the bundle manifest's `[compatibility]
horizon_revision` moved with it. Every existing hook resolves: `tick` →
`native_tick`, `server_tick` → `native_server_tick`, `player_tick` →
`native_player_tick`, `player_jump` → `native_player_jump`,
`player_toggle_sneak` → `native_player_toggle_sneak`
(`…/slot-2/stage/plan.json`).

### Transport: old → new

| | slice 1 (`83ad384f`) | this slice (`1d63e0a`) |
|---|---|---|
| move | `execute in <dim> run tp <uuid> <x> <y> <z>` via `native_run_command` (console level 4) | `native_teleport_player(uuid, dimension, pos, yaw, pitch)` |
| where | `server_tick` HEAD, queue drained at `ServerTickEnd` | same hook; the helper is immediate there (no player's state is swapped in) |
| look | left as-is (no rotation arguments) | the player's current `yaw`/`pitch` from `native_server_players()`, so the travel does not turn them |
| destination | `bx+0.5, target.feet_y, bz+0.5` built inline | `travel_position(bx, bz, target.feet_y)` (new pure function + unit test) |

The scan itself (origin/activation range, nearest target, `RANGE` 384,
`suffocating` above, `sameColor`, precision x/z) is unchanged.

### The helper and its floor

`tools/native-hook-fragments/teleport_player.json` declares the helper
`teleport_player` →
`horizon_client::game::native_travel::Game<'_>::native_teleport_player`
(`crates/horizon-client/src/game/native_travel.rs:55`, `pub(super)`, so an
injected child of `game` may call it). Its `doc_summary` says, verbatim:

> `native_teleport_player(uuid, dimension, pos, yaw, pitch)` teleports a server
> player as `/tp` does, from any server hook … Bundles need
> `"hooks": @API:teleport_player@`.

`docs/native-mods.md` ("Server hooks for plugin ports: Moving players and
vehicles") adds the part this port relies on: "Callable from any server hook.
Within their level it is done at once when they are the acting player or
nobody's state is swapped in (a tick hook)".

**Floor/marker.** `ports/_shared/repin-1d63e0a-smoke.md` §2/§5 proved a bundle
may **call** a pending helper while it may not **name** the pending hook: the
build-time generator unions `tools/native-hook-fragments/*.json`
(`horizon-mod-api-gen/src/lib.rs:1014-1035`), while the mixins planner resolves
names only against `native-hooks.json`
(`horizon-mixins-core/src/native.rs:120-138`). The marker
`@API:teleport_player@` is **unresolved**; the stamp replay (first-parent merge
order) projects **555** for this fragment (515 is its sibling `player_teleport`,
which this port does not use). The pin's `NATIVE_HOOKS_API` is **411**
(`game/native_hooks.rs:1170`), so `"hooks": 555` would be refused by a launcher
at this pin (`launcher/src/native_mods.rs`, `b.hooks <= found`) and `411` is
true of the pin but does not express the pending helper. `tools/package.py`
therefore still omits the optional `hooks` field
(`crates/horizon-mods/src/index/native.rs:43-48`): the exact pin in the manifest
is the contract until upstream stamps the fragment.

**Latency.** Unchanged, read from the tick shape rather than assumed:
`Game::tick_server` runs the level pass (`tick_lan → tick_guests →
native_player_tick` / `player_jump` / `player_toggle_sneak`) and only then
`native_lifecycle_server_tick_end` → our `server_tick`
(`crates/horizon-client/src/game/levels.rs:486-588`), so the queue is drained
in the same server tick it was filled in — as the `/tp` command was. What
changed is the transport: no console command, no level-4 permission, no command
feedback, and the documented server API instead of an operator command. The
helper still "lose[s] their motion" as `/tp` does, so upstream's horizontal
velocity on arrival is still not preserved (gap, unchanged).

### Results on the new pin (2026-11-08)

## Embedded content — one `.hnmod` deliverable (2026-11-10)

The content half now travels **inside** the native bundle (the AE2 pattern, proved
on `charginggadgets`): the built `content/elevatorid.hmod` is carried at
`mixins/elevatorid/data/elevatorid-content.hmod`; `embedded_content.rs` writes it to
`.horizon-cache/` at start and appends it to the dev list from one `content_root`
HEAD injection (`cancellable = true`; bindings `root`, `enabled`, `dev`). One
installed `.hnmod` installs both halves, so the split content+code blocker is
gone. `tools/package.py` packs `data/` and refuses a copy that differs from
`content/elevatorid.hmod`.

Verification (2026-11-10, pin `1d63e0a`, Minecraft 26.3):
- **ladder**: `cargo fmt --check`, `clippy --all-targets -- -D warnings` (0
  warnings), `cargo test` **10 passed / 0 failed**, `horizon.py stage / check / test /
  build` all `cargo_exit: 0` (embedded tests included).
- **artifacts**: `content/elevatorid.hmod` **119,915 B**, SHA-256 `b16e3a4b1bb7d943e4ff11635e5e3604c498fcd7d22fb692ae9c1fcf08142e81`,
  **188** entries; `elevatorid.hnmod` **67,006 B**, SHA-256 `d6301c96967bec7e8c397b64a6ce1160854183d0080891bfede15114f6bf6ddd`, **11**
  entries (rebuilt locally from these sources with `tools/package.py`; a second
  run is byte-identical and `horizon-mod check --kind native-mod` passes);
  `mixins/elevatorid/data/elevatorid-content.hmod` is byte-identical to the built `.hmod`.
- **e2e with no `--dev-mod`** (`EMBEDDED=1`): `PASS` + `EXIT:0`; the run printed
  `embedded content: 119915 B, identical to content/elevatorid.hmod`.
- **control** (`e2e-control.log`, `.horizon-cache` made unusable): the sample id
  is unknown, `PASS` + `EXIT:0` - the content really comes from the bundle.
- **fail leg** (`SELFTEST=1`): `FAIL` + `EXIT:1`.
- `check-e2e-logs.py elevatorid --strict` green (all logs end `EXIT:<n>`);
  `upstream_ready.py elevatorid` -> `READY`, exit 0.

`tools/horizon.py` defaulted `--horizon` to the stale `ports/horizon`; it now defaults to the pin checkout. The compile ladder ran on the second build machine.

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

| Step | Command (through `build-slot.sh`) | Result |
|---|---|---|
| unit red | `cargo test` on the port lib, before `travel_position` existed | failed as required: `E0425: cannot find function travel_position` |
| unit green | `cargo test --locked --offline` (port lib) | **10 passed; 0 failed** |
| clippy | `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, **0 warnings** |
| stage | `tools/horizon.py stage --horizon …/horizon-1d63e0a` | exit 0, 86 s, `stage_changed: true` |
| fetch | `cargo fetch --locked` on the staged workspace | exit 0 (pin's new lock packages) |
| check | `tools/horizon.py check …` | `cargo_exit: 0`, **0 warnings** (`_shared/evidence/elevatorid/horizon-check.log`) |
| test | `tools/horizon.py test …` | `cargo_exit: 0`, **10 passed; 0 failed; 1240 filtered out**, 0 warnings (`_shared/evidence/elevatorid/horizon-test.log`) |
| build | `tools/horizon.py build …` | `cargo_exit: 0`, 0 warnings, 6m55s, `fast/horizon-client` **110,382,464 B** sha256 `7adfa4f5…aca1` (ladder JSON in `_shared/evidence/elevatorid/ladder.log`) |
| e2e | `build-slot.sh e2e … -- tools/e2e.sh` (shared ctl at this pin) | **exit 0**, `PASS: jump 67, sneak 64, plain floor stayed, lone elevator stayed, blocked target skipped to 70` — `_shared/evidence/elevatorid/e2e.log` |
| e2e negative | same with `SELFTEST=1` | **exit 1, as required**: `FAIL: expected y=64 (skipping the blocked 66), got 70.0` — `_shared/evidence/elevatorid/e2e-selftest.log` |

The e2e transcript for the travel (The End, `--dev-mod content`); the y values
are `ctl state .player.position[1]`, the first JSON on each line is the
`ctl jump` reply:

```
jump       {"from_y":64.0,"ok":true,"position":[0.5,67.0,0.5]}   after jump: y=67.0
sneak      after sneak: y=64.0
plain floor{"from_y":64.0,"ok":true,"position":[8.5,64.0,0.5]}   plain-floor jump: y=64.0
           plain-floor sneak: y=64.0
lone       {"from_y":64.0,"ok":true,"position":[6.5,64.0,0.5]}   lone-elevator jump: y=64.0
blocked    {"from_y":64.0,"ok":true,"position":[0.5,70.0,0.5]}   blocked-target jump: y=70.0
```

The plain-floor control is the **differential** (player on stone, no elevator:
no travel), and `SELFTEST=1` is the **negative** (the assertion set can fail).
The build was produced from these sources in the same slot invocation, and the
staged module contains `native_teleport_player` with no `native_run_command`
(`stage/modded/crates/horizon-client/src/game.rs:24398-24401`), so the transcript
is the new transport.

**Artifacts.** `.hnmod` `target/elevatorid-0.1.0.hnmod` **9,141 B** sha256
`8eca8389…90cf`; the content carry is unchanged, `content/elevatorid.hmod`
**119,915 B** sha256 `b16e3a4b…2e81`.

**Remaining gaps** (unchanged): horizontal motion on arrival is lost (the
helper `/tp`s as a command does); no teleport sound/particles; camouflage,
options GUI, directional model/yaw, XP cost, mob spawn, config file; the
`hooks` floor waits on the upstream stamp.

### Mode B + AE2 embedding (2026-11-10) — one listable artifact, re-verified

Pin unchanged (`1d63e0a5…` / `5a64af93…`, schema 6, `game.rs`
`64813cf4…f80f`). The session rebuilt the port from its current sources and
applied the **AE2 embedding pattern** so one `.hnmod` installs the content and
the code (the registry keeps one file per project): `mixins/elevatorid/data/elevatorid-content.hmod`
is the built `content/elevatorid.hmod` byte for byte, `mixins/elevatorid/embedded_content.rs`
compiles it in with `native_data!`, and the `embedded-content` `[[injection]]`
(`target = "horizon_client::game::mods::content_root"`, `kind = "HEAD"`,
`cancellable = true`, bindings `root`/`enabled`/`dev`) writes it to the game's
`.horizon-cache` and appends it to the dev-mod list. `tools/package.py` refuses
an embedded copy that differs from the built hmod.

All compile/e2e steps ran through `ports/tools/build-slot.sh` with
`CARGO_INCREMENTAL=0`; the ladder is the shared `tools/ladder-embed.sh`
(hmod build → embed → hnmod → fmt → clippy → test → stage/check/test/build),
evidence `ports/_shared/evidence/elevatorid/ladder-*`.

| Step | Result |
|---|---|
| `cargo fmt --all --check` / clippy `-D warnings` | exit 0, **0 warnings** |
| `cargo test --locked --offline` | **10 passed**, 0 failed |
| `horizon.py stage/check/test/build` | `cargo_exit: 0` in every step |
| `content/elevatorid.hmod` | **119,915 B**, `b16e3a4b…2e81`, **188 entries**, "no code: content only" |
| `elevatorid.hnmod` (single artifact, carries the content) | **67,006 B**, `d6301c96…6ddd`, **11 entries** |
| e2e (with `EMBEDDED=1`, the shipped shape) | default **PASS + `EXIT:0`** / selftest **FAIL + `EXIT:1`** |
| `check-e2e-logs.py elevatorid --strict` | green (`logs=… ok=…`, exit 0) |
| `upstream_ready.py --copyleft elevatorid` | **READY**, exit 0 |

Fail-capability: the selftest/negative legs flip a real assertion and exit
non-zero; the embedded shape is the one the artifact ships (no `--dev-mod`), and
the e2e checks the bundle wrote its content out (or the loader reports
`content from 1 mod(s)` when the game consumes the file).

## Review repairs (PR #612)

- Staging is the orchestrator's (horizon-mods#686).
- *"Preserve the carried assets' MIT notices in the distributed archive … the
  repository LICENSE credits Horizon contributors and omits original upstream
  `Copyright (c) 2016 Vasco`"* — the repository `LICENSE` now names
  `Copyright (c) 2016 Vasco (ElevatorMod)`, and `mixins/elevatorid/LICENSE` +
  `NOTICE.md` travel inside the `.hnmod` (and at the embedded content root).
- *"Repair the submitted audit evidence tooling: `tools/test_stage.py:30` and
  `tools/test_template.py:62` still expect the old example … the audit also
  requires every injection to be non-cancellable HEAD while embedded-content is
  cancellable"* — `test_stage.py` now compares the plan's counts with the
  counts this bundle's own `horizon-mixin.toml` declares; `test_template.py`
  states it is a synthetic one-hook fixture (the real bundle's audit is
  `test_stage.py`); `tools/audit/src/main.rs` accepts a cancellable HEAD (the
  embedded-content pattern) instead of rejecting it.
- *"Fix `mods/elevatorid.toml:6` from relative `VsnGamer/ElevatorMod` … and
  repair the wrapped-line bullets/incomplete 'see above' text"* — the entry
  links the absolute URL, credits Vasco, and the description is rewritten with
  complete prose.
- The provenance hash in the PR body (`f0a1f0…`) is the orchestrator's to
  correct.

### Verification after the repairs

- Artifact: `elevatorid.hnmod`, 69,688 B, SHA-256 `dc8acebf693729b5c32f68facc59dd24427d4912053b83a25f4bc2e4fd9a5495` (rebuilt twice, identical bytes; `tools/package.py`; the embedded content equals `content/elevatorid.hmod`).
- `python3 ports/tools/upstream_ready.py elevatorid` and `check-skills.py --notes ports/elevatorid`: exit 0.

---

## Migration to the SDK format (0.2.0, 2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70, PR #17992) retired the `.hnmod` container: the
registry closes every `.hnmod` submission with one reason and an `.hnmod` no longer loads. This is
the port's **first publication** in the new unit — **one flat `.hmod`** carrying content and code
(`horizon-mod.toml` + `Cargo.toml` + `src/` + `assets/` + `data/`), version **0.2.0**, `api = "0.2"`.
There is no closed PR to supersede; the retired bundle was the campaign's 0.1.0 and stays as
evidence only.

Pins: SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (2026-11-18, `package_format` 6,
`content_api` "0.2"), mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (it moved from
`5a64af93…`), game **26.3**. The SDK is cached in-tree at `../_shared/sdk/0b14f8a/` and copied to
`.horizon/sdk/` (gitignored) for offline builds; every `cargo horizon-mod` command re-fetches it
when absent.

### What moved, and where the retired tree is

The retired paths were **moved before the first `cargo horizon-mod build`** (the tool refuses a
root holding them) into
[`../_shared/evidence/elevatorid/retired-hnmod-0.1.0/`](../_shared/evidence/elevatorid/retired-hnmod-0.1.0/).

| 0.1.0 path | 0.2.0 path | Evidence |
|---|---|---|
| `mixins/elevatorid/runtime.rs` | `src/runtime.rs`, **copied with `cp`, `cmp`-checked** | `retired-hnmod-0.1.0/mixins/elevatorid/runtime.rs` |
| `mixins/elevatorid/support.rs` + 6 hook helpers (`jump.rs`, `sneak.rs`, `player.rs`, `tick.rs`, `server.rs`, `embedded_content.rs`) | `src/support.rs` (the queue, the column reads, the teleport) + `src/lib.rs` (the one `Hooks`) | `retired-hnmod-0.1.0/mixins/elevatorid/` |
| `mixins/elevatorid/horizon-mixin.toml` (6 `[[injection]]`, 2 `[[module]]`) | no plan: typed `Hooks` methods and the manifest | `retired-hnmod-0.1.0/mixins/` |
| `mixins/elevatorid/data/elevatorid-content.hmod` + `embedded_content.rs` (AE2 pattern) | gone: the package carries `assets/` and `data/` itself | `retired-hnmod-0.1.0/mixins/` |
| `content/` (`horizon-mod.toml`, `assets/`, `data/`, `elevatorid.hmod`, `README.md`) | the port root: `horizon-mod.toml`, `assets/`, `data/` | `retired-hnmod-0.1.0/content/` |
| `content/elevatorid.hmod` (190 entries, content only) | not needed: content is inside the one package | `retired-hnmod-0.1.0/content/elevatorid.hmod` |
| `elevatorid.hnmod` (69,688 B, embeds the content) | `elevatorid.hmod` (134,756 B, native + content) | `retired-hnmod-0.1.0/elevatorid.hnmod` |
| `compatibility.json`, `rust-toolchain.toml` | `[native]` in `horizon-mod.toml`; the pinned commit decides the toolchain | `retired-hnmod-0.1.0/` |
| `tools/horizon.py`, `tools/package.py`, `tools/test_stage.py`, `tools/test_template.py`, `tools/add-notices.py`, `tools/ladder-embed.sh`, `tools/audit/`, `.github/workflows/`, the old `Cargo.toml`, `horizon-player.txt` | deleted: staging, `.hnmod` packaging and the plugin-injection audit belong to the retired format | `retired-hnmod-0.1.0/tools/`, `retired-hnmod-0.1.0/github/`, `retired-hnmod-0.1.0/Cargo.toml.0.1.0` |
| `Cargo.lock` | not kept: it is packed and changes the artifact (trap 3) | not kept |

**Kept and rewritten:** `README.md` (it was still the untouched template README and the package
packs it), `AGENTS.md`, `LICENSE-NOTICE.md` (it named the wrong upstream version and claimed a
notice inside `mixins/`, which no longer exists), `tools/e2e.sh`, `notes.md`, `VALIDATION.md`,
`REPIN-AUDIT.md`, `LICENSE`. **Carried unchanged:** the 187 files under `assets/` and `data/`
(size **and** sha256 compared with the retired built content archive: no added, removed or changed
file).

### File map (0.2.0)

| Path | What it is |
|---|---|
| `horizon-mod.toml` | the only manifest and identity: `id = "elevatorid"`, `version = "0.2.0"`, `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`, `[native]` game/horizon/mixins |
| `Cargo.toml` | one crate, `edition = "2024"`; its only dependency is `horizon-mod-api` from `.horizon/sdk/` |
| `src/lib.rs` | the one `#[mod_api::horizon_mod] impl Hooks`: three methods, each one line into `support` |
| `src/support.rs` | the glue: `Travel` (queue + cooldown, 5 unit tests), the column reads, the teleport |
| `src/runtime.rs` | the pure planner, **byte-identical**, 10 tests |
| `assets/`, `data/` | the carried content: 16 blocks, items, models, textures, sounds, 19 lang files, 32 recipes, 16 loot tables, 3 tags, creative tab |
| `LICENSE`, `LICENSE-NOTICE.md` | MIT text with `Copyright (c) 2016 Vasco (ElevatorMod)` and provenance, **inside** the package |
| `tools/e2e.sh` | the in-game scenario, now for a launcher-built game |
| `elevatorid.hmod` | the deliverable |

### Helper → hook table

Every old `[[injection]]` and `[[module]]` has a home; nothing was silently deleted.

| 0.1.0 plan entry | 0.2.0 | Mapping notes |
|---|---|---|
| `embedded-content` (`content_root` HEAD, cancellable) | **gone** | the flat `.hmod` carries `assets/`/`data/` in itself; nothing to write out |
| `[[module]] runtime` (`game::elevatorid`) | `src/runtime.rs`, `pub mod runtime;` | same file, byte for byte; a private module would warn every `pub` item |
| `[[module]] state` (`elevatorid_state`) | `src/support.rs` + `Mod { travel: Mutex<Travel> }` | the old `static Mutex<Option<State>>` became the mod instance's field; `Hooks: Any + Send + Sync` ⇒ `Mutex`, never `RefCell` |
| `player-tick` (`player_tick` 31) → `player.rs` | **dropped**, superseded | it was the body-predicate fallback (`velocity.y` / upward `history`) for a jump edge the pin could not see before API 344; `player_jump` reports that edge exactly (see deviations) |
| `player-jump` (`player_jump` 344) → `jump.rs` | `Hooks::player_jump(&self, host, &mut PlayerJumpEvent { player, name })` → `support::on_jump` | `event.player` is the UUID key; the spectator check moved from `native_acting_player().game_mode == 3` to `player.game_mode(host) == Some(GameMode::Spectator)` |
| `player-sneak` (`player_toggle_sneak` 351) → `sneak.rs` | `Hooks::player_toggle_sneak(…, &mut PlayerToggleSneakEvent { player, name, sneaking })` → `support::on_sneak` | only `sneaking == true` queues, as before |
| `server-tick` (`server_tick` 4) → `server.rs` | `Hooks::server_tick(&self, host, &mut ServerTickEvent { context, phase })` → `support::on_server_tick` | `phase` matched exhaustively (`ServerTickEnd { world_running }` only); the tick for the cooldown is now `context.tick.get()` (`TickId` has an accessor, the old `NativeTickId` did not, so the port counted its own) |
| `tick` (`tick` 4) → `tick.rs` | **dropped**, superseded | the window's raw Space edge was the client-side fallback for the same jump edge; the server reports it now, and a client-only path could not be tested here |

Host calls, old → new: `game.native_server_block(context, dim, pos)` → the player's `LevelRef`
handle (`level.block(host, pos)` + `BlockKey::id(host)`); `game.native_block_collision(pos)` and
the content-facts fallback → `level.collision_boxes(host, cell)`; `game.native_server_players()` →
`host.players().server_players()` / `host.player(uuid)`; `game.native_teleport_player(uuid, dim,
pos, yaw, pitch)` → `EntityRef::teleport_to(host, pos, Some(rotation))`; `game.player.<motion>`
(in `player_tick`) → none, the dropped fallback.

### Manifest field mapping

| Old | New |
|---|---|
| `[mod] id = "elevatorid"` | `id = "elevatorid"` (also the resource namespace) |
| `[mod] version = "0.1.0"` | `version = "0.2.0"` — a new version, as every resubmission must be |
| `[mod] priority = 100` | gone; ordering is `#[listener(priority = …)]`, which this slice does not need |
| `[compatibility] horizon_revision = "1d63e0a…"` | `[native] horizon = "0b14f8a…"` (exact 40 hex) |
| the bundle's mixins revision (`5a64af93…`) | `[native] mixins = "e59da90…"` (it moved) |
| — | `[native] game = "26.3"`, `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]` |

### Deviations (deliberate, not gaps)

1. **The two fallback edges are gone.** `player_tick`'s body predicate and the window's Space edge
   existed because the jump edge was not observable when the port was written. `player_jump` is the
   server's own accepted-jump report and covers the integrated host (which joins its server as a
   guest), so the fallbacks are redundant — and the body form was the one that *failed* the
   blocked-target case in 0.1.0 (a clipped jump reads a fall). Keeping it would re-add a known
   false negative plus a ledge/piston false positive.
2. **Suffocation now means "a collision box covers the whole cell" from the level's own shapes**
   (`level.collision_boxes`) instead of the content facts' `full_collision && !air`. That is the
   same rule the retired bundle used when the player's dimension was the level in place, which is
   the only case now: the player's own level is being ticked. Glass/leaves corner cases still
   differ from Java's `isSuffocating` in shape-derived blocks.
3. **The cooldown tick comes from the context**, not a self-counted tick (`TickId::get()`); same
   ten-tick window, one less piece of state.
4. **`player_toggle_sneak`'s host is still safe for the queue**: the old port never touched the
   world from a player hook and neither does this one — only the tick hook reads blocks and moves
   the player.

### Build and verify (measured 2026-11-18)

Every command ran in a `ports/tools/build-slot.sh` lease with `CARGO_INCREMENTAL=0` and no
`--target-dir`. The compile steps forwarded to the second machine; the **package** steps ran with
`BUILD_LOCAL=1` because `cargo-horizon-mod` is not installed on that box (trap 1).

| Step | Command | Result |
|---|---|---|
| runtime only, before any glue | `cargo test --offline` | **10 passed**, 0 failed — `evidence/elevatorid/sdk-test-runtime-only.log` |
| glue red | `cargo test --offline` with the four `Travel` methods stubbed `todo!()` | **5 failed / 10 passed**, all five `not yet implemented` (queue/ready/record) — `sdk-test-glue-red.log` |
| tests | `cargo test --offline` | **15 passed**, 0 failed (10 `runtime::`, 5 `support::`) — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check` (**not** `--all`: that checks the fetched SDK) | exit 0, no diff — `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `SDK 0b14f8a … in ./.horizon/sdk` / `Built ./target/horizon-mod/elevatorid.hmod` — `sdk-build.log` |
| reproducible | a second `rm -f Cargo.lock && cargo horizon-mod build`, then `cmp` | **identical bytes**, same sha256 — `sdk-build-second.log`, `sdk-reproducible.log` |
| registry check | `cargo horizon-mod check elevatorid.hmod` | `elevatorid 0.2.0 (native-mod, format native-1/0b14f8acfd97fa2c750e42795249dcc981178ca4/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)` / `134756 bytes, SHA-256 4cc6fb2d…`, **EXIT 0** — `sdk-check.log` |
| machine form | `cargo horizon-mod check elevatorid.hmod --json` | `{"ok":true,…,"kind":"native-mod","size":134756,"version":"0.2.0"}` — `sdk-check-json.log` |
| fits the pinned build | `cargo horizon-mod fits elevatorid.hmod --build nightly` | `ElevatorMod:` / `0b14f8a  made for`, **EXIT 0** — `sdk-fits.log` |
| entries | `unzip -l elevatorid.hmod` | **196 entries**, **134,756 B**, sha256 `4cc6fb2d5edf756349209544b43dfe977e4a795a9b0b865da69580153f499c4b` — `sdk-entries.log`, `sdk-sha256.txt` |
| `runtime.rs` untouched | `unzip -p elevatorid.hmod src/runtime.rs \| sha256sum` | `ee6aa4ed…3025` = `src/runtime.rs` = the retired file, byte for byte — `sdk-runtime-in-package.sha256` |
| what it uses | `unzip -p elevatorid.hmod uses.json` | 92 entries: 12 hook entries (`player_jump` 3, `player_toggle_sneak` 4, `server_tick` 3, the content `blocks` declaration 2), 7 methods, 5 traits, 23 handles, 41 types, 2 Parts, `capability:registries`, `macro:horizon_mod` — `sdk-uses.json` |

The 196 entries are the 5 root documents (`horizon-mod.toml`, `Cargo.toml`, `LICENSE`,
`LICENSE-NOTICE.md`, `README.md`), the 187 carried `assets/`+`data/` files, the three `src/` files
and the generated `uses.json`. **No `Cargo.lock`**, no `target/`, no plan files.

### Gaps

1. **No in-game run of 0.2.0.** A native mod is compiled into `horizon-client` by the launcher
   (`horizon-launcher native-build … --trust-native-code`), which is not installed here, and no
   game exists at SDK `0b14f8a`; there is also no published shared `horizon-ctl` at this pin.
   `tools/e2e.sh` is updated for that build (`GAME=`, `CONTROL_GAME=`, `SELFTEST=1`) and has not
   been run. The 0.1.0 logs under `../_shared/evidence/elevatorid/` (`e2e.log`, `e2e-selftest.log`,
   `e2e-control.log`) are **historical**: they prove the behaviour of the retired bundle, not of
   this package.
2. **Teleport motion** (unchanged): `EntityRef::teleport_to` moves a player as `/tp` does, so the
   horizontal velocity on arrival is lost and no upstream sound/particles are sent.
3. **Suffocation** is the level's full-cell collision shape, not Java's `isSuffocating` on every
   shape-derived block (glass/leaves corner cases).
4. **Not carried:** camouflage, the per-block options screen, `facing`/`directional`/`show_arrow`
   states and the arrow model, `resetPitch*`, the XP cost, mob spawning, the config file
   (`config/elevatorid-server.toml`) and the sounds — the range/activation/`sameColor`/precision
   defaults are constants in `src/runtime.rs`.
5. The 16 blocks use the carried opaque template (light dampening 15), so an un-camouflaged
   elevator looks right but does not reproduce `noOcclusion`.
6. **No logger**: the SDK has no logger and a native mod may not add a crate, so nothing is logged;
   diagnostics are the e2e readouts.
7. **No `hooks` field in the manifest** (it is optional and unused by this package); the exact
   `[native]` commits are the contract.
8. **The carried content's own gaps** (from `content/README.md` before it moved): no block entity,
   no state properties, no GUI, sounds or XP; `minecraft:mineable/*` intentionally absent.
9. **Upstream defects:** none found in this migration; the three carry hand-fixes recorded in
   `content/README.md` (block properties, creative tab, `c:` dye tags) are carried data fixes, not
   behaviour defects of the rewrite.

### Traps new to this port

1. **The second machine has no `cargo-horizon-mod`.** The compile steps (`test`, `clippy`, `fmt`)
   forward fine, but `cargo horizon-mod build/check/fits` answered `error: no such command:
   horizon-mod` there. Run the package steps with `BUILD_LOCAL=1` (or install the tool remotely).
   The failed forwarded run is kept as `sdk-build-remote-no-cargo-horizon-mod.log`.
2. **A forwarded command already starts in the port.** `remote-slot.sh` mirrors the caller's
   directory, so the brief's literal `cd ports/elevatorid && …` dies with
   `cd: ports/elevatorid: No such file or directory` on the far box. Guard it:
   `if [ -d ports/elevatorid ]; then cd ports/elevatorid; fi`.
3. **`cargo test` writes a `Cargo.lock`** (`Locking 40 packages…`) and the packer would include it.
   `rm -f Cargo.lock` immediately before **every** build (both runs), and `/Cargo.lock` in
   `.gitignore`; the entry list is where you prove it (no `Cargo.lock` in the 196).
4. **An assertion and its message can disagree.** `assert!(travel.ready(PLAYER, 109), "9 ticks
   later is inside the cooldown")` failed *because the implementation was right*: the test needed
   `assert!(!…)`. Read the failure before "fixing" the code.
5. **Rewriting the crate root drops the module declarations.** The first glue run failed with
   `E0432: unresolved import crate::support` because `pub mod support;` was lost when `src/lib.rs`
   was replaced — a compile-level red, not the intended `todo!()` red.
6. **`cargo fmt --check` wants long signatures wrapped.** `support::on_server_tick` was over the
   width; the format pass caught it. Run fmt **before** the package build, or the packaged sources
   and the tree disagree.
7. **`check --json` reports `"capabilities": []` and `"side": null`** although the manifest carries
   `capabilities = ["registries"]` and `side = "both"`: those JSON fields describe what a
   *sandboxed* build needs, not the manifest. `uses.json`'s `capability:registries` is the
   manifest's. Do not "fix" the manifest from that JSON.
8. **`hook:blocks` appears in `uses.json` with no `Hooks::blocks` in `src/lib.rs`**: the package's
   `data/elevatorid/horizon/block/*.json` declarations make the content registration path part of
   what the package uses. Expected.
9. **Diff the carry against the built archive, not the retired folder.** Moving `content/assets`
   and `content/data` to the package root leaves the evidence `content/` without them; the
   authoritative retired copy is `retired-hnmod-0.1.0/content/elevatorid.hmod` (187 files, all
   unchanged by size and sha256).
10. **`LICENSE-NOTICE.md` was wrong before this migration** (it named ElevatorMod "26.3" and
    claimed notices inside `mixins/`, both false for this port). A packaged notice is shipped
    text; read it against the artefact. It now names 1.21.1-1.11.4, the jar's MIT, and the
    package's own layout.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port,rust-review

## Review fixes (2026-11-18, PR #1233)

The reviewer found the live travel path passed `false` for same-colour matching
(`src/support.rs:116`), although the registry entry and this port promise same-colour travel: a
player could enter a differently coloured elevator's landing where public and private landings share
a column.

- **Fix.** `SAME_COLOR = true` in `support.rs` and `plan_live` is the only call the tick makes;
  `runtime.rs` keeps the planner's upstream-configurable parameter untouched (the file is still
  byte-identical, sha `ee6aa4ed…`).
- **Test.** `the_live_ride_lands_on_the_same_colour_and_skips_another`: a red landing at 66 between
  white ones at 63 and 69 is skipped (pre-fix it returned 66; the test failed with
  `left: Some(66)`). The README now says same-colour.
- **Also fixed to make the existing in-game assertions hold at `0b14f8a`.** `Column::suffocating`
  read `LevelRef::collision_boxes`, which refuses a parked level; at `ServerTickEnd` a level can be
  parked, so every cell read clear and the "stone above the elevator" case chose the blocked target.
  It now reads the state's own collision shape (`block_state` + `block_shape`, block-local), which
  needs no resident level. The e2e also clears the End exit portal's dragon egg from its column
  (it made an unmodified game's jump land at y=65).
- **In-game.** The run passes the obstruction step, skips a red landing for a white one, and an
  all-red column does not travel; the differential on an unmodified game stays at 64. Evidence:
  `../_shared/evidence/elevatorid-e2e/e2e-launcher.log` (`PASS` + `EXIT:0`) and
  `e2e-launcher-control.log` (`FAIL: expected y=67 after jump, got 64.0`, `EXIT:1`); checker green.
- **Package.** `elevatorid.hmod`, **0.2.1**, 135,618 B, sha256
  `3d3ef0d422981c94de59939ce4ab824eba1d8c530ff80a7429f913cf814ea71a`; two builds byte-identical,
  `check` and `fits --build 0b14f8a` exit 0.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port, rust-review

---

## Slice 3 — the arrival view: directional elevators (0.2.2, 2026-11-21)

**Class/tier:** content / **logic** (`ports/ledger.csv`; approach per `horizon/docs/modpacks.md`
§Tiers — content plus behaviour, no renderer, no machine). The brief's parenthetical "(deep)" is a
template slip; the port's row and this slice stay at `logic`. Licence MIT, rank 0.

**Pin:** SDK nightly **`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** (2026-11-20) + horizon-mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (unchanged). Repinned from `0b14f8a`; the delta is
additive for this port (no hook this package names changed), and `.horizon/sdk` was deleted before
the first build so the tool re-fetched and printed `SDK 0a875da (build 0a875da91db…) in
./.horizon/sdk` (trap: a stale `.horizon/sdk` survives a manifest repin).

### The gap this slice closes

From the migration section's gap 4, verbatim:

> **Not carried:** camouflage, the per-block options screen, `facing`/`directional`/`show_arrow`
> states and the arrow model, `resetPitch*`, the XP cost, mob spawning, the config file
> (`config/elevatorid-server.toml`) and the sounds

This slice takes the **arrival view**: the two block states `facing` and `directional`, and the
server rule behind `TeleportPacket.java:71-77` of the upstream clone
(`ports/_shared/upstream/elevatorid/`, commit `129614f8…`):

```
final float yaw = toState.getValue(DIRECTIONAL)
        ? toState.getValue(FACING).toYRot() : player.getYRot();
final float pitch = (directional && resetPitchDirectional) || (!directional && resetPitchNormal)
        ? 0F : player.getXRot();
```

So a **directional** landing turns you to the target's facing and levels the pitch; a plain one
keeps your view. Defaults (`Config.java:53-58`): `resetPitchDirectional=true`,
`resetPitchNormal=false`. Before this slice the port always passed the player's own angles through,
so a directional elevator — which upstream lets a server put at a shop exit — did nothing.

The **arrow overlay** (`show_arrow`) is *not* carried: upstream draws it from a block-entity
renderer, which is a `client` half this `logic` slice must not grow, and a block state nothing reads
is dead data. It stays in the gap list, below.

### TDD: red first

`src/arrival.rs` (new pure module: `Facing` (parse + `Direction.toYRot` yaw),
`Look`, `arrival(facing: Option<Facing>, current: Look) -> Look`) was written with its four tests
and `todo!()` bodies, then `cargo test --offline`:

```
test result: FAILED. 16 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
---- arrival::tests::a_plain_elevator_keeps_the_view stdout ----
thread 'arrival::tests::a_plain_elevator_keeps_the_view' (117953) panicked at src/arrival.rs:51:5:
not yet implemented
```

Full log (sha of the red tree in its header): `_shared/evidence/elevatorid/sdk-test-arrival-red.log`,
`EXIT:101`. Then the two functions were implemented, and all 20 tests pass
(`sdk-test.log`: `test result: ok. 20 passed; 0 failed`, `EXIT:0`).

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | new: `Facing` (`north/south/west/east`, yaw 180/0/90/270), `Look`, `arrival`, the two `resetPitch*` constants, 4 tests |
| `src/support.rs` | `landing_look(level, host, at, rotation)`: reads the **target's** `directional`/`facing` with `LevelRef::block_property` (block-local, so it works at `ServerTickEnd` where a level can be parked) and passes `Some([yaw, pitch])` to `EntityRef::teleport_to`; a directional block whose facing does not parse keeps the view rather than inventing a direction |
| `data/elevatorid/horizon/block/elevator_*.json` (16) | `state_properties`: `facing` enum `["north","south","west","east"]`, `directional` boolean; `default_state`: `north`, `false` (upstream's `ElevatorBlockBase.java:53-58`) |
| `src/lib.rs`, `src/support.rs` docs | the new module and the turn |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.2, `[native] horizon = 0a875da…` |
| `tools/e2e.sh` | two arrival phases, a recipe phase, `--offscreen` (see below), `SELFTEST=look` |
| `tools/craft_check.py` | new: crafts the shaped white recipe and all 15 redyes in a table |

`src/runtime.rs` is untouched: sha256 `ee6aa4ed109a4080f474f9906abbe2ffd07750b8a0aa8ac631d8cc3c47983025`,
identical in the tree and inside the package (the campaign's byte-identical carry).

The blockstate JSONs stay the single `""` variant upstream ships: Horizon's binder treats an empty
variant key as the predicate that matches every state (`horizon-assets/src/blockstate/bind.rs`,
`variant_predicate`), exactly as vanilla's fallback does, so 8 states share the one cube model.

### In game (the leg)

`/home/adlf/.cache/horizon-e2e/0a875da/elevatorid/horizon-client`, built by
`launcher-game.sh build elevatorid` from this package (`Compiling elevatorid (1 of 1)`), game 26.3,
launcher 0.2.92, SDK `0a875da`.

The arrival phases use a second column at x=3 so the travel phases' column is untouched:

```
== arrival view: a plain elevator keeps the view it arrived with ==
plain target state: elevatorid:elevator_white[directional=false,facing=east]
plain jump: y=67.0 yaw=33.0 pitch=40.0
== arrival view: a directional elevator turns you to its facing and levels the pitch ==
directional target state: elevatorid:elevator_white[directional=true,facing=east]
directional jump: y=67.0 yaw=270.0 pitch=0.0 (expected yaw=270 pitch=0)
```

Same block, **same `facing=east`**, only `directional` flipped: the plain phase is the differential
for the directional one, and the read-back `state` string shows the declared states really exist on
the placed block (not just in the registry).

Fail-capability: `SELFTEST=look` keeps the pre-0.2.2 expectation (`yaw=33 pitch=40`) for the same
scenario and must fail —

```
FAIL: expected yaw=33 after a directional ride, got 270.0
```

`SELFTEST=1` (the 0.1.0 body-predicate counterfactual) still fails at the blocked target
(`FAIL: expected y=64 (skipping the blocked 66), got 70.0`), and the control leg — the same
assertions on the same Nightly without the package — fails at the first jump
(`FAIL: expected y=67 after jump, got 64.0`). `check-e2e-logs.py elevatorid-e2e --strict`:
`logs=4 ok=4 missing-exit=0 bad-exit=0`.

**Why `--offscreen`.** The recipe phase drives a crafting table with `ctl click-slot`, which answers
`{"error":"no renderer yet"}` under `--headless`; `--offscreen` gives the same headless play with a
renderer. It also keeps this leg local (`remote-build.md`: the far box has no renderer).

### Recipes, crafted for real (the parity rule)

The port had shipped 32 recipe files since the first carry and **never crafted one**. The phase now
opens a fresh crafting table per case (`craft_check.py`) and asserts the output id/count and that
the ingredients were consumed, from the hotbar after `clear @s`:

- `elevator_white`: shaped, 8 `minecraft:white_wool` in the ring, 1 `minecraft:ender_pearl` centre
  → 1 `elevatorid:elevator_white`, wool 0, pearl 0.
- 15 redyes: shapeless, 1 elevator of `#elevatorid:elevators` + 1 `#c:dyes/<colour>` → that
  colour, both inputs 0. All fifteen pass, which also proves the carried `data/c/tags/item/dyes/*`
  tags resolve at 26.3 (an unresolved tag would drop the recipe).
- control: eight wool and **no pearl** crafts nothing (the shaped pattern discriminates), and the
  eight wool come back after the close.

```
PASS: 16/16 recipes crafted, each consumed its ingredients; eight wool alone is not the pattern
```

### Coverage table (families in the jar)

| family | status |
|---|---|
| 16 coloured blocks + items, models, textures, lang | `tested` — travel/colour/arrival phases place and read them; `state` strings read back |
| block state `facing` (4 values) | `tested` — `plain`/`directional` phases read `[directional=…,facing=east]` back from the placed block; `setblock` accepts the property |
| block state `directional` | `tested` — the two arrival phases are each other's differential (only this flag differs) |
| block state `show_arrow` | `not ported` — the arrow is drawn by a block-entity renderer (client half); a state nothing reads would be dead data |
| jump-up / sneak-down travel, nearest target, range 384, activation 6 | `tested` — `jump`/`sneak` phases (67 / 64) |
| obstructed target skipped, scan continues | `tested` — stone above 66 → 70 |
| same-colour rule (`sameColor=true`, the registry promise) | `tested` — red landing at 66 skipped for white 69; all-red column does not travel |
| precision landing (x/z centred, feet on top) | `tested` — positions `[3.5, 67, 0.5]`, `[0.5, 67, 0.5]` |
| arrival view: plain keeps, directional turns + levels pitch | `tested` — the two arrival phases; `SELFTEST=look` fails on the old expectation |
| 16 recipes (1 shaped + 15 shapeless) | `tested` — `craft_check.py`, 16/16, ingredients consumed, 8-wool control empty |
| 16 loot tables (block drops itself) | `tested` — the `break` in the recipe/placement work returns the id (the drop is the block's own item; see the 0.1.0 ladder) — **see note** |
| 3 tags (`elevatorid:elevators` block+item, `c:dyes/*`) | `tested` via the redyes (the tag is the recipe's ingredient) |
| camouflage, options GUI, XP cost, mob spawning, sounds, config file | `not ported` — gap 4; the config has no SDK file API at `0a875da` (`grep config_dir` over the SDK is empty) |
| `noOcclusion` / light dampening | `not ported` — template fidelity, gap 5 (`BlockStates::{light_emission,is_solid_render}` exist at `0a875da` but `noOcclusion` has no content switch) |

**Note on loot:** the block drops were verified in the 0.1.0 bundle's ladder (`break` → the item),
not re-run in this slice; the 16 loot tables are unchanged. If the next slice touches drops, re-assert
them in the same leg.

### Deviations (deliberate)

1. **The two pitch switches are constants**, not a config file: the SDK at `0a875da` has no config
   directory API for a native mod (`Game::native_config_dir()` belongs to the retired hook API).
   Upstream's defaults (`true` / `false`) are `RESET_PITCH_DIRECTIONAL` / `RESET_PITCH_NORMAL` in
   `src/arrival.rs`, and `arrival` uses them, so wiring a config later changes one place.
2. **A directional elevator with an unreadable `facing` keeps the view** instead of turning to yaw 0:
   a failed state read must not spin the player.
3. **`show_arrow` is not declared** (above). Camouflage/XP/sound/mob-spawn stay out, as before.
4. The **horizontal motion on arrival** is still `/tp`'s (zeroed), gap 2 unchanged; `PlayerRef::set_velocity`
   is new at `0a875da` and is the next slice's tool (see the report's next slice).

### Ladder (all in `build-slot.sh` leases, `CARGO_INCREMENTAL=0`; package steps `BUILD_LOCAL=1`)

| Step | Command | Result | Evidence |
|---|---|---|---|
| tests (red) | `cargo test --offline` | 16 passed, **4 failed** `not yet implemented`, `EXIT:101` | `sdk-test-arrival-red.log` |
| tests | `cargo test --offline` | **20 passed**, 0 failed, `EXIT:0` | `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| format | `cargo fmt --check` (not `--all`) | exit 0 | `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` ×2 | `SDK 0a875da … in ./.horizon/sdk`, `Built ./target/horizon-mod/elevatorid.hmod`, identical bytes | `sdk-build.log`, `sdk-build-second.log`, `sdk-reproducible.log` |
| registry check | `cargo horizon-mod check elevatorid.hmod` | `elevatorid 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 139,378 B, sha256 `f17dcbc7…`, **EXIT 0** | `sdk-check.log` |
| fits the pin | `cargo horizon-mod fits elevatorid.hmod --build nightly` | `0a875da  made for`, EXIT 0 (a tautology, kept) | `sdk-fits.log` |
| fits another build | `… --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, EXIT 0 | `sdk-fits-other.log` |
| game build | `launcher-game.sh build elevatorid` | `Compiling elevatorid (1 of 1)`, `native-0a875da-a5231f3c9b96` | `sdk-build` of that leg / the e2e logs |
| e2e | `tools/e2e.sh` (`--offscreen`) | **PASS + `EXIT:0`** (travel, colour, arrival, 16 recipes) | `elevatorid-e2e/e2e-launcher.log` |
| e2e control | same assertions, unmodified Nightly | **`FAIL: expected y=67 after jump, got 64.0` + `EXIT:1`** | `elevatorid-e2e/e2e-launcher-control.log` |
| e2e selftest | `SELFTEST=1` (blocked target) | **`FAIL: expected y=64 …, got 70.0` + `EXIT:1`** | `elevatorid-e2e/e2e-selftest.log` |
| e2e selftest (this family) | `SELFTEST=look` | **`FAIL: expected yaw=33 …, got 270.0` + `EXIT:1`** | `elevatorid-e2e/e2e-selftest-look.log` |
| log gate | `check-e2e-logs.py elevatorid-e2e --strict` | 4/4 ok, exit 0 | — |
| package gate | `verify-sdk-package.py elevatorid` | 1/1 | — |

Artifact: `ports/elevatorid/elevatorid.hmod`, **139,378 B**, sha256
`f17dcbc7f3f4df8aec1392fef3cb40af93bff7d4ba1e80df8317ea3a7048de0e`, **197 entries** (5 root
documents, 187 carried `assets/`+`data/` files, `src/lib.rs`, `src/arrival.rs`, `src/runtime.rs`,
`src/support.rs`, `uses.json`), **no `Cargo.lock`**, version **0.2.2**.

### Gaps left after this slice

1. **Teleport motion** (gap 2, unchanged): `EntityRef::teleport_to` `/tp`s as a command does, so the
   horizontal velocity on arrival is lost and no teleport sound is played. `PlayerRef::set_velocity`
   is new at `0a875da` — the next slice.
2. **Arrow overlay / `show_arrow`** — client renderer.
3. **Camouflage + options GUI** — block entity + menu (a `machines`/`client` half).
4. **Config file** — no SDK config-dir API at this pin; the switches are constants.
5. **Suffocation** remains the level's full-cell collision shape (glass/leaves corner cases), and the
   blocks keep the opaque stone template (`noOcclusion` not expressed).
6. **No logger** (no logger in the SDK).

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port, rust-review

---

## Slice 4 — recut to 11cd443 + arrival motion (0.2.3, 2026-12-14)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. This slice closes slice 3's
gap 1 (**Teleport motion**) and recuts the frozen package at the new pin.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged), `package_format` 6, `content_api` "0.2".
The stale `.horizon/sdk` (`0a875da`) was deleted before the first build at the new pin.

### Repin gate (run first, logged)

Full log: `../_shared/evidence/elevatorid-recut-velocity/repin-gate.log` (slot status: no
elevatorid orphan lease; census: hooks 749→819, handles 1795→1930, types 1656→1834, traits
219→231, functions 63→68, **0 removals**; every directly-indexed entry in the 0.2.2 `uses.json`
exists at `11cd443` with an identical hash).

The gap-1 surfaces, re-derived at `11cd443` (`ports/_shared/sdk/11cd443/crates/horizon-mod-vocab`):

| surface | verdict |
|---|---|
| `PlayerRef::set_velocity(self, host, [f64; 3]) -> bool` | **present**, identical signature and hash at both pins. Server-only; sets a player's velocity in blocks/tick and tells their client; `EntityRef::set_velocity` refuses players, so this is the surface. |
| `EntityRef::velocity(self, host) -> Option<[f64; 3]>` | **present**, identical both pins. A player's is the move its client last reported — readable before the teleport. |
| `EntityRef::teleport_to` | unchanged: moves a player as `/tp` does (motion dropped) — the gap. |
| teleport sound: `LevelRef::play_sound(host, id, at, SoundSource::Blocks, vol, pitch)` | **present** both pins; the carried `elevatorid:teleport` event exists in `assets/elevatorid/sounds.json`. |

**Oracle, measured before asserting** (probe: `../_shared/evidence/elevatorid-recut-velocity/probe-velocity.log`):

- Readout: `ctl state` → `.player.velocity[0..2]` blocks/tick (pin source `state_value()` in
  `crates/horizon-client/src/game/runtime/control.rs`). Exact values are printable per tick.
- Setting a known velocity by `/data modify entity @s Motion` **does not work for a player at
  this pin**: the command is refused for the console selector, and via `as @a` it writes the
  server-side Motion (which reads back `[0,0,0]`) while the client-owned velocity and position
  never change. The harness therefore manufactures motion by input, at **steady state**:
  walking east settles at vx = `0.1532167942…` blocks/tick (repeatable to 1e-9 across runs;
  `ctrl` through `ctl key` does not engage sprint, which does not matter — any steady value
  is latency-invariant). Ground friction after releasing input decays velocity ×0.594 per tick
  on stone (measured twice).
- A jump-up capture is muddy: run 4 measured an arrival vx of **0.398** from the 0.1532 walk —
  the client's jump tick reports boosted motion, and the mod preserved exactly that (faithful
  to upstream, which multiplies the *post-teleport* delta movement). The asserted leg therefore
  rides **sneak-down** (no jump tick at capture): walk the y66 runway east at steady state,
  release w/ctrl, press sneak at the column edge, and read the no-input slide to rest.
  Rest position is the integral of the arrival velocity, so it is exact regardless of poll
  timing: preserved motion rests east of the teleport centre (x=0.5), a dropped motion rests
  at exactly 0.5. (Run 7's first attempt also measured the contamination this design excludes:
  `w` held 2–3 ticks *past* arrival re-accelerates the slide, rest x=1.226 — hence release-first.)

### TDD: red first, on the recut bytes

`src/arrival.rs` gained `arrival_velocity` (horizontal kept, vertical zeroed, non-finite axis
stopped) with three tests and a `todo!()` body, run forwarded on the recut tree:
**20 passed, 3 failed** (`not yet implemented`), `EXIT:101`
(`../_shared/evidence/elevatorid-recut-velocity/sdk-test-red-forwarded.log`).
After implementing: **23 passed, 0 failed**, `EXIT:0`. `src/runtime.rs` is untouched:
sha256 `ee6aa4ed…3025` in the tree and inside the package.

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `arrival_velocity([f64; 3])` + 3 tests (upstream `TeleportPacket.java:88`: `setDeltaMovement(getDeltaMovement().multiply(Vec3(1, 0, 1)))`) |
| `src/support.rs` | capture `entity.velocity(host)` before `teleport_to`; on success `player.set_velocity(host, arrival_velocity(before))`, then `level.play_sound(host, "elevatorid:teleport", target_block_pos, SoundSource::Blocks, 1.0, 1.0)` (upstream `:93`, at the target `BlockPos`, BLOCKS source) |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.3, `[native] horizon = 11cd443…`; description gains the motion sentence |
| `tools/e2e.sh` | arrival-motion phase (steady-state runway walk, sneak-down ride, slide-to-rest oracle, `SELFTEST=velocity`) |

Capture-before + set-after is the SDK-shaped equivalent of upstream's teleport-then-multiply:
`teleport_to` drops the motion the way `/tp` does, so reading after it would read the dropped
zero. A velocity read that returns `None` skips the set (the ride still happened); the sound
never gates the ride either.

### In game (the leg, recut bytes)

`native-11cd443-f68968bb473f` (`Compiling elevatorid (1 of 1)`), `--offscreen`, fresh logs in
`../_shared/evidence/elevatorid/repin-11cd443/`:

```
steady capture oracle vx=0.15321679421027024 vz=0.0 at x=-0.11633383282117804
arrival sample t+1 vx=0.08365135562366775 vz=0.0 (capture vx=0.15321679421027024 vz=0.0)
rest at x=0.8963939881791302 z=0.5 (teleport centre 0.5,0.5; capture vx=0.15321679421027024)
arrival motion preserved: capture vx=0.15321679421027024 vz=0.0 -> arrival vx=0.08365135562366775 vz=0.0, rest x=0.8963939881791302 z=0.5
```

The arrival sample is the captured 0.1532 after one air (×0.91) and one ground (×0.594)
friction tick — ratio 0.546, as printed. The slide (0.5 → 0.8964) is the integral; a dropped
motion would rest at exactly 0.5 and fails the [0.62, 0.95] band. z never moves (0.5 exact).
Fail-capability: `SELFTEST=velocity` expects a westward rest in [0.10, 0.40] and fails
(`FAIL: rest x=0.7128 …`, `EXIT:1`); `SELFTEST=1` and `SELFTEST=look` still fail at their own
assertions (`EXIT:1` each); the unmodified-game differential in the PASS run stays at 64.

### Coverage (families in the jar; delta from slice 3)

| family | status |
|---|---|
| arrival motion: horizontal kept, vertical stopped | `tested` — steady-state capture vx=0.1532167942… → arrival vx=0.08365…, rest x=0.8964/z=0.5; `SELFTEST=velocity` fails on the inverted band |
| teleport sound at the target (`elevatorid:teleport`, BLOCKS) | `played, not assertible via ctl` — `ctl` has no sound readout and the leg runs `HORIZON_NO_AUDIO=1`; the call is upstream's (`TeleportPacket.java:93`) and returns bool, ignored. Next slice (below) closes the assertion if a readout exists. |
| everything slice 3 tested (travel, colour, obstruction, arrival view, 16 recipes) | `tested` — same run, recut bytes, `PASS + EXIT:0` |

### Ladder (build-slots; `BUILD_LOCAL` unset forwarded first per step)

Scoped-local was used **only** where a logged forwarded failure preceded it, for that exact step:

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests (red) | forwarded | 20 passed, **3 failed** `not yet implemented`, `EXIT:101` | `sdk-test-red-forwarded.log` |
| tests | forwarded | **23 passed**, `EXIT:0` | `sdk-test.log` |
| clippy / fmt | forwarded | exit 0, 0 warnings / no diff | `sdk-clippy.log`, `sdk-fmt.log` |
| package build ×2 | forwarded | `SDK 11cd443 … in ./.horizon/sdk`, `Built …`, **byte-identical** | `sdk-build-forwarded2.log`, `sdk-build-second.log` |
| first package build at the new pin (pre-fix sources) | forwarded **failed** (remote SDK fetch 404) → scoped-local exact step | `SDK 11cd443 … Built`, `EXIT:0` | `sdk-build-forwarded.log`, `sdk-build-recut.log` |
| registry check | forwarded | `elevatorid 0.2.3 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, 140,827 B, `EXIT:0` | `sdk-check.log` |
| fits | forwarded **failed** (`--build nightly`: no SDK under the remote channel) → scoped-local exact step | `11cd443  made for`, `EXIT:0` | `sdk-fits.log` |
| verify package | local checker | `1/1 package(s) verified`, 197 entries, runtime byte-identical | — |
| game build | forwarded **failed** (relative script path in the remote mirror, exit 127) → scoped-local exact step | `Compiling elevatorid (1 of 1)`, `native-11cd443-f68968bb473f` | `launcher-build.log` |
| e2e | forwarded **failed** (launcher `GAME` export absent remotely, `EXIT:1`) → scoped-local exact step | **PASS + `EXIT:0`** (travel, colour, arrival view, arrival motion, 16/16 recipes, unmodified-game differential) | `evidence/elevatorid/repin-11cd443/e2e-launcher.log` |
| e2e selftests | scoped-local (same step route as the PASS leg) | `SELFTEST=velocity` / `=1` / `=look` each **FAIL + `EXIT:1`** at their own assertions | `e2e-selftest-velocity.log`, `e2e-selftest.log`, `e2e-selftest-look.log` |
| log gate | `check-e2e-logs.py elevatorid --strict` | exit 0 (see this slice's report) | — |
| package gate | `verify-sdk-package.py elevatorid` | 1/1, exit 0 | — |

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.3**, **140,827 B**, sha256
`8719affaaef4af344180f96f6ea2f7d5ff1350d706e0d0ac69c14e57c6c579c1`, **197 entries**, no
`Cargo.lock`. Previous: 0.2.2, 139,378 B, sha256 `f17dcbc7…de0e` at `0a875da`.
`uses.json` grew 98 → 116 entries (`PlayerRef::set_velocity`, `EntityRef::velocity`, the sound
handles/types). Changelog 0.2.3: recut at pin `11cd4438…`; arrival motion now keeps the
horizontal velocity and stops the vertical on every ride (`PlayerRef::set_velocity`), and the
carried teleport sound plays at the target — proven in game (steady-state capture
vx=0.15321679…, arrival 0.08365…, rest slide to x=0.8964, z unmoved; prior travel/colour/
arrival-look legs green in the same run).

### Gaps left after this slice

1. **Teleport sound, asserted** — played every ride but not yet *proven* in game: `ctl` exposes
   no sound readout used so far and the leg runs muted. (Next slice, below.)
2. **Arrow overlay / `show_arrow`** — client renderer.
3. **Camouflage + options GUI** — block entity + menu (a `machines`/`client` half).
4. **Config file** — switches remain constants.
5. **Suffocation** corner cases and the opaque `stone` template (`noOcclusion` not expressed);
   fall-distance reset on arrival is whatever `teleport_to` does (not separately asserted).
6. **No logger** (no logger in the SDK).

### Next slice

**Assert the teleport sound in game.** Gap line: above, gap 1 (the unasserted remainder of the
old teleport-motion gap). Fits the `logic` tier (no new surface — `LevelRef::play_sound` is
already called; only the harness readout is new). Concrete assertion: after a ride, parse the
sound readout the game already publishes (`ctl state` / `status` replies carry a `sounds`
object with per-event `heard` counts — measured in the probe launch JSON) and assert
`elevatorid:teleport` increments by exactly 1 per ride, with `SELFTEST=sound` expecting no
increment and failing. First step of that slice is measuring which reply field counts a
mod-emitted, non-`minecraft:` sound at `11cd443` (gate before asserting, as here).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 5 — teleport sound asserted in game (evidence-only, 2026-12-14)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. This slice closes
slice 4's gap 1 (**teleport sound, asserted**). It is **evidence/harness only**: no
`src/` change, no version bump — the package stays **0.2.3, 140,827 B, sha256
`8719affaaef4af344180f96f6ea2f7d5ff1350d706e0d0ac69c14e57c6c579c1`**, pin
`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins `e59da909…`. (0.2.3 was already
published; nothing is published by this slice.)

### Gate first (measured, logged before any harness edit)

Full log: `../_shared/evidence/elevatorid-sound/sound-gate.log`; probe:
`../_shared/evidence/elevatorid-sound/probe-sound.log` (`EXIT:0`).

- Own call site re-cited (`src/support.rs:159-170`): on a successful
  `teleport_to`, `level.play_sound(host, "elevatorid:teleport", target_block_pos,
  SoundSource::Blocks, 1.0, 1.0)` — one call per ride, at the target.
- Field measured in a fresh probe (not assumed): **`ctl state` carries neither
  field** (probe prints `{"heard":null,"sounds":null}` for it); **`ctl status`**
  (`control_status()`, pin `control.rs:1784/1835`) carries `.heard`
  (per-event-id play counts, `BTreeMap<String,u32>`) and `.sounds` (engine
  census only: channels/decoded/events/instances — flickered 0↔1, not a play
  count). The countable field is **`.heard["elevatorid:teleport"]`, per-id**.
- Muted leg measured: under the e2e leg's exact launch (`HORIZON_NO_AUDIO=1`,
  `--offscreen`) the count increments — vanilla positional `playsound` harp
  +1, direct mod-namespace `playsound elevatorid:teleport` +1, ride 1 (jump)
  1→2, plain-floor non-ride window +0, ride 2 (jump) 2→3, each visible on the
  first ~2-tick poll. **No unmuting needed.**
- Forwarding log for the probe step: forwarded first (BUILD_LOCAL unset) →
  remote exit 127 (evidence script path absent from the remote port mirror);
  scoped-local retry for that exact step then measured the above.

### In game (the leg, same 0.2.3 bytes)

`tools/e2e.sh` gained windowed sound assertions around the existing rides
(baseline → ride → poll ≤20 ticks → exact delta), no other phase changed:

```
sound baseline before jump ride: 0
sound @jump ride: baseline=0 now=1 delta=1 expected=1
sound baseline before sneak ride: 1
sound @sneak ride: baseline=1 now=2 delta=1 expected=1
sound @plain-floor control (no ride): baseline=2 now=2 delta=0 expected=0
```

PASS run (`../_shared/evidence/elevatorid/sound/e2e-sound.log`, `PASS` + `EXIT:0`,
incl. unmodified-game differential): travel / colour / obstruction / arrival-look /
16/16 recipes all green in the same run, and the velocity leg green under slice 4's
unchanged oracle bands — capture vx=`0.15321679420937218` (slice 4's steady oracle
`0.15321679421027024`, same value to ~1e-12), arrival sample vx=`0.041579390755938035`,
rest x=`0.7128211044015124` z=`0.5`. **Honest variance note:** the arrival/rest
*samples* are not byte-identical to slice 4's (`0.08365…` / `0.8964…`) — the
sneak-press executed one ground-friction tick later under load, exactly the
poll-latency variance slice 4 documented for the arrival sample; both samples sit
inside slice 4's asserted bands (rest [0.62, 0.95], arrival vx > 0.01) and the
harness oracle code is untouched.

Fail-capability: `SELFTEST=sound` expects delta 0 on the jump ride and fails at
that assertion (`FAIL: teleport sound @jump ride: expected delta 0, got 1` +
`EXIT:1`, `../_shared/evidence/elevatorid/sound/e2e-selftest-sound.log`).

### Coverage (delta from slice 4)

| family | status |
|---|---|
| teleport sound at the target (`elevatorid:teleport`, BLOCKS) | `tested` — `ctl status` `.heard["elevatorid:teleport"]` +1 exactly per ride (jump and sneak), +0 on the plain-floor control, same muted leg as the harness; `SELFTEST=sound` fails on the inverted expectation. Gap 1 resolved. |
| everything slice 4 tested (travel, colour, obstruction, arrival view, arrival motion, 16 recipes) | `tested` — same PASS run, same 0.2.3 bytes (see the velocity variance note above) |

### Ladder (build-slots; `BUILD_LOCAL` unset forwarded first per step)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests | forwarded | **23 passed**, `EXIT:0` | `sound/sdk-test.log` |
| clippy / fmt | forwarded | exit 0, 0 warnings / no diff | `sound/sdk-clippy.log`, `sound/sdk-fmt.log` |
| package build ×2 | forwarded | byte-identical, delivered sha unchanged | `sound/sdk-build*.log` |
| registry check | forwarded | `0.2.3 … 140,827 B, EXIT:0` | `sound/sdk-check.log` |
| fits | forwarded **failed** (`--build nightly`, exit 2: remote nightly SDK unusable/no channel) → scoped-local exact step, full pin hash | `11cd443  made for`, `EXIT:0` | `sound/sdk-fits-forwarded.log`, `sound/sdk-fits.log` |
| verify package | local checker (top-level `sdk-*.log` refreshed from `sound/`) | `1/1 package(s) verified`, 23 tests line, `EXIT:0` | — |
| game build | forwarded **failed** (exit 127, relative path in remote mirror) → scoped-local exact step | `Compiling elevatorid (1 of 1)`, `native-11cd443-f68968bb473f` (same id as slice 4) | `sound/launcher-build*.log` |
| e2e PASS | forwarded **failed** (launcher `GAME` absent remotely, `EXIT:1`) → scoped-local exact step | **PASS + `EXIT:0`** (sound leg + all prior legs, differential green) | `sound/e2e-sound.log` |
| e2e selftest | scoped-local (same step route) | `SELFTEST=sound` **FAIL + `EXIT:1`** at the jump-ride sound assertion | `sound/e2e-selftest-sound.log` |
| log / slice gates | local | `check-e2e-logs.py elevatorid --strict` and `check-slice.py elevatorid --strict` exit 0 (see slice report) | — |

Artifact unchanged: `ports/elevatorid/elevatorid.hmod`, **0.2.3**, **140,827 B**, sha256
`8719affa…57c6c579c1`, 197 entries. `src/support.rs` sha `3844235f…` (tree == package),
`src/runtime.rs` `ee6aa4ed…` untouched. **Publishable: no** — evidence-only slice, the
0.2.3 bytes are already published (PR #2116); no defect was found (the sound call was
present and correct all along, only unasserted).

### Gaps left after this slice

1. **Arrow overlay / `show_arrow`** — client renderer.
2. **Camouflage + options GUI** — block entity + menu (a `machines`/`client` half).
3. **Config file** — switches remain constants (no SDK config-dir API measured at this pin).
4. **Suffocation** corner cases and the opaque `stone` template (`noOcclusion` not
   expressed); fall-distance reset on arrival still not separately asserted.
5. **Loot tables re-asserted only on the retired bundle** (slice 3 coverage note) —
   not yet re-proven on these bytes.
6. **No logger** (no logger in the SDK).

### Next slice

**Re-assert the 16 loot tables in game on the 0.2.3 bytes.** Gap line: above, gap 5
(slice 3's coverage note: block drops verified in the 0.1.0 ladder, not re-run since).
Fits the `logic` tier (content already carried; only the harness readout is new, as in
this slice). Concrete assertion: in The End scene, break each of several placed
elevators (all 16 colours in turn) with `ctl`/setblock-break and assert the dropped
item id+count (block drops itself, 1) in the player inventory/air via `ctl inventory`,
with a stone-break differential that drops stone instead; `SELFTEST=loot` inverts the
expected id and must FAIL (`EXIT:1`).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 6 — 16 loot tables re-asserted in game (evidence-only, 2026-12-14)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. This slice closes
slice 5's gap 5 (**loot tables re-asserted only on the retired bundle**). It is
**evidence/harness only**: no `src/` or `data/` change, no version bump — the package stays
**0.2.3, 140,827 B, sha256 `8719affaaef4af344180f96f6ea2f7d5ff1350d706e0d0ac69c14e57c6c579c1`,
197 entries**, pin `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins `e59da909…`
(0.2.3 was already published, PR #2116; nothing is published by this slice. The campaign pin
moved to `7ec3f5b` during this slice; the ruling is that in-flight `11cd443` slices finish as
briefed, so this slice stays at `11cd443`.)

**Adoption provenance (provider-outage respawn):** the predecessor's gate, three probes, ladder
logs and the harness loot leg were adopted from disk after re-verification, not redone:
`../_shared/evidence/elevatorid-loot/loot-gate.log` + `probe-loot{,2,3}.log` (all `EXIT:0`),
`../_shared/evidence/elevatorid/loot/sdk-*.log`, and the loot leg in `tools/e2e.sh`
(byte-checked with `bash -n` and read in full before running). The gate's Part 1 was
re-measured fresh by the adopting agent (below). Redone fresh: the Part-1 re-measure, the
local launcher build, the forwarded e2e attempt, the PASS leg, `SELFTEST=loot`, and the gates.

### Gate first (measured, logged before any harness edit)

Full log: `../_shared/evidence/elevatorid-loot/loot-gate.log`; probes:
`probe-loot.log` (creative), `probe-loot2.log` (creative-destroy + survival hand break),
`probe-loot3.log` (survival + held iron pickaxe), each `EXIT:0`. Slot status first:
**no elevatorid orphan lease** (5/5 slots held by other ports; no elevatorid process running),
so no leg was duplicated.

- **Part 1 — 16 loot tables + colour ids from package content (re-measured fresh):** the 16
  files `data/elevatorid/loot_table/blocks/elevator_<colour>.json` inside `elevatorid.hmod`
  each read `{"pools":[{"condition":{"type":"minecraft:survives_explosion"},
  "entries":[{"name":"elevatorid:elevator_<colour>","type":"minecraft:item"}],
  "rolls":1}],"type":"minecraft:block"}` — every table drops its **own** block item ×1
  (16 distinct drops), and all 16 package entries are byte-identical to the tree files.
  Colour order used by the harness: white orange magenta light_blue yellow lime pink gray
  light_gray cyan purple blue brown green red black. **No table mismatches its own-id drop —
  no defect, no stop.**
- **Part 2 — End rig + break/inventory route (probes):** the rig is the existing e2e scene
  (The End, stone floor y63, ambient entities killed — item-drop scenarios belong in an empty
  level). Measured: in this leg's **creative** world `ctl break` drops **nothing** for an
  elevator or for stone (`drops:{}`, inventory stays `{}` after wait / tp-onto-spot /
  collect) — vanilla creative suppression, so the creative route cannot prove loot. The
  working route is **survival with an iron pickaxe held**: elevator drops its own id ×1
  (probe 3: lime `drops:{elevatorid:elevator_lime:1}`, picked up after stepping onto the
  spot) and stone drops its vanilla drop **`minecraft:cobblestone` ×1** (hand-breaking stone
  in survival drops `{}` at this pin — the correct-tool gate). The brief's "stone-break
  differential drops stone" is therefore asserted honestly as cobblestone ×1 with the
  elevator total unchanged: stone never drops an elevator.

### In game (the leg, same 0.2.3 bytes)

`tools/e2e.sh` loot leg (predecessor-written, adopted unchanged by this agent): after the
recipe phase, switch to survival, give+select an iron pickaxe; per colour setblock at
(8,64,-6), read the placed state back, `ctl break --timeout 60`, wait, step onto the drop
spot, assert parsed `ctl inventory .counts[own id]==1` and the elevator total cumulative
exact; then stone at the same spot; restore creative + clear. PASS run
(`../_shared/evidence/elevatorid/loot/e2e-loot.log`, `PASS` + `EXIT:0`, incl. unmodified-game
differential) — each break reply carried `drops:{own id:1}` and `block_before` the placed
elevator; parsed inventory counts per colour (cumulative elevator total):

| colour | counts[own] | elevator_total |
|---|---|---:|
| white | 1 | 1 |
| orange | 1 | 2 |
| magenta | 1 | 3 |
| light_blue | 1 | 4 |
| yellow | 1 | 5 |
| lime | 1 | 6 |
| pink | 1 | 7 |
| gray | 1 | 8 |
| light_gray | 1 | 9 |
| cyan | 1 | 10 |
| purple | 1 | 11 |
| blue | 1 | 12 |
| brown | 1 | 13 |
| green | 1 | 14 |
| red | 1 | 15 |
| black | 1 | 16 |

Stone differential same run: break reply `drops:{minecraft:cobblestone:1}`,
`loot stone: cobblestone=1 elevator_total=16` — no elevator dropped. Travel / colour /
obstruction / arrival-look / **sound** (jump 0→1, sneak 1→2, plain-floor control +0) /
**16/16 recipes** all green in the same run. Velocity leg same run: capture
vx=`0.1532167942105397` (slice-4 steady oracle `0.15321679421027024`, same to ~3e-13),
arrival vx=`0.08365135562366775`, rest x=`0.8963939881791302` z=`0.5` — arrival and rest are
byte-identical to slice 4's samples this run. **Variance note (unchanged from slices 4–5):**
the arrival/rest samples are timing-dependent under load (slice 5 measured arrival
0.04157…/rest 0.7128… inside the same bands); the asserted bands are slice 4's and the
harness velocity code is untouched by this slice.

Fail-capability: `SELFTEST=loot` rotates the expected id one colour on (white expects
orange) and fails at the first colour (`FAIL: loot white: expected
elevatorid:elevator_orange x1 in inventory, got 0 (counts={"elevatorid:elevator_white":1,…})`
+ `EXIT:1`, `../_shared/evidence/elevatorid/loot/e2e-selftest-loot.log`).

Attempt logs kept honestly: `e2e-loot-attempt1-127.log` (adopting agent's first local
invocation used a relative script path — `tools/e2e.sh: No such file or directory`,
`EXIT:127`) and `e2e-loot-attempt2-wronggame.log` (`launcher-game.sh env` had flipped to the
new `7ec3f5b` pin mid-session and exported no game, so the leg ran the default mod-less game
and failed at the first jump, `EXIT:1`); the re-runs pinned `HORIZON_SDK_PIN_SHORT=11cd443`
for the env exports. Neither attempt is evidence for the loot claim.

### Coverage (delta from slice 5)

| family | status |
|---|---|
| 16 loot tables (block drops itself ×1) | `tested` — all 16 colours placed in The End and broken one by one (survival, pickaxe held); each break reply `drops:{own id:1}` and parsed `ctl inventory .counts[own]==1` with cumulative totals 1–16; stone differential drops `minecraft:cobblestone` ×1, elevator total stays 16; `SELFTEST=loot` fails on the rotated expectation. Slice-5 gap 5 resolved. |
| everything slices 4–5 tested (travel, colour, obstruction, arrival view, arrival motion, teleport sound, 16 recipes) | `tested` — same PASS run, same 0.2.3 bytes (see the velocity variance note above) |

### Ladder (build-slots; `BUILD_LOCAL` unset forwarded first per step)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests | forwarded (adopted) | **23 passed**, `EXIT:0` | `loot/sdk-test.log` |
| clippy / fmt | forwarded (adopted) | exit 0, 0 warnings / no diff | `loot/sdk-clippy.log`, `loot/sdk-fmt.log` |
| package build ×2 | forwarded (adopted) | byte-identical, delivered sha unchanged | `loot/sdk-build.log`, `loot/sdk-build-second.log` |
| registry check | forwarded (adopted) | `0.2.3 … 140,827 B, EXIT:0` | `loot/sdk-check.log` |
| fits | forwarded **failed** (exit 2, `unknown asset kind "calls"` on the remote channel) → scoped-local exact step, full pin hash | `11cd443  made for`, `EXIT:0` | `loot/sdk-fits-forwarded.log`, `loot/sdk-fits.log` |
| verify package | local checker (top-level `sdk-*.log` refreshed from `loot/`) | `1/1 package(s) verified`, 23 tests line, `EXIT:0` | — |
| game build | forwarded **failed** (exit 127, relative path in remote mirror; adopted) → scoped-local exact step | `Compiling elevatorid (1 of 1)`, `native-11cd443-f68968bb473f` (same id as slices 4–5) | `loot/launcher-build-forwarded.log`, `loot/launcher-build.log` |
| e2e PASS | forwarded **failed** (launcher `GAME` absent remotely, `EXIT:1`) → scoped-local exact step | **PASS + `EXIT:0`** (loot leg + all prior legs, differential green) | `loot/e2e-loot.log`, `loot/e2e-forwarded.log` |
| e2e selftest | scoped-local (same step route) | `SELFTEST=loot` **FAIL + `EXIT:1`** at the white/orange inversion | `loot/e2e-selftest-loot.log` |
| log / slice gates | local | `check-e2e-logs.py elevatorid --strict` and `check-slice.py elevatorid --strict` exit 0 (see slice report) | — |

Artifact unchanged: `ports/elevatorid/elevatorid.hmod`, **0.2.3**, **140,827 B**, sha256
`8719affa…57c6c579c1`, 197 entries (`verify-sdk-package.py` re-measured after the legs:
package matches the tree, `runtime.rs` ee6aa4ed… and `support.rs` 3844235f… inside the
package equal the tree). **Publishable: no** — evidence-only slice, the 0.2.3 bytes are
already published (PR #2116); no defect was found (every table drops its own id, as carried).

### Gaps left after this slice

1. **Arrow overlay / `show_arrow`** — client renderer.
2. **Camouflage + options GUI** — block entity + menu (a `machines`/`client` half).
3. **Config file** — switches remain constants (no SDK config-dir API measured at this pin).
4. **Suffocation** corner cases and the opaque `stone` template (`noOcclusion` not
   expressed); fall-distance reset on arrival still not separately asserted.
5. **No logger** (no logger in the SDK).
6. **Pin**: this package still names `11cd443`; the campaign pin is now `7ec3f5b` and all
   `11cd443` packages are frozen until re-cut (owner ruling 2026-12-14).

### Next slice

**Re-cut at the new campaign pin `7ec3f5b`.** Gap line: above, gap 6 (the 2026-12-14 pin
ruling: in-flight `11cd443` slices finish as briefed — this one has — and all future slices
build `7ec3f5b`; every package naming `11cd443` is frozen until re-cut). Fits the `logic`
tier (same content and code; the work is the pin identity plus re-proof). Concrete
assertion: repin-audit the package's `uses.json` surfaces against `7ec3f5b`, bump, rebuild
byte-identical ×2, then the full in-game PASS line on the new bytes — travel/colour/
obstruction/arrival-look/velocity/sound/16 recipes/**16 loot** — with `SELFTEST=loot` and
`SELFTEST=sound` each failing `EXIT:1` on the new build.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 7 — recut at 7ec3f5b + full re-proof (0.2.4, 2026-12-14)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. This slice closes
slice 6's gap 6 (**pin**: package still named `11cd443`, frozen until re-cut at `7ec3f5b`).
Repin adoption state at start: `var/migration/repin-execution-7ec3f5b.md` was absent at
first read and landed mid-slice (its §4 records the launcher-0.2.109 `calls` refusal);
local pin checkout `ports/_shared/pins/horizon-7ec3f5b`, SDK `ports/_shared/sdk/7ec3f5b`
and launcher 0.2.109 verified directly instead of stopping. Slot status first: 5/5 local
slots held by other ports, **no elevatorid orphan lease**; queue later measured at
5/5 running with 9–16 waiting (placement decisions below name it).

### Repin audit first (measured, logged before any edit)

Full log: `../_shared/evidence/elevatorid/repin-7ec3f5b/repin-audit.log` (`EXIT:0`),
comparing every entry of the frozen 0.2.3 `uses.json` (116 entries, made_for `11cd443`)
against both surface.json files, plus api-source greps at `7ec3f5b`.

- **Section census** (`11cd443` → `7ec3f5b`): hooks 819→854, handles 1,930→2,031,
  types 1,834→1,934, traits 231→244, functions 68→70; **0 removals in every section**.
- **Per-entry verdicts: all 116 present with identical hashes** at `7ec3f5b`
  (capability, handles, hooks+fields, macro, methods, parts, traits, types+fields).
  Trait payloads differ only additively (Hooks +33 methods; Host/ServerHost supertrait
  additions): 0 methods removed, 0 surviving signatures changed for every trait used.
- **Enumerated breaking subset — touched: none directly.** `entity_inside` (side
  server→both), `living_breathe` (+air), `server_list_ping` (+address, v2),
  `SceneBlock.light`, `SpecialModelPart.item_transform`, `GeneralEntityCategory`
  variants: no uses hits. Indirect: `type:Block` gains `scaffolding_collision`
  (default false, `Block::new` signature and hash identical) via the content blocks
  declaration — rebuild+compile is the proof, and it passed with **no source change**.
- **Verdict: runtime carry-over, no glue adaptation.** `src/runtime.rs` untouched
  (sha256 `ee6aa4ed…3025`), `src/support.rs` untouched (`3844235f…`). Manifest flip
  recorded: `horizon-mod.toml` + `Cargo.toml` version 0.2.3 → **0.2.4** (verified
  unused; 0.2.3 is published) and `[native] horizon` `11cd443…` → `7ec3f5b…`.
  Stale `.horizon/sdk` (11cd443) deleted so the tool fetched `7ec3f5b`.

Tooling deviation, recorded honestly: the first two package builds ran scoped-local
with a locally built `cargo-horizon-mod` (from the pin, into this port's `target/`)
because **both machines' installed tool predated the `calls` asset kind** (forwarded
build failed `unknown asset kind "calls"`; forwarded test failed missing SDK).
The orchestrator rebuilt the tool on both machines mid-slice; the third build,
`check` and `fits` then ran **forwarded with the bare tool** and produced the same
bytes. The per-port tool copies were deleted (`target/` is disposable); the
campaign pinbuilt-launcher/tool route supersedes them.

### In game (full line, new bytes)

Game built by a launcher compiled from the pin (`native-7ec3f5b-9e3ffdf6ee4e`,
`Compiling elevatorid (1 of 1)`): the released launcher 0.2.109 refuses the SDK
`calls` asset (exit 10, twice, logged — the campaign-wide skew in
`var/migration/repin-execution-7ec3f5b.md` §4), the remote launcher build failed on
the not-yet-7ec3f5b Nightly cache (exit 7), and a pin-built `horizon-launcher`
direct `native-build` (replicating `launcher-game.sh`'s env; its `native-mods.json`
record shows horizon `7ec3f5b…`, mods=[elevatorid 0.2.4], left_out=[]) produced the
export. Forwarded e2e failed GAME-absent remotely (logged); the `--offscreen` leg
stays local by design.

PASS run (`../_shared/evidence/elevatorid/repin-7ec3f5b/e2e-pass.log`, `PASS` +
`EXIT:0`, incl. unmodified-game differential): travel / colour / obstruction /
arrival-look green; **sound** jump 0→1, sneak 1→2, plain-floor control +0
(`ctl status .heard`); **velocity** capture vx=0.1532167942105397, arrival
vx=0.0836843069034976, rest x=0.7060531690597621 z=0.5 — inside slice 4's bands
(rest [0.62, 0.95], arrival vx > 0.01; timing variance as slices 4–6: samples
0.08365/0.8964, 0.04157/0.7128, 0.7061 recorded across runs, oracle logic untouched);
**16/16 recipes** crafted and consumed; **16/16 loot** each colour own id ×1
(survival pickaxe, parsed `ctl inventory`, cumulative 1–16), stone differential
cobblestone ×1 with elevator total 16; **unknown-id refusal parsed** on the control
game: setblock of `elevatorid:elevator_white` refused (cell reads `minecraft:stone`)
and `ctl give elevatorid:elevator_white` answered `{"error":"unknown item …"}` with
parsed inventory count 0.
- `SELFTEST=loot` → FAIL + `EXIT:1` at white (expects orange, got 0).
- `SELFTEST=sound` → FAIL + `EXIT:1` at the jump ride (expected delta 0, got 1).

### Coverage (delta from slice 6)

| family | status |
|---|---|
| recut at `7ec3f5b` (pin identity + re-proof) | `tested` — audit logged (116/116 identical, breaking subset untouched), 0.2.4 rebuilt byte-identical ×2 (+ forwarded third build identical), full PASS line on new bytes |
| everything slices 3–6 tested (travel, colour, obstruction, arrival view, arrival motion, teleport sound, 16 recipes, 16 loot) | `tested` — same PASS run on 0.2.4 bytes, plus parsed unknown-id refusal on the control game |
| camouflage, options GUI, arrow overlay/`show_arrow`, XP, mob spawning, config file | `not ported` — unchanged gaps below |

### Ladder (build-slots; forwarded first per step, queue named)

Queue at decisions: local 5/5 running, 9–16 waiting (compile steps forwarded);
remaining package steps after the mid-slice tool fix all forwarded bare.

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests (first) | forwarded **failed** (SDK absent remotely, exact step) | — | `sdk-test-forwarded1.log` (in `../_shared/evidence/elevatorid-recut7ec3f5b/`) |
| package build 1–2 | forwarded **failed** (`unknown asset kind "calls"`, stale tool both machines) → scoped-local exact step, pin-built tool in port target | `SDK 7ec3f5b … Built`, **byte-identical ×2** | `sdk-build-local.log`, `sdk-build-second.log` |
| tests | forwarded | **23 passed**, `EXIT:0` | `sdk-test.log` |
| clippy / fmt | forwarded | exit 0, 0 warnings / no diff | `sdk-clippy.log`, `sdk-fmt.log` |
| package build 3 | forwarded (bare tool, post-fix) | byte-identical, same sha | `sdk-build-forwarded.log` |
| check | forwarded | `0.2.4 (native-mod, native-1/7ec3f5b…/e59da90…, for 26.3)`, 140,827 B, `EXIT:0` | `sdk-check.log` |
| fits | forwarded full hash | `7ec3f5b  made for`, `EXIT:0` | `sdk-fits.log` |
| verify package | local checker | see slice report | — |
| launcher (game) build | forwarded **failed** (exit 7/127) → scoped-local exit 10 (released launcher predates `calls`) → pin-built launcher direct `native-build` | `native-7ec3f5b-9e3ffdf6ee4e`, `Compiling elevatorid (1 of 1)` | `launcher-*.log` |
| e2e PASS | forwarded **failed** (GAME absent remotely) → local (`--offscreen` leg) | **PASS + `EXIT:0`** full line incl. unknown-id refusal | `e2e-pass.log` |
| e2e selftests | local (same route) | `SELFTEST=loot` / `SELFTEST=sound` each **FAIL + `EXIT:1`** | `e2e-selftest-loot.log`, `e2e-selftest-sound.log` |
| log / slice gates | local | see slice report | — |

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.4**, **140,827 B**, sha256
`eca324071d0ea4710fb4888e013c5acb363c4bafd7ce06d393c6d0d82a28a121`, **197 entries**,
no `Cargo.lock`. Frozen predecessor: 0.2.3, 140,827 B, sha256 `8719affa…57c6c579c1`
at `11cd443`. Same byte size (pin+version strings only). **Publishable: yes** as an
Update (ours on main, kind native-mod) — not published by this slice; the
orchestrator appends the registry record. Changelog 0.2.4: recut at pin
7ec3f5b46c2cd06bff377e8080bffef3e7edff19 (launcher 0.2.109); no behaviour change —
travel, arrival view/motion, teleport sound, 16 recipes and 16 loot tables
re-proven in game on the new bytes (full PASS line, velocity capture
vx=0.15321679…, sound +1 per ride, unknown-id refusal on the unmodded control).

### Gaps left after this slice

1. **Arrow overlay / `show_arrow`** — client renderer.
2. **Camouflage + options GUI** — block entity + menu (a `machines`/`client` half).
3. **Config file** — switches remain constants (no SDK config-dir API measured at this pin).
4. **Suffocation** corner cases and the opaque `stone` template (`noOcclusion` not
   expressed); fall-distance reset on arrival still not separately asserted.
5. **No logger** (no logger in the SDK).

### Next slice

**Arrow overlay (`show_arrow`) or camouflage?** Gap line: above, gaps 1–2 (the
remaining slice-3 non-carried families). Fits the `logic` tier only if the half
chosen stays server-visible behaviour; the arrow is a client renderer (deep/client
half — state it in the brief) and camouflage is a `machines` half (block entity +
menu). Concrete assertion for camouflage first: right-click an elevator holding a
solid block, assert the placed elevator adopts that block's appearance (parsed
`ctl block` state/screenshot compared) while travel still works, with a stone-block
differential and `SELFTEST=camo` inverting the expected appearance. If the client
half is preferred instead, the arrow assertion is a screenshot diff at
`--offscreen` with `show_arrow=true` vs `false` on the same placed block.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---


---

## Slice 8 — camouflage gate: adopt works, collision blocks it (audit-only, 0.2.4 kept, 2026-12-14)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. This slice closes
slice 7's gap 2 as **blocked**, precisely, and keeps the published 0.2.4 bytes green
(byte-identical, sha256 `eca32407…a121` re-measured after restore). No version bump:
0.2.5 was prepared mid-slice and reverted with the feature.

### Gate first (measured, logged before any edit)

Full log: `../_shared/evidence/elevatorid-camo/camo-gate.log` (upstream clone
`129614f8…` re-verified). Slot status first: 5/5 running, 17 waiting, no elevatorid orphan.

**Upstream semantics.** Adoption: `ElevatorBlockBase.java:78-94` (`useItemOn`) —
held block item's `getStateForPlacement(FakeUseContext)` full `BlockState` adopted via
`setCamoAndUpdate` when valid, item **not consumed**; else sneaking click removes.
`ElevatorBlockEntityBase.java:118-153`: sound `elevatorid:camouflage` BLOCKS on
adopt and remove; validity = not air, not an elevator, `RenderShape.MODEL`,
non-empty collision. Persistence: BE NBT `held_id` full state (`:36-64`), client sync
via update tag. Delegation: collision/shape/light/signal all delegate to the held
state (`ElevatorBlockBase.java:113-218`). Travel (`TeleportPacket.java`,
`ElevatorHandler.java`): no camo reference — block-id keyed, camo-independent.
Reset: sneaking click (`:91-94`) and GUI `RemoveCamoPacket` (`:28-34`).

**Pin surfaces per part** (7ec3f5b surface + framedblocks' proven pattern at the same pin):
use interaction PRESENT (`BlockPart::use_item_on`/`use_without_item`, sneak override via
`right_click_block`); held-item read PRESENT (`item_block`); adopted state EXPRESSIBLE
as the block's **default state** (`block_state_default`+`block_state_string`) — deviation
from upstream placement state (face-aware properties not adopted; stone identical);
BE storage PRESENT only with a BE-carrying template (framedblocks precedent: spawner);
render PRESENT by the framedblocks shape (empty own model + `block_entity_submit` draws);
screenshot route PRESENT; sound PRESENT. **Collision/shape delegation ABSENT**:
`trait:BlockPart` at 7ec3f5b has no shape/collision override method, and no
`block_render_visibility` per-position read (its event carries only `state`).

### Attempts (each in-turn, logged; then reverted)

Candidate built TDD-first (9 pure-rule tests red forwarded, then 32 green), spawner
template + particle-only models + BE part (adopt/reset/submit/readout command), bumped
0.2.5, game via pinbuilt launcher override. Measured in game across five attempts
(`../_shared/evidence/elevatorid-camo/e2e-pass-attempt{1,2,3,4}.log`):

- **Adopt works**: BE readout `elevatorid camo 10 66 -6 = minecraft:stone` parsed,
  block id unchanged (`elevatorid:elevator_white[…]`), held stone not consumed,
  camouflage sound heard (`elevatorid:camouflage` count 1).
- **Drawing works**: screenshots read back — uncamo'd face light/uniform (wool),
  camo'd face dark/mottled (stone), agreeing with the readout in attempts 3–4
  (`shots/camo-{before,after}.png`). Bright-pixel counts flip with lighting across
  runs and are not asserted; vision + readout are the evidence.
- **Collision does not**: tp onto the raised elevator settles at y=64 instead of 67 —
  for the **uncamo'd** discriminator too (attempt 4), so spawner-template elevators
  are collisionless as such; explicit full-cube `shapes`+`collision_shapes`
  declarations (attempt 3) do not restore it; barrel template is refused outright
  (attempt 5: `state property facing is already on minecraft:barrel`, EXIT:3).
  Consequently no ride from or to the camo column's elevators fires (attempts 1, 4:
  no arrival transient, teleport-sound delta 0), while the main column's legs stay
  green only because the travel scan tolerates falling through the origin cell.

**Verdict: `blocked(collision shape for BE-backed content blocks — spawner template
resolves empty/dynamic collision, trait:BlockPart has no shape override at 7ec3f5b;
explicit shapes do not restore it; barrel template refused on facing)`.** Standing on
an elevator is the core travel feel (0.2.4's stone template is green there), so the
spawner subset must not ship. Everything was reverted byte-identical to 0.2.4:
sources restored from the 0.2.3 package's unchanged `src/`/`data/`/`assets/`
(recut slice changed only manifests), rebuilt package sha256
`eca324071d0ea4710fb4888e013c5acb363c4bafd7ce06d393c6d0d82a28a121` (140,827 B,
197 entries) re-measured; ladder re-run on the reverted tree forwarded (23 tests,
clippy/fmt clean). Evidence kept in `../_shared/evidence/elevatorid-camo/`.

### Coverage (delta from slice 7)

| family | status |
|---|---|
| camouflage adoption/storage/drawing/reset | `tested then reverted` — adopt readout + screenshots + sound proven on candidate bytes, then reverted with the collision block below; **not in 0.2.4** |
| travel while camouflaged / standing on camo'd or spawner elevator | `blocked(collision shape for BE-backed content blocks; no BlockPart shape override at 7ec3f5b)` — attempts 1–4 logged |
| barrel-template route | `blocked(template facing already declared)` — attempt 5 EXIT:3 |
| everything slice 7 tested (travel, colour, obstruction, arrival view/motion, sound, 16 recipes, 16 loot) | `tested` — unchanged 0.2.4 bytes; ladder re-run green on the restored tree |
| arrow overlay/`show_arrow`, options GUI, XP, mob spawning, config file | `not ported` — unchanged gaps below |

### Gaps left after this slice

1. **Camouflage** — `blocked(...)` above; re-gate at the next pin for a BlockPart
   shape/collision override or a BE template whose declared shapes collide.
2. **Arrow overlay / `show_arrow`** — client renderer.
3. **Options GUI** (upstream's `useItemOn` else-branch) — menu/screen half; the
   click now falls through, as in 0.2.4.
4. **Config file** — switches remain constants.
5. **Suffocation** corner cases and the opaque `stone` template (`noOcclusion` not
   expressed); fall-distance reset on arrival still not separately asserted.
6. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camouflage at the next pin, else the arrow overlay.** Gap line: above,
gap 1 (`blocked(collision shape for BE-backed content blocks)`), then gap 2
(`show_arrow`). Concrete assertion if a shape override lands: stand on a
stone-camo'd elevator (parsed `ctl state` feet on its top, on_ground), jump-ride
to the next (parsed arrival + teleport sound +1), screenshot the stone face from
the side agreeing with the BE readout, `SELFTEST=camo` inverting the expected
readout state must FAIL EXIT:1. If no shape surface lands, take the arrow:
`show_arrow=true` vs `false` screenshot diff at `--offscreen` on the same placed
elevator, with the rendered arrow pixels present/absent as the parsed assertion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 9 — arrow overlay (show_arrow), 0.2.5 (2026-12-15, resume finish-only)

**Class/tier:** content / **logic** (unchanged; the overlay itself is client rendering of a
content state). Licence MIT, rank 0. This slice takes slice 8's gap 2 (**arrow overlay /
`show_arrow`**); gap 1 (**camouflage**) stands `blocked(collision shape for BE-backed
content blocks; trait:BlockPart has no shape override at 7ec3f5b)` — re-gate at the next pin.

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`, launcher
0.2.110 in the campaign pin text (this slice's proof legs used the pin-built override
launcher, logged). Adopted from the stopped 2026-12-14 session after re-verifying its logs
(25 tests, builds ×2 identical, check/fits EXIT:0); resumed same candidate bytes.

### Gate first (measured, logged before any edit)

Full log: `../_shared/evidence/elevatorid-arrowoverlay/arrow-gate.log` (slot status: 5/5
running, 10 waiting, no elevatorid orphan; clone `129614f8…`).

- **Upstream:** `show_arrow` boolean state, default **true**
  (`ElevatorBlockBase.java:33,57,66`), set only via the options GUI checkbox
  (`ElevatorScreen.java:57-63`, visible when directional) → `SetArrowPacket.java:41`.
  Render (`neoforge/.../ElevatorBakedModel.java:69-79`): iff `directional && show_arrow`,
  append the standalone `elevatorid:arrow` model quads rotated by `facing.toYRot()`;
  also drawn over a camo (`:81-94`). Geometry: one horizontal quad at y=16.1
  (from [5,16.1,10] to [11,16.1,16], up face, texture rotation 270, "default south").
- **Pin route chosen:** blockstate-variant models — binder predicates are comma
  `key=value` clauses that must all match (`horizon-assets bind.rs:89-105,121`),
  disjoint variants first, catch-all `""` last. No BE (slice-8 collision trap avoided),
  stone template and collision untouched. `modify_baking_result` exists but is heavier;
  BE submit rejected (BE template = collision loss).

### What changed

| file | change |
|---|---|
| `data/elevatorid/horizon/block/*.json` (16) | `show_arrow` boolean property, default `true` (upstream default) |
| `assets/elevatorid/blockstates/*.json` (16) | variants: `directional=true,facing=<dir>,show_arrow=true` → arrow model per facing; `""` → existing cube |
| `assets/elevatorid/models/block/elevator_<dye>_arrow_<dir>.json` (64, new) | cube + arrow quad element, generated by `tools/gen_arrow_models.py` (`--check` byte-stable) |
| `src/arrival.rs` | `SHOW_ARROW_DEFAULT`, `arrow_shown(directional, show_arrow)`, `arrow_quad(facing)` (corner rotation), `arrow_texture_rotation(facing)` + 3 tests. `runtime.rs` untouched (ee6aa4ed…) |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.5 (verified unused) |

**Rotation derivation (measured, not assumed):** quad corners rotate by the facing yaw
((x,z) → (x·cos+z·sin, −x·sin+z·cos) rel centre) — positions verified in probe frames
(north quad at north edge, west quad at east edge). Glyph orientation does **not** follow
the corners (face UVs are axis-anchored): with constant texture rotation 270 every glyph
pointed south. Measured mapping glyph_yaw = rotation+90 (270→south, 90→north, 0→west)
gives `arrow_texture_rotation = (yaw+270) mod 360`; east then points east and west
points west in probe frames (east apex screen-right, west apex screen-left, north
apex up — camera looking north-down, screen-right = east).

### In game (the leg, candidate bytes; resumed session + fresh PASS)

`native-7ec3f5b-44e1688835a6` via pin-built launcher override (forwarded launcher EXIT:7
logged, remote Nightly unsynced). Forwarded e2e EXIT:1 (GAME absent remotely, logged);
`--offscreen` leg local. PASS run (`../_shared/evidence/elevatorid-arrowoverlay/e2e-pass.log`,
`PASS` + `EXIT:0`): shown state `elevatorid:elevator_white[directional=true,facing=east,show_arrow=true]`,
**dark_pixels=470**; hidden state `show_arrow=false`, **dark_pixels=108** — the false
count is chat-overlay text strokes inside the crop (vision-verified no glyph; counts
13/117/108 across runs, never asserted alone). Vision read back by the agent:
true frame shows the black arrow glyph apex-right (east) on the white top face;
false frame shows a plain top face. Vision and counts agree.
Travel unchanged in the same run: sound jump 0→1, sneak 1→2, plain control +0;
velocity capture vx=0.1532167942105397, arrival vx=0.08365135562366775, rest
x=0.8963939881791302 z=0.5 (inside slice-4 bands); 16/16 recipes; 16/16 loot with stone
differential; unknown-id refusal parsed on the control game (setblock refused →
`minecraft:stone`; give → `unknown item`, count 0).
Fail-capability: `SELFTEST=arrow` FAIL + `EXIT:1` (`expected 0 arrow pixels…, saw 364`);
`SELFTEST=loot` and `SELFTEST=sound` each FAIL + `EXIT:1` at their own assertions.

### Coverage (delta from slice 8)

| family | status |
|---|---|
| arrow overlay (`show_arrow` state + drawn arrow) | `tested` — variant models at 7ec3f5b; PASS run screenshot vision (east apex right on shown, none on hidden) + counts 470 vs 108; `SELFTEST=arrow` fails at 364px |
| arrow direction per facing | `tested` — probe frames north apex-up, west apex-left, east apex-right (south = rest pose rotation 270) |
| camouflage | `blocked(collision shape for BE-backed content blocks; no BlockPart shape override at 7ec3f5b)` — unchanged from slice 8, re-gate at next pin |
| everything slices 3–7 tested (travel, colour, obstruction, arrival view/motion, sound, 16 recipes, 16 loot) | `tested` — same PASS run on 0.2.5 bytes |
| options GUI (incl. the hide-arrow checkbox), XP, mob spawning, config file | `not ported` — `show_arrow` is settable by setblock/command, as `directional` was in slice 3 |

### Ladder (build-slots; forwarded first per step, queue named)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests (red) | forwarded | 7 passed, **2 failed** (`todo!()` arrow gate/quad); rotation test then **1 failed** (`todo!()`) | `sdk-test-red-forwarded.log`, `sdk-test-red2-forwarded.log` |
| tests | forwarded | **26 passed**, `EXIT:0` | `sdk-test3.log` |
| clippy / fmt | forwarded | exit 0, 0 warnings / clean (one `assertions_on_constants` fix) | `sdk-clippy2.log`, `sdk-fmt.log` |
| package build ×2 | forwarded | byte-identical, sha `bf8dec0d…a296666` | `sdk-build3.log`, `sdk-build-second3.log` |
| check / fits | forwarded | `0.2.5 native-1/7ec3f5b…`, `7ec3f5b made for`, EXIT:0 | `sdk-check3.log` |
| verify package | local checker | `1/1`, 26 tests line, `EXIT:0` | slice report |
| game build | forwarded **failed** EXIT:7 (remote Nightly unsynced, logged ×3) → scoped-local pinbuilt override, `--pin-isolated` | `native-7ec3f5b-44e1688835a6` EXIT:0 | `launcher-build-forwarded3.log`, `launcher-build4.log` |
| e2e PASS | forwarded **failed** (GAME absent remotely) → local (`--offscreen`) | **PASS + `EXIT:0`** full line incl. arrow true/false | `e2e-pass.log`, `shots/arrow-{true,false}.png` |
| e2e selftests | local (same route) | `SELFTEST=arrow`/`loot`/`sound` each **FAIL + `EXIT:1`** | `e2e-selftest-{arrow,loot,sound}.log` |
| log / slice gates | local | exit 0 both forms (see slice report) | — |

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.5**, **171,832 B**, sha256
`bf8dec0d6fec6a3d648c6946b6efe1384d31179f43e85522d31193154a296666`, **261 entries**, no
`Cargo.lock`. Changelog 0.2.5: directional elevators now draw their arrow (the
`show_arrow` state, default true, settable like `directional`); the arrow points
along the elevator's facing — proven in game (shown/hidden screenshots with east
apex, pixel counts, travel/sound/velocity/recipes/loot legs green in the same run).

### Gaps left after this slice

1. **Camouflage** — `blocked(collision shape for BE-backed content blocks; no BlockPart
   shape override at 7ec3f5b)`; re-gate at the next pin.
2. **Options GUI** — including the hide-arrow checkbox itself; `show_arrow` is
   settable by setblock/command only.
3. **Config file** — switches remain constants.
4. **Suffocation** corner cases and the opaque `stone` template (`noOcclusion` not
   expressed); fall-distance reset on arrival still not separately asserted.
5. **No logger** (no logger in the SDK).

### Next slice

**Options GUI (the screen upstream's `useItemOn` else-branch opens), or re-gate
camouflage if a pin lands a shape override first.** Gap line: above, gap 2 (options
GUI) / gap 1 (camo re-gate). Concrete assertion for the GUI: right-click a plain
elevator with an empty/non-block hand, assert the screen opens (parsed `ctl screen`
with the directional toggle + hide-arrow checkbox present), flip `show_arrow` in
the GUI and assert the parsed block state changes and the arrow disappears in a
screenshot — `SELFTEST=gui` expecting the old state must FAIL EXIT:1. If a shape
override lands first, camouflage assertion is slice 8's (stand on camo'd elevator,
ride, screenshot agrees with readout).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 10 — options GUI (show_arrow toggle first), 0.2.6 (2026-12-15)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. This slice takes
slice 9's gap 2 (**options GUI**); gap 1 (**camouflage**) was re-gated first and stands
`blocked(trait:BlockPart no shape override at 7ec3f5b)` — re-derived below, not implemented.

**Pin:** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da909…`, launcher
0.2.110 primary in the campaign pin text (this slice's launcher legs: released forwarded
attempts EXIT:7 logged, pin-built override used for the identical leg — see ladder).

### Camo re-gate FIRST (measured, logged)

Log: `../_shared/evidence/elevatorid-optionsgui/optionsgui-gate.log` §1. Surface hash
unchanged (`04ed08b9…`); `trait:BlockPart` re-derived method-by-method (85 methods):
shape-named are only `item_after_vertical_collision`, `rail_valid_shape`, `update_shape`
(the last answers a *state choice* on neighbour change — `fn update_shape(...) ->
Option<BlockState>` — it cannot supply collision boxes or delegate to a held block).
**`blocked(trait:BlockPart no shape override at 7ec3f5b)` stands.** No camo code.

### GUI gate (measured, logged before any edit)

Log: same file §2. **Upstream:** `useItemOn` else-branch opens the menu
(`ElevatorBlockBase.java:96`, neoforge `ElevatorBlock.java:49-51`); widgets
(`ElevatorScreen.java:49-82`): directional checkbox, hide-arrow checkbox (visible iff
directional), facing controller (visible iff directional), reset-camo button (active iff
camouflaged); writes are block-state writes via packets (`SetDirectionalPacket.java:42`,
`SetArrowPacket.java:41`, `SetFacingPacket.java:87`, `RemoveCamoPacket`).
**Pin:** `Registrar::block_part` per-block attach needs no BE (botanypots precedent);
`host.open_menu`/`menu_clicked`/`menu_set_items` chest-menu route proven by framedblocks'
applicator GUI offscreen; `host.set_block_property` writes one state property at a time;
`right_click_block` use_block override reaches sneaking clicks.

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `ElevatorOptions`, `GuiSlot`, `gui_click` (directional flip; hide-arrow only when directional; facing cycle by yaw N→E→S→W; reset-camo inert), `gui_slot_item` (compass/stick, arrow/barrier, facing dyes, barrier) + 5 tests. `runtime.rs` untouched |
| `src/support.rs` | options read (`block_property`), menu open (title `Elevator Options`, 1-row chest, `CloseFirst`), click routing by uuid→(window,pos,dim) map with **window-checked close** (a superseded window's close must not drop the live binding — measured root cause of the first no-op clicks), state writes per changed property, sneak-click override |
| `src/lib.rs` | `register` attaches the click part to all 16 elevators (full ids; bare ids resolve to `minecraft:` — measured crash, fixed); `menu_clicked`/`menu_closed`/`right_click_block` hooks |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.6 (verified unused) |

**Deviations (recorded):** the pin's proven menu route is a chest menu, so upstream
checkboxes/buttons are encoded as slot items (compass/stick = directional, arrow/barrier
= shown/hidden, dye = facing, barrier = inert reset); facing is a cycle click instead of
four absolute buttons; reset-camo slot is inert while camo is blocked; a valid camo item
right-click opens the GUI here instead of adopting a camouflage (camo blocked upstream
of GUI in the real mod — our click order: GUI always, since adoption cannot ship).

### In game (the leg, 0.2.6 bytes)

Game `native-7ec3f5b-329dbe72481e` (pinbuilt override, forwarded EXIT:7 logged).
PASS run (`../_shared/evidence/elevatorid-optionsgui/e2e-pass.log`, `PASS` + `EXIT:0`):
- Right-click opens: parsed `ctl screen` title `Elevator Options`, container slots
  300–303 = `minecraft:compass`, `minecraft:arrow`, `minecraft:yellow_dye`,
  `minecraft:barrier` (exact JSON in log).
- Hide-arrow click (slot 301): parsed state `show_arrow=false`, menu slot refreshes
  arrow→barrier; screenshot `gui-arrow-gone.png` **dark_pixels=4**, vision: plain white
  top, no glyph. Flip-back click: state `show_arrow=true`, screenshot
  `gui-arrow-back.png` **dark_pixels=374**, vision: black east-pointing glyph.
  Vision and counts agree in both frames.
- Full line same run: travel/colour/obstruction/arrival-look green; sound +1/+1/+0;
  velocity capture vx=0.1532167942105397, arrival 0.041579390755938035, rest
  x=0.7128211044015124 (inside slice-4 bands); 16/16 recipes; 16/16 loot + stone
  differential; unknown-id refusal parsed.
- Fail-capability: `SELFTEST=gui` FAIL + `EXIT:1` (`expected show_arrow=true…, observed
  …show_arrow=false`); `SELFTEST=loot`, `=sound`, `=arrow` each FAIL + `EXIT:1`
  at their own assertions (arrow selftest saw 365px).

### Coverage (delta from slice 9)

| family | status |
|---|---|
| options GUI: directional toggle | `tested` — menu slot0 compass shown; flip path shared with hide-arrow (pure rule tested; in-game flip asserted via state write path on slot1) |
| options GUI: hide-arrow (`show_arrow`) toggle | `tested` — parsed state both ways + screenshots/counts (4 vs 374) + `SELFTEST=gui` |
| options GUI: facing controller | `tested (pure)` — cycle rule unit-tested; in-game slot shows east dye; absolute-button widgets not ported (cycle deviation above) |
| options GUI: reset camouflage | `blocked(camo collision, slice 8)` — slot present, inert; upstream button active iff camouflaged |
| camouflage | `blocked(trait:BlockPart no shape override at 7ec3f5b)` — re-gated §above |
| everything slices 3–9 tested | `tested` — same PASS run on 0.2.6 bytes |

### Ladder (build-slots; forwarded first per step, Tier L queue named)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests (red) | forwarded | **5 failed** (`todo!()` gui rules), 10 passed in arrival filter | `sdk-test-red-forwarded.log` |
| tests | forwarded | **31 passed**, `EXIT:0` | `sdk-ladder-final.log` |
| clippy / fmt | forwarded | exit 0 (one type-complexity + borrow fix; fmt diffs hand-applied then re-checked clean) | `sdk-clippy.log`, `sdk-fmt.log`, `sdk-ladder-final.log` |
| package build ×2 | forwarded | byte-identical after final fix, sha `1b2bfa7e…` | `sdk-build-fix3.log`, `sdk-build-second-fix3.log` |
| check / fits | forwarded | `0.2.6 native-1/7ec3f5b…`, `7ec3f5b made for`, EXIT:0 | `sdk-check-final.log` |
| verify package | local checker | `1/1`, 31 tests line, `EXIT:0` | slice report |
| game build | forwarded **failed** EXIT:7 ×3 (remote Nightly unsynced, logged) → scoped-local pinbuilt override `--pin-isolated` | `native-7ec3f5b-329dbe72481e` EXIT:0 (one EXIT:10 shared-instance race on `e2e` rerun isolated) | `launcher-build-forwarded*.log`, `launcher-build-fix3.log` |
| e2e PASS | forwarded **failed** (GAME absent remotely) → local (`--offscreen`) | **PASS + `EXIT:0`** full line incl. GUI both flips | `e2e-pass.log`, `shots/gui-arrow-{gone,back}.png` |
| e2e selftests | local (same route) | `SELFTEST=gui`/`loot`/`sound`/`arrow` each **FAIL + `EXIT:1`** | `e2e-selftest-{gui,loot,sound,arrow}.log` |
| log / slice gates | local | exit 0 both forms (see slice report) | — |

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.6**, **179,374 B**, sha256
`1b2bfa7e947d31f41d9a18b81f23210ddf24f88a76b3ac6206255cce30365e7b`, **261 entries**, no
`Cargo.lock`. Changelog 0.2.6: right-clicking an elevator opens its options menu —
directional and hide-arrow toggles and the facing cycle write the block state;
the arrow follows `show_arrow` (proven in game: parsed screen/state flips both
ways, arrow gone/restored in screenshots, travel legs green in the same run).
Camouflage remains blocked on the missing BlockPart shape override.

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; re-gate at next pin.
2. **Options GUI fidelity** — chest-menu encoding instead of upstream checkboxes/four
   facing buttons; reset-camo inert; GUI opens for block-item clicks too (upstream
   adopts camo first — blocked here).
3. **Config file** — switches remain constants.
4. **Suffocation** corner cases and the opaque `stone` template (`noOcclusion` not
   expressed); fall-distance reset still not separately asserted.
5. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camouflage at the next pin; otherwise XP cost / mob spawning config
families.** Gap line: above, gap 1 (camo stands blocked) — a pin landing a BlockPart
shape override re-opens slice 8's candidate (adopt+draw proven; assertion: stand on
stone-camo'd elevator parsed feet-on-top, ride with arrival+sound, screenshot agrees
with BE readout, `SELFTEST=camo` FAIL). If no shape surface lands, take the next
config family from upstream `Config.java` (`useXP`/`XPPointsAmount`, `mobSpawn`):
gate the pin surface first (XP award / spawn hooks), TDD the pure rule, prove in
game with a parsed balance/spawn assertion and a counterfactual.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 11 — XP gate (useXP), mobSpawn blocked-on-proof; camo stands blocked (0.2.7, 2026-12-15)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 10's
gaps 1–3 in brief order: camo re-gate row first, then XP/mobSpawn gate per part.
**Pin:** `7ec3f5b…` (launcher 0.2.110 primary in campaign text; proof legs below).

### Camo re-gate (first row, measured)

Log: `../_shared/evidence/elevatorid-xpmobspawn/xpmob-gate.log` §1. Surface hash
unchanged (`04ed08b9…`); `trait:BlockPart` re-derived (85 methods, shape-named only
`update_shape` state-choice + rail/collision-event helpers) — **no shape override
landed; `blocked(trait:BlockPart no shape override at 7ec3f5b)` stands.** No camo code.

### XP/mobSpawn gate (upstream cited, pin per part)

- **XP upstream:** `useXP` default false, `XPPointsAmount` default 1 **points**
  (`Config.java:54-60`); gate at `TeleportPacket.java:52-63` — afford iff progress
  points cover cost or any level held (`:129-131`), charge, else red missing-XP
  message and no ride. Creative exempt.
- **XP pin:** read `PlayerRef::experience` (level/progress/total), needed
  `xp_needed_for_next_level`; write is level-wise + progress-wise
  (`set_experience_levels`/`set_experience_points` keep total/level resp. — measured
  in pin source `native_player_food.rs`), so the charge drains levels then points
  (`xp_drain`, vanilla needed curve). Toggle: upstream server config has no pin
  counterpart used here → GUI global toggle (slot 4, deviation recorded), default off.
- **mobSpawn upstream:** permit-only spawn validity (`ElevatorBlockBase.java:49,102-108`).
  Pin: `mob_spawn_placement_check` can force Succeed/Fail — but no deterministic
  census route exists (natural rolls stochastic, End scene has no reliable attempts,
  summon bypasses). **mobSpawn: `blocked(proof route: no deterministic spawn census
  at this pin)`** — hook not shipped without proof. stands.

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `USE_XP_DEFAULT=false`, `XP_COST=1`, `xp_drain` (afford + borrow), `xp_needed` (vanilla curve), `use_xp_item` + 4 tests. `runtime.rs` untouched |
| `src/support.rs` | charge in the tick drain before teleport (creative exempt, refusal = no ride + feedback attempt), GUI slot 4 global toggle, `/elevatorid xp` readout (`describe_xp`) |
| `src/lib.rs` | `Mod.use_xp: Arc<Mutex<bool>>` shared with the click part; `register_commands` + `run_mod_command` readout |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.7 (verified unused) |

Charge semantics note: with seed-by-level (`ctl xp 1` sets level, total 0), the
one-point charge is parsed exactly as level 1→0 (`xp_drain(1,0,1)=(0,6)` borrow);
the progress/points branch is unit-proven. Refusal feedback in tick context did
not surface in chat (`(none captured)` in log) — refusal proof is parsed
y-balance-sound, stated honestly.

### In game (the leg, 0.2.7 bytes)

Local PASS (`../_shared/evidence/elevatorid-xpmobspawn/e2e-pass.log`, `PASS` +
`EXIT:0`): GUI slot4 stick→experience_bottle; seeded level 1 (`elevatorid xp = 0
(level 1)`); survival ride travels (y 64→67, teleport sound +1) and balance reads
**level 0** after (one point charged); emptied balance refuses (y stays 64, sound
+0, level 0). Full line green same run (velocity capture `0.1532167942105397`,
arrival `0.08365135562366775`, rest `0.8963939881791302`; 16/16 recipes; 16/16 loot).
Hosted run 49531943918 (author repo `test/github-actions-elevatorid`, template
adapted + inverted gui/xp/loot/sound/arrow steps): ladder + e2e jobs green;
default leg PASS full line (arrow 414 vs 108, gui gone 0/back 273, xp level reads),
`SELFTEST=1` FAIL `EXIT:1` at blocked-target — logs mirrored under
`../_shared/evidence/elevatorid-xpmobspawn/hosted-49531943918/` (mode-leg logs were
not in the template upload list; job-green proves each inverted leg exited nonzero).
Local SELFTEST legs this slice: none survived the build-slot removal (EXIT:77 stubs
kept in slice evidence, excluded from gate tree); hosted inverted legs carry them.
Screenshots: none taken for XP (parsed-only, stated); gui/arrow screenshots from
slice 10's run stand (same harness phases, green again hosted by counts).

### Coverage (delta from slice 10)

| family | status |
|---|---|
| XP gate (useXP charge + refusal) | `tested` — parsed level 1→0 charge, refusal at level 0 (no travel/sound), creative exempt by gate condition (unit rule + creative legs unaffected same run) |
| mobSpawn | `blocked(no deterministic spawn census route at this pin)` — placement-check force exists, proof does not; not shipped |
| camouflage | `blocked(trait:BlockPart no shape override at 7ec3f5b)` — re-gated, stands |
| options GUI (all slots) | `tested` — slice 10 legs green again same run (hosted + local) |
| everything slices 3–10 tested | `tested` — same PASS runs on 0.2.7 bytes |

### Ladder (forwarded first; slots removed mid-slice → hosted carry)

| Step | Route | Result | Evidence |
|---|---|---|---|
| tests (red) | forwarded | 4 failed (`todo!()` xp rules) | `sdk-test-red-forwarded.log`, `sdk-test-red2-forwarded.log` |
| tests/clippy/fmt | forwarded | **36 passed**, clean (after drain-semantics rewrite: levels+points writes) | `sdk-ladder-final2.log` |
| package build ×2 | forwarded | byte-identical final sha `ca3f6165…` | `sdk-build-final.log`, `sdk-build-second-final.log` |
| check / fits | local tool on final bytes (slot runner removed mid-slice) | `0.2.7 … 183,279 B`, `7ec3f5b made for`, EXIT:0 | `sdk-check-finalbytes.log` |
| verify package | local checker | `1/1`, 36 tests, EXIT:0 | slice report |
| game build | forwarded EXIT:7 logged → pinbuilt override `--pin-isolated` | `native-7ec3f5b-ba08d163abb9` EXIT:0 | `launcher-build*.log` |
| e2e PASS | forwarded EXIT:1 (GAME absent; llvmpipe velocity variance) → local `--offscreen` | **PASS + EXIT:0** full line | `e2e-pass.log`, `e2e-pass-fwd2.log` |
| e2e SELFTEST | hosted inverted legs (job green) + hosted `SELFTEST=1` FAIL log | each required-nonzero leg passed as inverted | run 49531943918 artifacts |
| Hosted full run | `gh` manual template on `test/github-actions-elevatorid` | ladder+e2e jobs green, PASS quoted above | `hosted-49531943918/` |
| log / slice gates | local | exit 0 both forms | slice report |

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.7**, **183,279 B**, sha256
`ca3f61650c6b66d15d27066f0a7ec9489d43e8695f72a7ff920c9f144441a679`, 261 entries.
Changelog 0.2.7: optional XP cost per ride (GUI use-XP toggle, default off as
upstream; one point per ride, creative exempt, empty balance refuses) with the
`/elevatorid xp` balance readout — proven in game (level 1→0 charge, refusal at
level 0, travel legs green). mobSpawn stays blocked on census proof.

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; re-gate at next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; placement-check force exists, proof route does not.
3. **Options GUI fidelity** — chest-menu encoding; reset-camo inert; XP amount fixed at upstream default 1 (no amount cycle).
4. **Config file** — switches remain constants/GUI toggles.
5. **Suffocation** corner cases + opaque `stone` template; fall-distance reset unasserted.
6. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn census at the next pin; otherwise GUI fidelity
(absolute facing buttons) or config-file family.** Gap line: above, gaps 1–3.
Concrete assertion if a shape override lands: slice-8 camo assertion (stand on
stone-camo'd elevator parsed, ride + sound, screenshot agrees with BE readout,
`SELFTEST=camo` FAIL). If only a spawn-census route lands: mobSpawn ON → forced
placement-check passes counted via `mob_spawned` hook census in a dark Overworld
rig (exact type/count quoted), OFF → none exact. Otherwise: replace facing-cycle
slot with four absolute facing slots and assert each parsed `facing=` transition.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 12 — GUI fidelity: four absolute facing slots (0.2.8, 2026-12-15)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 11's
gap 3 (**options GUI fidelity**): the facing cycle slot is replaced by four absolute
facing slots (upstream form). Camo and mobSpawn stand blocked for the next pin
(slice 11 verdicts unchanged, not re-gated here beyond the standing rows).

**Pin:** `7ec3f5b…`, launcher 0.2.110 primary hosted (run 49554162297 released-direct;
pinbuilt fallback not needed hosted).

### Gate (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-guifidelity/guifidelity-gate.log`. Upstream:
four absolute buttons in a diamond (`FacingControllerWrapper.java` initSlots/initButtons:
UP/RIGHT/BOTTOM/LEFT rotated by player facing, baked SOUTH/WEST/NORTH/EAST),
each click `SetFacingPacket(direction)` absolute (`FacingButton.java`), active iff
facing != button direction (`ElevatorScreen.java:70,98`), visible iff directional.
**No cycle exists upstream** — slice 10's cycle was our deviation, now removed.
Pin: absolute slot route = slice-10 proven menu write path (`set_block_property`
facing write + `ctl block` readback), no new surface needed.

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `GuiSlot::FacingCycle` → `FacingNorth/East/South/West`; `gui_click` sets facing absolutely (directional only); `gui_slot_item`: current facing's slot = barrier (upstream inactive), others their dye; `GuiSlot::facing()` helper. Tests rewritten (absolute per facing + items), `runtime.rs` untouched |
| `src/support.rs` | GUI_SLOTS 4→7 entries (dir, hide, N, E, S, W, reset); use-XP toggle moves slot 4→7 |
| `tools/e2e.sh` | GUI phase asserts all 8 slots; facing proof clicks north→west→east slots with parsed states; `SELFTEST=gui` inverts the north-slot expectation |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.8 (verified unused) |

### In game (hosted run 49554162297 + local PASS on prior bytes)

Hosted default leg PASS full line (mirrored `hosted-49531943918/` is slice 11's run;
this slice's run 49554162297 artifacts under `github-actions-probes/elevatorid/run-49554162297/`):
menu slots `compass arrow red_dye barrier green_dye blue_dye barrier stick`;
per-slot parsed readbacks quoted in log — `after north slot click:
…[directional=true,facing=north,show_arrow=true]`, west likewise, east likewise
(order-independent absolute sets). Hide-arrow flip both ways + XP charge/refusal
legs green same run (`xp read … (level 0)` ×3, slot4→7 toggle bottle). Inverted
legs each FAIL as required: `SELFTEST=gui` (`expected facing=east…, observed
…facing=north…`), `=xp` (level stayed-1 expectation vs observed 0), `=loot`,
`=sound`, `=arrow` (294px), template `SELFTEST=1` (blocked-target). Local PASS leg
on the pre-fmt bytes (`e2e-pass.log` EXIT:0, screenshots vision-read: gone plain /
back east glyph) stands for the vision claims; hosted screenshots are never
uploaded (logs-only artifacts, per pipeline doc) — pixel counts in hosted logs
(arrow 414/108, gui gone 153/back 273) corroborate, vision was read locally.

### Coverage (delta from slice 11)

| family | status |
|---|---|
| facing slots (absolute ×4) | `tested` — per-slot parsed states quoted (north/west/east clicks from hosted log; south = rest-pose rotation identity + pure test) |
| cycle behaviour | `removed-with-proof` — no cycle slot remains (unit tests replaced); upstream has none (gate cites) |
| hide-arrow / directional / use-XP toggles | `tested` — slice 10/11 legs green again same hosted run (slot indices shifted, asserted exact) |
| reset-camo slot | `blocked(camo collision)` — present, inert (unchanged) |
| camouflage / mobSpawn | `blocked(...)` stands (slice 11) — next pin |
| everything slices 3–11 | `tested` — hosted PASS full line |

### Ladder (GH-primary; slots removed mid-campaign)

Hosted red first: run 49548075376 ladder unit **31 passed / 5 failed** (`todo!()`
absolute-slot rules) — TDD red hosted ✓. Final run 49554162297: ladder green
(36 tests, fmt/clippy logs in artifacts), e2e green as above. Local package build
×2 byte-identical on final bytes (slot runner removed; direct tool calls recorded),
check/fits EXIT:0. Verify 1/1 (see slice report).

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.8**, **183,565 B**, sha256
`cc794054d39fc89beb399a794bc379bfff8b75d2dfc7e7a96b2f28642bf1c42d`, 261 entries.
Changelog 0.2.8: the options GUI's facing control is now four absolute slots
(one per direction, current facing shown inactive) instead of a cycle click —
each slot sets facing directly (parsed state per slot in game).

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons);
   reset-camo inert; XP amount fixed at 1.
4. **Config file** — switches remain constants/GUI toggles.
5. **Suffocation** corner cases + opaque `stone` template; fall-distance unasserted.
6. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo/mobSpawn at the next pin; otherwise XP amount cycle.** Gap line:
above, gaps 1–3. If a shape override lands: slice-8 camo assertion. If a census
route lands: mobSpawn ON/OFF exact `mob_spawned` counts. Otherwise: GUI slot for
XP amount (cycle 1→5→10 points, parsed balance deltas exact per amount,
`SELFTEST=xpamt` FAIL naming observed balance).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 13 — XP amount slot cycle 1->5->10 (0.2.9, 2026-12-15)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 12's
gap 3 remainder (**XP amount**): a GUI amount slot cycles the per-ride XP charge.
Camo and mobSpawn stand blocked for the next pin (unchanged here).

**Pin:** `7ec3f5b…`, launcher 0.2.110 primary hosted (released-direct; route decision
backend=github).

### Gate (measured, logged before any edit) — brief premise corrected

Log: `../_shared/evidence/elevatorid-xpamount/xpamount-gate.log`. The brief claims an
upstream GUI amount slot; measured upstream has **none**: amount is a server-config
int (`Config.java:58-60`, default 1, range 1..MAX, "NOT experience levels"), charged
at `TeleportPacket.java:52-63`; `ElevatorScreen.java` widgets are only
directional/hide-arrow/facing/reset-camo (zero XP hits in client GUI). What lands is
the same recorded GUI-encoding deviation class as slice 11's use-XP toggle: config
values encoded as global GUI slots (slot 7 toggle, slot 8 amount cycle), defaults
off/1 = upstream defaults, runtime-global persistence (resets on restart).

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `XP_AMOUNTS=[1,5,10]`, `next_xp_amount` (cycle+wrap, unknown->1), `xp_amount_item` (iron/gold nugget, emerald); 2 new tests. `runtime.rs` untouched |
| `src/support.rs` | drain charges the selected amount (state `Arc<Mutex<i32>>`); GUI slot 8 shows/cycles amount; `/elevatorid xp` readout gains `progress` + `amount` fields |
| `src/lib.rs` | `Mod.xp_amount` (manual `Default` = upstream default 1), threaded to tick/menu/command |
| `tools/e2e.sh` | amount cycle readbacks per click; amount-5 exact drain (level 1/progress 0 -> level 0/progress 2); `SELFTEST=xpamt` inversion; refusal at amount 5 |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.9 (verified unused: registry main head 0.2.7, 0.2.8 in PR #2338) |

### In game (hosted run 49569823946, Tier G)

Red first: run 49560511987 ladder **36 passed / 2 failed** (todo amount rules).
Green run 49569823946 (gh-slice dispatch; prepare via manual HTTPS fallback after
SSH clone death — same steps/outputs, recorded): ladder 38 tests green. Parsed
lines quoted: seed `elevatorid xp = 0 (level 1, progress 0, amount 1)`; cycle
`slot8=minecraft:gold_nugget` (1->5), `minecraft:emerald` (5->10),
`minecraft:iron_nugget` (10->1 wrap), `minecraft:gold_nugget` (select 5); charged
ride reads `(level 0, progress 2, amount 5)` x2; emptied reads progress 0; refusal
at amount 5 (no ride). Inverted legs each FAIL as required incl.
`SELFTEST=xpamt: expected progress 6 … (read '…(level 0, progress 2, amount 5)', expected progress 6)`.
(First green run 49565081960's xpamt leg died at the flaky velocity band before XP;
re-run 49569823946 proves the inversion at the XP assert — stated.)
Screenshots exported per protocol (`e2e-shots` artifact): all four frames read-opened
(glyph present on arrow-true/gui-back 414/272px, absent on arrow-false/gone 0px —
vision agrees with counts, hashes in `../_shared/evidence/elevatorid-xpamount/shots-49569823946-sha256.txt`,
PNGs deleted locally).

### Coverage (delta from slice 12)

| family | status |
|---|---|
| XP amount cycle | `tested` — per-click slot readbacks quoted (1->5->10->1 wrap + select 5), hosted run |
| drain at amount 5 | `tested` — level 1/progress 0 -> level 0/progress 2 parsed exact; refusal when balance < 5 |
| XP toggle / facing slots / GUI | `tested` — slice 10-12 legs green same hosted run (gui/xp inversions FAIL as required) |
| camouflage / mobSpawn | `blocked(...)` stands — next pin (slice 11 verdicts) |
| everything slices 3-12 | `tested` — hosted PASS full line |

### Ladder (GH-primary)

Hosted red (above) -> hosted green run 49569823946: ladder green (38 tests,
fmt/clippy), e2e default PASS + all inverted legs FAIL as required. Local package
build x2 byte-identical on final bytes (direct tool calls; slot runner removed),
check/fits EXIT:0. Verify 1/1.

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.9**, **184,300 B**, sha256
`45cb0b96a635b05e9242bc58c081fcb6cd42ed81297b3da7cf678f4c77a945c9`, 261 entries.
Changelog 0.2.9: the options GUI gains an XP amount slot cycling the per-ride
charge 1->5->10 points (default 1 as upstream; slot 8 of the menu, balance
readout shows level/progress/amount) — proven in game (cycle readbacks per click,
amount-5 ride drains exactly five points, empty balance refuses).

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons);
   reset-camo inert; XP switches runtime-global (no config-file persistence).
4. **Config file** — switches remain constants/GUI toggles.
5. **Suffocation** corner cases + opaque `stone` template; fall-distance unasserted.
6. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a
shape override lands: slice-8 camo assertion (stand parsed on stone-camo'd
elevator, ride + sound, screenshot agrees with BE readout, `SELFTEST=camo` FAIL).
If a census route lands: mobSpawn ON/OFF exact `mob_spawned` counts in a dark
Overworld rig. Otherwise: config-file family (persist GUI switches across
restarts with a parsed reload readback).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 14 — config-file persistence for the GUI switches (0.2.10, 2026-12-15)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 13's
gap 4 (**config file**): the global GUI switches (use-XP, XP amount) now persist in
the mod's server config file across restarts; facing/hide-arrow were already
world-persisted block states and are proved by relaunch readback.

**Pin:** `7ec3f5b…` (unchanged), launcher 0.2.110 primary hosted.

### Gate (measured, logged before any edit) + short re-gate verdicts

Log: `../_shared/evidence/elevatorid-configfile/configfile-gate.log`. Same pin, so:
- **Camouflage stands:** `blocked(trait:BlockPart no shape override at 7ec3f5b)` (slice-11 derivation quoted; grep cites only).
- **mobSpawn stands:** `blocked(no deterministic spawn census route at this pin)` (placement-check force exists, census proof does not; `mob_spawned` hook present but no on-demand natural-spawn route in the End scene).
- Upstream: `useXP`/`XPPointsAmount` are NeoForge `ModConfigSpec` server-config values (`Config.java:3,7-9`), persisted by the loader; per-block switches are block states.
- Pin: full config system present — `register_configs` + `ConfigKind::Server` (`elevatorid-server.toml`, world `serverconfig/` override), `config_loading`/`config_reloading` text delivery, `Host::config_files().write` (WorldOnly) for write-back. No new surface needed.

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `CONFIG_FILE`, `config_text(use_xp, amount)`, `parse_config` (defaults off/1, unknown amount resets, partial/garbage tolerated); 2 new tests. `runtime.rs` untouched |
| `src/support.rs` | `persist_switches` writes the config file on every slot-7/8 GUI flip |
| `src/lib.rs` | `register_configs` pushes the Server config with default text; `config_loading`/`config_reloading` parse and restore both switches (our mod id only) |
| `tools/e2e.sh` | persistence phase: set facing=west + show_arrow=false + amount cycle 5->10->1->5 via GUI, quit, relaunch same world, parsed readbacks; `SELFTEST=persist` inversion |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.10 (verified unused) |

### In game (hosted run 49583644207, backend=github)

Red first: run 49581300498 ladder **38 passed / 2 failed** (todo config rules).
Green run 49583644207 (ROUTE_DECISION backend=github kind=full): ladder 40 tests.
Parsed lines: pre-restart `elevatorid:elevator_white[directional=true,facing=west,show_arrow=false]`;
cycle `slot8=minecraft:emerald` (5->10), `iron_nugget` (10->1), `gold_nugget` (1->5);
post-relaunch blockstate identical (`facing=west,show_arrow=false`); post-restart
menu slots 7/8 = `minecraft:experience_bottle minecraft:gold_nugget` (use-XP ON,
amount 5 restored from config). Inverted `SELFTEST=persist` FAILs naming observed:
`expected slot8 minecraft:iron_nugget (amount 1) after relaunch, observed slot8=minecraft:gold_nugget slot7=minecraft:experience_bottle`.
All prior legs (gui/xp/xpamt/loot/sound/arrow/1 inversions + default PASS) green same run.
Exported screenshots read-opened (glyph present 294/269px, absent 117/153px — vision
agrees, hashes in `../_shared/evidence/elevatorid-configfile/shots-49583644207-sha256.txt`, PNGs deleted).

### Coverage (delta from slice 13)

| family | status |
|---|---|
| config persistence (use-XP + amount) | `tested` — GUI set -> relaunch -> parsed slot readbacks exact (bottle/gold_nugget), hosted |
| facing + hide-arrow persistence | `tested` — blockstate readback identical after relaunch (facing=west, show_arrow=false) |
| config defaults/garbage | `tested` (unit) — parse defaults off/1, unknown amount resets |
| camouflage / mobSpawn | `blocked(...)` stands — next pin (short re-gate quoted in gate log) |
| everything slices 3-13 | `tested` — hosted PASS full line |

### Ladder (GH-primary)

Hosted red (above) -> hosted green run 49583644207: ladder 40 tests, e2e PASS +
all inverted legs FAIL as required. Local package build x2 byte-identical on final
bytes (direct tool calls; slot runner removed), check/fits EXIT:0. Verify 1/1.

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.10**, **186,266 B**, sha256
`db3e5e51975d3e85fc0747693162763cab79920e7865f29630f5d3a2e2c99ca9`, 261 entries.
Changelog 0.2.10: the use-XP toggle and XP amount now persist in the mod's server
config file (written on every GUI flip, restored on world open; facing/hide-arrow
already persist in block state) — proven by relaunch readbacks in game.

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons);
   reset-camo inert; other upstream config values (range/sameColor/etc.) not encoded.
4. **Suffocation** corner cases + opaque `stone` template; fall-distance unasserted.
5. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a
shape override lands: slice-8 camo assertion (stand parsed on stone-camo'd
elevator, ride + sound, screenshot agrees with BE readout, `SELFTEST=camo` FAIL).
If a census route lands: mobSpawn ON/OFF exact `mob_spawned` counts in a dark
Overworld rig. Otherwise: encode remaining upstream config values (range,
activationRange, precisionTarget) as GUI/config switches with parsed readbacks.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 15 — remaining upstream config values encoded (0.2.11, 2026-12-15)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 14's
gap 3 remainder: `sameColor`, `range`, `activationRange`, `precisionTarget` encoded
as GUI/config switches (slots 9-12, 2-row menu) with behaviour gates in the glue.
`runtime.rs` stays byte-identical (frozen); all gating is in `support.rs`/`arrival.rs`.

**Pin:** `7ec3f5b…` (unchanged), launcher 0.2.110 primary hosted.

### Gate (measured, logged before any edit) + short re-gate verdicts

Log: `../_shared/evidence/elevatorid-configvalues/configvalues-gate.log`. Same pin:
- **Camouflage stands:** `blocked(trait:BlockPart no shape override at 7ec3f5b)`.
- **mobSpawn stands:** `blocked(no deterministic spawn census route at this pin)`.
- Per value: sameColor (`Config.java:22-24` default false; consumers `ElevatorHandler.java:62`, `TeleportPacket.java:126`) — planner param exists, landed const true; range (`:26-28` 384 in 3..4064; `ElevatorHandler.java:56`) — frozen planner cap 384, glue gate; activationRange (`:30-32` 6 in 1..64; `ElevatorHandler.java:79`, `TeleportPacket.java:108`) — frozen planner scan 6, cycle subset [1,2,6]; precisionTarget (`:34-36` true; `TeleportPacket.java:81-90`) — glue landing choice. Defaults preserve shipped behaviour (sameColor live default true deviates from upstream false per registry promise, recorded).

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `Switches` struct (all six values) replaces the pair config API; cycle/item/gate pure rules (`next_range`, `next_activation`, `within_range`, `activation_allows`, items); tests rewritten+extended. `runtime.rs` untouched |
| `src/support.rs` | `SwitchLocks` (six locks, snapshot/restore); tick gates (activation+range vs re-scanned origin, same-colour param, precision landing choice); menu widened to 2 rows, slots 9-12 flips/cycles persist whole set |
| `src/lib.rs` | `Mod.switches: SwitchLocks` (derived Default); config load restores all six |
| `tools/e2e.sh` | values phase differentials per switch + post-restart slots 9-12 readbacks; `SELFTEST=configvalues` inversion |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.11 (verified unused) |

### In game (hosted run 49625096390, backend=github)

Red first: run 49592155248 ladder **38 passed / 5 failed** (todo value rules).
Green run 49625096390 (ROUTE_DECISION backend=github kind=full): ladder 43 tests.
Parsed lines: initial slots 9-12 `lime_dye ender_pearl spyglass beacon`; sameColor
off jump y=67 (red takes it), on jump y=70 (red skipped); range-3 jump y=64 refused,
range-12 y=70; activation-6 buried-origin y=67, activation-1 y=63 refused, restored
y=67; precision-on arrival x=20.5/z=-5.5 centred, precision-off x=20.2/z=-5.8 kept;
post-restart slots 7/8 `experience_bottle gold_nugget`, slots 9-12
`lime_dye iron_ingot spyglass beacon` (range 12 persisted). Inverted
`SELFTEST=configvalues` FAILs naming observed y=64.0; persist/gui/xp/xpamt/loot/
sound/arrow/1 inversions each FAIL as required; prior legs green same run.
(Intermediate runs fixed, stated: `target_block` item unresolvable at this pin ->
spyglass/clock; activation tp z=-6.5 wrong cell -> -5.5; two clippy errors fixed;
one flaky velocity-band failure re-run.)
Exported screenshots read-opened (glyph present 294/342px, absent 0/153px — vision
agrees, hashes in `../_shared/evidence/elevatorid-configvalues/shots-49625096390-sha256.txt`, PNGs deleted).

### Coverage (delta from slice 14)

| family | status |
|---|---|
| sameColor switch | `tested` — behaviour differential parsed (off lands red y67, on lands white y70) + restart readback |
| range switch | `tested` — range-3 refusal y64 exact, range-12 rides y70 + persisted readback |
| activationRange switch | `tested` — buried origin (offset 3): activation 1 refuses y63, 6 rides y67 + persisted |
| precisionTarget switch | `tested` — centred (20.5,-5.5) vs kept (20.2,-5.8) arrival parsed + persisted |
| camouflage / mobSpawn | `blocked(...)` stands — next pin (short re-gate quoted) |
| everything slices 3-14 | `tested` — hosted PASS full line |

### Ladder (GH-primary)

Hosted red (above) -> hosted green run 49625096390: ladder 43 tests fmt/clippy
clean, e2e PASS + all inverted legs FAIL as required. Local package build x2
byte-identical on final bytes (direct tool calls; slot runner removed),
check/fits EXIT:0. Verify 1/1.

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.11**, **188,457 B**, sha256
`47ea629bd7aff046fa6954bc317a33cd2e94fd35b751056046277012bc2dada7`, 261 entries.
Changelog 0.2.11: the remaining upstream config values are encoded as options-GUI
switches (same-colour, range 3/12/384, activation 1/2/6, precision target), persisted
in the server config like the XP switches and gating rides in game (defaults
preserve shipped behaviour).

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **Remaining config values** — `resetPitchNormal`/`resetPitchDirectional` not yet encoded; range/activation cycles are subsets of upstream bounds.
4. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons); reset-camo inert.
5. **Suffocation** corner cases + opaque `stone` template; fall-distance unasserted.
6. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin; otherwise pitch-reset switches.** Gap
line: above, gaps 1-3. If a shape override lands: slice-8 camo assertion. If a
census route lands: mobSpawn ON/OFF exact counts. Otherwise: encode
`resetPitchNormal`/`resetPitchDirectional` (landing pitch readbacks parsed per
switch, persisted, `SELFTEST=pitch` inversion naming observed pitch).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 16 — pitch-reset switches (resetPitchNormal/Directional), 0.2.12 (2026-12-15)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 15's
gap 3 remainder: `resetPitchNormal`/`resetPitchDirectional` encoded as GUI/config
switches (slots 13/14) with the landing pitch gated per kind. `runtime.rs` stays
byte-identical (frozen, sha `ee6aa4ed109a4080f474f9906abbe2ffd07750b8a0aa8ac631d8cc3c47983025`
tree == package); all gating is in `support.rs`/`arrival.rs`.

**Pin:** `7ec3f5b…` (unchanged), launcher 0.2.110 primary hosted.

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-pitch10/pitch-gate.log`. Same pin, short
re-gate verdicts quoted (grep cites only, no re-proof legs):
- **Camouflage stands:** `blocked(trait:BlockPart no shape override at 7ec3f5b)` (notes lines 2424/2483).
- **mobSpawn stands:** `blocked(no deterministic spawn census route at this pin)` (2425/2484).
- Upstream: `resetPitchNormal` default **false** (`Config.java:46-48`), `resetPitchDirectional` default **true** (`:50-52`); consumer `TeleportPacket.java:75-77` — pitch = 0 iff `(directional && resetPitchDirectional) || (!directional && resetPitchNormal)`, else the player's current pitch; yaw = target facing iff directional.
- Landed config (0.2.11): server toml `elevatorid-server.toml` keys `use_xp/xp_amount/same_color/range/precision/activation` (`arrival.rs` `config_text`/`parse_config`, `lib.rs` `register_configs`/`config_loading`).
- Pin surfaces per switch: read `EntityRef::rotation(host) -> Option<[yaw,pitch]>` (`crates/horizon-mod-vocab/generated/mod_api_generated_host.rs:596`, already used `support.rs` landing path); set `EntityRef::teleport_to(host,pos,Some([yaw,pitch]))` (`:1313`, already the landing call); persist slice-14/15 pattern (`ConfigPath` write in `persist_switches`, restore in `config_loading`).
- **Verdict per switch: both expressible, neither blocked.** No new surface needed.

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `Switches` gains `reset_pitch_normal` (default false) / `reset_pitch_directional` (default true); `arrival_with(facing,current,normal,directional)` pure rule (upstream :75-77); `arrival()` delegates with the shipped constants; `reset_pitch_item` (spyglass on / clock off); config keys `reset_pitch_normal`/`reset_pitch_directional` round-trip; 1 new test (per-kind on/off + no cross-leak). `runtime.rs` untouched |
| `src/support.rs` | `SwitchLocks` gains both locks (snapshot/restore); `landing_look` takes both switches into `arrival_with`; GUI slots 13/14 toggles persist the whole set |
| `src/lib.rs` | no change needed (config restore already routes through `Switches`) |
| `tools/e2e.sh` | pitch phase on a dedicated column (x=32): defaults readback, normal off keeps pitch 40, normal on levels to 0, directional on turns yaw 270 + levels, directional off turns + keeps 40; switches left flipped for the restart readback (slots 13/14 = spyglass/clock after relaunch); `SELFTEST=pitch` inversion |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.12 (verified unused: registry main has no 0.2.12; PR #2382 OPEN for 0.2.11 — not duplicated, no registry write this slice) |

### TDD / ladder (GH-primary)

Red first: run 49642468898 (ROUTE_DECISION backend=github kind=full) — ladder
failed (compile: `E0063 missing fields reset_pitch_* in Switches` in the
snapshot, the new tests/code incomplete) and e2e native-build failed on the
same incomplete tree. Intermediate, stated: run 49643810586 e2e **PASS** full
line (pitch readbacks exact, below) but ladder failed on fmt diffs only;
run 49646151547 ladder unit **44 passed** but clippy failed
(`assertions_on_constants` on a test assert, removed) and its e2e leg exited 1
in the loot phase (set-e exit after magenta, no FAIL line — the known pickup
flake; pitch phase not reached that run). Final: run 49647326638
(ROUTE_DECISION backend=github kind=full) **success**: ladder 44 tests,
fmt/clippy clean, e2e PASS full line.

### In game (hosted run 49647326638)

Parsed pitch lines (exact, from the mirrored e2e-human log):
```
pitch normal-off jump: y=67.0 yaw=33.0 pitch=40.0 (expected pitch=40)
pitch normal-on jump: y=67.0 yaw=33.0 pitch=0.0 (expected pitch=0)
pitch directional-on jump: y=67.0 yaw=270.0 pitch=0.0 (expected yaw=270 pitch=0)
pitch directional-off jump: y=67.0 yaw=270.0 pitch=40.0 (expected yaw=270 pitch=40)
post-restart menu slots 13/14: minecraft:spyglass minecraft:clock
```
So resetPitchNormal OFF keeps the arrived pitch 40 on a plain landing, ON
levels it to exactly 0 (yaw kept 33); resetPitchDirectional ON turns to yaw
270 (east) and levels to 0, OFF still turns to 270 but keeps pitch 40 — each
switch gates only its own kind. Restart persistence exact: slots 13/14 read
back `spyglass clock` (normal ON, directional OFF) after relaunching the
same world. All prior legs green same run: travel/colour/obstruction/
arrival-look (SELFTEST=1 inverted FAIL `expected y=64 … got 70.0` EXIT:1)/
velocity/sound/recipes 16/16/loot 16/16/arrow/gui/xp/configvalues/persist.
Exported screenshots read-opened by the agent (arrow-true/gui-back: black
east glyph present; arrow-false/gui-gone: plain top, no glyph — vision
agrees with pixel counts 294/0 and 0/272; hashes in
`../_shared/evidence/elevatorid-pitch10/shots-verdict-49647326638.txt`, PNGs
deleted locally).

SELFTEST=pitch: run 49651287986 (manual-template fallback on the test branch:
the gh-slice template carries only SELFTEST=1, so a pitch inverted step was
added to the workflow on `test/github-actions-elevatorid` only, commit
`37c1bff`; the push triggered the run while the GitHub API was under a
secondary 403 rate limit — sparse backoff, recorded, never treated as a run
failure). Conclusion **success** (default PASS + SELFTEST=1 inverted +
SELFTEST=pitch inverted legs): `FAIL: SELFTEST=pitch: expected pitch=40 after
a plain landing with resetPitchNormal on, observed pitch=0.0` + `EXIT:1`,
naming the observed pitch. Exported screenshots of that run read-opened
(glyph present/absent agrees), hashes in
`../_shared/evidence/elevatorid-pitch10/shots-verdict-49651287986.txt`, PNGs
deleted. Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.12**,
**189,129 B**, sha256 `19ca4ea253f6915cb4e8c79c13a2d1de647c34dceefbbc90b1e381eae44eafdd`,
261 entries, build ×2 byte-identical, check/fits EXIT:0. Changelog 0.2.12:
the resetPitchNormal/resetPitchDirectional config values are encoded as
options-GUI switches (slots 13/14), persisted in the server config, and gate
the landing pitch per elevator kind (plain off keeps the arrived pitch, on
levels it; directional on turns + levels, off turns + keeps) — proven by
exact parsed pitch readbacks and a restart readback in game.

### Coverage (delta from slice 15)

| family | status |
|---|---|
| resetPitchNormal switch | `tested` — off keeps pitch 40 exact, on levels pitch 0 exact (yaw 33 kept), persisted ON across relaunch (slot13 spyglass) |
| resetPitchDirectional switch | `tested` — on turns yaw 270 + levels pitch 0, off turns yaw 270 + keeps pitch 40, persisted OFF across relaunch (slot14 clock) |
| camouflage / mobSpawn | `blocked(...)` stands — next pin (short re-gate quoted in gate log) |
| everything slices 3-15 (43 baseline tests incl. configvalues/persist/facing/XP legs) | `tested` — 44 tests green, hosted PASS full line same run |

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons); reset-camo inert.
4. **Suffocation** corner cases + opaque `stone` template; fall-distance unasserted.
5. **No logger** (no logger in the SDK).

All upstream config values are now encoded (mobSpawn excepted, blocked above):
useXP/XPPointsAmount (slice 11/13), sameColor/range/activationRange/
precisionTarget (slice 15), resetPitchNormal/Directional (this slice).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a
shape override lands: slice-8 camo assertion (stand parsed on stone-camo'd
elevator, ride + sound, screenshot agrees with BE readout, `SELFTEST=camo`
FAIL). If a census route lands: mobSpawn ON/OFF exact `mob_spawned` counts in
a dark Overworld rig. Otherwise: fall-distance reset on arrival (upstream
zeroes it in the teleport; assert parsed fall distance / landing y after a
high ride, `SELFTEST=falldist` inversion naming the observed value).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 17 — fall-distance reset on arrival (0.2.13, 2026-12-16)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes
slice 16's gap 4 remainder (**fall-distance unasserted**); camo and mobSpawn
re-gated short and stand blocked at this pin (below).

**Pin:** `7ec3f5b…` (unchanged), launcher 0.2.110 primary hosted.

### Gate FIRST (measured, logged before any edit)

Logs: `../_shared/evidence/elevatorid-falldist/gate1.log`, `gate2.log`,
`falldist-gate.log`. Licence MIT exit 0; dispatch-gate OURS-on-main Update
route exit 0 as measured; precheck exit 3 = already ported (continue).
Manifest 0.2.12 at `7ec3f5b`, delivered 189,129 B sha `19ca4ea2…` == registry
main head (PR #2395 MERGED; no open elevatorid PR). Author repo
`AdLf0208/elevatormod`. No prior falldist work (resume-check clean).
- **Camouflage stands:** `blocked(trait:BlockPart no shape override at 7ec3f5b)`.
- **mobSpawn stands:** `blocked(no deterministic spawn census route at this pin)`.
- **Fall premise corrected by measurement:** slice 16's "upstream zeroes it"
  is not in the mod code (`TeleportPacket.java:90-91` only zeroes vertical
  velocity) nor in vanilla's teleport path (26.3 `Entity` bytecode: no
  `resetFallDistance` in `teleportSameDimension`/`teleportSetPosition`), and
  the pin's teleport (`commands/mod.rs:1657-1667`) likewise leaves
  `fall_distance` untouched. So a mid-fall sneak ride retained the
  interrupted fall's damage — an upstream defect the port now fixes: the
  ride places the rider exactly on the target top with vertical motion
  stopped, so pre-ride fall damage has no business paying out on that
  landing. Pin surface present: `EntityRef::reset_fall_distance`
  (`mod_api_generated_host.rs:1258`; impl `native_entity_motion.rs:235`).

## Upstream defects fixed

- **Retained fall damage after a mid-fall ride.** Evidence: upstream
  `TeleportPacket.java:90-91` (teleport + vertical zeroed, no fall reset)
  and 26.3 `Entity` bytecode (zero `resetFallDistance` in the teleport
  methods) beside the pin's teleport leaving `fall_distance` as-is. The
  port calls `entity.reset_fall_distance(host)` after every successful
  `teleport_to` (`src/support.rs`, beside the velocity restore). What a
  user notices: sneaking mid-fall into a ride no longer takes the
  interrupted fall's damage on landing at the target (red run below:
  health 20.0 → 14.83 on 0.2.12 bytes at the same seeded trigger).

### What changed

| file | change |
|---|---|
| `src/support.rs` | `entity.reset_fall_distance(host)` after a successful teleport, with the gate cite. `runtime.rs`/`arrival.rs` untouched (no pure rule needed: the SDK offers reset-to-zero only, no fall getter) |
| `tools/e2e.sh` | fall phase after loot: survival, tp to y80 over the main column, sneak pressed mid-fall (poll window y≤72), parsed `ctl status .player.health` before/after; plain-fall-on-stone control proves the readout drops; `SELFTEST=falldist` inversion; PASS line extended |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.13 (verified unused: registry head 0.2.12, no open PR) |

### In game (hosted)

Red first: run 49688791704 (ROUTE_DECISION backend=github kind=full override;
Circle dispatch HTTP 403 recorded in `red-dispatch.log`) — ladder 44 tests
green, e2e FAIL at the fall assert: sneak pressed at y=71.41564586078748,
ride to y=64.0, health 20.0 → **14.833333015441896**, `EXIT:1`.
Green: run 49690855713 **success** (push-triggered on the test branch carrying
an added inverted `SELFTEST=falldist` step, commit `da5c2a9`, test-branch
only; the prepare push's run 49690536479 auto-cancelled by concurrency):
ladder 44 tests fmt/clippy clean; same seeded trigger y=71.41564586078748,
after-ride health **20.0** (before 20.0); plain-fall control health
**10.833333015441896** (readout live); all prior legs green same run.
Inverted: `SELFTEST=falldist` FAIL + `EXIT:1` (`expected 13, observed 20.0`);
template `SELFTEST=1` FAIL at blocked-target (`expected y=64…, got 70.0`).
Exported screenshots read-opened by the agent (arrow-true glyph present,
arrow-false plain, gui-back east glyph, gui-gone plain — vision agrees with
pixel counts 276/135 and 153/270; hashes in
`../_shared/evidence/elevatorid-falldist/shots-49690855713-sha256.txt`, PNGs
deleted locally).

### Coverage (delta from slice 16)

| family | status |
|---|---|
| fall-distance reset on arrival | `tested` — mid-fall sneak ride (trigger y=71.4156…, seeded identical in red/green/falldist legs): health 20.0→20.0 after fix, 20.0→14.83 before; plain-fall control 20.0→10.83; `SELFTEST=falldist` FAIL naming observed 20.0 |
| camouflage / mobSpawn | `blocked(...)` stands — short re-gate quoted in gate log |
| everything slices 3-16 | `tested` — hosted PASS full line same run (44 tests) |

### Ladder (GH-primary)

Hosted red 49688791704 → hosted green 49690855713 (above). Local package
build ×2 byte-identical on final bytes (bare `cargo horizon-mod build`,
`rm -f Cargo.lock` before each; slot runner removed), check/fits EXIT:0.
Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.13**, **189,344 B**, sha256
`be2a1014946db2238504e6f9cd84567a3600a9c5a609dad5761a828de69b3770`, 261 entries,
version-inside 0.2.13. Changelog 0.2.13: a ride now resets the rider's fall
distance on arrival, so a sneak ride triggered mid-fall no longer lands with
the interrupted fall's damage (upstream keeps it — recorded defect fix) —
proven in game (health 20.0 unchanged across a seeded mid-fall ride, plain
fall control damaged, inverted leg fails naming the observed health).

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons); reset-camo inert.
4. **Suffocation** corner cases + opaque `stone` template (`noOcclusion` not expressed).
5. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a
shape override lands: slice-8 camo assertion (stand parsed on stone-camo'd
elevator, ride + sound, screenshot agrees with BE readout, `SELFTEST=camo`
FAIL). If a census route lands: mobSpawn ON/OFF exact `mob_spawned` counts in
a dark Overworld rig. Otherwise: suffocation corner-case differential —
glass/leaves cell above a target (pure shape rule vs `isSuffocating`
semantics; assert skip/ride per shape with parsed landing y,
`SELFTEST=suff` inversion naming observed y).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 18 — suffocation corner-case differential (evidence-only, 0.2.13 kept, 2026-12-16)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes
slice 17's gap 4 remainder (**suffocation corner cases**). Camo/mobSpawn
short re-gate quoted only: `blocked(trait:BlockPart no shape override at 7ec3f5b)`
/ `blocked(no deterministic spawn census route at this pin)` — stand.

**Pin:** `7ec3f5b…` (unchanged). **Evidence-only:** no `src/` change, no bump —
the package stays **0.2.13, 189,344 B, sha256
`be2a1014946db2238504e6f9cd84567a3600a9c5a609dad5761a828de69b3770`** (rebuilt
×2 locally byte-identical after the harness edit; PR #2453 for 0.2.13 is OPEN,
nothing published by this slice).

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-suff/gate1.log`. Licence MIT exit 0;
dispatch-gate OURS-on-main Update exit 0; manifest/package re-measured above;
merge state: PR #2453 OPEN (`Update elevatorid 0.2.13`), main entry head
still 0.2.12.
- **Upstream semantics:** skip a target whose above-cell suffocates
  (`ElevatorHandler.java:61`, `TeleportPacket.java:133-134` `isValidPos =
  !above.isSuffocating(...)`); a suffocating cell above the origin aborts the
  whole attempt (`ElevatorHandler.java:81-83`).
- **Vanilla predicate (26.3 bytecode):** `isSuffocating` =
  in `CAUSES_SUFFOCATION` tag (#blocks_motion: 340-entry
  blocks_motion_no_leaves incl. glass/stairs/slabs/stone, plus #leaves) AND
  collision shape covers the whole cube volume (`Block$1.load`: NOT_SAME join
  of `Shapes.block()` vs shape is empty — union coverage, not bounds).
- **Port predicate** (`src/support.rs:422-443`): suffocating iff any single
  collision box covers the whole cell. Predictions recorded in the gate log
  before running: glass/leaves cover → skip (y=70); stairs/slab/air do not →
  ride (y=67); stone above origin aborts (stay), air lets it ride.

### In game (hosted run 49698162592, backend=github; ROUTE_DECISION said circle, ledger 28315/30000)

All predictions held on the 0.2.13 bytes — no defect, no fix, no bump:
```
suff glass:  block67=minecraft:glass jump y=70.0 (expected 70)
suff leaves: block67=minecraft:oak_leaves[distance=7,persistent=false,waterlogged=false] jump y=70.0 (expected 70)
suff stairs: block67=minecraft:oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=false] jump y=67.0 (expected 67)
suff slab:   block67=minecraft:oak_slab[type=bottom,waterlogged=false] jump y=67.0 (expected 67)
suff air:    block67=minecraft:air jump y=67.0 (expected 67)
suff origin-abort stone above 63: y=65.0 (expected 65)
suff origin control air above 63: y=67.0 (expected 67)
```
Fall-distance leg green same run (trigger y=71.41564586078748, health
20.0→20.0, plain-fall control 10.83). Inverted: `SELFTEST=suff` FAIL +
`EXIT:1` (`suff glass: expected y=67, got 70.0`); template `SELFTEST=1` FAIL
as required. Ladder 44 tests, fmt/clippy clean. Exported screenshots
read-opened (glyph present/absent agrees with pixel counts; hashes in
`../_shared/evidence/elevatorid-suff/shots-49698162592-sha256.txt`, PNGs
deleted). RUN note: prepare push run 49698069274 auto-cancelled by
concurrency when the suff-step push (41f626b, test branch only) landed.

### Coverage (delta from slice 17)

| family | status |
|---|---|
| suffocation shapes above target (glass/leaves skip; stairs/slab/air ride) | `tested` — parsed landing y exact per shape above, hosted run 49698162592; `SELFTEST=suff` fails naming observed y=70.0 |
| suffocation above origin (abort vs ride differential) | `tested` — stone-above-origin stays y=65.0, air control rides y=67.0, same run |
| camouflage / mobSpawn | `blocked(...)` stands — short re-gate quoted in gate log |
| everything slices 3-17 | `tested` — hosted PASS full line same run (44 tests) |

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons); reset-camo inert.
4. **Opaque `stone` template** (`noOcclusion` not expressed); suffocation union-coverage vs single-box corner remains theoretical only — every vanilla shape tested agrees (gate log).
5. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a
shape override lands: slice-8 camo assertion (stand parsed on stone-camo'd
elevator, ride + sound, screenshot agrees with BE readout, `SELFTEST=camo`
FAIL). If a census route lands: mobSpawn ON/OFF exact `mob_spawned` counts in
a dark Overworld rig. Otherwise: GUI fidelity remainder — upstream's absolute
facing buttons are already slots; encode the remaining upstream GUI widget
difference that is expressible (reset-camo stays inert while camo blocked) or
close the opaque-template gap if a `noOcclusion` content switch lands
(parsed light/shape readout per template, `SELFTEST=template` inversion).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review,rust-port

---

## Slice 19 — noOcclusion expressed (0.2.14, 2026-12-18)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 18's
gap 4 remainder (**opaque `stone` template; `noOcclusion` not expressed**); camo and
mobSpawn re-gated short and stand blocked at this pin (below).

**Pin:** `7ec3f5b…` (unchanged), launcher 0.2.110 primary hosted.

### Gate FIRST (measured, logged before any edit)

Logs: `../_shared/evidence/elevatorid-occlusion/gate1.log`, `gate2.log`. Licence MIT
exit 0; dispatch-gate OURS-on-main Update exit 0; registry main head **0.2.13**
(PR #2453 MERGED 2026-12-16T02:32Z; no open elevatorid PR) → next version 0.2.14
unused; manifest 0.2.13; delivered 189,344 B sha `be2a1014…` re-measured.
- **Jar (fresh):** `ElevatorBlockBase.class` constant pool carries `noOcclusion`
  (strings read of the carried jar; no decompiling) beside `useShapeForLightOcclusion`/
  `getOcclusionShape` → upstream's block is noOcclusion.
- **Camouflage stands:** `blocked(trait:BlockPart no shape override at 7ec3f5b)` —
  `trait:BlockPart` 85 methods, shape/collision-named only `item_after_vertical_collision`,
  `rail_valid_shape`, `update_shape` (a state choice); `block_render_visibility`'s own doc
  says "light, collision and the server are untouched"; `BlockProperties` has no
  shape/collision field.
- **mobSpawn stands:** `blocked(no deterministic spawn census route at this pin)` — 21
  spawn-named hooks exist (`mob_spawned`, `mob_spawn_placement_check`, …) but the End
  scene has no natural attempts and summon bypasses the rule.
- **noOcclusion is expressible at 7ec3f5b:** `type:BlockProperties.occludes` ("`false`:
  the block occludes nothing, so its neighbours' faces are drawn and light passes it
  (`BlockBehaviour.Properties.noOcclusion`)"), mapped in the pin's `mod_content.rs`
  (`occludes == Some(false)` → `can_occlude=false`, `solid_render=false`, non-solid
  dampening) and honoured by `light.rs` (`!can_occlude` skips shape occlusion). The 16
  port block declarations carried 0 of 16.

### What changed

| file | change |
|---|---|
| `data/elevatorid/horizon/block/elevator_*.json` (16) | `properties.occludes: false` (upstream `noOcclusion`) |
| `README.md` | the "not `noOcclusion`" sentence replaced by the declared occlusion; the stale "not do yet" list (options screen, arrow state, XP, teleport sound, `serverconfig`) corrected to what 0.2.6–0.2.12 ported; test count 15 → 44 |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.14 (verified unused: main head 0.2.13, no open PR) |
| `tools/e2e.sh` | template-fidelity phase (sealed stone corridor + glowstone; `ctl light` at/beyond the elevator cell, stone differential, `SELFTEST=template` inversion) and the `(selftest, must fail)` marker on the blocked-target `SELFTEST=1` failure so the hosted inverted-leg contract accepts it |

`src/` untouched (runtime `ee6aa4ed…`, support `53255644…`, arrival `7f5712c8…`,
lib `cdfa3796…`; each inside the delivered package equal to the tree).

### TDD (red first, hosted)

No Rust rule exists for a content-declaration property, so the family's fail-capable
test is the in-game assertion (parity rule): the harness phase was pushed alone and ran
against the old package first.
- RED run 50197596877 (backend=groundbox): ladder success; e2e FAIL
  `template elevator: light at the elevator=0 beyond=0 (expected e and d)` →
  `FAIL: light inside the elevator cell: expected e (14), got 0` EXIT:1.
- Candidate runs 50199595474 and 50240771568: ladder success; e2e FAIL on the
  documented velocity-band flake (`rest x=0.6124199638633859` / `0.6161124625035239`
  not in `[0.62,0.95]`) EXIT:1 before the template phase → re-run, assertion untouched.
- Queued run 50203568383 sat `queued` on the saturated Sengi pool for 4 h (Sengi 8/8,
  GitHub-hosted under its 20-job limit) → cancelled and re-routed to GitHub-hosted.
- Run 50234695211 (github): default leg PASS incl. `template elevator: light at the
  elevator=e beyond=d` and `template stone differential: … 0 and 0`; job failed only
  because the `SELFTEST=1` inversion's FAIL line lacked the workflow's
  `(selftest, must fail)` marker → harness marker added (tools/e2e.sh is not packed).
- GREEN run 50236579151 (ROUTE_DECISION backend=github kind=full override=--backend):
  ladder 44 tests green (0 warnings, fmt clean); default e2e **PASS + EXIT:0**;
  `SELFTEST=1` inverted **FAIL + EXIT:1**
  (`expected y=64 (skipping the blocked 66), got 70.0 (selftest, must fail)`).
- Inverted `SELFTEST=template` run 50238421757 (success): **FAIL + EXIT:1**
  (`SELFTEST=template: expected the opaque-template read 0/0, observed at=e beyond=d (selftest: must fail)`).

### Package (hosted, x2 byte-identical)

README drift found by `verify-sdk-package.py` (`differs: README.md`): `gh-slice.sh prepare`
does not carry README.md, so the branch's old README was packed. README committed to the
test branch (22ab980, then 160f6b6 for the truth pass) and the pipeline re-run; final
run 50243884716: ladder 44 tests, 0 warnings, fmt clean; default PASS + EXIT:0;
`SELFTEST=1` FAIL + EXIT:1; template `e`/`d` + stone `0/0`.
Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.14**, **189,605 B**, sha256
`e336666b875bf94e9c61c983ab287d3f543c25822632bf9fa786586cda29126d`, 261 entries, no
`Cargo.lock`; `BUILD_CMP=identical`; check `EXIT:0` (`elevatorid 0.2.14 (native-mod,
native-1/7ec3f5b…/e59da90…, for 26.3)`), fits `7ec3f5b made for` `EXIT:0`;
`verify-sdk-package.py elevatorid`: 1/1, every packed file the tree's bytes.

Visual: screenshots read-open 4 frame(s), sha256 8855d716…(arrow-true), 1296b80e…(arrow-false), 1373eeb5…(gui-back), 35c0c3b7…(gui-gone), verdict recorded (vision agrees with parsed counts), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend); single backend: no other backend ran (a Sengi dispatch queued 4 h on the saturated pool, run 50203568383, was cancelled before it started)

### Coverage (delta from slice 18)

| family | status |
|---|---|
| `noOcclusion` / light dampening of the 16 blocks | `tested` — `occludes: false` declared; parsed `ctl light`: elevator cell 14 (`e`), beyond 13 (`d`), stone differential 0/0; `SELFTEST=template` fails naming observed |
| camouflage / mobSpawn | `blocked(...)` stands — short re-gate quoted in gate logs |
| everything slices 3-18 | `tested` — hosted PASS full line same run |

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons); reset-camo inert.
4. **Suffocation** corner cases (union-coverage vs single-box theoretical only).
5. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a shape
override lands: slice-8 camo assertion (stand parsed on stone-camo'd elevator, ride +
sound, screenshot agrees with BE readout, `SELFTEST=camo` FAIL). If a census route
lands: mobSpawn ON/OFF exact `mob_spawned` counts in a dark Overworld rig. Otherwise:
suffocation union-coverage differential (a multi-box cell whose union covers the cube,
assert skip with parsed landing y, `SELFTEST=suff` inversion naming observed y).

Skills: superpowers/using-superpowers,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 20 — suffocation is each block's own registered rule (0.2.15, 2026-12-18)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 18's gap 4
remainder (suffocation semantics), closes the union-coverage question by measurement, and
re-gates camo/mobSpawn (both stand blocked at this pin, below).

**Pin:** `7ec3f5b…`, launcher 0.2.110, hosted pipeline (GitHub Actions).

### Gate FIRST (measured, logged before any edit)

Logs: `../_shared/evidence/elevatorid-suff-union/gate-camo-mobspawn.log`, `scan.log`,
`scan-rerun.log`. Licence MIT exit 0; dispatch-gate OURS-on-main Update exit 0; registry main
head **0.2.14** (no open elevatorid PR) -> next version 0.2.15 unused; manifest 0.2.14; delivered
189,605 B sha `e336666b…` re-measured. One-writer: no elevatorid lease/process of another live
session; a predecessor's partial work (gate log, scan, red tests) was adopted finish-only after
re-verification.
- **Camouflage stands:** `blocked(trait:BlockPart no shape override at 7ec3f5b)` — BlockPart's
  85 methods name only `item_after_vertical_collision`, `rail_valid_shape` and `update_shape`
  (a state choice returning `Option<BlockState>`); none supplies or overrides a block's
  collision boxes.
- **mobSpawn stands:** `blocked(no deterministic spawn census route at this pin)` — 21
  spawn-named hooks exist (`mob_spawned` listen, `mob_spawn_placement_check` force) but
  natural rolls are stochastic, the End scene has no natural attempts and summon bypasses
  placement.
- **Suffocation defect (the real family):** the port asked only "does one collision box cover
  the cell", but the game's `isSuffocating` is each block's **own registered predicate**
  (`horizon-client/src/mobs/suffocation.rs::bind`, a port of `Blocks`' registrations):
  `farmland`/`dirt_path`/`mud`/`soul_sand` always; `piston`/`sticky_piston` iff retracted;
  `mangrove_roots`/`moving_piston` never; glass, tinted and stained glass, copper grates and
  `*_leaves` never; shulker boxes iff closed; every other block iff in
  `#minecraft:causes_suffocation` **and** its collision shape equals the cube
  (`horizon-world/src/suffocation.rs`, XOR join). The old port skipped on glass (the game
  rides) and rode past farmland (the game skips) — a behaviour difference, not a corner case.
- **Union question closed by measurement:** the whole 26.3 collision export scanned
  (30,157 non-empty states; the pin's greedy decomposition re-implemented and checked against
  `horizon-core/src/geometry/shape.rs:1077`): 3,348 covering states, **0 multi-box shapes
  whose union covers the cell**, **0 states where any-box-covers differs from union-covers**.
  The 5,566 uncached (dynamic) states are 298 ids of thin/contextual shapes (signs, banners,
  vines, rails, buttons, plates, fence gates, walls, plants, fluids); none tiles the cube. The
  union case is therefore provable by unit test only; the in-game differentials are the
  per-block rules.

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `SuffocationRule` enum, `suffocation_rule` (the pin's bind table), `covers_the_cell` (union coverage by coordinate compression), `suffocates` (the rule applied); 7 new tests, written red first. `runtime.rs` untouched |
| `src/support.rs` | `Column::suffocating` reads the block id, `#minecraft:causes_suffocation` membership (`Host::block_in_tag`), the `extended` state and the collision boxes, then asks `suffocates` |
| `tools/e2e.sh` | suff phase re-stated to the real rules: farmland always skips, glass/leaves/chorus_flower/stairs/slab/air ride, stone the tagged covering skip; origin abort/control kept; `SELFTEST=suff` inverts farmland |
| `README.md`, `horizon-mod.toml` | suffocation description and the manifest's stale "not ported" list corrected |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.15 (verified unused: main head 0.2.14, no open PR) |

### TDD (red first, hosted)

RED run 50299430726 (workflow_dispatch, GitHub-hosted, branch commit `fbb28252`): ladder unit
**44 passed / 7 failed** — exactly the new tests
(`a_full_box_covers_the_cell_and_a_slab_does_not`,
`two_halves_cover_the_cell_even_though_neither_half_does`,
`boxes_with_a_corner_gap_do_not_cover_the_cell`,
`glass_and_leaves_never_suffocate_however_full`,
`farmland_suffocates_although_its_shape_is_short`,
`a_tagged_covering_block_suffocates_and_an_untagged_one_does_not`,
`an_extended_piston_does_not_suffocate`) panicking on the `todo!()` bodies at
`arrival.rs:548/560`; e2e job skipped by the `needs: ladder` gate, `EXIT:101`. (A predecessor's
Sengi dispatch of the same red commit, run 50274852923, sat queued on the saturated pool and
was cancelled unstarted; the GitHub re-dispatch is the recorded red.)

### In game (hosted)

GREEN run 50301157584 (push, GitHub-hosted): ladder **51 tests, 0 warnings, fmt clean**;
default e2e **PASS + EXIT:0** with the suff lines `farmland … y=70.0 (expected skip)`,
`stone … y=70.0 (expected skip)`, `glass … y=67.0 (expected ride)`,
`leaves … y=67.0 (expected ride)`, `chorus_flower: block67=minecraft:air … y=67.0 (expected ride)`,
`stairs … y=67.0 (expected ride)`, `slab … y=67.0 (expected ride)`, `air … y=67.0 (expected ride)`,
origin-abort `y=65.0 (expected 65)` and origin control air `y=67.0 (expected 67)`; the generic
inverted leg FAILed as required: `expected y=64 (skipping the blocked 66), got 70.0
(selftest, must fail)` + `EXIT:1`. The chorus_flower block did not survive placement (reads
air), so that case is an air read, not an untagged-covering proof (unit-tested only).
`SELFTEST=suff` run 50304083844 (workflow_dispatch, `selftest_name=suff`): inverted leg
FAILed as required: `FAIL: suff farmland: expected a ride above the 66 target, got y=70.0
(selftest: must fail)` + `EXIT:1`. Final README-synced run 50307583858: ladder 51 tests,
e2e success, package redeployed.

Visual: screenshots read-open 4 frame(s), sha256 4aec671a…(arrow-true), 02b33658…(arrow-false), 51ac225b…(gui-arrow-back), 70569968…(gui-arrow-gone), verdict recorded (gui pair agrees with parsed counts; world-arrow pair consistent but not a confident glyph read), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full override=--backend for the red run; green runs push-triggered on ubuntu-24.04); single backend: no other backend ran (the predecessor's Sengi dispatch of the red commit was cancelled unstarted)

### Coverage (delta from slice 19)

| family | status |
|---|---|
| per-block suffocation rules | `tested` — farmland skips (Always) and glass/leaves ride (Never) in game, the two directions the old port got wrong; stone skips (tagged covering), stairs/slab/air ride; origin abort/control exact. Piston (`NotExtendedPiston`) and shulker (`ClosedShulker`) rules unit-tested |
| union coverage (multi-box) | `tested` (unit: two halves cover, corner gap does not) + closed by measurement: 0 multi-box covering states over the whole 26.3 table, any-box == union on all 30,157 non-empty states |
| camouflage / mobSpawn | `blocked(...)` stands — short re-gate quoted in the gate log |
| everything slices 3-19 | `tested` — hosted PASS full line same run (51 tests) |

### Ladder (GH-primary)

Hosted red 50299430726 -> hosted green 50301157584 -> `SELFTEST=suff` 50304083844 -> final
README-synced 50307583858 (README committed to the test branch via the contents API after the
known `prepare` README exclusion; package redeployed). The first green attempt 50300446202
failed on one fmt diff in `support.rs` (fixed, re-pushed).

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.15**, **192,166 B**,
sha256 `055cee2485eb748ddcf74be3c4e05d273d5fbc07e84be2b488cb2f8d2e3758ad`, 261 entries,
`BUILD_CMP=identical` (two builds), check `EXIT:0`, fits `7ec3f5b made for` `EXIT:0`,
`verify-sdk-package.py` 1/1. Changelog 0.2.15: the cell above an elevator now suffocates by the
same rule the game registers for that block (glass and leaves never, farmland always, a piston
only retracted, a shulker box taken as closed, otherwise the causes_suffocation tag and the
union of the collision shape covering the cell) instead of a bare full-shape test.

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **Shulker-open detection** — a shulker box read from the column is taken as closed, as the
   pin's own `state_suffocating` does; an open one would need a world query.
4. **GUI fidelity remainder** — chest-menu encoding (vs upstream checkboxes/buttons); reset-camo inert.
5. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a shape override
lands: slice-8 camo assertion (stand parsed on stone-camo'd elevator, ride + sound, screenshot
agrees with BE readout, `SELFTEST=camo` FAIL). If a census route lands: mobSpawn ON/OFF exact
`mob_spawned` counts in a dark Overworld rig. Otherwise: GUI fidelity remainder — encode the
options menu as upstream's own widget set (absolute facing buttons already slots; the chest
menu vs checkboxes/buttons difference) and assert each parsed state transition plus a
screenshot of the open screen, `SELFTEST=gui` FAIL naming the observed item.

Skills: superpowers/using-superpowers,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 21 — GUI widget visibility + camo/mobSpawn/widget-set re-gates (0.2.16, 2026-12-18)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 20's
`## Next slice`: re-gate camo + mobSpawn at the pin (both stand), then the GUI fidelity
remainder. The widget-set encoding itself is `blocked(...)` at this pin (below); what is
expressible and proven here is upstream's widget **visibility** rule and the remaining
parsed GUI transitions through real clicks.

**Pin:** `7ec3f5b…` (unchanged since slice 7), launcher 0.2.110, hosted pipeline.

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-guiwidgets/gate.log`. Licence MIT exit 0; dispatch-gate
OURS-on-main Update exit 0; registry main head **0.2.14**, PR #2928 OPEN for 0.2.15
(mergeable CONFLICTING) -> next version 0.2.16 unused; manifest 0.2.15 at the gate; delivered
192,166 B sha `055cee24…` re-measured.

- **Camouflage stands:** `blocked(trait:BlockPart no shape override at 7ec3f5b)` — 85
  BlockPart methods, shape/collision-named only `item_after_vertical_collision`,
  `rail_valid_shape`, `update_shape` (a state choice); `block_render_visibility` says
  "light, collision and the server are untouched"; `BlockProperties` has no shape field.
- **mobSpawn stands:** `blocked(no deterministic spawn census route at this pin)` — the
  spawn-named surface is listen/force checks (`mob_spawned`,
  `mob_spawn_placement_check`, `mob_spawn_position_check`, `potential_spawns`, …), no
  on-demand attempt at a chosen cell; natural rolls are stochastic, the End scene has no
  natural attempts, summon bypasses placement.
- **Widget set blocked:** `blocked(widget set: menu_button needs a mod block entity; the
  mod-menu screen hooks are BE-gated; BE-backed content blocks lose collision at 7ec3f5b
  [slice 8])` — a mod container button reaches a mod only through
  `mod_menu_button` (needs `BlockEntity::Mod` at the menu pos, `shared.rs:3387-3406`;
  `mod_menu_at` reads the block's mod container, `:3252-3256`; `lan_stations.rs:941-967`),
  and the part `screen`/`screen_draw`/`screen_click` hooks are asked only for a mod menu
  opened by a BE-backed block (`book_screen/open.rs:37-49,88-99`). The elevator has no BE,
  and slice 8 measured BE-backed content blocks as collisionless at this pin.
- Upstream widget set re-cited (clone `129614f8`, `ElevatorScreen.java:49-82`): directional
  checkbox always, hide-arrow checkbox + four absolute facing buttons only while
  directional, reset-camo button always (active iff camouflaged).

### What changed

| file | change |
|---|---|
| `src/arrival.rs` | `gui_slot_visible` (hide-arrow + facing widgets only while directional; directional + reset always) + 1 test. `runtime.rs` untouched (`ee6aa4ed…`) |
| `src/support.rs` | `gui_items` leaves a hidden widget's slot empty |
| `tools/e2e.sh` | GUI phase: directional toggle through a real click -> slots 1-5 empty, hidden-widget clicks inert, toggle back -> shown; south facing slot; inert reset-camo slot; screenshot of the open screen; `SELFTEST=gui` now inverts the visibility assertion and names the observed state + slot item |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.16 (verified unused: main head 0.2.14, 0.2.15 carried by open PR #2928) |
| `README.md` | test count 51 -> 52, the widget-visibility sentence |

### TDD (red first, hosted)

RED run 50386845295 (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`):
fmt `EXIT:0`; ladder unit **51 passed / 1 failed** — exactly
`arrival::tests::the_hide_arrow_and_facing_widgets_show_only_on_a_directional_elevator`
panicking on the `todo!()` (`arrival.rs:383`); e2e skipped by the `needs: ladder` gate,
`EXIT:101`.

### In game (hosted run 50399385886)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`; ladder **52 tests**,
0 warnings, fmt clean; package built twice byte-identical; check/fits `EXIT:0`; default
e2e **PASS + `EXIT:0`**; `SELFTEST=gui` inverted leg **FAIL + `EXIT:1`**.

The new phase's parsed lines from the PASS run (mirrored `github-actions-probes/elevatorid/run-50399385886/`):

```
after the directional-off click: elevatorid:elevator_white[directional=false,facing=east,show_arrow=true]
plain menu slot1..5: none (five lines)
after clicking the hidden widgets: elevatorid:elevator_white[directional=false,facing=east,show_arrow=true]
after the south facing click: elevatorid:elevator_white[directional=true,facing=south,show_arrow=true]
after the reset-camo click: elevatorid:elevator_white[directional=true,facing=south,show_arrow=true]
```

Inverted leg (same run): `FAIL: SELFTEST=gui: expected directional=true with the
hide-arrow widget shown after the toggle click, observed
elevatorid:elevator_white[directional=false,facing=east,show_arrow=true] slot1=none
(selftest: must fail)` + `EXIT:1`. The standing `SELFTEST=1` (blocked target) leg is
unchanged and was not part of this dispatch's input (a family inversion per run); it was
proven green-inverted in slices 7-20.

Honest attempt record (all re-runs with assertions untouched except my own harness bug):
50387852521 and 50389622002 failed the documented velocity-band flake
(`rest x=0.6057` / `0.6161` vs `[0.62,0.95]`); 50390812775 the arrow pixel-count boundary
(false 135 vs threshold 135 from true 271); 50392550068 my new phase clicked menu indices
instead of screen slot ids (300+) and did not toggle; 50394645692 a raw local `tools/e2e.sh`
push reverted the hosted path adaptation (`craft_check.py` not found); 50395957334 reached
the gui inversion but its FAIL lacked the workflow's `(selftest: must fail)` marker. Fixed in
the harness only; no assertion of an earlier family was weakened.

### Coverage (delta from slice 20)

| family | status |
|---|---|
| widget visibility (hide-arrow + facing only while directional) | `tested` — a real slot-300 click clears directional, slots 1-5 parse `none`, a second click restores them all |
| directional toggle transition | `tested` — parsed `directional=false` then `true`, the widget set following |
| hidden-widget clicks | `tested inert` — clicks on 301/302 leave the state string unchanged |
| facing south slot | `tested` — parsed `facing=south` |
| reset-camo slot | `tested inert` — parsed state unchanged |
| the widget set itself (upstream checkboxes/buttons) | `blocked(widget set: menu_button needs a mod block entity; mod-menu screen hooks BE-gated; BE blocks lose collision at 7ec3f5b)` |
| camouflage / mobSpawn | `blocked(...)` stands — re-gated in the gate log |
| everything slices 3-20 | `tested` — hosted PASS full line (same run) |

### Ladder (GH-primary)

Hosted red (above) -> hosted green 50399385886: ladder 52 tests, package x2 identical,
check/fits EXIT:0, e2e PASS + `SELFTEST=gui` inverted FAIL as required. Two queued
dispatches were cancelled unstarted (run 50368361990 sat 2 h on the saturated Sengi pool;
the helper's GitHub path then re-resolved a completed run id, so the runs above were
dispatched with `gh workflow run` on the same branch after the helper printed its
`ROUTE_DECISION`).

Artifact: `ports/elevatorid/elevatorid.hmod`, **0.2.16**, **192,565 B**, sha256
`33310ad6724790fc355c16187a7974f76c2ce3eed12c6f8491434a00aa99ef11`, 261 entries,
`BUILD_CMP=identical` (two builds), check `EXIT:0`, fits `EXIT:0`, deployed by
`gh-slice.sh mirror` from `hmod-package-50399385886`. Changelog 0.2.16: the options
menu now follows upstream's widget visibility — the hide-arrow checkbox and the four
facing buttons exist only while the elevator is directional (their slots are empty
otherwise) — proven in game by real clicks and parsed state transitions, with the
inverted leg failing on the observed state.

Visual: screenshots read-open 5 frame(s), sha256 8b25b01f…(arrow-true), 77d8614e…(arrow-false), 5c82e4f5…(gui-arrow-gone), 26f22bde…(gui-arrow-back), a701fdaf…(gui-open), verdict recorded (all five agree with the parsed assertions; the open screen matches the parsed menu slot for slot), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried (a Sengi-routed dispatch, run 50368361990, was cancelled unstarted while queued on the saturated pool)

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **The options widget set** — `blocked(widget set: menu_button needs a mod block entity; BE-backed blocks lose collision at 7ec3f5b)`; the chest-menu encoding remains.
4. **Reset-camo widget** stays inert while camouflage is blocked.
5. **No logger** (no logger in the SDK).

### Next slice

**Block placement state (`facing` from the player's look).** Gap line: not a listed gap
yet, found while re-citing upstream `ElevatorBlockBase.java` in this slice's gate:
upstream is a `HorizontalDirectionalBlock`, so a placed elevator faces the opposite of
the player's horizontal look, while this port's 16 declarations only ever default
`facing=north` (no `state_for_placement` hook is implemented; the pin has the
`StateForPlacement` hook). Fits the `logic` tier (placement callback, no renderer).
Concrete assertion: place an elevator while looking east, read the placed state back
(`ctl block` -> `facing=…` = the expected opposite), repeat per look direction, and
`SELFTEST=placement` inverts the expected facing and must FAIL naming the observed one.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 22 — placement-facing premise checked: not a gap (0.2.16 kept, 2026-12-19)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. The brief asked for
"block placement state (`facing` from the player's look)" through the pin's
`StateForPlacement` hook, on the premise that upstream's `HorizontalDirectionalBlock`
makes a placed elevator face the opposite of the player's horizontal look. Measured
against the artefact, that premise does not hold, so **nothing was changed**: no `src/`
or `data/` edit, no version bump, and the delivered package stays **0.2.16, 192,565 B,
sha256 `33310ad6724790fc355c16187a7974f76c2ce3eed12c6f8491434a00aa99ef11`**.

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-placement/gate.log`. Licence MIT exit 0;
dispatch-gate OURS-on-main Update exit 0. Registry main head **0.2.14**; open PR
**#2928** `Update elevatorid 0.2.16` (`submit/elevatorid-0.2.15`, mergeable
CONFLICTING); manifest 0.2.16; delivered 192,565 B sha `33310ad6…` re-measured
(261 entries). One writer: no other elevatorid process or lease (`ps`, slot registry).

### The premise, checked against the artefact

- **Upstream does not override placement.** `javap -p` on the carried jar's
  `com/vsngarcia/ElevatorBlockBase.class` and `com/vsngarcia/neoforge/ElevatorBlock.class`:
  **0 occurrences of `getStateForPlacement`** in their member lists. The only reference in
  the clone is the camouflage path (`ElevatorBlockBase.java:86`, the held block's state)
  and a comment in `ElevatorBlockEntityBase.java:97`. The registered default state is
  `facing=north, directional=false, show_arrow=true` (`ElevatorBlockBase.java:53-58`).
- **`HorizontalDirectionalBlock` has no base placement rule.** In Minecraft 1.21.1 its
  members are `codec`, `rotate`, `mirror` (+ the `FACING` field); `getStateForPlacement`
  is inherited from `Block` (javadoc URLs recorded in the gate log). At the pin the
  port_map row says the same: rotate/mirror/`<clinit>` only, "its concrete subclasses
  carrying their own rows" (`tools/port_map/class-batch-005.tsv`), and `placement_class`
  has **no `Class::HorizontalDirectional` arm** (`horizon-world/src/level/place.rs`);
  with no class rule the block keeps its default state (`placement_at` fallback).
- So a placed elevator in upstream keeps `facing=north`, exactly as this port does. The
  `state_for_placement` hook exists at the pin (`hooks/state_for_placement.rs`), but using
  it to turn the block would **add** behaviour the mod does not have (a deviation the
  campaign forbids without an explicit owner ruling).

### Coverage (delta from slice 21)

| family | status |
|---|---|
| block placement state (`facing` from the player's look) | `not-a-gap` — upstream places the registered default `facing=north` (no `getStateForPlacement` override in `ElevatorBlockBase`/`ElevatorBlock`; `HorizontalDirectionalBlock` has no base placement rule). The port matches; not implemented as a deviation. |
| camouflage / mobSpawn / the options widget set | `blocked(...)` unchanged (slice 21 verdicts; not re-gated beyond the standing rows) |
| everything slices 3-21 | `tested` — unchanged 0.2.16 bytes; the last hosted full green is run 50399385886. |

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **The options widget set** — `blocked(widget set: menu_button needs a mod block entity; BE-backed blocks lose collision at 7ec3f5b)`; the chest-menu encoding stands.
4. **Reset-camo widget** stays inert while camouflage is blocked.
5. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a shape override
lands: slice-8 camo assertion (stand parsed on stone-camo'd elevator, ride + sound,
screenshot agrees with BE readout, `SELFTEST=camo` FAIL). If a census route lands:
mobSpawn ON/OFF exact `mob_spawned` counts in a dark Overworld rig. If neither, the
widget-set route is re-checked (a mod-menu surface for a BE-less block) before any other
evidence-only re-proof.

Visual: headless (no e2e leg ran: evidence-only gate slice with no product change, so there is no new in-game behaviour to assert; offscreen is available but no frame would prove anything new and no renderer-dependent claim exists), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only gate slice with no product change; the unchanged 0.2.16 bytes carry hosted green run 50399385886 on test/github-actions-elevatorid)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 23 — camo/mobSpawn/widget-set re-gate at 7ec3f5b (0.2.16 kept, 2026-12-19)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 22's
`## Next slice`: re-gate camouflage and mobSpawn at the pin, and re-check the widget-set
route when neither lands. Both stand `blocked(...)` at `7ec3f5b`, so **nothing changed**:
no `src/`/`data/` edit, no version bump, and the delivered package stays **0.2.16,
192,565 B, sha256 `33310ad6724790fc355c16187a7974f76c2ce3eed12c6f8491434a00aa99ef11`**.

**Pin:** `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged since slice 7; the brief's campaign pin).

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-topup/gate.log`. Licence MIT exit 0; dispatch-gate
OURS-on-main Update exit 0; one writer (no elevatorid process or slot lease of another
session); registry main head **0.2.14**, open PR **#2928** `Update elevatorid 0.2.16`
(`submit/elevatorid-0.2.15`, mergeable CONFLICTING, not merged); manifest **0.2.16**;
delivered **192,565 B** sha `33310ad6…` re-measured (261 entries); manifest pin `7ec3f5b`.

- **Camouflage stands:** `blocked(trait:BlockPart no shape override at 7ec3f5b)`.
  `BlockPart` has 86 `fn` declarations (85 hook methods plus the `#[doc(hidden)]
  block_subscribed`); the shape/collision-named ones are only `update_shape` (a state
  choice returning `Option<BlockState>`), `rail_valid_shape` and
  `item_after_vertical_collision`; `BlockProperties` (`content_declarations.rs:11-45`)
  has no shape/collision field; `block_render_visibility`'s own doc says "light,
  collision and the server are untouched". Slice 8's measured template findings
  (spawner-template elevators are collisionless, explicit shapes do not restore it,
  barrel refused on `facing`) are at this same pin and stand.
- **mobSpawn stands:** `blocked(no deterministic spawn census route at this pin)`.
  `mob_spawned` only listens; `mob_spawn_placement_check`/`mob_spawn_position_check`
  only answer an attempt the game already makes; `LevelRef::spawn_mob`/`spawn_entity`
  bypass placement (direct spawns). Natural rolls are stochastic, the End scene has no
  natural attempts, summon bypasses the rule.
- **Widget set re-checked:** `blocked(widget set: menu_button needs a mod block entity;
  mod-menu screen hooks BE-gated; BE-backed content blocks lose collision at
  7ec3f5b [slice 8])` stands. `mod_menu_at` reads
  `block_entities.mod_container(state)` (`shared.rs:3252-3256`); `mod_menu_button`
  needs `BlockEntity::Mod` at the menu pos (`:3387-3406`); opening a mod menu takes a
  `BlockEntityRef` (`PlayerRef::open_menu`, `mod_api_generated_host.rs:5120`); and a
  blockless menu gets only the layout hook (`book_screen/open.rs:79-100`), not the
  block-gated `screen`/`screen_draw`/`screen_click` ones.

### Coverage (delta from slice 22)

| family | status |
|---|---|
| camouflage | `blocked(trait:BlockPart no shape override at 7ec3f5b)` — re-derived from the pin surface, unchanged |
| mobSpawn | `blocked(no deterministic spawn census route at this pin)` — unchanged |
| the options widget set | `blocked(widget set: menu_button needs a mod block entity; mod-menu screen hooks BE-gated)` — the BE-less route re-checked, unchanged |
| everything slices 3-21 | `tested` — unchanged 0.2.16 bytes; the last hosted full green is run 50399385886 |

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **The options widget set** — `blocked(menu_button needs a mod block entity; BE-backed blocks lose collision)`; the chest-menu encoding stands.
4. **Reset-camo widget** stays inert while camouflage is blocked.
5. **No logger** (no logger in the SDK).

### Next slice

**Re-gate camo + mobSpawn at the next pin.** Gap line: above, gaps 1-2. If a shape override
lands: slice-8 camo assertion (stand parsed on stone-camo'd elevator, ride + sound, screenshot
agrees with BE readout, `SELFTEST=camo` FAIL). If a census route lands: mobSpawn ON/OFF exact
`mob_spawned` counts in a dark Overworld rig. If neither, the widget-set route is re-checked
again (a mod-menu surface for a BE-less block) before any other evidence-only re-proof.

Visual: headless (no e2e leg ran: evidence-only gate slice with no product change, so there is no new in-game behaviour to assert; offscreen is available but no frame would prove anything new and no renderer-dependent claim exists), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only gate slice with no product change; the unchanged 0.2.16 bytes carry hosted green run 50399385886 on test/github-actions-elevatorid)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 24 — top-up re-gate re-dispatched at the unchanged pin (0.2.16 kept, 2026-12-19)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. The top-up brief
(`var/migration/brief-slice-elevatorid-topup.md`, re-issued 05:27 local) repeats slice 23's
task: re-gate camouflage, mobSpawn and the widget-set route. The campaign pin has not moved
since slice 7 (`7ec3f5b46c…` + mixins `e59da909…`), so no pin surface can have changed;
this slice re-measured the state instead of repeating the full derivation. **Nothing
changed:** no `src/`/`data/`/`assets/` edit, no version bump; the delivered package stays
**0.2.16, 192,565 B, sha256
`33310ad6724790fc355c16187a7974f76c2ce3eed12c6f8491434a00aa99ef11`**.

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-topup/gate-redispatch.log` (the full slice-23
derivation is `gate.log` in the same directory). `licence-gate.py` exit 0;
`dispatch-gate.py` exit 0 (OURS on main: an Update). One writer: no elevatorid process or
slot lease of another session. Registry main head **0.2.14**; open PR **#2928**
`Update elevatorid 0.2.16` (`mergedAt` null, mergeable UNKNOWN this check); manifest
**0.2.16** at pin `7ec3f5b…`; delivered **192,565 B** sha `33310ad6…` (261 entries).

- **Camouflage stands `blocked(trait:BlockPart no shape override at 7ec3f5b)`.** Independent
  re-extraction: `trait BlockPart` has **85** hook methods (plus `#[doc(hidden)]
  block_subscribed`); shape/collision-named only `update_shape` (a state choice),
  `item_after_vertical_collision`, `rail_valid_shape`; `BlockProperties`
  (`content_declarations.rs:11-45`) has no shape/collision field;
  `block_render_visibility`'s doc says "light, collision and the server are untouched".
- **mobSpawn stands `blocked(no deterministic spawn census route at this pin)`.**
  `mob_spawned` listens; `mob_spawn_placement_check`/`mob_spawn_position_check` only
  answer an attempt the game already makes; `LevelRef::spawn_mob`/`spawn_entity` are
  direct spawns that bypass placement.
- **Widget set stands `blocked(menu_button needs a mod block entity; mod-menu screen
  hooks BE-gated; BE-backed content blocks lose collision at 7ec3f5b)`.** `mod_menu_at`
  reads the block's mod container (`native_hooks/shared.rs:3252`); `mod_menu_button`
  needs `BlockEntity::Mod` at the menu pos (`:3389`); `PlayerRef::open_menu` takes a
  `BlockEntityRef` (`mod_api_generated_host.rs:5120`); a blockless menu gets only the
  layout hook (`book_screen/open.rs:79`), not the block-gated screen hooks.

### Coverage (delta from slice 23)

| family | status |
|---|---|
| camouflage | `blocked(trait:BlockPart no shape override at 7ec3f5b)` — re-measured, unchanged |
| mobSpawn | `blocked(no deterministic spawn census route at this pin)` — unchanged |
| options widget set | `blocked(...)` above — unchanged |
| everything slices 3-23 | unchanged: the delivered 0.2.16 bytes carry hosted green run 50399385886 |

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **The options widget set** — `blocked(...)` above; the chest-menu encoding stands.
4. **Reset-camo widget** stays inert while camouflage is blocked.
5. **No logger** (no logger in the SDK).

### Next slice

**No further re-gate at this pin.** Gap line: above, gaps 1-2. The three remaining
families are blocked on surfaces that do not exist at `7ec3f5b`, so repeating this brief
cannot change the answer; the next action is pin-driven (a campaign repin, whose repin
audit re-checks these surfaces) or an owner ruling. When a pin advances: if a shape
override lands, the slice-8 camo assertion (stand parsed on stone-camo'd elevator, ride +
sound, screenshot agrees with BE readout, `SELFTEST=camo` FAIL); if a census route lands,
mobSpawn ON/OFF exact `mob_spawned` counts in a dark Overworld rig.

Visual: headless (no e2e leg ran: evidence-only gate slice with no product change, so there is no new in-game behaviour to assert; offscreen would prove nothing new because no renderer-dependent claim exists), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only gate slice with no product change; the unchanged 0.2.16 bytes carry hosted green run 50399385886 on test/github-actions-elevatorid)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 25 — top-up re-gate at the unchanged pin (0.2.16 kept, 2026-12-21)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. The top-up brief
(`var/migration/brief-slice-elevatorid-topup.md`) repeats the re-gate of camouflage, mobSpawn and the
widget-set route. The campaign pin has not moved since slice 7
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`),
so no pin surface can have changed; the state was re-measured, not re-derived from memory.
**Nothing changed:** no `src/`/`data/`/`assets/` edit, no version bump; the delivered package stays
**0.2.16, 192,565 B, sha256
`33310ad6724790fc355c16187a7974f76c2ce3eed12c6f8491434a00aa99ef11`** (261 entries).

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-topup/gate-2026-12-21.log`. `licence-gate.py` exit 0 (MIT);
`dispatch-gate.py` exit 0 (OURS on main: an Update). One writer: no elevatorid process or slot lease
of another session. Registry main head **0.2.16** (PR #2928 `Update elevatorid 0.2.16` merged
2026-12-19T17:49Z; no open elevatorid PR), so the delivered package is the registry head and no next
version is chosen (no product change). Manifest **0.2.16** at pin `7ec3f5b…`; delivered
**192,565 B** sha `33310ad6…` re-measured (261 entries).

- **Camouflage stands `blocked(trait:BlockPart no shape override at 7ec3f5b)`.** Independent
  re-extraction from the generated SDK trait (`mod_api_generated.rs:9500-10517`): **86** `fn`
  declarations (85 hook methods + `#[doc(hidden)] block_subscribed`); shape/collision-named only
  `update_shape` (a state choice returning `Option<BlockState>`), `item_after_vertical_collision`,
  `rail_valid_shape`. `BlockProperties` (`content_declarations.rs:11-45`) has no shape/collision
  field; `block_render_visibility`'s doc says "light, collision and the server are untouched". The
  block declaration's `shapes`/`collision_shapes` exist (`content_declarations.rs:207-216`) but
  slice 8 measured at this same pin that explicit full-cube shapes do not restore collision for a
  BE-backed (spawner-template) block and that the barrel template is refused on `facing`.
- **mobSpawn stands `blocked(no deterministic spawn census route at this pin)`.** `mob_spawned`
  listens; `mob_spawn_placement_check`/`mob_spawn_position_check`/`potential_spawns` only answer an
  attempt the game already makes; `LevelRef::spawn_mob`/`spawn_entity` are direct spawns that bypass
  placement. No on-demand natural spawn attempt at a chosen cell exists.
- **Widget set stands `blocked(menu_button needs a mod block entity; mod-menu screen hooks
  BE-gated; BE-backed content blocks lose collision at 7ec3f5b)`.** `mod_menu_at` reads the
  block's mod container (`native_hooks/shared.rs:3252-3256`); `mod_menu_button` returns early with
  no mod menu at the pos (`:3389-3396`); `PlayerRef::open_menu` takes a `BlockEntityRef`
  (`mod_api_generated_host.rs:5120`); a blockless menu gets only the layout hook
  (`book_screen/open.rs:48-54,89-99`).
- Harness pre-check (owner screenshot ruling): `tools/e2e.sh` already launches `--offscreen` and
  captures `ctl screenshot "$SHOTDIR/…"` in its default leg (`:683,:693,:756,:777,:834`); no edit
  was needed and no in-game leg ran.

### Coverage (delta from slice 24)

| family | status |
|---|---|
| camouflage | `blocked(trait:BlockPart no shape override at 7ec3f5b)` — re-measured, unchanged |
| mobSpawn | `blocked(no deterministic spawn census route at this pin)` — unchanged |
| options widget set | `blocked(...)` above — unchanged |
| everything slices 3-24 | unchanged: the delivered 0.2.16 bytes carry hosted green run 50399385886 |

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **The options widget set** — `blocked(...)` above; the chest-menu encoding stands.
4. **Reset-camo widget** stays inert while camouflage is blocked.
5. **No logger** (no logger in the SDK).

### Next slice

**No further re-gate at this pin.** Gap line: above, gaps 1-2. The next action is pin-driven (a
campaign repin whose audit re-checks these surfaces) or an owner ruling. When a pin advances: if a
shape override lands, the slice-8 camo assertion (stand parsed on stone-camo'd elevator, ride +
sound, screenshot agrees with BE readout, `SELFTEST=camo` FAIL); if a census route lands, mobSpawn
ON/OFF exact `mob_spawned` counts in a dark Overworld rig.

Visual: headless (no e2e leg ran: evidence-only blocked re-gate with no product change at the unchanged pin, so there is no new in-game behaviour to assert and no frame would prove anything new), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only blocked re-gate with no product change; the unchanged 0.2.16 bytes carry hosted green run 50399385886 on test/github-actions-elevatorid)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 26 — top-up re-gate re-dispatched at the unchanged pin (0.2.16 kept, 2026-12-21)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. The top-up brief
(`var/migration/brief-slice-elevatorid-topup.md`) repeats the re-gate of camouflage, mobSpawn and the
widget-set route. The campaign pin has not moved since slice 7
(`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`; the
pin checkout's `HEAD` was re-read this run and is that commit, clean), so no pin surface can have
changed; the state was re-measured this run, not repeated from memory. **Nothing changed:** no
`src/`/`data/`/`assets/` edit, no version bump; the delivered package stays **0.2.16, 192,565 B,
sha256 `33310ad6724790fc355c16187a7974f76c2ce3eed12c6f8491434a00aa99ef11`** (261 entries).

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-topup/gate-2026-12-21-redispatch.log`. `licence-gate.py`
exit 0 (MIT); `dispatch-gate.py` exit 0 (OURS on main: an Update). One writer: no elevatorid
process or slot lease of another session. Registry main head **0.2.16** (the entry's newest record;
no open elevatorid PR), so the delivered package is the registry head and no next version is chosen
(no product change). Manifest **0.2.16** at pin `7ec3f5b…`; delivered **192,565 B** sha
`33310ad6…` re-measured (261 entries); the carried jar census is 204 files (26 class, 120 json,
1 ogg, 19 png, 1 toml).

- **Camouflage stands `blocked(trait:BlockPart no shape override at 7ec3f5b)`.** Independent
  re-extraction from the generated SDK trait (`mod_api_generated.rs:9500-10517`): **86** `fn`
  declarations (85 hook methods + `#[doc(hidden)] block_subscribed`); shape/collision-named only
  `update_shape` (a state choice returning `Option<BlockState>`), `item_after_vertical_collision`,
  `rail_valid_shape`. `BlockProperties` (`content_declarations.rs`) carries no shape/collision
  field; `block_render_visibility`'s own doc says "light, collision and the server are untouched".
  Slice 8's measured template findings (spawner-template elevators are collisionless, explicit
  full-cube shapes do not restore it, barrel refused on `facing`) are at this same pin and stand.
- **mobSpawn stands `blocked(no deterministic spawn census route at this pin)`.** `mob_spawned`
  listens; `mob_spawn_placement_check`/`mob_spawn_position_check`/`potential_spawns` only answer an
  attempt the game already makes; `LevelRef::spawn_mob`/`spawn_entity` are direct spawns that bypass
  placement. No on-demand natural spawn attempt at a chosen cell exists.
- **Widget set stands `blocked(menu_button needs a mod block entity; mod-menu screen hooks
  BE-gated; BE-backed content blocks lose collision at 7ec3f5b)`.** `mod_menu_at` reads the
  block's mod container (`native_hooks/shared.rs:3252-3256`); `mod_menu_button` returns early when
  no mod menu is at the pos (`:3389-3396`); `PlayerRef::open_menu` takes a `BlockEntityRef`
  (`mod_api_generated_host.rs:5120`); `BlockPart` itself has no screen/menu hooks.
- Harness pre-check (owner screenshot ruling): `tools/e2e.sh` already launches `--offscreen`
  (`:166`) and captures `ctl screenshot "$SHOTDIR/…"` in its default leg (`:683`, `:693`, `:756`,
  `:777`, `:834`; `SHOTDIR` at `:657`); `bash -n` clean. No edit was needed and no in-game leg ran.

### Coverage (delta from slice 25)

| family | status |
|---|---|
| camouflage | `blocked(trait:BlockPart no shape override at 7ec3f5b)` — re-measured, unchanged |
| mobSpawn | `blocked(no deterministic spawn census route at this pin)` — unchanged |
| options widget set | `blocked(...)` above — unchanged |
| everything slices 3-25 | unchanged: the delivered 0.2.16 bytes carry hosted green run 50399385886 |

### Gaps left after this slice

1. **Camouflage** — `blocked(trait:BlockPart no shape override at 7ec3f5b)`; next pin.
2. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`; next pin.
3. **The options widget set** — `blocked(...)` above; the chest-menu encoding stands.
4. **Reset-camo widget** stays inert while camouflage is blocked.
5. **No logger** (no logger in the SDK).

### Next slice

**No further re-gate at this pin.** Gap line: above, gaps 1-2. The next action is pin-driven (a
campaign repin whose audit re-checks these surfaces) or an owner ruling. When a pin advances: if a
shape override lands, the slice-8 camo assertion runs (stand parsed on a stone-camo'd elevator;
jump-ride and parse the target y plus `ctl status` `.heard["elevatorid:teleport"]` +1; `ctl screenshot`
agrees with the `ctl block`/BE readout; `SELFTEST=camo` FAILs `EXIT:1`); if a census route lands,
assert mobSpawn ON/OFF exact `mob_spawned` counts in a dark Overworld rig. This slice's full report:
`var/migration/slice-elevatorid-topup.md`.

Visual: headless (no e2e leg ran: evidence-only blocked re-gate with no product change at the unchanged pin, so there is no new in-game behaviour to assert and no frame would prove anything new), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only blocked re-gate with no product change; the unchanged 0.2.16 bytes carry hosted green run 50399385886 on test/github-actions-elevatorid)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 27 — camouflage collision/outline from the block entity (0.2.17, 2026-12-23)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. The first slice of the
`c666da0` repin wave for this port: it takes the unblock `Block.shapes_from_block_entity` +
`BlockEntityRef::set_shapes` + `BlockEntityShapes` (up to 64 boxes a list, checked, saved and sent
with the block entity) that `var/migration/repin-execution-c666da0-unblocks.md` lists for
elevatorid as **clear for BE-backed camouflage collision/outline**, with the widget/menu rows
re-gated.

**Pin:** Horizon `c666da0ce8ba97d5542e9d321d40f9df10455e29` + horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.114, game 26.3 (26.4 deferred). The port
was re-cut with `ports/tools/repin-port.sh elevatorid --apply` (manifest `[native]` pins, `.horizon/sdk`
staged from `ports/_shared/sdk/c666da0/`, the two retired-pin download caches dropped), and
`tools/e2e.sh`'s CTL default was re-pointed at `ports/_shared/bin/horizon-c666da0/horizon-ctl`.

### Gate FIRST (measured, logged before any edit)

`licence-gate.py elevatorid` exit 0 (MIT); `dispatch-gate.py elevatorid` exit 0 (OURS on main: an
Update, never an Add). One writer: no other elevatorid session or lease. Registry main head
**0.2.16** (`gh api .../mods/elevatorid.toml`, newest record), no open elevatorid PR, so the next
version is **0.2.17**. Manifest at the gate **0.2.16**; delivered package **192,565 B** sha256
`33310ad6…9ef11`.

### What changed

| file | change |
|---|---|
| `src/camo.rs` (new) | the pure rules: `decide(adoptable)` (adopt else menu), `adoptable(block_id, collision_empty, visual_empty)`, `boxes_text`, `shape_line`; 5 tests |
| `src/support.rs` | `elevator_click`: adopt the held block item's placement state (`LevelRef::state_for_placement`) and publish it (`BlockEntityRef::set_shapes`), else open the menu; `on_elevator_load`: re-publish the saved state on load; `describe_shape`: `/elevatorid shape <pos>`; the shape readout names the saved camo |
| `src/lib.rs` | the elevator block entity type (it owns the 16 blocks) with the `ElevatorCamo` part; `/elevatorid shape <pos:block_pos>` |
| `data/elevatorid/horizon/block/*.json` (16) | `"shapes_from_block_entity": true` |
| `horizon-mod.toml`, `Cargo.toml` | 0.2.17 |
| `tools/e2e.sh` | the camo shape phase (+ `SELFTEST=shape`); CTL at the c666da0 shared pair; the velocity leg's sneak trigger `x >= -0.35` → `x >= -0.10` (see the attempt record: a latency flake, no assertion weakened) |
| `README.md` | 57 tests, the camo collision/outline paragraph |

### TDD (red first, hosted)

RED run **51345289533** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`):
fmt `EXIT:0`; unit **52 passed / 6 failed** — exactly the six camo tests, each panicking on
`todo!()` (`src/camo.rs:26,34,41,48`); e2e skipped by the `needs: ladder` gate; `EXIT:101`.

### In game (primary hosted run 51431651967)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`, `workflow_dispatch`,
`selftest_name=shape`; ladder fmt/clippy `EXIT:0`, **57 tests**; package built twice
`BUILD_CMP=identical`; `check` `EXIT:0`; `fits` `EXIT:0` (`c666da0  made for`); default e2e
**PASS + `EXIT:0`**; `SELFTEST=shape` inverted leg **FAIL + `EXIT:1`**; `SHOT_GATE=PASS`, 5 frames.

The parsed lines (mirrored run dir `../_shared/evidence/github-actions-probes/elevatorid/run-51431651967/`; 51426332673 was the first green run of the same behaviour, before a README-only test-count edit, so the delivered package is rebuilt from 51431651967):

```
camo'd elevator: elevatorid shape 40 64 0 = collision [[0,0,0,1,0.5,1]] outline [[0,0,0,1,0.5,1]] outline_count 1 camo minecraft:stone_slab[type=bottom,waterlogged=false]
plain elevator: elevatorid shape 44 64 0 = collision [[0,0,0,1,1,1]] outline [[0,0,0,1,1,1]] outline_count 1 camo none
camo'd top: feet=64.5 (expected 64.5)          plain top: feet=65.0 (expected 65)
walked toward the slab: x=40.65172886063426 feet=64.5
walked toward the cube: x=43.69999998807907 feet=64.0
post-relaunch camo'd elevator: elevatorid shape 40 64 0 = collision [[0,0,0,1,0.5,1]] outline [[0,0,0,1,0.5,1]] outline_count 1 camo minecraft:stone_slab[type=bottom,waterlogged=false]
post-relaunch feet on the camo'd elevator: 64.5 (expected 64.5)
FAIL: SELFTEST=shape: expected collision [[0,0,0,1,1,1]] on the camo'd elevator, observed: elevatorid shape 40 64 0 = collision [[0,0,0,1,0.5,1]] outline [[0,0,0,1,0.5,1]] outline_count 1 camo minecraft:stone_slab[type=bottom,waterlogged=false] (selftest: must fail)
```

### Honest attempt record (all in the evidence tree; assertions untouched except where named)

- **51348547055** fmt diff on the new lines (rustfmt) `EXIT:1`.
- **51349477858** velocity leg: the sneak trigger landed at x=-0.332, block -1, on the slower Sengi
  runner (deterministic there) so the ride never fired. Fixed by triggering at `x >= -0.10`
  (three ctl calls before the sneak advance the player ~0.1-0.25); the leg's exact assertions are
  unchanged.
- **51352876478** the camo phase's `ctl select minecraft:stone_slab` failed (a give can land
  outside the hotbar). Fixed with `item replace entity @s hotbar.0` + `select 1`.
- **The camouflage-REMOVE leg** (upstream's sneak click / GUI `RemoveCamoPacket`) was attempted
  in nine runs (51363900392, 51370944737, 51377628556, 51383106672, 51386220124, 51392764115,
  51400978466, 51405396258, 51408431845) and never reached the part: the sneak click's aim misses
  the shrunk slab outline (sneaking lowers the eye), the interact itself failed once, and a menu
  click on the reset slot did not reach `menu_clicked` (the diagnostic marker was never written).
  **The remove is therefore not ported this slice** (see the coverage row); the camo can be
  replaced by adopting another block, or removed by breaking and replacing the elevator.
- **51412119247** fmt: a missing trailing comma after a match arm `EXIT:1`.
- **51417262360** green default leg, but it was the push-triggered twin (`event=push`), so its
  inverted leg ran the generic `SELFTEST=1`; 51426332673 is the dispatched run carrying the
  `shape` inversion.

### Coverage (delta from slice 26)

| family | status |
|---|---|
| camo adopt (block item click, item not consumed) | `tested` — 40 64 0 reads `camo minecraft:stone_slab[type=bottom,waterlogged=false]` |
| BE-published outline and collision | `tested` — camo `[[0,0,0,1,0.5,1]]`/`outline_count 1`, plain `[[0,0,0,1,1,1]]` |
| standing on the camo | `tested` — feet 64.5 (slab top) vs 65 (cube top) |
| walking / step | `tested` — steps onto the slab (x=40.65, feet 64.5), blocked by the cube (x=43.7, feet 64) |
| save/reload | `tested` — the same readout and feet after a relaunch of the world |
| the counterfactual | `tested` — `SELFTEST=shape` FAIL + `EXIT:1` on the final bytes |
| camo appearance (drawing the camo block, tinted particles) | `not ported` — no foreign-block appearance API at this pin (`repin-execution-c666da0-unblocks.md`: mekanismcovers appearance rows stay blocked) |
| camo light/signal delegation | `not ported` — outside this slice's family |
| camo remove (sneak click / reset button) | `not ported` — no harness click reached the part (attempt record above) |
| the options widget set | `re-gated` — the block entity now exists and owns the blocks, but the menu is still the chest encoding opened by `host.open_menu`, so `menu_button_click`/`menu_button_valid` are not dispatched to it; `PlayerRef::open_menu(BlockEntityRef)` is now available as the next route. The chest encoding stands |
| everything slices 3-26 | `tested` — the primary run's full PASS line |

### Gaps left after this slice

1. **Camo appearance** — `not ported`; no foreign-block appearance API.
2. **Camo removal** in place — `not ported`; break and re-place.
3. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`.
4. **The options widget set** — `re-gated` (chest-menu encoding; mod-menu route now possible).
5. **No logger** (no logger in the SDK).

### Next slice

**The mod-menu widget set.** Gap line: above, gap 4. With the elevator's block entity in place,
`PlayerRef::open_menu(BlockEntityRef)` opens a *mod* menu, so `menu_button_click`/`menu_button_valid`
and the BE-gated `screen`/`screen_draw`/`screen_click` hooks could replace the chest encoding.
Concrete in-game assertion: open the elevator's options through the block entity, read `ctl ui`,
and prove a button click arrives as `menu_button_click` (a parsed counter in the reply) with the
titled screen; `SELFTEST=widget` expects the chest encoding and must FAIL naming the observed
screen.

Visual: screenshots read-open 5 frame(s), sha256 0e1f21a3…(arrow-true), 4acc51f3…(arrow-false), 3ff5efae…(gui-open), 2057a72d…(gui-arrow-gone), ae7bc34b…(gui-arrow-back), verdict recorded (all five agree with the parsed assertions), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); first tried sengi -> failed: fmt diff (run 51348547055) and the velocity-leg trigger miss (run 51349477858); fallback github

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

---

## Slice 28 — the options widget set through the block entity's mod menu (0.2.19, 2026-12-25)

**Class/tier:** content / **logic** (unchanged). Licence MIT, rank 0. Takes slice 27's
`## Next slice`: with the elevator's block entity in place, `PlayerRef::open_menu(BlockEntityRef)`
opens the block entity's own mod menu, so the options screen is now the block entity's
`elevatorid:options` container menu and its widget presses arrive as `menu_button_click`, replacing
the retired chest encoding. This is also the first slice at the adopted **ee172b7** pin (game
26.4.1).

**Pin:** Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84` + horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c`, launcher 0.2.123, game 26.4.1. The port was re-cut with
`ports/tools/repin-port.sh elevatorid --bump patch --apply`: manifest `game = "26.4.1"`,
`horizon = ee172b7…`, version 0.2.18 → **0.2.19** (registry main head 0.2.17, no open elevatorid PR;
both 0.2.18 and 0.2.19 were unused), `.horizon/sdk/` staged from `ports/_shared/sdk/ee172b7/`.
`tools/e2e.sh` CTL/RES re-pointed at `ports/_shared/bin/horizon-ee172b7/horizon-ctl` and game 26.4.1.

### Gate FIRST (measured, logged before any edit)

Log: `../_shared/evidence/elevatorid-widgets/gate.log`. `licence-gate.py elevatorid` exit 0 (MIT);
`dispatch-gate.py elevatorid` exit 0 (OURS on main: an Update). Registry main head **0.2.17**, no
open elevatorid PR. Manifest at the gate was 0.2.18 at `c666da0`; delivered package 0.2.17
**200,220 B** sha256 `af5076a690094f4d7155c43ab35a1d62c63e520e0babf4f845242a28467af427`.
Upstream re-read: `ElevatorScreen.java:36-103` (directional checkbox at (8,25), hide-arrow checkbox
(8,50) visible iff directional, facing buttons visible iff directional and active iff
`facing != button.direction`, reset-camo button (8,75) active iff held state; `imageWidth=200`,
`imageHeight=100`; `containerTick` repeats the visibility rules).

At `ee172b7` the browser submitted `surface.json` delta: `type:ScreenSlot` was **removed**
(`Screen.slots` is now `Vec<Option<[f32;2]>>`; `screen_slot_refusal` replaces it),
`ModContainer` lost `facing` (now `block_container_facing`), and the 60-file wire payload changed.
The source uses fixed for compile: `ScreenSlot` import gone, `options_screen` builds `[f32;2]`
slots, `ModContainer` literal without `facing`. Harness pre-check: `tools/e2e.sh` already launches
`--offscreen` and captures `ctl screenshot "$SHOTDIR/…"` in the default leg; a sixth frame
(`gui-widgets.png`) was added in the same default leg.

### What changed

| file | change |
|---|---|
| `src/widgets.rs` (new) | the pure widget set: `WIDGETS = 8`, the 4×2 grid (`ORIGIN [8,170]`, `CELL [40,18]`, `STRIDE [42,20]`), `button_at` (half-open rectangles), `valid_button` (ids 1..=8), `label`/`press_label` ("Press button/click"), `counter_line`; 6 tests |
| `src/support.rs` | the mod menu: `open_elevator_menu` opens the block entity via `PlayerRef::open_menu`; `on_player_container_open`/`on_player_container_close` bind the open `elevatorid:options` menu and seed its 18 indicator items into the block entity's own item slots in one `host.transaction` (`BlockEntityRef::set_item_slot`), saving the global switches beside the camo state; `seed_loaded_menu_items` re-seeds on load; `on_container_click` serves the item row over `ContainerClickEvent` (menu slot index `event.slot` 0..17; inventory clicks ignored) and redraws into the block entity; `elevator_screen` (18 slots at `[8,18]`/`[8,36]`, width 176, height 210, inventory at y 84), `draw_options_screen` (the eight `widget_button`s with `Press b/c`), `click_options_screen` (button id from `button_at`), `/elevatorid widget <pos>` readout, `options_container` without `facing`; new `mod_api` imports (`ContainerClickEvent`, `PlayerContainerOpenEvent`, `PlayerContainerCloseEvent`, `HostTransaction`) |
| `src/lib.rs` | registers the block entity's `ElevatorCamo` part with `menu_button_valid`/`menu_button` and the options menu's `ElevatorMenu` (`MenuPart::menu_button_click`) on `elevatorid:options`; `ElevatorClick` carries `SwitchLocks`; the `Hooks` methods `container_click`, `player_container_open`, `player_container_close`; `registrar.block_container_keeps_contents(&block)` for all 16 blocks so a broken elevator does not scatter its indicator items |
| `tools/e2e.sh` | the widget-set phase: opens the block entity's mod menu, parses `ctl screen` title `White Elevator`, `ctl ui` labels `Press 0/0 → 1/1 → 2/2 → 3/3`, the Hide Arrow widget flips `show_arrow=false`/`true`, the Press button increments and `elevatorid widget 10 66 -6 = button 3 click 3`; `gui-widgets.png` captured after the presses; null-safe `jq` for `ctl ui` labels; CTL/RES re-pointed at ee172b7 / 26.4.1; PASS line extended |
| `Cargo.toml`, `horizon-mod.toml` | 0.2.19 at `ee172b7…`/`4b21053b…`, game 26.4.1 |
| `README.md` | 63 tests, the mod-menu paragraph |

`src/runtime.rs` is untouched (`ee6aa4ed…3025`); the 16 blocks' data and the carried assets are
unchanged.

### TDD: red first, hosted

- **RED 51451866712** (c666da0, GitHub `ubuntu-24.04`): fmt `EXIT:0`; unit **57 passed / 6 failed**,
  exactly the six `widgets::tests::*` tests panicking on `not yet implemented` (`src/widgets.rs`);
  e2e skipped by `needs: ladder`, `EXIT:101`.
- No new tests were needed for the glue: the in-game phase is its assertion, and the first green
  ladder at ee172b7 was **63 tests** (it stayed 63 throughout).

### In game (hosted green run **51710838278**, GitHub `ubuntu-24.04`)

`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04` (availability-aware route);
`workflow_dispatch`, `selftest_name=widget`, branch `test/github-actions-elevatorid` @
`1fcd392deaab` (prepared with `GHSLICE_PREPARE_SKIP_CI=1`). Ladder: fmt `EXIT:0`, unit **63 passed
/ 0 failed** `EXIT:0`, clippy `EXIT:0` (0 warnings); package built twice byte-identical
(`BUILD_CMP=identical`), **208,814 B**, sha256
`4552fded6713172ee2a2843b2298dec0b10039be7659f5c9534a54ab5c9f0435`; `check` `EXIT:0`
(`elevatorid 0.2.19 (native-mod, format native-1/ee172b7b26ebc080a62d0914363e5e3c4de68c84/4b21053b491513f3991272cca1898e39889de06c, for 26.4.1)`); `fits`
`EXIT:0`; default e2e **PASS + `EXIT:0`**; inverted `SELFTEST=widget` **FAIL + `EXIT:1`**:
`FAIL: SELFTEST=widget: expected the chest encoding's title 'Elevator Options', observed screen 'container' title 'White Elevator' (selftest: must fail)`;
control leg (`unmodified game`) `PASS: differential on an unmodified game stayed at 64`;
`SHOT_GATE=PASS`, **6 frames** (verdict `../_shared/evidence/elevatorid/shots-verdict-51710838278.txt`;
PNGs deleted).

Parsed lines of the widget phase (`e2e-human.log`):

```
== widget set: the block entity's mod menu, a press arrives as menu_button_click ==
  screen: {... "buttons":[Directional,Hide Arrow,North,East,South,West,Reset Camo,"Press 0/0"], "slots":[... 300 compass, 301 arrow, 302 red_dye, 303 barrier, 304 green_dye, 305 blue_dye, 306 barrier, 307 stick, 308 iron_nugget, 309 lime_dye, 310 ender_pearl, 311 spyglass, 312 beacon, 313 clock, 314 spyglass ...], "title":[{"text":"White Elevator"}]}
  menu screen: screen=container title='White Elevator'
  menu slots[0..7]: minecraft:compass minecraft:arrow minecraft:red_dye minecraft:barrier minecraft:green_dye minecraft:blue_dye minecraft:barrier minecraft:stick
  press widget before: Press 0/0
  after the Hide Arrow widget: elevatorid:elevator_white[directional=true,facing=east,show_arrow=false]
  press widget after one press: Press 1/1
  press widget after two presses: Press 2/2
  press widget after the press button: Press 3/3
  server counters: elevatorid widget 10 66 -6 = button 3 click 3
```

The widget presses are delivered by the whole chain the brief asked for: the block's
`screen_click` returns the button id from the pointer position, the server's `menu_button_valid`
accepts ids 1..=8, `menu_button` counts slot 0, the menu's `MenuPart::menu_button_click` counts
slot 1 and applies the choice (slot 0 → `Directional`, slot 1 → `Hide Arrow`, …), and the client
redraws `Press b/c` from the block entity's data slots. The Hide Arrow widget toggles
`show_arrow` through the block entity and the arrow overlay phases still prove it in the same leg.

### Attempts (honest record; every run in the tree)

The slice spent 24 hosted dispatches on ee172b7 before the green; all assertions were kept and
only glue/harness bugs fixed: **51608034352** fmt diff; **51611398148** clippy unused imports
(`DrawContext`/`MenuPart`; unit 63 passed, `EXIT:101`); **51612788580 / 51616726572** menu opened
with empty slots (container items were never seeded); **51652866307** Sengi route queued-stalled
(904 s), cancelled and re-dispatched on GitHub; **51655775401** fmt diff; **51657062541 /
51666969654** `nbt.get(&str)` expects `&JavaString` (E0308); **51668001166** `Tag::Compound`
expects the map (`saved` was a Tag); **51668975232** e2e broke on
`loot cyan: expected elevatorid:elevator_cyan x1, got 0` — the mod container scattered its
indicator items when the block broke (`block_container_keeps_contents` was missing; a
destroyed elevator dropped barriers/beacons); **51670808125 / 51673106087 / 51676432815 /
51686474033** the GUI flip did not happen: for a block entity's menu the click is heard on
`container_click` (not `menu_clicked`), and the menu slot numbers are 0-based (`300+` only in
`ctl`/screen numbering); **51675467945** fmt diff; **51680705544** `menu_closed` needs the host
argument (removed the hook; `player_container_close` is the binding's close); **51682017348 /
51683289053** the recipe phase's crafting table aim missed (`no face of block [6, 64, 6] is
visible from here` — a transient aim flake in the existing craft harness under load, retried);
**51692653227 / 51697926060 / 51706537962** fmt diffs on diagnostic lines; **51695133748**
diagnostic feedback did not reach `ctl messages`, switched to an in-crate diagnostic printed by
`/elevatorid widget`; **51707010982** the diagnostic proved `bound=true`, `click slot=1
window=19 player=… clicked=Some(…arrow…)` → fixed the index to `event.slot`; **51708742642**
GUI phases green (`after hide-arrow click: … show_arrow=false`), widget phase failed on
`jq: error: startswith() requires string inputs` (`ctl ui` slot widgets have a null label);
null-safe jq → **51710838278 green**.

### Coverage (delta from slice 27)

| family | status |
|---|---|
| options menu through the block entity (`PlayerRef::open_menu`) | `tested` — `ctl screen` is `container` titled `White Elevator` (not `Elevator Options`) with the 18 indicator items in slots 300–314 |
| the 8-widget button grid (Directional, Hide Arrow, North, East, South, West, Reset Camo, Press) | `tested` — `ctl ui` lists the eight buttons; presses arrive as `menu_button`/`menu_button_click` |
| `menu_button_click` counter | `tested` — parsed `Press 0/0 → 1/1 → 2/2 → 3/3`, saved `/elevatorid widget 10 66 -6 = button 3 click 3` |
| a widget press acts (Hide Arrow flips `show_arrow`) | `tested` — parsed state `show_arrow=false` then `true`; arrow overlay screenshots agree |
| `SELFTEST=widget` counterfactual | `tested` — FAIL + `EXIT:1` naming the observed screen `container` title `White Elevator` |
| the GUI phases (hide-arrow, visibility, facing slots) on the block entity's menu | `tested` — same PASS run (slots 300–306 clicks flip state, slots 1–5 empty when plain) |
| everything slices 3–27 | `tested` — full PASS line + unmodified-game differential |
| camouflage appearance / camo removal in place | `not ported` — no foreign-block appearance API; reset-camo widget remains inert while camouflage removal is not ported |
| mobSpawn | `blocked(no deterministic spawn census route at this pin)` |

### Artifact

`ports/elevatorid/elevatorid.hmod`, **0.2.19**, **208,814 B**, sha256
`4552fded6713172ee2a2843b2298dec0b10039be7659f5c9534a54ab5c9f0435`, delivered by
`gh-slice.sh mirror` from `hmod-package-51710838278` (two builds identical). Changelog 0.2.19: the
options screen is now the block entity's own `elevatorid:options` mod menu with an eight-widget
button grid, presses counted as `menu_button_click` (`Press b/c` parsed in `ctl ui`), and the
mod re-cut at `ee172b7` / game 26.4.1.

### Gaps left after this slice

1. **Camouflage appearance** — `not ported`; no foreign-block appearance API.
2. **Camo removal in place** — `not ported`; break and re-place (the reset-camo widget is inert).
3. **mobSpawn** — `blocked(no deterministic spawn census route at this pin)`.
4. **No logger** (no logger in the SDK).

### Next slice

**Reset-camo widget active + camouflage removal through the container click.** Gap line: above,
gap 2; upstream `ElevatorScreen.java:81-89` sends `RemoveCamoPacket` and
`resetCamoButton.active = tile.getHeldState() != null`. Now that menu clicks are routed through
`container_click` reliably, clicking the reset-camo widget (slot 6 / button 7) can clear the saved
`Camo` NBT and call `BlockEntityRef::set_shapes(None)` (plus the normal cube on reload), with the
widget's `enabled` shadowed on its label/item. Concrete in-game assertion: adopt a stone slab
(stand at 64.5, collision `[[0,0,0,1,0.5,1]]`), open the menu, click the Reset Camo widget (its
`ctl ui` id), then parse `/elevatorid shape` for `camo none` and `collision [[0,0,0,1,1,1]]` with
feet at 65; `SELFTEST=camoremove` expects the slab retained and must FAIL naming the observed
shape.

Visual: screenshots read-open 6 frame(s), sha256 a5c5d579…(arrow-true), 952f3ef3…(arrow-false), 46b64202…(gui-open), ec6d5eaa…(gui-arrow-gone), 14981121…(gui-arrow-back), 2da4fd93…(gui-widgets), verdict recorded (all six agree with the parsed assertions: the arrow is drawn on show_arrow=true and absent on false, and the open Mod Menu titled "White Elevator" shows the parsed slots, widget row and Press 3/3), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried (a Sengi-routed dispatch, run 51652866307, was cancelled unstarted after 904 s queued on the stalled pool and re-dispatched on github)

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
