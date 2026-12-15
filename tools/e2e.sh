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
set -euo pipefail

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/elevatorid
# The control client must speak the same protocol as GAME. The campaign pin's shared pair is
# published at `ports/_shared/bin/horizon-7ec3f5b/` (`ports/tools/shared-bin.sh env`), so CTL
# defaults to its `horizon-ctl`; point CTL elsewhere only at a horizon-ctl built from the same
# Horizon revision as GAME.
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-7ec3f5b/horizon-ctl}
GAME=${GAME:-$PORT/target/horizon-cargo/fast/horizon-client}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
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
near "$y" "$expected" || fail "expected y=$expected (skipping the blocked 66), got $y"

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
        # column edge: polls land ~0.6-1.4 blocks apart, so x>=-0.35 puts the jump tick
        # inside block 0 on most attempts (the other attempts retry, loudly).
        if awk -v v="$vx" -v p="$prev_vx" 'BEGIN { d = v - p; if (d < 0) d = -d; exit !(v > 0.14 && d < 0.001) }'; then
            cap_vx=$vx; cap_vz=$vz; steady=1
            echo "  steady capture oracle vx=$cap_vx vz=$cap_vz at x=$x"
        fi
        prev_vx=$vx
        if [ "$steady" = 1 ] && awk -v x="$x" 'BEGIN { exit !(x >= -0.35) }'; then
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
case "$screen_json" in *"Elevator Options"*) ;; *) fail "the options menu did not open with its title (screen: $screen_json)" ;; esac
slot_item() { ctl screen | jq -r --argjson n "$1" '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[$n].item // "none"'; }
s0=$(slot_item 0); s1=$(slot_item 1); s2=$(slot_item 2); s3=$(slot_item 3)
echo "  menu slots[0..3]: $s0 $s1 $s2 $s3"
[ "$s0" = "minecraft:compass" ] || fail "slot0 directional indicator is $s0, expected minecraft:compass"
[ "$s1" = "minecraft:arrow" ] || fail "slot1 hide-arrow indicator is $s1, expected minecraft:arrow (shown)"
[ "$s3" = "minecraft:barrier" ] || fail "slot3 reset-camo indicator is $s3, expected minecraft:barrier"
hide_slot=$(ctl screen | jq -r '[.slots[] | select(.item == "minecraft:arrow")] | first | .slot // -1')
[ "$hide_slot" != "-1" ] || fail "no arrow-item slot to click in the options menu"
ctl click-slot "$hide_slot" >/dev/null
ctl wait 15
state=$(ctl block 10 66 -6 | jq -r '.state')
echo "  after hide-arrow click: $state"
if [ "$SELFTEST" = gui ]; then
    case "$state" in *"show_arrow=true"*) ;; *) fail "SELFTEST: expected show_arrow=true after the flip click, observed $state" ;; esac
fi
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
ctl command "execute in minecraft:the_end run setblock 10 67 -5 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 12 66 -6 minecraft:air" >/dev/null
ctl wait 5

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
echo "PASS: jump 67, sneak 64, plain floor stayed, lone elevator stayed, blocked target skipped to 70, another colour's landing skipped and only a same-colour one taken, plain arrival kept the view and directional arrival turned to the facing with a level pitch, arrival kept the captured horizontal motion with the vertical stopped, teleport sound heard exactly once per ride and never on a plain floor (ctl status .heard), 16/16 recipes crafted and consumed their inputs, 16/16 loot tables drop their own elevator id x1 (survival pickaxe break, parsed ctl inventory) and stone drops cobblestone with no elevator, the directional arrow overlay draws on show_arrow=true and not on false (screenshots + pixel counts), and the options GUI flips show_arrow with parsed state/screenshot proof both ways"
[ -n "$CONTROL_GAME" ] && echo "PASS: differential on an unmodified game stayed at 64"
echo "EXIT:0"
