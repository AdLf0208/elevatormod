#!/usr/bin/env bash
# In-game check for ElevatorMod 0.2.0 (jump up / sneak down).
#
# STATUS (2026-11-18, SDK migration): this scenario needs a game the **launcher** built with this
# flat SDK package — a native mod is compiled into `horizon-client`:
#
#   horizon-launcher native-build ports/elevatorid --instance <i> --trust-native-code
#
# then point `GAME=` at that build. `horizon-launcher` is not installed in this environment and no
# game exists at the pinned SDK (`0b14f8a`) here, so this migration did **not** re-run it; the
# 0.1.0 runs under `../_shared/evidence/elevatorid/` (e2e.log, e2e-selftest.log, e2e-control.log)
# are historical evidence of the same behaviour from the retired `.hnmod`, and `notes.md` records
# the missing run as a gap. The scenario and its assertions are format-independent.
#
# The flat package carries `assets/` and `data/` itself, so there is no `--dev-mod` and no embedded
# content to check; the elevators are simply blocks of the installed mod.
#
# The leg launches `--offscreen`, not `--headless`: the recipe phase drives a crafting table with
# `ctl click-slot`, which answers "no renderer yet" without one. That also keeps the leg local —
# the far build box has no renderer (`ports/_shared/remote-build.md`).
#
# The End, stone floor at y=63 (feet 64), elevators at y=63/66/69 in one column.
#  - jump: nearest target 66 -> feet y=67
#  - sneak: down to 63 -> feet y=64
#  - plain floor jump / sneak: no travel
#  - lone elevator: no target above -> normal jump, lands back
#  - stone above the middle elevator: jump skips to 69 -> feet y=70
#  - a second column (x=3) for the arrival view: a plain target (directional=false, facing=east)
#    keeps the look (yaw 33, pitch 40); the same target with directional=true turns to yaw 270
#    (east) and levels the pitch to 0
#  - a crafting table at 6,64,6: `tools/craft_check.py` crafts the shaped white recipe and all
#    fifteen redyes, asserting each output id/count and that the ingredients were consumed, with
#    eight wool and no pearl as the control that must find no result
#
# CONTROL_GAME=<an unmodified build> adds the differential leg: the same scene on a game without
# the mod has no `elevatorid:` blocks at all, so the jump stays at y=64.
# SELFTEST=1 keeps the old body-predicate expectation (64) for the blocked-target step, so the run
# must FAIL: the proof the assertion can fail.
#
# 0.2.2 adds the arrival view (upstream's `directional`/`facing`): a directional target turns the
# player to its facing and levels the pitch, a plain one keeps the view it arrived with — the same
# block, same facing value, only `directional` flipped, so the pair is its own differential.
# SELFTEST=look keeps the pre-0.2.2 view-kept expectation for the directional step and must FAIL.
#
# 0.2.3 (repin 11cd443) adds arrival motion (notes Gap 1): `PlayerRef::set_velocity` puts back
# the horizontal motion the `/tp`-style teleport drops, vertical stopped — upstream's
# setDeltaMovement(v.multiply(1,0,1)). Oracle measured before asserting (repin gate + probe):
# readout is `ctl state` .player.velocity[x,y,z] (blocks/tick); `/data Motion` does NOT set a
# player's client motion at this pin (server Motion stays [0,0,0]), so the harness manufactures
# motion by sprinting east on a long runway to STEADY state (measured: tick-counted walks are
# not repeatable through ctl latency, and releasing w decays velocity x0.594 per ground tick;
# two agreeing polls at steady state are latency-invariant). The ride is sneak-DOWN (a jump-up
# capture carries the client's jump boost -- measured vx 0.398 from a 0.1532 walk -- which the
# mod faithfully preserved; sneak captures plain walking motion). Up to 3 attempts. The first sample at arrival height must carry the captured
# rest position after the no-input slide from the teleport centre (x=0.5: a dropped motion
# rests exactly there), with the z axis unmoved. The arrival velocity sample is corroborating.
# SELFTEST=velocity inverts the expected sign and must FAIL. A `/tp`-zeroed arrival
# (pre-0.2.3 behaviour) reads vx=0.0 and fails as well.
#
# Evidence-only sound leg (slice after 0.2.3; no package change): the teleport
# sound `level.play_sound("elevatorid:teleport", target, SoundSource::Blocks,
# 1.0, 1.0)` (src/support.rs) is asserted in game. Gate probe measured the
# readout first (`ports/_shared/evidence/elevatorid-sound/probe-sound.log`):
# `ctl state` carries neither field (both null), `ctl status` (= control_status)
# carries `.heard` (per-event-id play counts) and `.sounds` (engine census
# only, not countable per event). Under this leg's muted launch
# (HORIZON_NO_AUDIO=1, --offscreen) `.heard["elevatorid:teleport"]` increments
# exactly +1 per ride (probe: ride1 1->2, plain-floor control +0, ride2 2->3),
# so no unmuting is needed. Assertions below are windowed deltas around the
# existing jump/sneak rides and the plain-floor control: each ride +1 exactly,
# the control window +0. SELFTEST=sound expects +0 on a ride and must FAIL
# (FAIL + EXIT:1) because the sound does arrive.
#
# Evidence-only loot leg (slice after sound; no package change): the 16 loot tables
# (data/elevatorid/loot_table/blocks/elevator_<colour>.json, each drops its own item x1)
# are re-asserted in game. Gate probes measured the route first
# (ports/_shared/evidence/elevatorid-loot/): in this leg's CREATIVE world `ctl break`
# drops nothing for elevator or stone alike (drops:{} -- vanilla creative suppression),
# so the leg switches to SURVIVAL with an iron pickaxe held (probe 3: elevator drops its
# own id, picked up after stepping onto the spot; stone drops its vanilla drop
# minecraft:cobblestone x1 -- hand-breaking stone drops {} at this pin, correct-tool gate).
# Each colour: setblock at (8,64,-6), read the placed state back, break it, step onto the
# spot, then assert parsed `ctl inventory` .counts[own id]==1 with the elevator total
# cumulative exact. Stone at the same spot is the differential: cobblestone x1 and no
# elevator change. SELFTEST=loot rotates the expected id one colour on (white expects
# orange) and must FAIL at the first colour. Creative is restored afterwards.
#
# 0.2.17 camo shape leg (c666da0: shapes_from_block_entity + BlockEntityRef::set_shapes):
# a stone slab adopted on an elevator must publish the slab's outline and collision from
# the elevator's block entity: the parsed `/elevatorid shape <pos>` readout, the standing
# height (64.5 on the slab vs 65 on the full-cube control), a walkable step (0.5 <= step
# height) where the cube blocks, and the same readout after a relaunch of the world.
# SELFTEST=shape expects the full cube on the camo'd elevator and must FAIL.
#
set -euo pipefail

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/elevatorid
# The control client must speak the same protocol as GAME. The campaign pin's shared pair is
# published at `ports/_shared/bin/horizon-c666da0/` (`ports/tools/shared-bin.sh env`), so CTL
# defaults to its `horizon-ctl`; point CTL elsewhere only at a horizon-ctl built from the same
# Horizon revision as GAME.
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-ee172b7/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.4.1}}
SOCK=${SOCK:-/tmp/opencode/elevatorid-e2e.sock}
SELFTEST=${SELFTEST:-0}

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client (a launcher build with this mod): $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d /tmp/opencode/elevatorid-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
feet_y() { ctl state | jq -r '.player.position[1]'; }
vel_csv() { ctl state | jq -r '.player.velocity | @csv'; }
state_yzv() { ctl state | jq -rc '[.player.position[1], .player.velocity[0], .player.velocity[1], .player.velocity[2], .player.on_ground] | @csv'; }
yaw() { ctl state | jq -r '.player.yaw'; }
pitch() { ctl state | jq -r '.player.pitch'; }
near() { awk -v a="$1" -v b="$2" 'BEGIN { d = a - b; if (d < 0) d = -d; exit !(d < 0.6) }'; }
# Teleport-sound readout (gate-measured): ctl status .heard["elevatorid:teleport"].
teleport_heard() { ctl status | jq -r '.heard["elevatorid:teleport"] // 0'; }
# Poll up to 20 ticks until the count exceeds $1; sets SOUND_LAST. The probe
# measured the increment on the first ~2-tick poll, so this is a latency
# allowance, not a search: no increment inside the window stays a loud +0.
wait_sound_window() {
    SOUND_LAST=$1
    for _ in $(seq 1 20); do
        ctl wait 1 >/dev/null
        SOUND_LAST=$(teleport_heard)
        [ "$SOUND_LAST" -gt "$1" ] && break
    done
    return 0
}
# assert_sound_delta <label> <baseline> <expected-delta>
assert_sound_delta() {
    local delta=$((SOUND_LAST - $2))
    echo "sound @$1: baseline=$2 now=$SOUND_LAST delta=$delta expected=$3 heard_all=$(ctl status | jq -c '.heard')"
    [ "$delta" = "$3" ] || fail "teleport sound @$1: expected delta $3, got $delta (baseline $2, now $SOUND_LAST)"
}
# Inventory tallies for the loot leg (ctl inventory .counts{item_id:n}; the same readout
# craft_check.py uses). Counts land on the next ticks after a break, so callers wait first.
inv_count() { ctl inventory | jq -r --arg id "$1" '.counts[$id] // 0'; }
elevator_total() { ctl inventory | jq -r '[.counts // {} | to_entries[] | select(.key | startswith("elevatorid:")) | .value] | add // 0'; }
# Two angles are the same turn when they differ by less than a degree, either spelling of the
# wrap (-90 is 270).
angle_near() {
    awk -v a="$1" -v b="$2" 'BEGIN { d = (a - b) % 360; if (d < 0) d += 360; if (d > 180) d = 360 - d; exit !(d < 1.0) }'
}

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" 2>/dev/null || true
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch <game> <world>
    cd "$SCRATCH"
    "$CTL" --socket "$SOCK" launch \
        --game "$1" --world "$2" --seed 20261102 --creative --offscreen --wait \
        --resources "$RES"
    ctl wait-ready 120
}

# The scene: floor and the three elevators, the player on the bottom one.
scene() {
    ctl command "execute in minecraft:the_end run tp @s 0.5 64 0.5"
    ctl wait 10
    ctl command "execute in minecraft:the_end run fill -12 63 -12 12 63 12 minecraft:stone"
    ctl command "execute in minecraft:the_end run fill -12 64 -12 12 72 12 minecraft:air"
    ctl command "execute in minecraft:the_end run kill @e[type=!player]"
    ctl command "execute in minecraft:the_end run setblock 0 63 0 elevatorid:elevator_white"
    ctl command "execute in minecraft:the_end run setblock 0 66 0 elevatorid:elevator_white"
    ctl command "execute in minecraft:the_end run setblock 0 69 0 elevatorid:elevator_white"
    ctl command "execute in minecraft:the_end run tp @s 0.5 64 0.5"
    # The End's exit portal puts a dragon egg at 0,64,0 when the player arrives; clear the column
    # so the scene is the elevator blocks and air.
    ctl command "execute in minecraft:the_end run setblock 0 64 0 minecraft:air"
    ctl command "execute in minecraft:the_end run setblock 0 65 0 minecraft:air"
    ctl wait 5
}

echo "== launch (The End, launcher-built game carrying the mod) =="
launch "$GAME" ElevatorE2E
scene

# SELFTEST=sound inverts the ride expectation (+0 instead of +1) and must FAIL
# at the first ride's sound assertion: the sound does arrive, exactly once.
sound_ride_expect=1
[ "$SELFTEST" = sound ] && sound_ride_expect=0

echo "== jump: nearest elevator above is 66 =="
s_base=$(teleport_heard); echo "sound baseline before jump ride: $s_base"
ctl jump
ctl wait 10
y=$(feet_y); echo "after jump: y=$y"
near "$y" 67 || fail "expected y=67 after jump, got $y"
wait_sound_window "$s_base"
assert_sound_delta "jump ride" "$s_base" "$sound_ride_expect"

echo "== sneak: down to 63 =="
s_base=$(teleport_heard); echo "sound baseline before sneak ride: $s_base"
ctl hold shift 0.2
ctl wait 10
y=$(feet_y); echo "after sneak: y=$y"
near "$y" 64 || fail "expected y=64 after sneak, got $y"
wait_sound_window "$s_base"
assert_sound_delta "sneak ride" "$s_base" "$sound_ride_expect"

echo "== control: plain floor, no elevator =="
s_ctrl=$(teleport_heard); echo "sound baseline before plain-floor control: $s_ctrl"
ctl command "execute in minecraft:the_end run tp @s 8.5 64 0.5"
ctl wait 5
ctl jump
ctl wait 10
y=$(feet_y); echo "plain-floor jump: y=$y"
near "$y" 64 || fail "a plain-floor jump travelled (y=$y)"
ctl hold shift 0.2
ctl wait 10
y=$(feet_y); echo "plain-floor sneak: y=$y"
near "$y" 64 || fail "a plain-floor sneak travelled (y=$y)"
# Same window, no ride: the teleport sound must not increment at all (+0),
# in SELFTEST=sound mode too (that mode already failed at the ride above).
wait_sound_window "$s_ctrl"
assert_sound_delta "plain-floor control (no ride)" "$s_ctrl" 0

echo "== control: lone elevator has no target above =="
ctl command "execute in minecraft:the_end run setblock 6 63 0 elevatorid:elevator_red"
ctl command "execute in minecraft:the_end run tp @s 6.5 64 0.5"
ctl wait 5
ctl jump
ctl wait 10
y=$(feet_y); echo "lone-elevator jump: y=$y"
near "$y" 64 || fail "a lone elevator travelled (y=$y)"

echo "== obstruction: stone above 66 makes the jump skip to 69 =="
ctl command "execute in minecraft:the_end run setblock 0 67 0 minecraft:stone"
ctl command "execute in minecraft:the_end run tp @s 0.5 64 0.5"
ctl wait 5
ctl jump
ctl wait 10
y=$(feet_y); echo "blocked-target jump: y=$y"
# The recorded failing case of the 0.1.0 body predicate: a jump clipped under the 2-block ceiling
# reported a fall, so the run stayed at 64. SELFTEST=1 keeps that old expectation and must fail,
# proving the assertion is not vacuous.
expected=70
[ "$SELFTEST" = 1 ] && expected=64
# The hosted workflow accepts an inverted leg only when its log carries the marker
# "(selftest, must fail)" for SELFTEST=1 (or "(selftest: must fail)" for a family name).
if [ "$SELFTEST" = 1 ]; then
    near "$y" 64 || fail "expected y=64 (skipping the blocked 66), got $y (selftest, must fail)"
else
    near "$y" 70 || fail "expected y=70 (skipping the blocked 66), got $y"
fi

echo "== colour: a red landing at 66 is skipped, the white one at 69 is taken =="
ctl command "execute in minecraft:the_end run setblock 0 67 0 minecraft:air"
ctl command "execute in minecraft:the_end run setblock 0 66 0 elevatorid:elevator_red"
ctl command "execute in minecraft:the_end run tp @s 0.5 64 0.5"
ctl wait 5
ctl jump
ctl wait 10
y=$(feet_y); echo "same-colour jump past red at 66: y=$y"
near "$y" 70 || fail "expected y=70 (the white elevator at 69), got $y"

echo "== colour control: no same-colour target above means no travel =="
ctl command "execute in minecraft:the_end run setblock 0 69 0 elevatorid:elevator_red"
ctl command "execute in minecraft:the_end run tp @s 0.5 64 0.5"
ctl wait 5
ctl jump
ctl wait 10
y=$(feet_y); echo "all-red-above jump: y=$y"
near "$y" 64 || fail "a jump landed on another colour's elevator (y=$y)"

echo "== suffocation: the block's own rule decides skip vs ride =="
# Gate (../_shared/evidence/elevatorid-suff-union/gate-camo-mobspawn.log,
# scan.log): upstream isValidPos = !above.isSuffocating(...), and the pin's
# per-block rule (horizon-client/src/mobs/suffocation.rs::bind, a port of
# Blocks' registrations) is: farmland/dirt_path/mud/soul_sand ALWAYS; piston
# iff retracted; mangrove_roots/moving_piston NEVER; glass, tinted glass,
# stained glass, copper grates and leaves NEVER; shulker boxes iff closed;
# every other block iff in #minecraft:causes_suffocation AND its collision
# shape covers the cell (the union, not one box). The union question is closed
# by measurement: no 26.3 shape is multi-box and covering, and the pin's
# decomposition merges any covering union into the full box (scan.log: 0
# mismatches over 30,157 states). So the cases below are the rules that
# actually differ: farmland covers nothing yet always suffocates; glass,
# leaves and chorus_flower (full shape, not in the tag) do not suffocate;
# stairs and a slab neither cover nor suffocate; stone is the tagged covering
# control. A ride lands above the 66 target (y=67, or 68 if the game ejects
# the body from the covering non-suffocating block); a skip leaves 64 only if
# nothing is above, but 69 is still there, so a skip reads y=70.
# SELFTEST=suff inverts farmland (expects the ride) and must FAIL naming the
# observed y.
ctl command "execute in minecraft:the_end run setblock 0 66 0 elevatorid:elevator_white"
ctl command "execute in minecraft:the_end run setblock 0 69 0 elevatorid:elevator_white"
mark=""
[ "$SELFTEST" = suff ] && mark=" (selftest: must fail)"
suff_case() { # <label> <block-at-0-67-0> <ride|skip>
    ctl command "execute in minecraft:the_end run setblock 0 67 0 $2" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s 0.5 64 0.5" >/dev/null
    ctl wait 5
    placed=$(ctl block 0 67 0 | jq -r '.name // .state')
    ctl jump
    ctl wait 10
    y=$(feet_y)
    echo "suff $1: block67=$placed jump y=$y (expected $3)"
    case "$3" in
    ride) awk -v y="$y" 'BEGIN { exit !(y > 66.4 && y < 69.4) }' || fail "suff $1: expected a ride above the 66 target, got y=$y$mark" ;;
    skip) near "$y" 70 || fail "suff $1: expected y=70 (skipped to the 69 target), got y=$y$mark" ;;
    esac
}
suff_farmland=skip
[ "$SELFTEST" = suff ] && suff_farmland=ride
suff_case farmland minecraft:farmland "$suff_farmland"
suff_case stone minecraft:stone skip
suff_case glass minecraft:glass ride
suff_case leaves minecraft:oak_leaves ride
suff_case chorus_flower minecraft:chorus_flower ride
suff_case stairs minecraft:oak_stairs ride
suff_case slab "minecraft:oak_slab[type=bottom]" ride
suff_case air minecraft:air ride
echo "== suffocation origin: a covering cell above the origin aborts the ride =="
# Player stands on a stone cell at y64 (feet 65); the origin scan finds the
# elevator at 63 two cells below the feet, and the stone directly above that
# origin suffocates it, so upstream returns no origin and no ride happens
# (ElevatorHandler.java:81-83). Clearing the stone lands the player on the
# 63 elevator itself and the same jump rides to 66: the pair is the
# differential, and the abort leg's jump is unclipped (headroom above feet 65).
ctl command "execute in minecraft:the_end run setblock 0 67 0 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 0 64 0 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 0.5 65 0.5" >/dev/null
ctl wait 10
ctl jump
ctl wait 10
y=$(feet_y); echo "suff origin-abort stone above 63: y=$y (expected 65, landed back on the stone)"
near "$y" 65 || fail "suff origin stone: expected y=65 (abort, no ride), got $y"
ctl command "execute in minecraft:the_end run setblock 0 64 0 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 0.5 65 0.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 10
y=$(feet_y); echo "suff origin control air above 63: y=$y (expected 67, ride to 66)"
near "$y" 67 || fail "suff origin air: expected y=67 (ride), got $y"
ctl command "execute in minecraft:the_end run setblock 0 64 0 minecraft:air" >/dev/null
ctl wait 5

echo "== arrival view: a plain elevator keeps the view it arrived with =="
ctl command "execute in minecraft:the_end run setblock 3 63 0 elevatorid:elevator_white"
ctl command "execute in minecraft:the_end run setblock 3 66 0 elevatorid:elevator_white[directional=false,facing=east]"
ctl wait 5
state=$(ctl block 3 66 0 | jq -r '.state')
echo "plain target state: $state"
case "$state" in *"facing=east"*) ;; *) fail "the plain target lost its declared facing: $state" ;; esac
case "$state" in *"directional=false"*) ;; *) fail "the plain target is not directional=false: $state" ;; esac
ctl command "execute in minecraft:the_end run tp @s 3.5 64 0.5"
ctl wait 5
ctl look 33 40
ctl wait 5
ctl jump
ctl wait 10
y=$(feet_y); a=$(yaw); p=$(pitch)
echo "plain jump: y=$y yaw=$a pitch=$p"
near "$y" 67 || fail "expected y=67 on the plain elevator, got $y"
angle_near "$a" 33 || fail "a plain elevator turned the player (yaw=$a, expected 33 kept)"
near "$p" 40 || fail "a plain elevator levelled the pitch (pitch=$p, expected 40 kept)"

echo "== arrival view: a directional elevator turns you to its facing and levels the pitch =="
ctl command "execute in minecraft:the_end run setblock 3 66 0 elevatorid:elevator_white[directional=true,facing=east]"
ctl wait 5
state=$(ctl block 3 66 0 | jq -r '.state')
echo "directional target state: $state"
case "$state" in *"facing=east"*) ;; *) fail "the directional target lost facing=east: $state" ;; esac
case "$state" in *"directional=true"*) ;; *) fail "the directional target is not directional=true: $state" ;; esac
ctl command "execute in minecraft:the_end run tp @s 3.5 64 0.5"
ctl wait 5
ctl look 33 40
ctl wait 5
ctl jump
ctl wait 10
y=$(feet_y); a=$(yaw); p=$(pitch)
# Same block, same facing value, only `directional` flipped from the plain phase above, so the
# two phases are each other's differential. SELFTEST=look keeps the pre-0.2.2 view-kept
# expectation and must fail, proving this assertion is not vacuous.
expected_yaw=270; expected_pitch=0
if [ "$SELFTEST" = look ]; then expected_yaw=33; expected_pitch=40; fi
echo "directional jump: y=$y yaw=$a pitch=$p (expected yaw=$expected_yaw pitch=$expected_pitch)"
near "$y" 67 || fail "expected y=67 on the directional elevator, got $y"
angle_near "$a" "$expected_yaw" || fail "expected yaw=$expected_yaw after a directional ride, got $a"
near "$p" "$expected_pitch" || fail "expected pitch=$expected_pitch after a directional ride, got $p"

echo "== arrival motion: a ride keeps the horizontal motion and stops the vertical (0.2.3) =="
# Restore the main column to all-white with clear cells above each landing.
ctl command "execute in minecraft:the_end run setblock 0 63 0 elevatorid:elevator_white"
ctl command "execute in minecraft:the_end run setblock 0 66 0 elevatorid:elevator_white"
ctl command "execute in minecraft:the_end run setblock 0 67 0 minecraft:air"
ctl command "execute in minecraft:the_end run setblock 0 69 0 elevatorid:elevator_white"
ctl command "execute in minecraft:the_end run setblock 0 70 0 minecraft:air"
# Sneak-down ride (not jump-up): the capture tick carries no jump boost (run 4 measured a
# jump-up arrival of vx=0.398 from a 0.1532 walking capture -- the client's jump tick reports
# boosted motion and the mod preserved exactly that; faithful, but a muddy oracle). A runway
# at y=66 (stone, with the elevator re-set into it) lets the player walk east at feet 67 and
# sneak down to the 63 elevator.
ctl command "execute in minecraft:the_end run fill -12 66 -2 12 66 2 minecraft:stone"
ctl command "execute in minecraft:the_end run setblock 0 66 0 elevatorid:elevator_white"
ctl command "execute in minecraft:the_end run fill -12 67 -2 12 72 2 minecraft:air"
ctl command "execute in minecraft:the_end run tp @s -11.5 67 0.5"
ctl look 270 0
ctl wait 5
for _ in $(seq 1 40); do
    [ "$(ctl state | jq -r '.player.on_ground')" = true ] && break
    ctl wait 2 >/dev/null
done
echo "baseline velocity=$(vel_csv) position=$(ctl state | jq -rc '.player.position')"
# Manufacture eastward motion at STEADY state (runs 1-2 measured that tick-counted walks are
# not repeatable through ctl latency: wait 4 advanced ~6 ticks and stopped at x=0.85,
# vx=0.107). Sprint east on the long stone runway until two polls agree (steady velocity is
# latency-invariant), capture that as the oracle, then jump at the column edge. The jump may
# execute one block early/late under latency, so the attempt retries from the west up to 3
# times; a missed jump is loud in the samples (no arrival), never silently passed.
arr_vx=""; arr_vz=""; cap_vx=""; cap_vz=""
for attempt in 1 2 3; do
    echo "== motion attempt $attempt: sprint to steady state, jump at the column =="
    ctl key w down
    ctl key ctrl down
    prev_vx=0; steady=0
    for i in $(seq 1 60); do
        ctl wait 1 >/dev/null
        s=$(ctl state | jq -rc '[.player.position[0], .player.velocity[0], .player.velocity[2]] | @csv')
        x=$(echo "$s" | cut -d, -f1); vx=$(echo "$s" | cut -d, -f2); vz=$(echo "$s" | cut -d, -f3)
        echo "  run t+$i x=$x vx=$vx vz=$vz"
        # Steady state (measured run 3: walking vx settles at 0.15321679... within 1e-4 by
        # poll 6; ctrl-sprint does not engage through ctl keys, which does not matter -- any
        # steady value is latency-invariant). Record it, keep running, and only jump at the
        # column edge: polls land ~0.3-1.4 blocks apart, and the three ctl calls before the
        # sneak edge advance the player ~0.1-0.25 more, so x>=-0.10 puts the sneak tick
        # inside block 0 across that latency range (a -0.35 trigger was measured to land at
        # x=-0.095, block -1, on the slower Sengi runner; the other attempts retry, loudly).
        if awk -v v="$vx" -v p="$prev_vx" 'BEGIN { d = v - p; if (d < 0) d = -d; exit !(v > 0.14 && d < 0.001) }'; then
            cap_vx=$vx; cap_vz=$vz; steady=1
            echo "  steady capture oracle vx=$cap_vx vz=$cap_vz at x=$x"
        fi
        prev_vx=$vx
        if [ "$steady" = 1 ] && awk -v x="$x" 'BEGIN { exit !(x >= -0.10) }'; then
            echo "  sneak trigger at x=$x (capture vx=$cap_vx)"
            break
        fi
        if awk -v x="$x" 'BEGIN { exit !(x >= 1.5) }'; then
            echo "  overshot the column without reaching steady state"
            break
        fi
    done
    # Release w/ctrl FIRST, then the sneak press: ctl latency between the calls can then
    # only decay the captured velocity by ground-friction ticks (x0.594 each, measured),
    # never add post-arrival input accel (run 7's attempt 2: w held 2-3 ticks past the
    # teleport slid to x=1.226 vs the clean 0.896 -- that contamination is excluded here).
    ctl key w up
    ctl key ctrl up
    ctl key shift down
    if [ "$steady" != 1 ]; then
        echo "  attempt $attempt: no steady capture, resetting"
        ctl release >/dev/null 2>&1 || true
        ctl command "execute in minecraft:the_end run tp @s -11.5 67 0.5"
        ctl wait 10
        continue
    fi
    # Poll to rest. The teleport centres x/z on the target block (0.5, 0.5); with no input
    # the preserved eastward velocity slides the player east until ground friction stops
    # them (measured decay x0.594/tick on stone: runs 1-2). A /tp-dropped motion stops at
    # exactly x=0.5. The rest position is the integral of the arrival velocity, so this
    # oracle is exact regardless of which tick a poll lands on (run 5's first arrival
    # sample, vx=0.0243, was already ~3 friction ticks decayed -- timing, not behaviour).
    arrived_at=""; arr_vx=""; arr_vz=""; stop_x=""; stop_z=""
    for i in $(seq 1 40); do
        ctl wait 1 >/dev/null
        s=$(ctl state | jq -rc '[.player.position[0], .player.position[1], .player.position[2], .player.velocity[0], .player.velocity[1], .player.velocity[2], .player.on_ground] | @csv')
        echo "  slide t+$i x,y,z,vx,vy,vz,ground=$s"
        sx=$(echo "$s" | cut -d, -f1); sy=$(echo "$s" | cut -d, -f2); sz=$(echo "$s" | cut -d, -f3)
        svx=$(echo "$s" | cut -d, -f4); svy=$(echo "$s" | cut -d, -f5); svz=$(echo "$s" | cut -d, -f6); sgr=$(echo "$s" | cut -d, -f7)
        if [ -z "$arrived_at" ] && awk -v v="$sy" 'BEGIN { exit !(v <= 64.9) }'; then
            arrived_at=$i; arr_vx=$svx; arr_vz=$svz
            echo "  arrival sample t+$i vx=$arr_vx vz=$arr_vz (capture vx=$cap_vx vz=$cap_vz)"
            ctl key shift up
        fi
        if [ -n "$arrived_at" ] && [ "$sgr" = true ] && awk -v v="$svx" 'BEGIN { d = (v < 0) ? -v : v; exit !(d < 0.01) }'; then
            stop_x=$sx; stop_z=$sz
            echo "  rest at x=$stop_x z=$stop_z (teleport centre 0.5,0.5; capture vx=$cap_vx)"
            break
        fi
    done
    ctl release >/dev/null 2>&1 || true
    [ -n "$stop_x" ] && break
    echo "  attempt $attempt: sneak executed outside the column or no rest reached, resetting"
    ctl command "execute in minecraft:the_end run tp @s -11.5 67 0.5"
    ctl wait 10
done
[ -n "$stop_x" ] || fail "no rest sample after a ride in 3 attempts (sneak never executed inside the column, or the slide never settled)"
# Exact assertions on the parsed rest position (both axes) plus the arrival velocity sample:
# eastward slide from the 0.5 centre by the preserved motion (a /tp-zeroed arrival rests at
# exactly 0.5), no sideways slide at all, and a positive arrival vx (zero is the pre-0.2.3
# behaviour). SELFTEST=velocity expects a WESTWARD slide and must FAIL.
exp_lo=0.62; exp_hi=0.95
if [ "$SELFTEST" = velocity ]; then exp_lo=0.10; exp_hi=0.40; fi
awk -v v="$stop_x" -v lo="$exp_lo" -v hi="$exp_hi" 'BEGIN { exit !(v >= lo && v <= hi) }' \
    || fail "rest x=$stop_x is not the preserved-motion slide in [$exp_lo,$exp_hi] from centre 0.5 (capture vx=$cap_vx; a dropped motion rests at 0.5)"
awk -v v="$stop_z" 'BEGIN { d = v - 0.5; if (d < 0) d = -d; exit !(d < 0.03) }' \
    || fail "the ride slid sideways (rest z=$stop_z, teleport centre 0.5)"
awk -v v="$arr_vx" 'BEGIN { exit !(v > 0.01) }' \
    || fail "arrival vx=$arr_vx is the zero a /tp-style teleport leaves (capture vx=$cap_vx)"
echo "arrival motion preserved: capture vx=$cap_vx vz=$cap_vz -> arrival vx=$arr_vx vz=$arr_vz, rest x=$stop_x z=$stop_z"

echo "== recipes: the shaped white recipe and all fifteen redyes craft and consume their inputs =="
ctl command "execute in minecraft:the_end run tp @s 6.5 64 6.5"
ctl wait 5
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" 6 64 6 || fail "the recipe check failed"
ctl command "execute in minecraft:the_end run setblock 6 64 6 minecraft:air"
ctl command "clear @s"
ctl wait 5

echo "== loot tables: every placed elevator drops its own id x1 (survival, pickaxe held) =="
# Route measured at the gate (evidence/elevatorid-loot/probe-loot*.log): creative break
# drops nothing at this pin, so switch to survival with an iron pickaxe in hand. The block
# is read back before the break, the break reply (ok + block_before) is parsed, the player
# steps onto the drop spot, and the picked-up count is read from ctl inventory .counts.
# SELFTEST=loot expects the NEXT colour's id and must FAIL at white (orange count is 0).
ctl command "execute in minecraft:the_end run gamemode survival @s" >/dev/null
ctl give minecraft:iron_pickaxe 1 >/dev/null
ctl wait 3
ctl select minecraft:iron_pickaxe >/dev/null
ctl wait 3
loot_colours=(white orange magenta light_blue yellow lime pink gray light_gray cyan purple blue brown green red black)
loot_idx=0
for colour in "${loot_colours[@]}"; do
    own_id="elevatorid:elevator_${colour}"
    expected_id=$own_id
    if [ "$SELFTEST" = loot ]; then
        expected_id="elevatorid:elevator_${loot_colours[$(( (loot_idx + 1) % 16 ))]}"
    fi
    ctl command "execute in minecraft:the_end run setblock 8 64 -6 $own_id" >/dev/null
    ctl wait 3
    placed=$(ctl block 8 64 -6 | jq -r '.state')
    case "$placed" in *"$own_id"*) ;; *) fail "loot $colour: placed block reads back '$placed', not $own_id" ;; esac
    ctl command "execute in minecraft:the_end run tp @s 8.5 64 -4.5" >/dev/null
    ctl wait 3
    reply=$(ctl break 8 64 -6 --timeout 60)
    echo "loot $colour break: $reply"
    [ "$(echo "$reply" | jq -r '.ok')" = true ] || fail "loot $colour: ctl break not ok: $reply"
    case "$(echo "$reply" | jq -r '.block_before')" in *"$own_id"*) ;; *) fail "loot $colour: break block_before is not $own_id: $reply" ;; esac
    ctl wait 10
    ctl command "execute in minecraft:the_end run tp @s 8.5 64 -5.5" >/dev/null
    ctl wait 10
    got=$(inv_count "$expected_id")
    total=$(elevator_total)
    echo "loot $colour: counts[$expected_id]=$got elevator_total=$total cumulative_expect=$((loot_idx + 1)) counts=$(ctl inventory | jq -c '.counts')"
    [ "$got" = 1 ] || fail "loot $colour: expected $expected_id x1 in inventory, got $got (counts=$(ctl inventory | jq -c '.counts'))"
    [ "$total" = $((loot_idx + 1)) ] || fail "loot $colour: elevator total $total, expected cumulative $((loot_idx + 1))"
    loot_idx=$((loot_idx + 1))
done

echo "== loot differential: stone drops its own vanilla drop (cobblestone), never an elevator =="
ctl command "execute in minecraft:the_end run setblock 8 64 -6 minecraft:stone" >/dev/null
ctl wait 3
ctl command "execute in minecraft:the_end run tp @s 8.5 64 -4.5" >/dev/null
ctl wait 3
reply=$(ctl break 8 64 -6 --timeout 60)
echo "loot stone break: $reply"
ctl wait 10
ctl command "execute in minecraft:the_end run tp @s 8.5 64 -5.5" >/dev/null
ctl wait 10
cobble=$(inv_count "minecraft:cobblestone")
total=$(elevator_total)
echo "loot stone: cobblestone=$cobble elevator_total=$total counts=$(ctl inventory | jq -c '.counts')"
[ "$cobble" = 1 ] || fail "loot stone differential: expected minecraft:cobblestone x1 (stone's own drop), got $cobble"
[ "$total" = 16 ] || fail "loot stone differential: elevator total changed to $total (stone must drop no elevator)"
ctl command "execute in minecraft:the_end run gamemode creative @s" >/dev/null
ctl command "clear @s"
ctl wait 5

echo "== fall distance: a mid-fall sneak ride lands without the interrupted fall's damage =="
# Gate (../_shared/evidence/elevatorid-falldist/falldist-gate.log): upstream
# TeleportPacket.java:90-91 zeroes the vertical velocity but (26.3 Entity
# bytecode: no resetFallDistance anywhere in the teleport path) never resets
# the fall distance, and the pin's teleport leaves it too — so a sneak ride
# triggered mid-fall used to land on the target top still carrying the fall
# the ride interrupted. The port resets fall distance on arrival; parsed
# health (ctl status .player.health) proves it, and a plain-fall control on
# stone below proves the readout can drop. SELFTEST=falldist expects the old
# retained-fall health (13) and must FAIL naming the observed health.
health_now() { ctl status | jq -r '.player.health'; }
ctl command "execute in minecraft:the_end run gamemode survival @s" >/dev/null
ctl wait 5
h0=$(health_now); echo "fall-ride health before: $h0"
awk -v h="$h0" 'BEGIN { exit !(h >= 19.5) }' || fail "expected full health before the fall ride, got $h0"
ride_ok=false
trigger_y=""
for attempt in 1 2 3; do
    ctl command "execute in minecraft:the_end run tp @s 0.5 80 0.5" >/dev/null
    ctl wait 2
    for _ in $(seq 1 80); do
        st=$(ctl state)
        y_try=$(echo "$st" | jq -r '.player.position[1]')
        if awk -v y="$y_try" 'BEGIN { exit !(y <= 72 && y > 66.5) }'; then trigger_y=$y_try; break; fi
        [ "$(echo "$st" | jq -r '.player.on_ground')" = true ] && break
    done
    if [ -z "$trigger_y" ]; then
        echo "  fall attempt $attempt: never in the sneak window (last y=$y_try), retrying"
        ctl command "execute in minecraft:the_end run effect give @s minecraft:instant_health 1 5 true" >/dev/null
        ctl wait 10
        h0=$(health_now)
        continue
    fi
    echo "  fall attempt $attempt: sneak pressed mid-fall at y=$trigger_y"
    ctl key shift down >/dev/null
    ctl wait 5
    ctl key shift up >/dev/null
    ctl wait 15
    y=$(feet_y); h1=$(health_now)
    echo "  fall attempt $attempt: after ride y=$y health=$h1 (before=$h0)"
    if near "$y" 64 || near "$y" 67; then ride_ok=true; break; fi
    echo "  fall attempt $attempt: sneak never executed inside the column, retrying"
    ctl command "execute in minecraft:the_end run effect give @s minecraft:instant_health 1 5 true" >/dev/null
    ctl wait 10
    h0=$(health_now)
    trigger_y=""
done
[ "$ride_ok" = true ] || fail "no mid-fall sneak ride executed in 3 attempts (last y=$y health=$h1)"
exp_h=20
[ "$SELFTEST" = falldist ] && exp_h=13
awk -v a="$h1" -v b="$exp_h" 'BEGIN { d = a - b; if (d < 0) d = -d; exit !(d < 0.6) }' || fail "fall ride health: expected $exp_h, observed $h1 (before=$h0, sneak pressed at y=$trigger_y)"
echo "== fall control: a plain fall onto stone takes damage (the health readout is live) =="
ctl command "execute in minecraft:the_end run tp @s 8.5 80 0.5" >/dev/null
ctl wait 2
for _ in $(seq 1 80); do
    [ "$(ctl state | jq -r '.player.on_ground')" = true ] && break
    ctl wait 2 >/dev/null
done
ctl wait 10
hc=$(health_now)
echo "fall control: health after plain fall=$hc (ride health was $h1)"
awk -v h="$hc" -v b="$h1" 'BEGIN { exit !(h < b - 0.5) }' || fail "plain-fall control took no damage (health $hc vs ride $h1): the health readout or fall damage is inert"
ctl command "execute in minecraft:the_end run effect give @s minecraft:instant_health 1 5 true" >/dev/null
ctl command "execute in minecraft:the_end run gamemode creative @s" >/dev/null
ctl wait 5

echo "== arrow overlay: directional+show_arrow draws the arrow on top, hidden shows none =="
# Gate (evidence/elevatorid-arrowoverlay/arrow-gate.log): upstream appends the
# standalone arrow model (one quad just above the block, rotated by facing) iff
# directional && show_arrow. At this pin it is a blockstate variant model (cube +
# arrow quad); the state readback proves the variant key, the screenshots (read
# back by the agent after the run) prove the drawing, and near-black pixel counts
# in the top-face crop corroborate. SELFTEST=arrow expects zero arrow pixels on
# the shown elevator and must FAIL naming the observed count.
SHOTDIR=$CLONE/ports/_shared/evidence/elevatorid-arrowoverlay/shots
mkdir -p "$SHOTDIR"
arrow_pixels() { # file -> near-black pixels in the central crop (the arrow glyph)
    python3 - "$1" <<'ARROWPY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGB")
w, h = im.size
crop = im.crop((int(w*0.4), int(h*0.35), int(w*0.6), int(h*0.65)))
px = list(crop.getdata())
print(sum(1 for r, g, b in px if r < 30 and g < 30 and b < 30))
ARROWPY
}
ctl command "execute in minecraft:the_end run setblock 12 66 -6 minecraft:glowstone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 10 67 -5 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 10 66 -6 elevatorid:elevator_white[directional=true,facing=east,show_arrow=true]" >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
echo "  shown state: $state"
case "$state" in *directional=true*) ;; *) fail "the shown elevator lost directional=true: $state" ;; esac
case "$state" in *"show_arrow=true"*) ;; *) fail "the shown elevator lost show_arrow=true: $state" ;; esac
case "$state" in *"facing=east"*) ;; *) fail "the shown elevator lost facing=east: $state" ;; esac
ctl command "execute in minecraft:the_end run tp @s 10.5 68 -4.5" >/dev/null
ctl wait 10
ctl look-at block 10 66 -6 >/dev/null
ctl wait 10
ctl screenshot "$SHOTDIR/arrow-true.png" >/dev/null
true_px=$(arrow_pixels "$SHOTDIR/arrow-true.png")
echo "  arrow-true screenshot: $SHOTDIR/arrow-true.png dark_pixels=$true_px"
ctl command "execute in minecraft:the_end run setblock 10 66 -6 elevatorid:elevator_white[directional=true,facing=east,show_arrow=false]" >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
echo "  hidden state: $state"
case "$state" in *"show_arrow=false"*) ;; *) fail "the hidden elevator lost show_arrow=false: $state" ;; esac
ctl look-at block 10 66 -6 >/dev/null
ctl wait 10
ctl screenshot "$SHOTDIR/arrow-false.png" >/dev/null
false_px=$(arrow_pixels "$SHOTDIR/arrow-false.png")
echo "  arrow-false screenshot: $SHOTDIR/arrow-false.png dark_pixels=$false_px"
if [ "$SELFTEST" = arrow ]; then
    [ "$true_px" = 0 ] || fail "SELFTEST: expected 0 arrow pixels on the shown elevator, saw $true_px (the arrow is drawn)"
else
    [ "$true_px" -ge 50 ] || fail "the shown elevator drew no arrow (dark_pixels=$true_px, expected >=50)"
    # False-frame dark pixels are chat-overlay text strokes inside the crop
    # (measured 13 and 117 across runs, no glyph visible in either frame; the
    # vision read is primary). The shown glyph count must dwarf that noise.
    [ "$false_px" -lt $((true_px / 2)) ] || fail "the hidden elevator still drew an arrow (dark_pixels=$false_px vs shown $true_px)"
fi
ctl command "execute in minecraft:the_end run setblock 12 66 -6 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 10 67 -5 minecraft:air" >/dev/null
ctl wait 5

echo "== options GUI: right-click opens it, hide-arrow toggle flips the state =="
# Gate (evidence/elevatorid-optionsgui/optionsgui-gate.log): upstream opens the
# options screen from useItemOn's else-branch; ours opens the chest-menu
# encoding from the elevator click part. Parsed ctl screen proves title/slots;
# a click-slot flip proves the write path (parsed state + menu refresh), and
# screenshots prove the arrow follows. SELFTEST=gui expects show_arrow to stay
# true after the flip click and must FAIL naming the observed state.
ctl command "execute in minecraft:the_end run setblock 10 67 -5 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 12 66 -6 minecraft:glowstone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 10 66 -6 elevatorid:elevator_white[directional=true,facing=east,show_arrow=true]" >/dev/null
ctl wait 15
ctl command "execute in minecraft:the_end run tp @s 10.5 68 -4.5" >/dev/null
ctl wait 10
ctl look-at block 10 66 -6 >/dev/null
ctl wait 5
ctl interact 10 66 -6 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
echo "  screen: $screen_json"
# The mod menu is titled by its block (open_block_menu's display name), not by
# the retired chest encoding's literal. SELFTEST=widget expects the old chest
# title and must FAIL naming the observed screen.
screen_name=$(printf '%s' "$screen_json" | jq -r '.screen')
screen_title=$(printf '%s' "$screen_json" | jq -r '[.title[]?.text] | join("")')
echo "  menu screen: screen=$screen_name title='$screen_title'"
if [ "$SELFTEST" = widget ]; then
    case "$screen_title" in
        *"Elevator Options"*) ;;
        *) fail "SELFTEST=widget: expected the chest encoding's title 'Elevator Options', observed screen '$screen_name' title '$screen_title' (selftest: must fail)" ;;
    esac
fi
case "$screen_title" in *"White Elevator"*) ;; *) fail "the options menu did not open titled by its block (screen=$screen_name title='$screen_title')" ;; esac
slot_item() { ctl screen | jq -r --argjson n "$1" '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[$n].item // "none"'; }
s0=$(slot_item 0); s1=$(slot_item 1); s2=$(slot_item 2); s3=$(slot_item 3); s4=$(slot_item 4); s5=$(slot_item 5); s6=$(slot_item 6); s7=$(slot_item 7)
echo "  menu slots[0..7]: $s0 $s1 $s2 $s3 $s4 $s5 $s6 $s7"
[ "$s0" = "minecraft:compass" ] || fail "slot0 directional indicator is $s0, expected minecraft:compass"
[ "$s1" = "minecraft:arrow" ] || fail "slot1 hide-arrow indicator is $s1, expected minecraft:arrow (shown)"
[ "$s2" = "minecraft:red_dye" ] || fail "slot2 north indicator is $s2, expected minecraft:red_dye"
[ "$s3" = "minecraft:barrier" ] || fail "slot3 east indicator is $s3, expected minecraft:barrier (current facing inactive)"
[ "$s4" = "minecraft:green_dye" ] || fail "slot4 south indicator is $s4, expected minecraft:green_dye"
[ "$s5" = "minecraft:blue_dye" ] || fail "slot5 west indicator is $s5, expected minecraft:blue_dye"
[ "$s6" = "minecraft:barrier" ] || fail "slot6 reset-camo indicator is $s6, expected minecraft:barrier"
[ "$s7" = "minecraft:stick" ] || fail "slot7 use-xp indicator is $s7, expected minecraft:stick (off)"
s8=$(slot_item 8)
[ "$s8" = "minecraft:iron_nugget" ] || fail "slot8 xp-amount indicator is $s8, expected minecraft:iron_nugget (amount 1)"
hide_slot=$(ctl screen | jq -r '[.slots[] | select(.item == "minecraft:arrow")] | first | .slot // -1')
[ "$hide_slot" != "-1" ] || fail "no arrow-item slot to click in the options menu"
ctl click-slot "$hide_slot" >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
echo "  after hide-arrow click: $state"
case "$state" in *"show_arrow=false"*) ;; *) fail "the GUI flip did not hide the arrow: $state" ;; esac
s1_after=$(slot_item 1)
echo "  menu slot1 after flip: $s1_after"
[ "$s1_after" = "minecraft:barrier" ] || fail "the menu did not refresh after the flip (slot1=$s1_after)"
ctl close >/dev/null
ctl wait 5
ctl look-at block 10 66 -6 >/dev/null
ctl wait 10
ctl screenshot "$SHOTDIR/gui-arrow-gone.png" >/dev/null
gone_px=$(arrow_pixels "$SHOTDIR/gui-arrow-gone.png")
echo "  gui-arrow-gone screenshot: $SHOTDIR/gui-arrow-gone.png dark_pixels=$gone_px (shown control was 470/364)"
[ "$gone_px" -lt 235 ] || fail "the arrow is still drawn after the GUI flip (dark_pixels=$gone_px)"
echo "== options GUI: flip back restores the arrow =="
ctl look-at block 10 66 -6 >/dev/null
ctl wait 5
ctl interact 10 66 -6 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
echo "  screen reopened: $screen_json"
echo "  (flipping back via the same slot $hide_slot)"
ctl click-slot "$hide_slot" >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
echo "  after flip-back click: $state"
case "$state" in *"show_arrow=true"*) ;; *) fail "the flip-back click did not restore the arrow: $state" ;; esac
ctl close >/dev/null
ctl wait 5
ctl look-at block 10 66 -6 >/dev/null
ctl wait 10
ctl screenshot "$SHOTDIR/gui-arrow-back.png" >/dev/null
back_px=$(arrow_pixels "$SHOTDIR/gui-arrow-back.png")
echo "  gui-arrow-back screenshot: $SHOTDIR/gui-arrow-back.png dark_pixels=$back_px"
[ "$back_px" -ge 100 ] || fail "the arrow did not return after the flip-back (dark_pixels=$back_px)"
echo "== options GUI: widgets follow upstream's visibility (hidden on a plain elevator) =="
# Gate (evidence/elevatorid-guiwidgets/gate.log): upstream shows the hide-arrow
# checkbox and the four facing buttons only while directional
# (ElevatorScreen.java:64-70); the chest-menu encoding shows them as slots.
# A real click on the directional slot hides them (empty slots), clicks on the
# hidden widgets change nothing, and turning directional back on shows them.
ctl look-at block 10 66 -6 >/dev/null
ctl wait 5
ctl interact 10 66 -6 >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
case "$state" in *directional=true*) ;; *) fail "the elevator is not directional before the visibility toggle: $state" ;; esac
ctl click-slot 300 >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
echo "  after the directional-off click: $state"
if [ "$SELFTEST" = gui ]; then
    vis_item=$(slot_item 1)
    case "$state" in *directional=true*) ;; *) fail "SELFTEST=gui: expected directional=true with the hide-arrow widget shown after the toggle click, observed $state slot1=$vis_item (selftest: must fail)" ;; esac
fi
case "$state" in *directional=false*) ;; *) fail "the directional toggle did not clear directional: $state" ;; esac
[ "$(slot_item 0)" = "minecraft:stick" ] || fail "slot0 is $(slot_item 0), expected minecraft:stick on a plain elevator"
for i in 1 2 3 4 5; do
    vis_item=$(slot_item $i)
    echo "  plain menu slot$i: $vis_item"
    [ "$vis_item" = "none" ] || fail "slot$i still shows $vis_item on a plain elevator (upstream hides the widget)"
done
before=$(ctl block 10 66 -6 | jq -r '.state')
ctl click-slot 301 >/dev/null
ctl click-slot 302 >/dev/null
ctl wait 15
after=$(ctl block 10 66 -6 | jq -r '.state')
echo "  after clicking the hidden widgets: $after"
[ "$before" = "$after" ] || fail "a hidden widget's slot changed the state: $before -> $after"
ctl click-slot 300 >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
case "$state" in *directional=true*) ;; *) fail "the directional toggle did not restore directional: $state" ;; esac
for i in 1 2 3 4 5; do
    vis_item=$(slot_item $i)
    [ "$vis_item" != "none" ] || fail "slot$i is empty after directional was turned back on"
done
ctl click-slot 304 >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
echo "  after the south facing click: $state"
case "$state" in *"facing=south"*) ;; *) fail "the south slot did not set facing=south: $state" ;; esac
before=$(ctl block 10 66 -6 | jq -r '.state')
ctl click-slot 306 >/dev/null
ctl wait 15
after=$(ctl block 10 66 -6 | jq -r '.state')
echo "  after the reset-camo click: $after"
[ "$before" = "$after" ] || fail "the inert reset-camo slot changed the state: $before -> $after"
ctl screenshot "$SHOTDIR/gui-open.png" >/dev/null
echo "  gui-open screenshot (the open options screen): $SHOTDIR/gui-open.png"
ctl close >/dev/null
ctl wait 5
echo "== options GUI: four absolute facing slots set facing directly =="
ctl look-at block 10 66 -6 >/dev/null
ctl wait 5
ctl interact 10 66 -6 >/dev/null
ctl wait 15
click_facing() { # dye-item facing-name
    local dye="$1" want="$2" slot_id st
    slot_id=$(ctl screen | jq -r --arg i "$dye" '[.slots[] | select(.item == $i)] | first | .slot // -1')
    [ "$slot_id" != "-1" ] || fail "no $dye slot to click for facing $want"
    ctl click-slot "$slot_id" >/dev/null
    ctl wait 15
    st=$(ctl block 10 66 -6 | jq -r '.state')
    echo "  after $want slot click: $st"
    if [ "$SELFTEST" = gui ] && [ "$want" = north ]; then
        case "$st" in *"facing=east"*) ;; *) fail "SELFTEST: expected facing=east after the north slot click, observed $st (selftest: must fail)" ;; esac
    fi
    case "$st" in *"facing=$want"*) ;; *) fail "the $want slot did not set facing=$want: $st" ;; esac
}
click_facing minecraft:red_dye north
click_facing minecraft:blue_dye west
click_facing minecraft:yellow_dye east
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run setblock 10 67 -5 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 12 66 -6 minecraft:air" >/dev/null
ctl wait 5

echo "== widget set: the block entity's mod menu, a press arrives as menu_button_click =="
# Gate (../_shared/evidence/elevatorid-widgets/gate.log): at ee172b7 a mod menu
# opened by a block entity (PlayerRef::open_menu) dispatches the block's
# screen/screen_draw/screen_click, the block entity's menu_button_valid/
# menu_button and the menu type's MenuPart::menu_button_click. The press
# counters ride data slots 0/1: menu_button increments slot 0, menu_button_click
# slot 1, and the screen draws them in the press button's label, so a parsed
# ctl ui label proves the whole client -> server -> client round trip.
command_reply() { # command marker -> the newest chat line containing marker
    local cmd="$1" want="$2" prev line i=0
    prev=$(ctl messages 40 | jq -r '.chat[]' | grep -F "$want" | head -1 || true)
    ctl chat "/$cmd" >/dev/null
    while [ "$i" -lt 40 ]; do
        i=$((i + 1))
        ctl wait 2 >/dev/null
        line=$(ctl messages 40 | jq -r '.chat[]' | grep -F "$want" | head -1 || true)
        if [ -n "$line" ] && [ "$line" != "$prev" ]; then printf '%s\n' "$line"; return 0; fi
    done
    printf '%s\n' "$line"
}
ui_label() { ctl ui | jq -r '[.widgets[] | select((.label // "") | startswith("Press"))] | first | .label // "none"'; }
ui_press_id() { ctl ui | jq -r '[.widgets[] | select((.label // "") | startswith("Press"))] | first | .id // ""'; }
ui_widget_id() { ctl ui | jq -r --arg l "$1" '[.widgets[] | select((.label // "") == $l)] | first | .id // ""'; }
ctl command "execute in minecraft:the_end run setblock 10 66 -6 elevatorid:elevator_white[directional=true,facing=east,show_arrow=true]" >/dev/null
ctl wait 10
ctl command "execute in minecraft:the_end run tp @s 10.5 68 -4.5" >/dev/null
ctl wait 10
ctl command "item replace entity @s hotbar.0 with minecraft:air" >/dev/null
ctl select 1 >/dev/null
ctl look-at block 10 66 -6 >/dev/null
ctl wait 5
ctl interact 10 66 -6 >/dev/null
ctl wait 15
press=$(ui_label)
echo "  press widget before: $press"
[ "$press" = "Press 0/0" ] || fail "the press widget did not start at 0/0: $press"
hide=$(ui_widget_id "Hide Arrow")
[ -n "$hide" ] || fail "no Hide Arrow widget on the options screen"
before_state=$(ctl block 10 66 -6 | jq -r '.state')
ctl click "$hide" >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
echo "  after the Hide Arrow widget: $state"
case "$state" in *"show_arrow=false"*) ;; *) fail "the Hide Arrow widget did not flip show_arrow: $before_state -> $state" ;; esac
press=$(ui_label)
echo "  press widget after one press: $press"
[ "$press" = "Press 1/1" ] || fail "the press counters did not arrive as menu_button/menu_button_click: $press"
ctl click "$hide" >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
case "$state" in *"show_arrow=true"*) ;; *) fail "the second Hide Arrow widget press did not restore the arrow: $state" ;; esac
press=$(ui_label)
echo "  press widget after two presses: $press"
[ "$press" = "Press 2/2" ] || fail "the second press did not count: $press"
ctl click "$(ui_press_id)" >/dev/null
ctl wait 15
press=$(ui_label)
echo "  press widget after the press button: $press"
[ "$press" = "Press 3/3" ] || fail "the press button did not count: $press"
ctl screenshot "$SHOTDIR/gui-widgets.png" >/dev/null
echo "  gui-widgets screenshot (mod menu with Press 3/3): $SHOTDIR/gui-widgets.png"
widget_line=$(command_reply "elevatorid widget 10 66 -6" "elevatorid widget 10 66 -6 =")
echo "  server counters: $widget_line"
case "$widget_line" in
    *"elevatorid widget 10 66 -6 = button 3 click 3"*) ;;
    *) fail "the saved counters do not read back 3/3: $widget_line" ;;
esac
ctl close >/dev/null
ctl wait 5

echo "== XP gate: GUI amount cycle 1->5->10->1, amount-5 ride charges 5 points, empty balance refuses =="
# Gate (evidence/elevatorid-xpamount/xpamount-gate.log): upstream charges
# XPPointsAmount points (config int, default 1) when useXP is on and the
# rider is not creative, refusing with a red message when progress+level
# cannot pay. Ours: GUI slot7 use-XP toggle + slot8 amount cycle (global,
# defaults off/1 = upstream defaults; GUI encoding of the config values),
# balance read via /elevatorid xp (level, progress points, amount).
# SELFTEST=xp expects the level to stay 1 after the charged ride and must
# FAIL naming the observed line. SELFTEST=xpamt expects progress 6 (a
# one-point charge) after the amount-5 ride and must FAIL naming the
# observed progress 2.
xp_read() {
    local prev="" line="" i=0
    prev=$(ctl messages 40 | jq -r '.chat[]' | grep -F "elevatorid xp =" | head -1 || true)
    ctl chat "/elevatorid xp" >/dev/null
    while [ "$i" -lt 40 ]; do
        ctl wait 2 >/dev/null
        line=$(ctl messages 40 | jq -r '.chat[]' | grep -F "elevatorid xp =" | head -1 || true)
        if [ "$line" != "$prev" ] && [ -n "$line" ]; then echo "$line"; return; fi
        i=$((i + 1))
    done
    echo "$line"
}
expect_xp() { # total message
    local line
    line=$(xp_read)
    echo "  xp read: $line"
    case "$line" in
        *"elevatorid xp = $1 ("*) ;;
        *) fail "$2 (read '$line', expected total $1)" ;;
    esac
}
ctl command "execute in minecraft:the_end run setblock 10 67 -5 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 10 63 -6 elevatorid:elevator_white" >/dev/null
ctl command "execute in minecraft:the_end run gamemode survival @s" >/dev/null
ctl xp 1 >/dev/null
ctl wait 15
seed_line=$(xp_read)
echo "  xp seed: $seed_line"
seed_level=$(echo "$seed_line" | sed -n 's/.*level \([0-9][0-9]*\),.*/\1/p')
[ "$seed_level" = 1 ] || fail "the seeded XP level did not read back as 1 (seed '$seed_line')"
case "$seed_line" in *"amount 1"*) ;; *) fail "the seeded amount did not read back as 1 (seed '$seed_line')" ;; esac
case "$seed_line" in *"progress 0"*) ;; *) fail "the seeded progress did not read back as 0 (seed '$seed_line')" ;; esac
ctl command "execute in minecraft:the_end run tp @s 10.5 68 -4.5" >/dev/null
ctl wait 10
ctl look-at block 10 66 -6 >/dev/null
ctl wait 5
ctl interact 10 66 -6 >/dev/null
ctl wait 15
echo "== XP amount slot: cycle 1->5->10->1 parsed readbacks, then select 5 =="
amt_click() { # current-item expected-next-item label
    local cur="$1" nxt="$2" id after
    id=$(ctl screen | jq -r --arg i "$cur" '[.slots[] | select(.slot >= 300) | select(.item == $i)] | first | .slot // -1')
    [ "$id" != "-1" ] || fail "no amount slot showing $cur to click ($3)"
    ctl click-slot "$id" >/dev/null
    ctl wait 15
    after=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[8].item // "none"')
    echo "  xp amount after $3: slot8=$after (expected $nxt)"
    [ "$after" = "$nxt" ] || fail "the amount cycle did not reach $nxt ($3): slot8=$after"
}
amt_click minecraft:iron_nugget minecraft:gold_nugget "1->5"
amt_click minecraft:gold_nugget minecraft:emerald "5->10"
amt_click minecraft:emerald minecraft:iron_nugget "10->1 wrap"
amt_click minecraft:iron_nugget minecraft:gold_nugget "1->5 selected"
slot4_item=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[7].item // "none"')
slot4_id=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[7].slot // -1')
echo "  GUI slot4 before: item=$slot4_item id=$slot4_id"
[ "$slot4_item" = "minecraft:stick" ] || fail "slot4 use-XP indicator is $slot4_item, expected minecraft:stick (off)"
ctl click-slot "$slot4_id" >/dev/null
ctl wait 15
slot4_after=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[7].item // "none"')
echo "  GUI slot4 after click: $slot4_after"
[ "$slot4_after" = "minecraft:experience_bottle" ] || fail "the use-XP toggle did not switch on (slot4=$slot4_after)"
ctl close >/dev/null
ctl wait 5
echo "== XP gate: a survival ride at amount 5 charges exactly five points =="
s_base=$(teleport_heard); echo "sound baseline before xp ride: $s_base"
ctl command "execute in minecraft:the_end run tp @s 10.5 64 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 10
y=$(feet_y); echo "xp ride jump: y=$y"
near "$y" 67 || fail "the XP-gated ride did not travel (y=$y, expected 67)"
wait_sound_window "$s_base"
assert_sound_delta "xp ride" "$s_base" 1
# ctl xp seeds by level (total stays 0 at level 1 in this engine): level 1,
# progress 0 at amount 5 drains to level 0, progress 2 (borrow 7 needed
# points for level 0, pay 5) — parsed exactly below.
expect_level() { # level message
    local line lvl
    line=$(xp_read)
    lvl=$(echo "$line" | sed -n 's/.*level \([0-9][0-9]*\),.*/\1/p')
    echo "  xp read: $line"
    [ "$lvl" = "$1" ] || fail "$2 (read '$line', expected level $1)"
}
if [ "$SELFTEST" = xp ]; then
    expect_level 1 "SELFTEST: expected the level to stay 1 after the ride"
fi
expect_level 0 "the charged ride did not deduct five points (level 1 -> 0)"
expect_progress() { # progress-points message
    local line pts
    line=$(xp_read)
    pts=$(echo "$line" | sed -n 's/.*progress \([0-9][0-9]*\).*/\1/p')
    echo "  xp read: $line"
    [ "$pts" = "$1" ] || fail "$2 (read '$line', expected progress $1)"
}
if [ "$SELFTEST" = xpamt ]; then
    expect_progress 6 "SELFTEST=xpamt: expected progress 6 (one-point charge) after the amount-5 ride"
fi
expect_progress 2 "the amount-5 ride did not leave exactly 2 progress points"
case "$(xp_read)" in *"amount 5"*) ;; *) fail "the selected amount did not read back as 5" ;; esac
echo "== XP gate: an empty balance refuses the ride =="
ctl xp -10 >/dev/null
ctl wait 10
expect_level 0 "the emptied balance did not read back as level 0"
s_base=$(teleport_heard); echo "sound baseline before refused ride: $s_base"
ctl command "execute in minecraft:the_end run tp @s 10.5 64 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 15
y=$(feet_y); echo "refused ride jump: y=$y"
near "$y" 64 || fail "an unfunded ride travelled (y=$y, expected refusal at 64)"
wait_sound_window "$s_base"
assert_sound_delta "refused ride" "$s_base" 0
expect_level 0 "the refused ride changed the level"
expect_progress 0 "the refused ride changed the progress points"
echo "  refusal messages tail: $(ctl messages 40 | jq -r '.chat[]' | grep -i 'enough XP' | head -1 || echo '(none captured)')"
ctl command "execute in minecraft:the_end run gamemode creative @s" >/dev/null
ctl command "execute in minecraft:the_end run setblock 10 67 -5 minecraft:air" >/dev/null
ctl wait 5

echo "== config values: sameColor / range / activationRange / precisionTarget behaviour =="
# Gate (evidence/elevatorid-configvalues/configvalues-gate.log): all four are
# upstream server-config values GUI-encoded in slots 9-12 and persisted in
# elevatorid-server.toml (defaults preserve shipped behaviour). Differentials
# below flip one switch at a time on dedicated columns. SELFTEST=configvalues
# inverts the range-refusal expectation and must FAIL naming the observed y.
ctl command "execute in minecraft:the_end run fill 18 62 -8 22 62 -4 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 20 63 -6 elevatorid:elevator_white" >/dev/null
ctl command "execute in minecraft:the_end run setblock 20 66 -6 elevatorid:elevator_red" >/dev/null
ctl command "execute in minecraft:the_end run setblock 20 69 -6 elevatorid:elevator_white" >/dev/null
switch_click() { # native-index expected-item-after label
    local idx="$1" want="$2" id after
    id=$(ctl screen | jq -r --argjson i "$idx" '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[$i].slot // -1')
    [ "$id" != "-1" ] || fail "no switch slot $idx to click ($3)"
    ctl click-slot "$id" >/dev/null
    ctl wait 15
    after=$(slot_item "$idx")
    echo "  switch slot$idx after $3: $after (expected $want)"
    [ "$after" = "$want" ] || fail "switch slot$idx did not reach $want ($3): $after"
}
open_menu_at() { # x y z (elevator block) tp-left tp-top tp-front
    ctl command "execute in minecraft:the_end run tp @s $4 $5 $6" >/dev/null
    ctl wait 10
    ctl look-at block "$1" "$2" "$3" >/dev/null
    ctl wait 5
    ctl interact "$1" "$2" "$3" >/dev/null
    ctl wait 15
}
open_menu_at 20 63 -6 20.5 65 -5.5
s9i=$(slot_item 9); s10i=$(slot_item 10); s11i=$(slot_item 11); s12i=$(slot_item 12)
echo "  initial value slots 9-12: $s9i $s10i $s11i $s12i"
[ "$s9i" = "minecraft:lime_dye" ] || fail "slot9 same-color initial is $s9i, expected minecraft:lime_dye (on)"
[ "$s10i" = "minecraft:ender_pearl" ] || fail "slot10 range initial is $s10i, expected minecraft:ender_pearl (384)"
[ "$s11i" = "minecraft:spyglass" ] || fail "slot11 precision initial is $s11i, expected minecraft:spyglass (on)"
[ "$s12i" = "minecraft:beacon" ] || fail "slot12 activation initial is $s12i, expected minecraft:beacon (6)"
echo "== sameColor OFF: the red elevator above takes the ride =="
switch_click 9 minecraft:gray_dye "sameColor on->off"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 20.5 64 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 15
y=$(feet_y); echo "sameColor-off jump: y=$y"
near "$y" 67 || fail "with sameColor off the ride did not land on the red elevator (y=$y, expected 67)"
echo "== sameColor ON: the red elevator is skipped, the white one takes it =="
open_menu_at 20 66 -6 20.5 68 -5.5
switch_click 9 minecraft:lime_dye "sameColor off->on"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 20.5 64 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 15
y=$(feet_y); echo "sameColor-on jump: y=$y"
near "$y" 70 || fail "with sameColor on the ride skipped the red elevator wrongly (y=$y, expected 70)"
echo "== range=3: the six-block ride is refused; range=12 lets it through =="
open_menu_at 20 69 -6 20.5 71 -5.5
switch_click 10 minecraft:flint "range 384->3"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run setblock 20 66 -6 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 20.5 64 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 15
y=$(feet_y); echo "range-3 jump: y=$y"
if [ "$SELFTEST" = configvalues ]; then
    near "$y" 70 || fail "SELFTEST=configvalues: expected y=70 (range ignored) after the range-3 jump, observed y=$y"
fi
near "$y" 64 || fail "the range-3 ride travelled beyond range (y=$y, expected refusal at 64)"
open_menu_at 20 63 -6 20.5 65 -5.5
switch_click 10 minecraft:iron_ingot "range 3->12"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 20.5 64 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 15
y=$(feet_y); echo "range-12 jump: y=$y"
near "$y" 70 || fail "the range-12 ride did not travel (y=$y, expected 70)"
echo "== activationRange: origin three below the feet needs activation > 3 =="
ctl command "execute in minecraft:the_end run setblock 26 62 -6 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 26 61 -6 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 26 60 -6 elevatorid:elevator_white" >/dev/null
ctl command "execute in minecraft:the_end run setblock 26 66 -6 elevatorid:elevator_white" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 26.5 63 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 15
y=$(feet_y); echo "activation-6 jump: y=$y"
near "$y" 67 || fail "with activation 6 the buried-origin ride did not travel (y=$y, expected 67)"
open_menu_at 26 66 -6 26.5 68 -5.5
switch_click 12 minecraft:tripwire_hook "activation 6->1"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 26.5 63 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 15
y=$(feet_y); echo "activation-1 jump: y=$y"
near "$y" 63 || fail "with activation 1 the buried-origin ride travelled (y=$y, expected refusal at 63)"
open_menu_at 26 66 -6 26.5 68 -5.5
switch_click 12 minecraft:lantern "activation 1->2"
switch_click 12 minecraft:beacon "activation 2->6"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 26.5 63 -5.5" >/dev/null
ctl wait 15
ctl jump
ctl wait 15
y=$(feet_y); echo "activation-restored jump: y=$y"
near "$y" 67 || fail "with activation restored to 6 the ride did not travel (y=$y, expected 67)"
echo "== precisionTarget: centred landing vs kept x/z from an off-centre stand =="
ctl command "execute in minecraft:the_end run tp @s 20.2 64 -5.8" >/dev/null
ctl wait 20
ctl jump
ctl wait 15
px=$(ctl state | jq -r '.player.position[0]'); pz=$(ctl state | jq -r '.player.position[2]'); y=$(feet_y)
echo "precision-on jump: x=$px z=$pz y=$y"
awk -v v="$px" 'BEGIN { d = v - 20.5; if (d < 0) d = -d; exit !(d < 0.08) }' || fail "precision on did not centre the landing x (x=$px, expected 20.5)"
awk -v v="$pz" 'BEGIN { d = v + 5.5; if (d < 0) d = -d; exit !(d < 0.08) }' || fail "precision on did not centre the landing z (z=$pz, expected -5.5)"
open_menu_at 20 69 -6 20.5 71 -5.5
switch_click 11 minecraft:clock "precision on->off"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 20.2 64 -5.8" >/dev/null
ctl wait 20
ctl jump
ctl wait 15
px=$(ctl state | jq -r '.player.position[0]'); pz=$(ctl state | jq -r '.player.position[2]'); y=$(feet_y)
echo "precision-off jump: x=$px z=$pz y=$y"
awk -v v="$px" 'BEGIN { exit !(v >= 20.05 && v <= 20.4) }' || fail "precision off did not keep the player's x (x=$px, expected near 20.2, not centred 20.5)"
awk -v v="$pz" 'BEGIN { exit !(v >= -5.95 && v <= -5.65) }' || fail "precision off did not keep the player's z (z=$pz, expected near -5.8, not centred -5.5)"
open_menu_at 20 69 -6 20.5 71 -5.5
switch_click 11 minecraft:spyglass "precision off->on"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 10.5 64 -5.5" >/dev/null
ctl wait 10

echo "== pitch switches: resetPitchNormal / resetPitchDirectional gate the landing pitch =="
# Gate (evidence/elevatorid-pitch10/pitch-gate.log): upstream
# TeleportPacket.java:75-77 levels pitch iff (directional &&
# resetPitchDirectional) || (!directional && resetPitchNormal), defaults
# Config.java:46-52 normal=false, directional=true. Ours: GUI slots 13/14
# (clock=off/spyglass=on), persisted like the other switches. Differentials
# below flip one switch at a time on a dedicated column (x=32) with
# look 33 40 before each ride. SELFTEST=pitch expects the pitch to stay 40
# after switching resetPitchNormal on and must FAIL naming observed pitch.
ctl command "execute in minecraft:the_end run setblock 32 63 -6 elevatorid:elevator_white" >/dev/null
ctl command "execute in minecraft:the_end run setblock 32 66 -6 elevatorid:elevator_white[directional=false,facing=east]" >/dev/null
ctl wait 10
open_menu_at 32 66 -6 32.5 68 -5.5
s13i=$(slot_item 13); s14i=$(slot_item 14)
echo "  initial pitch slots 13/14: $s13i $s14i"
[ "$s13i" = "minecraft:clock" ] || fail "slot13 resetPitchNormal initial is $s13i, expected minecraft:clock (off, upstream default)"
[ "$s14i" = "minecraft:spyglass" ] || fail "slot14 resetPitchDirectional initial is $s14i, expected minecraft:spyglass (on, upstream default)"
ctl close >/dev/null
ctl wait 5
echo "== pitch: plain landing with resetPitchNormal OFF keeps pitch 40 =="
ctl command "execute in minecraft:the_end run tp @s 32.5 64 -5.5" >/dev/null
ctl wait 15
ctl look 33 40
ctl wait 5
ctl jump
ctl wait 15
y=$(feet_y); a=$(yaw); p=$(pitch)
echo "pitch normal-off jump: y=$y yaw=$a pitch=$p (expected pitch=40)"
near "$y" 67 || fail "the pitch plain ride did not travel (y=$y, expected 67)"
angle_near "$a" 33 || fail "the pitch plain ride turned the player (yaw=$a, expected 33)"
near "$p" 40 || fail "with resetPitchNormal off the pitch was levelled (pitch=$p, expected 40 kept)"
echo "== pitch: switch resetPitchNormal ON, plain landing levels pitch to 0 =="
open_menu_at 32 66 -6 32.5 68 -5.5
switch_click 13 minecraft:spyglass "resetPitchNormal off->on"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 32.5 64 -5.5" >/dev/null
ctl wait 15
ctl look 33 40
ctl wait 5
ctl jump
ctl wait 15
y=$(feet_y); a=$(yaw); p=$(pitch)
exp_pitch=0
if [ "$SELFTEST" = pitch ]; then exp_pitch=40; fi
echo "pitch normal-on jump: y=$y yaw=$a pitch=$p (expected pitch=$exp_pitch)"
near "$y" 67 || fail "the pitch normal-on ride did not travel (y=$y, expected 67)"
angle_near "$a" 33 || fail "the pitch normal-on ride turned the player (yaw=$a, expected 33 kept)"
near "$p" "$exp_pitch" || fail "SELFTEST=pitch: expected pitch=$exp_pitch after a plain landing with resetPitchNormal on, observed pitch=$p"
echo "== pitch: directional landing with resetPitchDirectional ON (default) turns and levels =="
ctl command "execute in minecraft:the_end run setblock 32 66 -6 elevatorid:elevator_white[directional=true,facing=east]" >/dev/null
ctl wait 10
ctl command "execute in minecraft:the_end run tp @s 32.5 64 -5.5" >/dev/null
ctl wait 15
ctl look 33 40
ctl wait 5
ctl jump
ctl wait 15
y=$(feet_y); a=$(yaw); p=$(pitch)
echo "pitch directional-on jump: y=$y yaw=$a pitch=$p (expected yaw=270 pitch=0)"
near "$y" 67 || fail "the pitch directional ride did not travel (y=$y, expected 67)"
angle_near "$a" 270 || fail "the directional pitch ride did not turn to east (yaw=$a, expected 270)"
near "$p" 0 || fail "with resetPitchDirectional on the pitch was not levelled (pitch=$p, expected 0)"
echo "== pitch: switch resetPitchDirectional OFF, directional still turns but keeps pitch 40 =="
open_menu_at 32 66 -6 32.5 68 -5.5
switch_click 14 minecraft:clock "resetPitchDirectional on->off"
ctl close >/dev/null
ctl wait 5
ctl command "execute in minecraft:the_end run tp @s 32.5 64 -5.5" >/dev/null
ctl wait 15
ctl look 33 40
ctl wait 5
ctl jump
ctl wait 15
y=$(feet_y); a=$(yaw); p=$(pitch)
echo "pitch directional-off jump: y=$y yaw=$a pitch=$p (expected yaw=270 pitch=40)"
near "$y" 67 || fail "the pitch directional-off ride did not travel (y=$y, expected 67)"
angle_near "$a" 270 || fail "the directional-off ride did not turn to east (yaw=$a, expected 270)"
near "$p" 40 || fail "with resetPitchDirectional off the pitch was levelled (pitch=$p, expected 40 kept)"
echo "  pitch switches left flipped (normal on, directional off) for the persistence readback below"
ctl command "execute in minecraft:the_end run tp @s 10.5 64 -5.5" >/dev/null
ctl wait 10

echo "== config persistence: GUI switches survive a relaunch of the same world =="
# Facing/hide-arrow ride in block state (world-persisted); use-XP + amount
# ride in the mod's server config file (written on every GUI flip). Set
# facing=west and show_arrow=false and amount=5 via the GUI, quit, relaunch
# the SAME world, and read every switch back parsed.
# SELFTEST=persist expects slot8 back at iron_nugget (amount 1) and must
# FAIL naming the observed slot8 item.
ctl look-at block 10 66 -6 >/dev/null
ctl wait 5
ctl interact 10 66 -6 >/dev/null
ctl wait 15
click_facing minecraft:blue_dye west
hide_id=$(ctl screen | jq -r '[.slots[] | select(.slot >= 300) | select(.item == "minecraft:arrow")] | first | .slot // -1')
[ "$hide_id" != "-1" ] || fail "no hide-arrow slot showing minecraft:arrow to click"
ctl click-slot "$hide_id" >/dev/null
ctl wait 15
st=$(ctl block 10 66 -6 | jq -r '.state')
echo "  pre-restart block: $st"
case "$st" in *"facing=west"*) ;; *) fail "the west slot did not set facing=west before restart: $st" ;; esac
case "$st" in *"show_arrow=false"*) ;; *) fail "the hide-arrow slot did not hide the arrow before restart: $st" ;; esac
amt_click minecraft:gold_nugget minecraft:emerald "persist 5->10"
amt_click minecraft:emerald minecraft:iron_nugget "persist 10->1"
amt_click minecraft:iron_nugget minecraft:gold_nugget "persist 1->5"
ctl close >/dev/null
ctl wait 5
echo "== relaunch the same world (ElevatorE2E) =="
ctl quit >/dev/null 2>&1 || true
rm -f "$SOCK"
launch "$GAME" ElevatorE2E
ctl command "execute in minecraft:the_end run tp @s 10.5 68 -5.5" >/dev/null
ctl wait 15
st=$(ctl block 10 66 -6 | jq -r '.state')
echo "  post-restart block: $st"
case "$st" in *"facing=west"*) ;; *) fail "facing did not persist as west across the relaunch: $st" ;; esac
case "$st" in *"show_arrow=false"*) ;; *) fail "show_arrow did not persist as false across the relaunch: $st" ;; esac
ctl look-at block 10 66 -6 >/dev/null
ctl wait 5
ctl interact 10 66 -6 >/dev/null
ctl wait 15
s7r=$(slot_item 7); s8r=$(slot_item 8)
echo "  post-restart menu slots 7/8: $s7r $s8r"
if [ "$SELFTEST" = persist ]; then
    [ "$s8r" = "minecraft:iron_nugget" ] || fail "SELFTEST=persist: expected slot8 minecraft:iron_nugget (amount 1) after relaunch, observed slot8=$s8r slot7=$s7r"
fi
[ "$s7r" = "minecraft:experience_bottle" ] || fail "use_xp did not persist ON across the relaunch (slot7=$s7r)"
[ "$s8r" = "minecraft:gold_nugget" ] || fail "xp_amount did not persist as 5 across the relaunch (slot8=$s8r)"
s9r=$(slot_item 9); s10r=$(slot_item 10); s11r=$(slot_item 11); s12r=$(slot_item 12)
echo "  post-restart menu slots 9-12: $s9r $s10r $s11r $s12r"
[ "$s9r" = "minecraft:lime_dye" ] || fail "same_color did not persist ON across the relaunch (slot9=$s9r)"
[ "$s10r" = "minecraft:iron_ingot" ] || fail "range did not persist as 12 across the relaunch (slot10=$s10r)"
[ "$s11r" = "minecraft:spyglass" ] || fail "precision did not persist ON across the relaunch (slot11=$s11r)"
[ "$s12r" = "minecraft:beacon" ] || fail "activation did not persist as 6 across the relaunch (slot12=$s12r)"
s13r=$(slot_item 13); s14r=$(slot_item 14)
echo "  post-restart menu slots 13/14: $s13r $s14r"
[ "$s13r" = "minecraft:spyglass" ] || fail "reset_pitch_normal did not persist ON across the relaunch (slot13=$s13r)"
[ "$s14r" = "minecraft:clock" ] || fail "reset_pitch_directional did not persist OFF across the relaunch (slot14=$s14r)"
ctl close >/dev/null
ctl wait 5

echo "== camo shape: the elevator's block entity publishes the camo block's outline and collision =="
# Gate (this slice's notes): upstream delegates collision/shape to the held camo
# state (ElevatorBlockBase.java:113-218); at c666da0 a block whose content declares
# shapes_from_block_entity gets its outline and collision from
# BlockEntityRef::set_shapes (BlockEntityShapes, up to 64 boxes a list). A stone
# slab camouflage must read as the slab's boxes, hold the player at the slab's top
# (0.5) and be a walkable step (0.5 <= the step height), where the un-camouflaged
# full cube holds at 1.0 and blocks the walk.
# SELFTEST=shape expects the full-cube collision on the camo'd elevator and must FAIL.
close() { awk -v a="$1" -v b="$2" 'BEGIN { d = a - b; if (d < 0) d = -d; exit !(d < 0.05) }'; }
shape_line() { # x y z -> the port's parsed /elevatorid shape reply
    local x=$1 y=$2 z=$3 line
    ctl chat "/elevatorid shape $x $y $z" >/dev/null
    for _ in $(seq 1 20); do
        ctl wait 1 >/dev/null
        line=$(ctl messages 60 | jq -r '.chat[]' | grep -F "elevatorid shape $x $y $z =" | tail -1 || true)
        if [ -n "$line" ]; then printf '%s\n' "$line"; return 0; fi
    done
    printf '%s\n' "no elevatorid shape reply"
}
ctl command "execute in minecraft:the_end run fill 38 63 -2 46 63 2 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 38 64 -2 46 66 2 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 40 64 0 elevatorid:elevator_white" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 64 0 elevatorid:elevator_white" >/dev/null
ctl wait 10
# A guaranteed hotbar position: the loot leg's give may land outside the hotbar.
ctl command "item replace entity @s hotbar.0 with minecraft:stone_slab" >/dev/null || fail "could not put a stone slab in the hotbar"
ctl select 1 >/dev/null || fail "could not select the stone slab"
ctl command "execute in minecraft:the_end run tp @s 39.5 64 1.5" >/dev/null
ctl wait 5
ctl look-at block 40 64 0 >/dev/null
ctl wait 5
ctl interact 40 64 0 up >/dev/null || fail "the stone-slab click on the elevator did not complete"
ctl wait 10
camo=$(shape_line 40 64 0)
echo "  camo'd elevator: $camo"
want="collision [[0,0,0,1,0.5,1]] outline [[0,0,0,1,0.5,1]] outline_count 1"
if [ "$SELFTEST" = shape ]; then want="collision [[0,0,0,1,1,1]]"; fi
case "$camo" in *"$want"*) ;; *) fail "SELFTEST=shape: expected $want on the camo'd elevator, observed: $camo (selftest: must fail)" ;; esac
plain=$(shape_line 44 64 0)
echo "  plain elevator: $plain"
case "$plain" in
    *"collision [[0,0,0,1,1,1]] outline [[0,0,0,1,1,1]] outline_count 1"*) ;;
    *) fail "the un-camouflaged elevator does not read as the full cube: $plain" ;;
esac
echo "== camo shape: standing holds at the slab's top (0.5), the cube's (1.0) =="
ctl command "execute in minecraft:the_end run tp @s 40.5 66.5 0.5" >/dev/null
ctl wait 30
y=$(feet_y); echo "  camo'd top: feet=$y (expected 64.5)"
close "$y" 64.5 || fail "standing on the camo'd elevator: feet $y, expected 64.5 (the slab's top)"
ctl command "execute in minecraft:the_end run tp @s 44.5 66.5 0.5" >/dev/null
ctl wait 30
y=$(feet_y); echo "  plain top: feet=$y (expected 65)"
close "$y" 65 || fail "standing on the un-camouflaged elevator: feet $y, expected 65 (the cube's top)"
echo "== camo shape: the slab is a walkable step, the full cube is not =="
ctl command "execute in minecraft:the_end run tp @s 38.5 64 0.5" >/dev/null
ctl wait 10
ctl look 270 0 >/dev/null
ctl wait 2
ctl move forward 0.5 || fail "the walk step did not run"
ctl wait 5
st=$(ctl state); px=$(jq -r '.player.position[0]' <<<"$st"); py=$(jq -r '.player.position[1]' <<<"$st")
echo "  walked toward the slab: x=$px feet=$py"
awk -v v="$px" 'BEGIN { exit !(v > 40.1) }' || fail "the player did not step onto the slab (x=$px, expected past 40)"
awk -v v="$py" 'BEGIN { exit !(v > 64.3) }' || fail "the player did not stand on the slab after the step (feet=$py, expected about 64.5)"
ctl command "execute in minecraft:the_end run tp @s 42.5 64 0.5" >/dev/null
ctl wait 10
ctl look 270 0 >/dev/null
ctl wait 2
ctl move forward 0.5 || fail "the walk step did not run"
ctl wait 5
st=$(ctl state); cx=$(jq -r '.player.position[0]' <<<"$st"); cy=$(jq -r '.player.position[1]' <<<"$st")
echo "  walked toward the cube: x=$cx feet=$cy"
awk -v v="$cx" 'BEGIN { exit !(v > 42.8) }' || fail "the player did not walk toward the cube (x=$cx, expected past 42.8)"
awk -v v="$cx" 'BEGIN { exit !(v < 43.8) }' || fail "the player entered the full cube (x=$cx, expected blocked before 43.8)"
awk -v v="$cy" 'BEGIN { exit !(v < 64.3) }' || fail "the player climbed the full cube (feet=$cy, expected 64)"
echo "== camo shape: the saved camo state and its boxes survive a relaunch =="
ctl quit >/dev/null 2>&1 || true
rm -f "$SOCK"
launch "$GAME" ElevatorE2E
ctl command "execute in minecraft:the_end run tp @s 40.5 66 0.5" >/dev/null
ctl wait 20
reload=$(shape_line 40 64 0)
echo "  post-relaunch camo'd elevator: $reload"
case "$reload" in
    *"collision [[0,0,0,1,0.5,1]] outline [[0,0,0,1,0.5,1]] outline_count 1"*) ;;
    *) fail "the camo shapes did not survive save/reload: $reload" ;;
esac
y=$(feet_y); echo "  post-relaunch feet on the camo'd elevator: $y (expected 64.5)"
close "$y" 64.5 || fail "the reloaded camo no longer holds the player at the slab top (feet $y)"


echo "== template fidelity: the elevator is noOcclusion, so light passes it (upstream Properties.noOcclusion) =="
# Gate (../_shared/evidence/elevatorid-occlusion/gate1.log): the carried jar's
# ElevatorBlockBase.class constant pool carries `noOcclusion` (fresh strings read
# of the jar, no decompiling). At c666da0 the content declaration expresses it:
# BlockProperties.occludes=false -> can_occlude=false, solid_render=false and a
# non-solid dampening (pin mod_content.rs override_gameplay; light.rs skips shape
# occlusion for !can_occlude). A sealed stone corridor makes the elevator the only
# path between a glowstone and the read cells: with the elevator the cell beyond it
# reads 13 (glowstone 15 -> 14 inside the elevator -> 13 beyond), with stone 0.
# SELFTEST=template keeps the opaque-template expectation (0/0) and must FAIL.
tpl_light() { ctl light "$1" 80 10 "$1" 80 10 | jq -r '.block'; }
ctl command "execute in minecraft:the_end run fill 19 79 9 27 81 11 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 20 80 10 26 80 10 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 20 80 10 minecraft:glowstone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 21 80 10 elevatorid:elevator_white" >/dev/null
ctl wait 15
tpl_at=$(tpl_light 21); tpl_beyond=$(tpl_light 22)
echo "template elevator: light at the elevator=$tpl_at beyond=$tpl_beyond (expected e and d)"
if [ "$SELFTEST" = template ]; then
    { [ "$tpl_at" = 0 ] && [ "$tpl_beyond" = 0 ]; } || fail "SELFTEST=template: expected the opaque-template read 0/0, observed at=$tpl_at beyond=$tpl_beyond (selftest: must fail)"
else
    [ "$tpl_at" = e ] || fail "light inside the elevator cell: expected e (14), got $tpl_at"
    [ "$tpl_beyond" = d ] || fail "light beyond the elevator: expected d (13), got $tpl_beyond"
fi
ctl command "execute in minecraft:the_end run setblock 21 80 10 minecraft:stone" >/dev/null
ctl wait 15
tpl_at_stone=$(tpl_light 21); tpl_beyond_stone=$(tpl_light 22)
echo "template stone differential: light at the stone=$tpl_at_stone beyond=$tpl_beyond_stone (expected 0 and 0)"
[ "$tpl_at_stone" = 0 ] || fail "the stone cell stored light ($tpl_at_stone, expected 0)"
[ "$tpl_beyond_stone" = 0 ] || fail "stone let light through ($tpl_beyond_stone, expected 0): the corridor is not sealed or the read is wrong"

if [ -n "$CONTROL_GAME" ]; then
    [ -x "$CONTROL_GAME" ] || fail "missing control game: $CONTROL_GAME"
    ctl quit >/dev/null 2>&1 || true
    rm -f "$SOCK"
    launch "$CONTROL_GAME" ElevatorE2E-control
    scene
    ctl jump
    # A normal jump has no ride to carry it: wait for the arc to land before reading.
    landed=false
    for _ in $(seq 1 40); do
        ctl wait 2 >/dev/null
        y=$(feet_y)
        if [ "$(ctl state | jq -r '.player.on_ground')" = true ]; then landed=true; break; fi
    done
    echo "unmodified-game landed=$landed y=$y block64=$(ctl block 0 64 0 | jq -r '.name // .block') block65=$(ctl block 0 65 0 | jq -r '.name // .block')"
    # No elevator ids exist there, so the setblocks did nothing and the jump cannot travel.
    near "$y" 64 || fail "a jump travelled without the mod (y=$y)"
    # Unknown-id refusal, parsed: the scene's setblock of elevatorid:elevator_white at (0,63,0)
    # was refused on the unmodded game (the cell reads back as stone floor / not an elevator),
    # and giving the bogus id is refused too. Either accepting would mean the differential is vacuous.
    b63=$(ctl block 0 63 0 | jq -r '.name // .block // .state')
    echo "unknown-id refusal: control block63=$b63 (scene setblock elevatorid:elevator_white refused)"
    case "$b63" in *elevatorid*) fail "the unmodded game accepted elevatorid:elevator_white at (0,63,0): $b63" ;; esac
    give_reply=$(ctl give elevatorid:elevator_white 1 2>&1 || true)
    ctl wait 5 >/dev/null
    got_unknown=$(inv_count "elevatorid:elevator_white")
    echo "unknown-id refusal: control give elevatorid:elevator_white -> $give_reply ; parsed inventory count=$got_unknown"
    [ "$got_unknown" = 0 ] || fail "the unmodded game accepted give elevatorid:elevator_white (count $got_unknown)"
fi

ctl quit >/dev/null 2>&1 || true
trap - EXIT
sleep 1
rm -rf "$SCRATCH" 2>/dev/null || true
echo "PASS: jump 67, sneak 64, plain floor stayed, lone elevator stayed, blocked target skipped to 70, another colour's landing skipped and only a same-colour one taken, plain arrival kept the view and directional arrival turned to the facing with a level pitch, arrival kept the captured horizontal motion with the vertical stopped, teleport sound heard exactly once per ride and never on a plain floor (ctl status .heard), 16/16 recipes crafted and consumed their inputs, 16/16 loot tables drop their own elevator id x1 (survival pickaxe break, parsed ctl inventory) and stone drops cobblestone with no elevator, the directional arrow overlay draws on show_arrow=true and not on false (screenshots + pixel counts), and the options GUI flips show_arrow with parsed state/screenshot proof both ways, the XP amount cycle 1->5->10->1 sets the per-ride charge (the amount-5 ride drained exactly five points: level 1/progress 0 -> level 0/progress 2) an empty balance refuses, and the GUI switches (facing, hide-arrow, use-XP, amount) persist across a relaunch of the same world, and the sameColor/range/activationRange/precisionTarget switches gate rides exactly (parsed differentials), and the resetPitchNormal/resetPitchDirectional switches level the landing pitch per kind exactly (normal off keeps 40, normal on levels to 0, directional on turns to 270 and levels, directional off turns and keeps 40) and persist across a relaunch (slots 13/14 spyglass/clock), and a mid-fall sneak ride lands with no fall damage (parsed health unchanged; a plain fall onto stone in the same scene damages), and suffocation follows each block's own rule above a target (farmland always skips, stone is the tagged covering skip, glass/leaves/chorus_flower/stairs/slab/air ride; a covering cell above the origin aborts while air lets the ride run), and a stone-slab camouflage publishes the slab's outline/collision from the block entity (parsed readout, standing at 64.5 vs the cube's 65, a walkable step vs a blocked cube), survives a relaunch, and the block entity's mod menu routes widget presses as menu_button_click with parsed ctl ui counters Press 0/0 -> 1/1 -> 2/2 -> 3/3 and saved server counters button 3 click 3"
[ -n "$CONTROL_GAME" ] && echo "PASS: differential on an unmodified game stayed at 64"
echo "EXIT:0"
