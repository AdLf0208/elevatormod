# Validation

Validated on Linux with the SDK nightly
**`7ec3f5b46c2cd06bff377e8080bffef3e7edff19`** (`package_format` 6, `content_api` "0.2",
mixins `e59da909…`, game 26.3) on 2026-12-14, for the flat SDK package `elevatorid.hmod`
**0.2.4** (the table below is the 0.2.2 run at `0a875da`, kept for history; the 0.2.3 ladder
is in `../_shared/evidence/elevatorid/repin-11cd443/` and the slice-4 section of `notes.md`:
23 tests, clippy/fmt clean, two byte-identical builds, `check`/`fits` exit 0, in-game PASS
with the arrival-motion leg — capture vx=0.15321679…, arrival vx=0.08365…, rest x=0.8964 —
and `SELFTEST=velocity`/`1`/`look` each FAIL + `EXIT:1`).

**Slice 5 (evidence-only, same 0.2.3 bytes, sha256 `8719affa…57c6c579c1`): the teleport
sound is now asserted in game.** Gate measured first (`../_shared/evidence/elevatorid-sound/sound-gate.log`
+ `probe-sound.log`): `ctl state` carries no sound fields (both null);
`ctl status` `.heard["elevatorid:teleport"]` is the per-id counter (`.sounds` is the
engine census only), and it increments under the leg's muted launch
(`HORIZON_NO_AUDIO=1`): probe ride1 1→2, plain-floor control +0, ride2 2→3.
Ladder re-run forwarded-first (test 23 passed, clippy/fmt clean, build ×2 identical,
check exit 0; fits nightly-absent remote → local full-hash `made for`; launcher
remote127 → local; e2e GAME-absent remote → local): PASS run
`../_shared/evidence/elevatorid/sound/e2e-sound.log` (`PASS` + `EXIT:0`) shows jump
ride 0→1, sneak ride 1→2, plain-floor control +0, with travel/colour/obstruction/
arrival-look/velocity/16-recipes/differential all green same run (velocity capture
vx=0.15321679420937218; arrival/rest samples inside slice-4 bands — see notes slice-5
variance note); `SELFTEST=sound` FAIL + `EXIT:1` (`../_shared/evidence/elevatorid/sound/e2e-selftest-sound.log`).
`verify-sdk-package.py elevatorid` 1/1 EXIT:0. No `src/` change, no bump, nothing
published (0.2.3 already published).

**Slice 6 (evidence-only, same 0.2.3 bytes, sha256 `8719affa…57c6c579c1`): the 16 loot
tables are re-asserted in game.** Gate measured first
(`../_shared/evidence/elevatorid-loot/loot-gate.log` + `probe-loot{,2,3}.log`): all 16
package loot tables drop their own block item ×1 (re-measured fresh on adoption:
package == tree, 16 distinct drops, no defect); in the leg's creative world `ctl break`
drops nothing (creative suppression), so the harness route is survival with an iron
pickaxe held in The End (probe 3), and stone's own vanilla drop is
`minecraft:cobblestone` ×1 (hand-breaking stone drops `{}` — correct-tool gate).
Ladder re-run forwarded-first (test 23 passed, clippy/fmt clean, build ×2 identical,
check exit 0; fits remote exit 2 → local full-hash `made for`; launcher remote127 →
local; e2e GAME-absent remote → local): PASS run
`../_shared/evidence/elevatorid/loot/e2e-loot.log` (`PASS` + `EXIT:0`) shows all 16
colours placed in The End and broken one by one, each `drops:{own id:1}` with parsed
`ctl inventory .counts[own]==1` and cumulative elevator totals 1–16, stone differential
cobblestone ×1 (elevator total stays 16), and travel/colour/obstruction/arrival-look/
sound (+1/+1/+0)/velocity (capture vx=0.1532167942105397, arrival 0.08365135562366775,
rest x=0.8964 — byte-identical to slice 4 this run; timing variance per slices 4–5
stands)/16-recipes/differential all green same run; `SELFTEST=loot` FAIL + `EXIT:1`
(white expects orange, got 0). `verify-sdk-package.py elevatorid` 1/1 EXIT:0. No
`src/`/`data/` change, no bump, nothing published (0.2.3 already published). This
completion was adopted from a predecessor session (gate/probes/ladder/harness on disk,
re-verified); the launcher build, forwarded e2e attempt, PASS and SELFTEST legs were
re-run fresh.

**Slice 7 (0.2.4, pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19`): recut + full re-proof.**
Package **0.2.4, 140,827 B, sha256 `eca324071d0ea4710fb4888e013c5acb363c4bafd7ce06d393c6d0d82a28a121`,
197 entries** (frozen 0.2.3 was 140,827 B `8719affa…57c6c579c1` at `11cd443`). Repin audit
first (`../_shared/evidence/elevatorid/repin-7ec3f5b/repin-audit.log`): all 116 frozen
`uses.json` entries present with identical hashes at `7ec3f5b`, 0 removals in every
surface section, enumerated breaking subset (`entity_inside`, `living_breathe`,
`server_list_ping`, `SceneBlock.light`, `SpecialModelPart.item_transform`,
`GeneralEntityCategory`) untouched, `type:Block`'s new `scaffolding_collision` field
the only indirect exposure (default false, `Block::new` identical) — no source change,
`runtime.rs`/`support.rs` hashes unchanged. Ladder forwarded-first (test 23 passed,
clippy/fmt clean; builds ×2 byte-identical plus a forwarded third build identical;
check/fits forwarded exit 0; the first two builds were scoped-local for the exact
step after logged forwarded failures on the then-stale cargo-horizon-mod, since
rebuilt on both machines). Game via pin-built launcher direct native-build
(`native-7ec3f5b-9e3ffdf6ee4e`; released launcher 0.2.109 refuses the SDK `calls`
asset, exit 10 logged): PASS run `../_shared/evidence/elevatorid/repin-7ec3f5b/e2e-pass.log`
(`PASS` + `EXIT:0`) re-proves travel/colour/obstruction/arrival-look, sound +1/+1/+0,
velocity (capture vx=0.1532167942105397, arrival vx=0.0836843069034976, rest
x=0.7060531690597621 z=0.5, inside slice-4 bands), 16/16 recipes, 16/16 loot (parsed
inventory, stone differential cobblestone), unknown-id refusal parsed on the control
game, and the unmodified differential; `SELFTEST=loot` and `SELFTEST=sound` each
FAIL + `EXIT:1`.

**Slice 8 (audit-only, 0.2.4 kept byte-identical, sha256 `eca32407…a121`): camouflage
gate BLOCKED on collision.** Gate first (`../_shared/evidence/elevatorid-camo/camo-gate.log`):
upstream adopts the held block's full placement state into the BE (`held_id`,
`ElevatorBlockBase.java:78-94`, `ElevatorBlockEntityBase.java:36-153`), delegates
collision/shape/light/signal to it, and travel is camo-independent. Pin per part:
use interaction, held-item read, BE storage (BE template required), submit-draw,
screenshot and sound all PRESENT (framedblocks pattern at 7ec3f5b); collision/shape
delegation ABSENT (no `BlockPart` shape override). Candidate (spawner template +
empty models + BE part, TDD 9 red → 32 green forwarded) proved adoption in game —
parsed BE readout `minecraft:stone`, block id unchanged, item not consumed, camouflage
sound heard, screenshots read back light-wool → dark-mottled-stone agreeing with the
readout — but spawner-template elevators are collisionless (tp onto the raised one
settles y=64, uncamo'd too; explicit full-cube `shapes`/`collision_shapes` do not
restore it; barrel template refused on `facing`), so no ride fires from/to the camo
column. Verdict `blocked(collision shape for BE-backed content blocks)`; standing on
an elevator is core travel feel, so the subset was reverted byte-identical to 0.2.4
(sha re-measured; ladder re-run forwarded: 23 tests, clippy/fmt clean). Five attempt
logs kept in `../_shared/evidence/elevatorid-camo/`.

**Slice 9 (0.2.5, pin `7ec3f5b…`): arrow overlay lands as blockstate variants.**
Gate first (`../_shared/evidence/elevatorid-arrowoverlay/arrow-gate.log`): upstream
`show_arrow` defaults true, drawn iff `directional && show_arrow` as the standalone
arrow model rotated by facing (`ElevatorBakedModel.java:69-79`). At this pin the
binder's disjoint variant predicates carry it with no BE (stone template untouched):
16 blockstates gain the four arrow variants, 64 generated arrow models
(`tools/gen_arrow_models.py`, `--check` byte-stable), `show_arrow` property default
true. Rotation measured in game: quad corners rotate by yaw (positions verified),
glyph orientation needs per-facing texture rotation `(yaw+270)%360` (derived from
three measured points; east apex-right, west apex-left, north apex-up in probe
frames). Resumed finish-only from the stopped 2026-12-14 session after re-verifying
its logs. PASS run (`../_shared/evidence/elevatorid-arrowoverlay/e2e-pass.log`,
`PASS` + `EXIT:0`): shown `dark_pixels=470`, hidden `108` (chat-overlay noise in the
crop; vision read back by the agent — black east-pointing glyph on shown, plain top
on hidden, agreeing), velocity capture vx=0.1532167942105397 arrival 0.08365135562366775
rest x=0.8964, sound +1/+1/+0, 16/16 recipes, 16/16 loot, unknown-id refusal parsed;
`SELFTEST=arrow` (364px), `=loot`, `=sound` each FAIL + `EXIT:1`. Package **0.2.5,
171,832 B, sha256 `bf8dec0d…a296666`**, 261 entries; ladder forwarded-first (26 tests,
clippy/fmt clean, builds ×2 byte-identical, check/fits EXIT:0; launcher forwarded
EXIT:7 logged → pinbuilt override `--pin-isolated`).

**Slice 10 (0.2.6, pin `7ec3f5b…`): options GUI lands (chest-menu encoding); camo re-gate stands blocked.**
Gate first (`../_shared/evidence/elevatorid-optionsgui/optionsgui-gate.log`): camo re-derived —
surface hash unchanged, `trait:BlockPart` 85 methods with no shape/collision provider
(`update_shape` answers a state choice only) ⇒ `blocked(trait:BlockPart no shape override
at 7ec3f5b)` stands, no camo code. GUI: upstream opens from `useItemOn` else-branch with
directional/hide-arrow checkboxes, facing controller, reset-camo button
(`ElevatorScreen.java:49-82`), all writes are block-state writes. Pin route proven
(framedblocks applicator pattern): `block_part` attach per elevator (no BE),
`open_menu`/`menu_clicked`/`menu_set_items`, `set_block_property` writes. PASS run
(`../_shared/evidence/elevatorid-optionsgui/e2e-pass.log`, `PASS` + `EXIT:0`): parsed
`ctl screen` title `Elevator Options`, slots compass/arrow/yellow_dye/barrier;
hide-arrow click → parsed `show_arrow=false` + slot refresh barrier + screenshot
`gui-arrow-gone.png` dark_pixels=4 (vision: plain top); flip-back → `show_arrow=true`,
`gui-arrow-back.png` dark_pixels=374 (vision: east glyph). Velocity capture
vx=0.1532167942105397 arrival 0.041579390755938035 rest x=0.7128, sound +1/+1/+0,
16/16 recipes, 16/16 loot — all green same run; `SELFTEST=gui/loot/sound/arrow` each
FAIL + `EXIT:1`. Package **0.2.6, 179,374 B, sha256 `1b2bfa7e…65e7b`**, 261 entries;
ladder forwarded-first (31 tests, clippy/fmt clean, builds ×2 byte-identical on final
bytes, check/fits EXIT:0; launcher forwarded EXIT:7 logged → pinbuilt override
`--pin-isolated`). A superseded window's `menu_closed` dropping the live binding was
the measured root cause of the first no-op clicks (window-checked removal fix).

**Slice 11 (0.2.7, pin `7ec3f5b…`): XP gate lands; mobSpawn blocked-on-proof; camo stands blocked.**
Gate first (`../_shared/evidence/elevatorid-xpmobspawn/xpmob-gate.log`): camo re-derived —
surface hash unchanged, `trait:BlockPart` 85 methods, no shape provider ⇒ stands blocked.
XP: upstream charges `XPPointsAmount` points (default 1) when `useXP` and not creative,
afford = progress points cover cost OR any level held, else red refusal message
(`TeleportPacket.java:52-63`). Pin writes are level-wise + progress-wise
(`set_experience_levels`/`set_experience_points` keep total), so the charge drains
levels then points (`xp_drain`, vanilla needed curve); toggle is GUI slot 4 (global,
default off = upstream default). mobSpawn: placement-check force exists but no
deterministic census route at this pin ⇒ `blocked(proof route)`, not shipped.
PASS run local (`../_shared/evidence/elevatorid-xpmobspawn/e2e-pass.log`, `PASS` +
`EXIT:0`): seed level 1 → charged ride level 0 (sound +1, travel complete), empty
balance refuses (y stays, sound +0, level 0; feedback message not captured in tick
context — stated), velocity/sound/recipes/loot legs green same run. Hosted run
49531943918 (`test/github-actions-elevatorid`, template adapted): ladder+e2e green,
default PASS full line quoted, `SELFTEST=1` FAIL EXIT:1, inverted gui/xp/loot/sound/
arrow legs each exited nonzero as required (job green; mode logs not in template
upload list). Package **0.2.7, 183,279 B, sha256 `ca3f6165…a679`**, 261 entries;
36 tests, clippy/fmt clean, builds ×2 byte-identical, check/fits EXIT:0.

**Slice 12 (0.2.8, pin `7ec3f5b…`): four absolute facing slots replace the cycle.**
Gate (`../_shared/evidence/elevatorid-guifidelity/guifidelity-gate.log`): upstream
facing control is four absolute buttons (`FacingControllerWrapper.java`,
`FacingButton.java` SetFacingPacket absolute), no cycle anywhere. Pure rules
rewritten (`GuiSlot::FacingNorth/East/South/West`, absolute set, current-facing
slot inactive/barrier) with hosted TDD red first (run 49548075376 ladder
31 passed/5 failed on todo bodies). Hosted green run 49554162297 (gh-slice
prepare/dispatch, template + branch-amended inverted mode legs): ladder 36 tests,
e2e default PASS full line incl. per-slot parsed facings (north/west/east quoted),
XP charge/refusal, arrow/gui counts; inverted `SELFTEST=gui/xp/loot/sound/arrow/1`
each FAIL as required. Local PASS leg on pre-fmt bytes stands for vision
(screenshots read back); hosted screenshots never upload (logs-only). Package
**0.2.8, 183,565 B, sha256 `cc794054…c42d`**, 261 entries (built ×2 byte-identical
direct tool calls after slot removal; check/fits EXIT:0). Camo/mobSpawn blocked
rows stand for next pin.

**Slice 13 (0.2.9, pin `7ec3f5b…`): XP amount slot cycle 1->5->10.** Gate corrects the
brief premise (`../_shared/evidence/elevatorid-xpamount/xpamount-gate.log`): upstream
amount is a config int (`Config.java:58-60`), no GUI slot exists; lands as the slice-11
GUI-encoding deviation (slot 8 cycle, default 1). Hosted red run 49560511987
(36 passed/2 failed) -> green run 49569823946 (gh-slice dispatch, manual HTTPS prepare
fallback): 38 tests, cycle readbacks 1->5->10->1 quoted, amount-5 drain parsed exact
(level 1/progress 0 -> level 0/progress 2, amount 5), refusal at amount 5,
`SELFTEST=xpamt` FAIL naming observed balance; exported screenshots read-opened
(glyph present 414/272px, absent 0px — vision agrees, PNGs deleted, hashes recorded).
Package **0.2.9, 184,300 B, sha256 `45cb0b96…45c9`**, 261 entries (builds x2 identical,
check/fits EXIT:0). Camo/mobSpawn blocked rows stand for next pin.

**Slice 14 (0.2.10, pin `7ec3f5b…`): GUI switches persist in the server config file.**
Gate (`../_shared/evidence/elevatorid-configfile/configfile-gate.log`): pin config
system present (`register_configs` Server kind, `config_loading` text, `config_files`
write-back); camo/mobSpawn short re-gate verdicts stand at the unchanged pin.
`use_xp`/`xp_amount` persist to `elevatorid-server.toml` on every GUI flip and restore
on world open; facing/hide-arrow persist as block states (proved by relaunch readback).
Hosted red run 49581300498 (38/2) -> green run 49583644207 (backend=github): 40 tests,
post-restart blockstate identical (facing=west, show_arrow=false), menu slots 7/8 =
experience_bottle/gold_nugget, `SELFTEST=persist` FAIL naming observed slots; exported
screenshots read-opened (vision agrees, PNGs deleted, hashes recorded). Package
**0.2.10, 186,266 B, sha256 `db3e5e51…ca9`**, 261 entries (builds x2 identical,
check/fits EXIT:0). Camo/mobSpawn blocked rows stand for next pin.

**Slice 15 (0.2.11, pin `7ec3f5b…`): remaining config values encoded as switches.**
Gate (`../_shared/evidence/elevatorid-configvalues/configvalues-gate.log`): sameColor /
range / activationRange / precisionTarget all expressible as glue gates over the frozen
planner (defaults preserve shipped behaviour; sameColor live default true deviates from
upstream false per registry promise). Camo/mobSpawn short re-gates stand at the pin.
Hosted red run 49592155248 (38/5) -> green run 49625096390 (backend=github): 43 tests,
per-switch behaviour differentials parsed exact (colour y67/y70, range refuse/ride,
activation refuse/ride, precision centred/kept), post-restart slots 9-12 readbacks,
`SELFTEST=configvalues` FAIL naming observed y; exported screenshots read-opened
(vision agrees, PNGs deleted, hashes recorded). Package **0.2.11, 188,457 B,
sha256 `47ea629b…ada7`**, 261 entries (builds x2 identical, check/fits EXIT:0).
Camo/mobSpawn blocked rows stand for next pin.
The retired `.hnmod` ladder
(`tools/horizon.py stage/check/test`) belongs to the
previous format and is no longer run; its evidence is in
`../_shared/evidence/elevatorid/retired-hnmod-0.1.0/` and the old logs.

Every command ran in a `ports/tools/build-slot.sh` lease with `CARGO_INCREMENTAL=0`; the package
steps used `BUILD_LOCAL=1` (the second machine has no `cargo-horizon-mod`).

| Check | Result | Evidence |
|---|---|---|
| `cargo test` before the arrival rule existed | 16 passed, **4 failed** `not yet implemented` (`EXIT:101`) | `evidence/elevatorid/sdk-test-arrival-red.log` |
| `cargo test --offline` | **20 passed**, 0 failed (10 `runtime::`, 6 `support::`, 4 `arrival::`) | `sdk-test.log` |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings | `sdk-clippy.log` |
| `cargo fmt --check` | exit 0, no diff | `sdk-fmt.log` |
| `cargo horizon-mod build` (×2, `rm -f Cargo.lock` before each) | `SDK 0a875da … in ./.horizon/sdk`, byte-identical | `sdk-build.log`, `sdk-build-second.log`, `sdk-reproducible.log` |
| `cargo horizon-mod check elevatorid.hmod` | `elevatorid 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 139,378 B, sha256 `f17dcbc7…`, EXIT 0 | `sdk-check.log` |
| `cargo horizon-mod fits elevatorid.hmod --build nightly` | `0a875da  made for`, EXIT 0 (the pin: a tautology, kept for the record) | `sdk-fits.log` |
| `cargo horizon-mod fits elevatorid.hmod --build 0b14f8a…` | `0b14f8a  fits`, EXIT 0 | `sdk-fits-other.log` |
| `runtime.rs` carry | `ee6aa4ed…3025` in `src/` and inside the package (byte-identical to the retired file) | `sdk-entries.log` |
| in-game leg (`launcher-game.sh build`, `--offscreen`) | `PASS` + `EXIT:0` — travel, colour, arrival view, 16/16 recipes | `evidence/elevatorid-e2e/e2e-launcher.log` |
| control (same assertions, unmodified Nightly) | `FAIL: expected y=67 after jump, got 64.0` + `EXIT:1` | `e2e-launcher-control.log` |
| selftest, blocked target | `FAIL: expected y=64 …, got 70.0` + `EXIT:1` | `e2e-selftest.log` |
| selftest, this slice's family | `FAIL: expected yaw=33 …, got 270.0` + `EXIT:1` | `e2e-selftest-look.log` |
| `check-e2e-logs.py elevatorid-e2e --strict` | 4/4 ok | — |
| `verify-sdk-package.py elevatorid` | 1/1 | — |

The package artifact: **139,378 B**, SHA-256
`f17dcbc7f3f4df8aec1392fef3cb40af93bff7d4ba1e80df8317ea3a7048de0e`, **197 entries**
(5 root documents, 187 carried `assets/`+`data/` files, `src/lib.rs`, `src/arrival.rs`,
`src/runtime.rs`, `src/support.rs`, `uses.json`), **no `Cargo.lock`**.

The in-game leg launches `--offscreen` (not `--headless`): the recipe phase drives a crafting
table with `ctl click-slot`, which needs a renderer. The build was made from this tree and the
log shows `Compiling elevatorid (1 of 1)`; the packaged `src/*.rs` are byte-identical to the tree.

No Minecraft resources, Mojang files or player data were read or changed by these checks.
