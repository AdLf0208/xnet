#!/usr/bin/env bash
# In-game check for XNet slice 1: one item channel moving items from the chest
# behind one connector to the chest behind another, through the controller and a
# cable run, at the jar's own rate.
#
# The End arena (stone floor at y=99, everything at y=100): an empty level keeps
# ambient item entities out of the container counts.
#
#  A  chest (0) - connector (1) - cable (2) - cable (3) - connector (4) - chest (5),
#     controller at (1,100,1) touching connector (1,100,0) — upstream's rule: a
#     controller owns the network of a *connector* it touches. Channel 0 is an
#     item channel with connector (1) west = extract and connector (4) east =
#     insert. 20 stone move one item per 10-tick operation (the jar's default:
#     `ItemConnectorSettings.speed = 2`, the screen's 10 ticks).
#  A2 `/xnet speed … 40` slows the same extractor to one item per 40 ticks.
#  A3 a whitelist filter that names dirt moves nothing; clearing it moves again;
#     a blacklist naming stone moves nothing either.
#  B  chest (7) - connector (8) - cable (9) - connector (10) - chest (11), NO
#     controller: nothing moves (control: a cable with no controller is inert).
#  B2 chest (13) - connector (14) - cable (15) - cable (16) - connector (17) -
#     chest (18) with the controller at (15,100,1) touching only a *cable*:
#     nothing moves (control: upstream's `findNeighbourConnector` wants a
#     connector, so this controller has no network at all).
#  C  chest (23) - connector (24) - cable (25) - cable (26) - connector (27) -
#     chest (28, full of dirt): nothing moves and the source keeps its items
#     (control: a refused item stays in its slot).
#  G  the controller's FE buffer and the jar's cost (slice 3): a fresh
#     controller charged to a known 600 FE (through its energy capability,
#     `/xnet charge`), one enabled item channel, and the buffer drop over a
#     tick-stamped window equals ticks*1 + paid-operations*2 exactly
#     (`Config.java:128-133`, `TileEntityController.java:297-301,316-326`,
#     `ItemChannelSettings.java:304-316`); drained to 0 the channel stops
#     and the source keeps its stone; a 500 FE recharge resumes movement.
#  H  the energy channel (0.2.5): a charged fluxnetworks storage (the
#     sibling's ENERGY-extract surface, read-only) beside an extractor
#     connector and an empty storage behind an inserter, in the two-native
#     game (xnet + fluxnetworks compiled together; rftoolsbase content as
#     --dev-mod for P). At 100 FE/tick both ends, a 150 FE controller
#     window pays exactly 50 energy ticks (1 channel + 2 operation per
#     tick, `EnergyChannelSettings.java:84`), the source loses and the
#     sink gains exactly 100 FE per paid tick, and the controller buffer
#     moves only by its costs (the G formula). Drained to 0 the sink
#     stops; recharging the source through its ENERGY capability resumes
#     movement. H0 is the gate in game: an extractor on a charged xnet
#     controller (receive-only, `max_extract` 0) moves nothing.
#  Q  the fluid channel (0.2.6): two industrialforegoing animal ranchers
#     (the named pair, read-only: one 8,000 mB tank answering FLUIDS
#     extract+insert on every face, seeded to a known mB by its own
#     `/industrialforegoing milk` command and read back parsed by its
#     `capability ... mB` readout) behind an extractor and an inserter,
#     in the three-native game (xnet + fluxnetworks + industrialforegoing;
#     rftoolsbase content as --dev-mod for P). At the jar defaults
#     (1,000 mB per operation, one operation every 20 ticks), an 88 FE
#     controller window pays exactly 4 due operations (80 paid ticks x 1
#     FE + 4 operations x 2 FE, `FluidChannelSettings.java:139-145`), the
#     source loses and the sink gains exactly 1,000 mB per paid
#     operation, and the controller buffer moves only by its costs.
#     A 250 mB seed drains exactly and stops; reseeding resumes exactly.
#  R  the logic channel (0.2.7): an RS sensor thresholds the signal behind
#     its connector to a boolean and a DIRECT output emits its configured
#     `redstoneOut` or 0 (`LogicChannelSettings.java:84-135`,
#     `RSSensor.java:177-180`, `RSOutput.java:28,220`) — the pair is
#     integrateddynamics, read-only (a Variable Store seeds a known level
#     exact into its cable network, whose writer emits it; a reader cable
#     samples the sink connector's signal back into its channel value,
#     read parsed by its `info`). The game must be the four-native build
#     carrying xnet + fluxnetworks + industrialforegoing +
#     integrateddynamics. Above the gt 5 threshold the sink parses exactly
#     the configured 7 (never the source 12), the buffer drops only 1 FE
#     per tick with the paid-operation counter unmoved; below threshold
#     the sink falls to 0; restoring resumes.
#  V  the advanced connector (0.2.8): an advanced extractor at the
#     advanced list head (5 ticks, `ADVANCED_SPEEDS`) against a normal
#     extractor whose request for 5 clamps to its list head (10 ticks,
#     `SPEEDS`) — frozen windows move exactly 20 vs 10 stone; the advanced
#     connector's own FE buffer (`Config.maxRfAdvancedConnector` =
#     500,000) charges to exactly capacity parsed and refuses one more FE.
#     H/Q pair legs are sibling-pin-gated: they run only when their sibling
#     registers in this game, else they print BLOCKED(parent-pin).
#  W  the cable colours (0.2.9): a red network and a blue network whose
#     cables touch each other stay two networks (upstream's blob rule
#     joins only equal colours, `ChunkBlob.java:260`); each controller
#     inherits its colour from the connector it touches. Frozen windows
#     move exactly 10 stone in each colour's own sink and none across.
#  X  the remaining colours (0.2.10): yellow touches blue and green
#     touches red with the same frozen-window exactness, and a routing
#     run touching blue inherits only `colour routing` (its network line
#     lists only routing positions; no routing movement is claimed
#     without routers). SELFTEST=colours2 inverts the yellow window.
#  Y  the advanced colours (0.2.11): an advanced yellow extractor
#     touching blue moves exactly 20 in a frozen window at the 5-tick
#     floor (blue sink 0) and its buffer holds exactly 500000/500000 FE;
#     an advanced routing run inherits only `colour routing`.
#     SELFTEST=advancedcolours inverts the advanced yellow window.
#  Z  routers (0.2.12): a routing network whose router publishes blue
#     bridges to the blue sink (exactly 10 through routing, red sink
#     0); switching the published colour to red moves the next window
#     to the red sink exactly. SELFTEST=routers inverts the first
#     routed window. Wireless routers stay a stated gap there.
#  AA wireless routers (0.2.13): blue published wirelessly (tier-1
#     antenna stacks, no wired router on blue or red) bridges the
#     routing network to the blue sink exactly 10 with red 0; switching
#     the routing-side wireless publication to red follows exactly.
#     SELFTEST=wireless inverts the first wireless window.
#  AB facades (0.2.14): a cable fitted with a facade still routes its
#     colour exactly 10 (mimic saved, rendering not modelled).
#  AC redstone proxy (0.2.14): a proxy set to level 7 lights its lamp
#     exactly while a stone-differential lamp stays dark; cleared, 0.
#     SELFTEST=facades inverts the facade window.
#  AD controller screen (0.2.15): opening the controller lists its
#     channel kinds parsed per slot; one click cycles channel 0 to
#     energy (info shows exactly that, menu redraws), screenshot
#     read-opened for vision. SELFTEST=screens inverts the click.
#  D  a relaunch keeps the channel, its sides, its rate, its stack mode and its
#     distribution mode with the controller.
#  F  how much one operation carries and where it goes (slice 2, `StackMode` +
#     `count` + `ChannelMode`):
#     F1 stack mode moves the whole slot (20 stone) in one operation, where single
#        moves one;
#     F2 count mode with amount 16 moves about 16 an operation (single: about 1);
#     F3 a stock count on the inserter stops it at 5 and leaves the surplus in the
#        source;
#     F4 a count on the extractor keeps 5 in the source and moves the other 15;
#     F5 round robin uses both inserters, while priority fills one and starves the
#        other (the differential, in the same run);
#     F6 an unknown stack mode is refused and changes nothing.
#  P  the carried content, as the parity rule (2026-11-20) requires: every id is
#     give-able and the block items place, every recipe crafts with its declared id
#     and count in a real crafting table with its ingredients consumed, every loot
#     table drops what it declares, and the vanilla block tag matches at runtime.
#     The controller recipe centres on `rftoolsbase:machine_frame`, so this leg runs
#     in a two-package game: the parent package's content half (a scratch copy with
#     `[native]` stripped; the rftoolsbase tree is read-only) loads as a second
#     `--dev-mod` on every launch, and the controller crafts x1 with every
#     ingredient consumed, while the same pattern with a stone centre crafts
#     nothing. The blue items place their blocks at pin 11cd443 (the item names
#     its `block`; a plain paper item places nothing as the differential).
#  E  one package: the delivered `xnet.hmod` (the SDK format) carries the content
#     under `assets/` and `data/` and the code under `src/`, and the launcher built
#     it into the game — xnet itself needs no second content file (the parent
#     content copy above is the harness's, not the package's).
#
# The SDK format: a native package is compiled into the client by the launcher
# (`horizon-launcher native-build <port> --instance <i> --trust-native-code`), so
# this scenario needs that game: `GAME=<launcher-built horizon-client>
# tools/e2e.sh`. There is no `--dev-mod` and no `.hnmod` any more, and nothing is
# written to `.horizon-cache`.
#
# SELFTEST=1 flips A's first assertion (the target must still be empty), so the
# scenario must FAIL; that proves the check can fail. SELFTEST=amount runs F1 with
# the stack mode left at its default, so its assertion must FAIL too: that is the
# counterfactual for slice 2's in-game assertion. SELFTEST=controller runs the
# controller craft leg requiring that nothing crafts, so it must FAIL naming the
# observed `xnet:controller` result: the counterfactual for the recut slice.
# SELFTEST=energy inverts G's exact buffer-drop assertion, so it must FAIL
# naming the observed drop. SELFTEST=energychannel inverts H's moved-FE
# assertion, so it must FAIL naming the observed delta. SELFTEST=fluidchannel
# inverts Q's moved-mB assertion, so it must FAIL naming the observed delta.
# SELFTEST=logicchannel inverts R's sink-level assertion, so it must FAIL
# naming the observed sink parsed level. SELFTEST=advanced inverts V's
# advanced moved-count assertion, so it must FAIL naming the observed count.
# SELFTEST=colours inverts W's wrong-colour count assertion, so it must FAIL
# naming the stone count observed in the blue sink during the red window.
# SELFTEST=colours2 inverts X's yellow-window wrong-colour count, so it must
# FAIL naming the stone count observed in the blue sink during that window.
# SELFTEST=advancedcolours inverts Y's advanced yellow moved count, so it must
# FAIL naming the stone count observed in the yellow sink in that window.
# SELFTEST=routers inverts Z's first routed window, so it must FAIL naming
# the stone counts observed in the blue and red sinks in that window.
# SELFTEST=wireless inverts AA's first wireless window, so it must FAIL
# naming the stone counts observed in the blue and red sinks there.
# SELFTEST=facades inverts AB's facade window, so it must FAIL naming the
# stone counts observed in the blue and red sinks in that window.
# SELFTEST=screens inverts AD's screen click, so it must FAIL naming the
# slot item observed after the click.
#
# The leg launches `--offscreen` (not `--headless`): the crafting phase's
# `click-slot` needs a renderer.
#
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs
# the console path and bypasses the native command hook.
set -euo pipefail
export LC_ALL=C

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
PORT=$CLONE/ports/xnet
CTL=${CTL:-$CLONE/ports/_shared/bin/horizon-11cd443/horizon-ctl}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/xnet-e2e.sock}
SELFTEST=${SELFTEST:-0}
export SELFTEST
KEEP=${KEEP:-0}
WORLD=XNetE2E

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "missing GAME: this scenario needs a game the launcher built with the package" >&2
    echo "  horizon-launcher native-build $PORT --instance <i> --trust-native-code" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }


SCRATCH=$(mktemp -d /tmp/opencode/xnet-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

# Two-package game: the parent package's CONTENT half loads as a second
# --dev-mod on every launch. The shipped rftoolsbase.hmod is a native package,
# so unpack a scratch copy holding only assets/+data/ with the [native] table
# stripped from the copy's manifest (the rftoolsbase tree is read-only and never
# edited; the shipped .hmod itself is refused as a dev-mod — the rftoolspower
# slice 18 precedent). rftoolsbase:machine_frame is a plain data item, so its
# content registration is the surface the controller recipe binds to. The
# parent sha is logged here once per run so a mid-slice parent change is visible.
PARENT_PKG=$CLONE/ports/rftoolsbase/rftoolsbase.hmod
PARENT_HMOD=$SCRATCH/rftoolsbase-content.hmod
if [ -f "$PARENT_PKG" ]; then
    python3 - "$PARENT_PKG" "$PARENT_HMOD" <<'PY'
import re, sys, zipfile
src, dst = sys.argv[1], sys.argv[2]
zin = zipfile.ZipFile(src)
man = zin.read("horizon-mod.toml").decode()
man = re.sub(r"(?ms)^\[native\].*?(?=^\[|\Z)", "", man)
assert not re.search(r"(?m)^\[native\]", man), "parent manifest strip failed"
with zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as zout:
    zout.writestr("horizon-mod.toml", man)
    for n in zin.namelist():
        if n.startswith(("assets/", "data/")):
            zout.writestr(n, zin.read(n))
PY
    echo "PARENT content copy: $PARENT_HMOD ($(stat -c%s "$PARENT_HMOD") bytes, from $PARENT_PKG sha256=$(sha256sum "$PARENT_PKG" | cut -d' ' -f1))"
else
    echo "PARENT package missing: $PARENT_PKG (the controller recipe leg will fail its gate)"
fi

# The energy leg's sibling: fluxnetworks is READ-ONLY. Its storage blocks
# (declared ENERGY buffers with extract, ports/fluxnetworks/src/lib.rs
# buffer_of) are the charged source and empty sink in game H; the game
# must be the two-native build carrying both packages (see the launcher
# exports merged by the slice). Its sha is logged once per run so a
# mid-slice sibling change is visible, as the parent's is.
FLUX_PKG=$CLONE/ports/fluxnetworks/fluxnetworks.hmod
if [ -f "$FLUX_PKG" ]; then
    echo "FLUX sibling package: $FLUX_PKG ($(stat -c%s "$FLUX_PKG") bytes, sha256=$(sha256sum "$FLUX_PKG" | cut -d' ' -f1))"
else
    echo "FLUX sibling package missing: $FLUX_PKG (the energy channel leg will fail its gate)"
fi

# The fluid leg's sibling: industrialforegoing is READ-ONLY. Its animal
# rancher declares one 8,000 mB tank answering FLUIDS extract+insert on
# every face (ports/industrialforegoing/src/animalrancher.rs tanks()),
# seeded to a known mB by `/industrialforegoing milk` and read back by
# `/industrialforegoing info`'s capability amount; the game must be the
# three-native build carrying all three packages. Its sha is logged once
# per run, as the other siblings' are.
IF_PKG=$CLONE/ports/industrialforegoing/industrialforegoing.hmod
if [ -f "$IF_PKG" ]; then
    echo "IF sibling package: $IF_PKG ($(stat -c%s "$IF_PKG") bytes, sha256=$(sha256sum "$IF_PKG" | cut -d' ' -f1))"
else
    echo "IF sibling package missing: $IF_PKG (the fluid channel leg will fail its gate)"
fi

# The logic leg's sibling: integrateddynamics is READ-ONLY. Its Variable
# Store seeds an exact integer level into a touching cable network, whose
# writer part emits it as a signal (the source), and its reader part
# samples the sink connector's signal into the sink cable's channel value
# (the sink); both read back parsed (`info` value / `probe`). The game
# must be the four-native build carrying all four packages. Its sha is
# logged once per run, as the other siblings' are.
ID_PKG=$CLONE/ports/integrateddynamics/integrateddynamics.hmod
if [ -f "$ID_PKG" ]; then
    echo "ID sibling package: $ID_PKG ($(stat -c%s "$ID_PKG") bytes, sha256=$(sha256sum "$ID_PKG" | cut -d' ' -f1))"
else
    echo "ID sibling package missing: $ID_PKG (the logic channel leg will fail its gate)"
fi

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
fail() { echo "FAIL: $*" >&2; ctl logs --lines 8 >&2 || true; exit 1; }

# count X Y Z ITEM: how many of ITEM the container at X,Y,Z holds.
count() {
    ctl container "$1" "$2" "$3" \
        | jq -r --arg i "$4" '[.slots[] | select(.item == $i) | .count] | add // 0'
}

# The `/xnet info` lines for a block, echoed and matched by TEXT.
expect_info() { # expect_info X Y Z TEXT
    say "xnet info $1 $2 $3"
    ctl wait 3 >/dev/null
    lines=$(ctl messages 12 | jq -r '.chat[]' | grep "at $1,$2,$3:" | head -8)
    echo "$lines" | sed 's/^/  /'
    echo "$lines" | grep -q -- "$4" || fail "expected /xnet info to say '$4'"
}

# Charge the controller at X,Y,Z with AMOUNT FE through its energy
# capability (`/xnet charge` inserts in capped transactions) and assert the
# reply moved and stored exactly that (a fresh controller, or one charged
# while no channel is enabled, holds it all: no tick cost can move it).
charge_xnet() { # X Y Z AMOUNT
    say "xnet charge $1 $2 $3 $4"
    ctl wait 2 >/dev/null
    local lines
    lines=$(ctl messages 20 | jq -r '.chat[]' | grep "charged $1,$2,$3 with $4 FE ($4 FE stored)" | head -1)
    echo "  $lines"
    case "$lines" in
        *"charged $1,$2,$3 with $4 FE ($4 FE stored)"*) ;;
        *) fail "charging the controller at $1,$2,$3 did not store $4 FE: $lines" ;;
    esac
}

# The controller at X,Y,Z's energy snapshot as "HELD OPS TICK", from the
# /xnet info line that carries all three as of its own read. Chat history
# may hold older readings, so the one with the largest tick wins.
info_energy() { # X Y Z
    say "xnet info $1 $2 $3"
    ctl wait 3 >/dev/null
    ctl messages 40 | jq -r '.chat[]' | grep "at $1,$2,$3: energy" \
        | sed -E 's/.*energy ([0-9]+)\/[0-9]+ FE, ([0-9]+) operation\(s\), tick ([0-9]+).*/\1 \2 \3/' \
        | sort -k3,3nr | head -1
}

# info_energy, failing clearly when the readout did not parse.
snap_energy() { # X Y Z
    local snap
    snap=$(info_energy "$1" "$2" "$3")
    local held ops tick
    read -r held ops tick <<< "$snap"
    case "${held:-}" in
        ''|*[!0-9]*) fail "could not parse the energy readout at $1,$2,$3: $snap" ;;
    esac
    echo "$snap"
}

# The fluxnetworks readout at X,Y,Z as "AMOUNT TICK": its status line
# carries the buffer and the game time (`lib.rs status_line`), so the
# largest tick wins over stale chat history, as snap_energy does.
flux_energy() { # X Y Z
    say "fluxnetworks info $1 $2 $3"
    ctl wait 3 >/dev/null
    ctl messages 40 | jq -r '.chat[]' | grep "at $1,$2,$3:" \
        | sed -E 's/.*: ([0-9]+)\/[0-9]+ FE.*t=([0-9]+).*/\1 \2/' \
        | sort -k2,2nr | head -1
}

# flux_energy, failing clearly when the readout did not parse.
snap_flux() { # X Y Z
    local snap
    snap=$(flux_energy "$1" "$2" "$3")
    local amount tick
    read -r amount tick <<< "$snap"
    case "${amount:-}" in
        ''|*[!0-9]*) fail "could not parse the flux readout at $1,$2,$3: $snap" ;;
    esac
    echo "$snap"
}

# Wait until the controller at X,Y,Z is frozen at a 0 FE buffer: with no
# enabled channel able to pay its tick cost, every readout (its own, and
# the source/sink amounts its channels move) is static, so snapshots read
# at slightly different ticks still describe one state.
drain_frozen() { # X Y Z
    local held ops tick
    for _ in $(seq 1 120); do
        read -r held ops tick <<< "$(snap_energy "$1" "$2" "$3")"
        [ "$held" = 0 ] && return 0
        ctl wait 10 >/dev/null
    done
    fail "the controller at $1,$2,$3 never drained to 0 (still $held FE)"
}

# The industrialforegoing rancher readout at X,Y,Z as "CAP_MB CAP_FLUID
# TICK": its status line carries the declared capability's fluid and
# amount and the game time, so the largest tick wins over stale chat
# history, as snap_flux does.
rancher_fluid() { # X Y Z
    say "industrialforegoing info $1 $2 $3"
    ctl wait 3 >/dev/null
    ctl messages 40 | jq -r '.chat[]' | grep -F "Animal Rancher at [$1, $2, $3]:" \
        | sed -E 's/.*capability ([^ ]+) ([0-9]+) mB,.* t=([0-9]+).*/\2 \1 \3/' \
        | sort -k3,3nr | head -1
}

# rancher_fluid, failing clearly when the readout did not parse.
snap_rancher() { # X Y Z
    local snap
    snap=$(rancher_fluid "$1" "$2" "$3")
    local amount fluid tick
    read -r amount fluid tick <<< "$snap"
    case "${amount:-}" in
        ''|*[!0-9]*) fail "could not parse the rancher readout at $1,$2,$3: $snap" ;;
    esac
    echo "$snap"
}

# The integrateddynamics cable channel value at X,Y,Z, parsed from the
# newest `info` reply (`value {v};`): the sink reader cable's parsed level
# and the source writer cable's channel alike.
id_cable_value() { # X Y Z
    say "integrateddynamics info $1 $2 $3"
    ctl wait 12 >/dev/null
    ctl messages 12 | jq -r '.chat[]' | grep -E "Logic Cable at $1,$2,$3: value" | head -1 \
        | sed -E 's/.*: value ([0-9]+);.*/\1/'
}

# The strongest neighbour signal at X,Y,Z, parsed from the newest `probe`
# reply: the source level reaching the sensor connector.
id_probe() { # X Y Z
    say "integrateddynamics probe $1 $2 $3"
    ctl wait 12 >/dev/null
    ctl messages 12 | jq -r '.chat[]' | grep "neighbour signal" | head -1 \
        | sed -E 's/.*neighbour signal ([0-9]+).*/\1/'
}

# Seed the Variable Store at X,Y,Z with integer VALUE and assert the exact
# stored string parses back (`variable integer:{v}`).
id_variable() { # X Y Z VALUE
    say "integrateddynamics variable $1 $2 $3 integer $4"
    ctl wait 12 >/dev/null
    local line exact
    line=$(ctl messages 12 | jq -r '.chat[]' | grep ': variable ' | head -1)
    exact=$(sed -n 's/.*: variable \([a-z]*:[^ ]*\).*/\1/p' <<<"${line:-}")
    echo "  $line"
    [ "$exact" = "integer:$4" ] || fail "the variable store at $1,$2,$3 did not hold integer:$4 ($exact)"
}

# Move COUNT stone into the source chest and wait for the transfer to finish.
refill() { # refill X Y Z COUNT
    ctl container "$1" "$2" "$3" minecraft:stone "$4" >/dev/null
    ctl wait 4
}

# An empty container: replacing the block gives it a new block entity.
fresh_chest() { # fresh_chest X Z
    block_at "$1" "$2" minecraft:air >/dev/null
    block_at "$1" "$2" minecraft:chest >/dev/null
}

# How many of ITEM the player's inventory holds.
item_count() { # item_count ITEM
    ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'
}

# Assert the newest chat lines contain TEXT.
expect_chat() { # expect_chat TEXT
    ctl messages 20 | jq -r '.chat[]' | grep -q -- "$1" \
        || fail "expected the game to say '$1'"
}

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch [extra args]
    rm -f "$SOCK"
    cd "$SCRATCH"
    local args=(--game "$GAME" --world "$WORLD" --seed 20261105 --creative
                --offscreen --wait --resources "$RES")
    [ -f "$PARENT_HMOD" ] && args+=(--dev-mod "$PARENT_HMOD")
    echo "  launch: the launcher built the game with the xnet package in it; the parent rftoolsbase content copy is the only --dev-mod" >&2
    "$CTL" --socket "$SOCK" launch "${args[@]}" "$@" >/dev/null
    ctl wait-ready 120 >/dev/null
    ctl wait 40
}

# A stone floor at y=99 in the End with clear air above, the player on it.
arena() {
    ctl command "execute in minecraft:the_end run tp @s 0.5 100 3.5"
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5
        if [ "$(ctl block 0 99 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill -8 99 -8 64 99 12 minecraft:stone"
    ctl command "execute in minecraft:the_end run fill -8 100 -8 64 108 12 minecraft:air"
    ctl command "execute in minecraft:the_end run kill @e[type=!player]"
    ctl wait 20
}

block_at() { # block_at X Z BLOCK
    ctl command "execute in minecraft:the_end run setblock $1 100 $2 $3"
}

echo "== launch (The End arena; the launcher built the package into the game) =="
launch
arena

echo "== build the networks =="
# A: chest - connector - cable - cable - connector - chest, controller on the connector.
block_at 0 0 minecraft:chest
block_at 1 0 xnet:connector
block_at 2 0 xnet:netcable
block_at 3 0 xnet:netcable
block_at 4 0 xnet:connector
block_at 5 0 minecraft:chest
block_at 1 1 xnet:controller

# B: the same run with no controller at all.
block_at 7 0 minecraft:chest
block_at 8 0 xnet:connector
block_at 9 0 xnet:netcable
block_at 10 0 xnet:connector
block_at 11 0 minecraft:chest

# B2: a controller that touches only a cable.
block_at 13 0 minecraft:chest
block_at 14 0 xnet:connector
block_at 15 0 xnet:netcable
block_at 16 0 xnet:netcable
block_at 17 0 xnet:connector
block_at 18 0 minecraft:chest
block_at 15 1 xnet:controller

# C: a full destination.
block_at 23 0 minecraft:chest
block_at 24 0 xnet:connector
block_at 25 0 xnet:netcable
block_at 26 0 xnet:netcable
block_at 27 0 xnet:connector
block_at 28 0 minecraft:chest
block_at 24 1 xnet:controller
ctl wait 8

for pos in "1 0" "4 0" "8 0" "10 0" "14 0" "17 0" "24 0" "27 0"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in
        xnet:connector*) ;;
        *) fail "the connector at $1,100,$2 did not register: $state" ;;
    esac
done
for pos in "1 1" "15 1" "24 1"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in
        xnet:controller*) ;;
        *) fail "the controller at $1,100,$2 did not register: $state" ;;
    esac
done
cable=$(ctl block 2 100 0 | jq -r '.state // .name // "unknown"')
echo "  cable at 2,100,0: $cable"
case "$cable" in xnet:netcable*) ;; *) fail "the cable did not register: $cable" ;; esac

refill 0 100 0 20
refill 7 100 0 4
refill 13 100 0 4
refill 23 100 0 4
for _ in $(seq 1 27); do ctl container 28 100 0 minecraft:dirt 64 >/dev/null; done
[ "$(ctl container 28 100 0 | jq '[.slots[] | select(. == null)] | length')" = 0 ] \
    || fail "the full target chest is not full"
ctl wait 4

echo "== A: the item channel moves 20 stone at the jar's default rate =="
charge_xnet 1 100 1 100000
say "xnet channel 1 100 1 0 item"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 1 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 1 100 1 0 4 100 0 east ins"
ctl wait 2 >/dev/null
expect_info 1 100 1 "network 1,100,0 2,100,0 3,100,0 4,100,0"
expect_info 1 100 1 "1 channel(s) enabled"
expect_info 1 100 1 "channel 0 item, 2 connector(s)"
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all"
expect_info 1 100 1 "4,100,0 east insert, 1 item every 10 ticks, priority 0, filter all"
expect_info 1 100 0 "channel 0 1,100,0 west extract"
echo "  source before: $(count 0 100 0 minecraft:stone), target before: $(count 5 100 0 minecraft:stone)"

# 160 ticks at one item per 10 ticks: 16 operations, plus or minus the phase.
before=$(count 5 100 0 minecraft:stone)
ctl wait 160 >/dev/null
after=$(count 5 100 0 minecraft:stone)
moved=$(( after - before ))
echo "  160 ticks moved $moved: source $(count 0 100 0 minecraft:stone), target $after"
if [ "$SELFTEST" = 1 ]; then
    [ "$moved" = 0 ] || fail "SELFTEST: the channel moved $moved stone in 160 ticks, so the check is alive"
else
    [ "$moved" -ge 13 ] || fail "only $moved items in 160 ticks, expected about 16"
    [ "$moved" -le 19 ] || fail "$moved items in 160 ticks: the channel is not one per 10 ticks"
fi
for _ in $(seq 1 120); do
    [ "$(count 5 100 0 minecraft:stone)" = 20 ] && break
    ctl wait 20 >/dev/null
done
echo "  source after: $(count 0 100 0 minecraft:stone), target after: $(count 5 100 0 minecraft:stone)"
[ "$(count 0 100 0 minecraft:stone)" = 0 ] || fail "the source chest is not empty"
[ "$(count 5 100 0 minecraft:stone)" = 20 ] || fail "the target chest did not receive all 20 stone"

echo "== A2: /xnet speed 40 slows the same extractor to one item per 40 ticks =="
refill 0 100 0 20
say "xnet speed 1 100 1 0 1 100 0 west 40"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 40 ticks"
before=$(count 5 100 0 minecraft:stone)
ctl wait 200 >/dev/null
after=$(count 5 100 0 minecraft:stone)
moved=$(( after - before ))
echo "  200 ticks at 40 ticks an operation moved $moved (expected about 5)"
[ "$moved" -ge 3 ] || fail "only $moved items in 200 ticks at 40 ticks an operation"
[ "$moved" -le 7 ] || fail "$moved items in 200 ticks at 40 ticks an operation"
say "xnet speed 1 100 1 0 1 100 0 west 10"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks"

echo "== A3: a filter decides what the extractor takes =="
refill 0 100 0 4
say "xnet filter 1 100 1 0 1 100 0 west minecraft:dirt"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter minecraft:dirt"
say "xnet filter 1 100 1 0 1 100 0 west minecraft:cobblestone"
ctl wait 2 >/dev/null
expect_info 1 100 1 "filter minecraft:dirt minecraft:cobblestone"
say "xnet unfilter 1 100 1 0 1 100 0 west minecraft:cobblestone"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks, priority 0, filter minecraft:dirt"
before=$(count 5 100 0 minecraft:stone)
ctl wait 100 >/dev/null
after=$(count 5 100 0 minecraft:stone)
echo "  whitelist dirt over 100 ticks moved $(( after - before ))"
[ "$(( after - before ))" = 0 ] || fail "a whitelist for dirt still took stone"
say "xnet filter 1 100 1 0 1 100 0 west -"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all"
for _ in $(seq 1 60); do
    [ "$(count 0 100 0 minecraft:stone)" = 0 ] && break
    ctl wait 20 >/dev/null
done
[ "$(count 0 100 0 minecraft:stone)" = 0 ] || fail "clearing the filter did not let the stone move"
echo "  filter cleared: source 0, target $(count 5 100 0 minecraft:stone)"

say "xnet filter 1 100 1 0 1 100 0 west minecraft:stone"
ctl wait 2 >/dev/null
say "xnet blacklist 1 100 1 0 1 100 0 west on"
ctl wait 3 >/dev/null
expect_info 1 100 1 "filter not minecraft:stone"
before=$(count 5 100 0 minecraft:stone)
refill 0 100 0 4
ctl wait 100 >/dev/null
after=$(count 5 100 0 minecraft:stone)
echo "  blacklist stone over 100 ticks moved $(( after - before )), source $(count 0 100 0 minecraft:stone)"
[ "$(( after - before ))" = 0 ] || fail "a blacklist for stone still took stone"
[ "$(count 0 100 0 minecraft:stone)" = 4 ] || fail "a blacklist for stone emptied the source"
say "xnet blacklist 1 100 1 0 1 100 0 west off"
ctl wait 2 >/dev/null
say "xnet filter 1 100 1 0 1 100 0 west -"
ctl wait 3 >/dev/null
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all"

echo "== B: a cable with no controller moves nothing (control) =="
ctl wait 100 >/dev/null
echo "  source: $(count 7 100 0 minecraft:stone), target: $(count 11 100 0 minecraft:stone)"
[ "$(count 7 100 0 minecraft:stone)" = 4 ] || fail "the controllerless source lost stone"
[ "$(count 11 100 0 minecraft:stone)" = 0 ] || fail "stone moved without a controller"

echo "== B2: a controller that touches only a cable has no network (control) =="
charge_xnet 15 100 1 100000
say "xnet channel 15 100 1 0 item"
ctl wait 2 >/dev/null
say "xnet connector 15 100 1 0 14 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 15 100 1 0 17 100 0 east ins"
ctl wait 3 >/dev/null
expect_info 15 100 1 "network none"
ctl wait 100 >/dev/null
echo "  source: $(count 13 100 0 minecraft:stone), target: $(count 18 100 0 minecraft:stone)"
[ "$(count 13 100 0 minecraft:stone)" = 4 ] || fail "the source lost stone to a controller with no network"
[ "$(count 18 100 0 minecraft:stone)" = 0 ] || fail "stone moved through a controller that touches only a cable"

echo "== C: a full destination refuses the items (control) =="
charge_xnet 24 100 1 100000
say "xnet channel 24 100 1 0 item"
ctl wait 2 >/dev/null
say "xnet connector 24 100 1 0 24 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 24 100 1 0 27 100 0 east ins"
ctl wait 3 >/dev/null
expect_info 24 100 1 "27,100,0 east insert"
ctl wait 100 >/dev/null
echo "  source: $(count 23 100 0 minecraft:stone), target stone: $(count 28 100 0 minecraft:stone), target dirt: $(count 28 100 0 minecraft:dirt)"
[ "$(count 23 100 0 minecraft:stone)" = 4 ] || fail "the source lost stone into a full target"
[ "$(count 28 100 0 minecraft:stone)" = 0 ] || fail "the full target took stone"
[ "$(count 28 100 0 minecraft:dirt)" = 1728 ] || fail "the full target lost its dirt"

echo "== C2: the higher-priority inserter takes the items =="
# A second destination on the same run: the connector at (32,100,1) hangs off the
# cable at (32,100,0) and serves the chest at (32,100,2) through its south side.
block_at 29 0 minecraft:chest
block_at 30 0 xnet:connector
block_at 31 0 xnet:netcable
block_at 32 0 xnet:netcable
block_at 33 0 xnet:connector
block_at 34 0 minecraft:chest
block_at 32 1 xnet:connector
block_at 32 2 minecraft:chest
block_at 30 1 xnet:controller
ctl wait 8
charge_xnet 30 100 1 100000
say "xnet channel 30 100 1 0 item"
ctl wait 2 >/dev/null
say "xnet connector 30 100 1 0 30 100 0 west ext"
ctl wait 2 >/dev/null
say "xnet connector 30 100 1 0 33 100 0 east ins"
ctl wait 2 >/dev/null
say "xnet connector 30 100 1 0 32 100 1 south ins"
ctl wait 2 >/dev/null
say "xnet priority 30 100 1 0 32 100 1 south 5"
ctl wait 3 >/dev/null
expect_info 30 100 1 "32,100,1 south insert, 1 item every 10 ticks, priority 5"
expect_info 30 100 1 "33,100,0 east insert, 1 item every 10 ticks, priority 0"
refill 29 100 0 4
for _ in $(seq 1 60); do
    [ "$(count 32 100 2 minecraft:stone)" = 4 ] && break
    ctl wait 20 >/dev/null
done
echo "  priority 5 wins: south $(count 32 100 2 minecraft:stone), east $(count 34 100 0 minecraft:stone)"
[ "$(count 32 100 2 minecraft:stone)" = 4 ] || fail "the priority-5 inserter did not take the items"
[ "$(count 34 100 0 minecraft:stone)" = 0 ] || fail "the priority-0 inserter took items a higher priority wanted"
say "xnet priority 30 100 1 0 33 100 0 east 9"
ctl wait 3 >/dev/null
expect_info 30 100 1 "33,100,0 east insert, 1 item every 10 ticks, priority 9"
refill 29 100 0 4
for _ in $(seq 1 60); do
    [ "$(count 34 100 0 minecraft:stone)" = 4 ] && break
    ctl wait 20 >/dev/null
done
echo "  priority 9 wins: south $(count 32 100 2 minecraft:stone), east $(count 34 100 0 minecraft:stone)"
[ "$(count 34 100 0 minecraft:stone)" = 4 ] || fail "the higher-priority inserter did not win after the change"
[ "$(count 32 100 2 minecraft:stone)" = 4 ] || fail "the lower-priority inserter took items the higher one wanted"

echo "== F: how much one operation carries, and where it goes =="
# chest(36) - connector(37) - cable(38) - cable(39) - connector(40) - chest(41),
# controller at (37,100,1). A second inserter, (38,100,1) on the cable at (38,0),
# serves the chest above it at (38,100,2) through its south side.
block_at 36 0 minecraft:chest
block_at 37 0 xnet:connector
block_at 38 0 xnet:netcable
block_at 39 0 xnet:netcable
block_at 40 0 xnet:connector
block_at 41 0 minecraft:chest
block_at 38 1 xnet:connector
block_at 38 2 minecraft:chest
block_at 37 1 xnet:controller
ctl wait 8
charge_xnet 37 100 1 100000
say "xnet channel 37 100 1 0 item"
ctl wait 2
say "xnet connector 37 100 1 0 37 100 0 west ext"
ctl wait 2
say "xnet connector 37 100 1 0 40 100 0 east ins"
ctl wait 3

echo "== F1: stack mode moves the whole slot in one operation =="
say "xnet speed 37 100 1 0 37 100 0 west 200"
ctl wait 3
if [ "$SELFTEST" = amount ]; then
    echo "  SELFTEST: the stack mode is left at its default (single)"
else
    say "xnet stack 37 100 1 0 37 100 0 west stack"
    ctl wait 3
    expect_info 37 100 1 "37,100,0 west extract, 64 items every 200 ticks, priority 0, filter all, stack"
fi
refill 36 100 0 20
before=$(count 41 100 0 minecraft:stone)
ctl wait 210
after=$(count 41 100 0 minecraft:stone)
moved=$(( after - before ))
echo "  one operation at 200 ticks moved $moved of 20 (single would move 1)"
[ "$moved" = 20 ] || fail "one operation moved $moved of 20 items, not the whole slot"
[ "$(count 36 100 0 minecraft:stone)" = 0 ] || fail "the stack mode left items in the source"
say "xnet speed 37 100 1 0 37 100 0 west 10"
say "xnet stack 37 100 1 0 37 100 0 west single"
ctl wait 3

echo "== F2: count mode takes the configured amount per operation =="
fresh_chest 36 0
fresh_chest 41 0
say "xnet stack 37 100 1 0 37 100 0 west count"
ctl wait 2
say "xnet amount 37 100 1 0 37 100 0 west 16"
ctl wait 3
expect_info 37 100 1 "37,100,0 west extract, 16 items every 10 ticks, priority 0, filter all, count"
refill 36 100 0 512
ctl wait 100
moved=$(count 41 100 0 minecraft:stone)
echo "  100 ticks at 16 an operation moved $moved (single would be about 10)"
[ "$moved" -ge 120 ] || fail "count mode moved only $moved items in 100 ticks"
[ "$moved" -le 200 ] || fail "count mode moved $moved items in 100 ticks, more than 16 an operation allows"

echo "== F3: a stock count caps the destination =="
fresh_chest 36 0
fresh_chest 41 0
say "xnet stack 37 100 1 0 37 100 0 west single"
ctl wait 2
say "xnet count 37 100 1 0 40 100 0 east 5"
ctl wait 3
expect_info 37 100 1 "40,100,0 east insert, 1 item every 10 ticks, priority 0, filter all, single, stock 5"
refill 36 100 0 20
ctl wait 200
echo "  stock 5 over 200 ticks: target $(count 41 100 0 minecraft:stone), source $(count 36 100 0 minecraft:stone)"
[ "$(count 41 100 0 minecraft:stone)" = 5 ] || fail "the destination did not stop at its stock of 5"
[ "$(count 36 100 0 minecraft:stone)" = 15 ] || fail "the source lost items the destination refused"

echo "== F4: a count on the extractor keeps items in the source =="
fresh_chest 36 0
fresh_chest 41 0
say "xnet count 37 100 1 0 40 100 0 east -"
ctl wait 2
say "xnet count 37 100 1 0 37 100 0 west 5"
ctl wait 3
expect_info 37 100 1 "37,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single, keep 5"
refill 36 100 0 20
ctl wait 200
echo "  keep 5 over 200 ticks: source $(count 36 100 0 minecraft:stone), target $(count 41 100 0 minecraft:stone)"
[ "$(count 36 100 0 minecraft:stone)" = 5 ] || fail "the extractor did not keep its 5 items"
[ "$(count 41 100 0 minecraft:stone)" = 15 ] || fail "the extractor did not move the other 15"
say "xnet count 37 100 1 0 37 100 0 west -"
ctl wait 3

echo "== F5: round robin uses both inserters; priority fills one =="
say "xnet connector 37 100 1 0 38 100 1 south ins"
ctl wait 2
say "xnet mode 37 100 1 0 roundrobin"
ctl wait 3
expect_info 37 100 1 "channel 0 item, 3 connector(s), roundrobin"
fresh_chest 36 0
fresh_chest 41 0
fresh_chest 38 2
refill 36 100 0 20
ctl wait 200
east=$(count 41 100 0 minecraft:stone)
south=$(count 38 100 2 minecraft:stone)
echo "  round robin: east $east, south $south"
[ "$east" -ge 5 ] || fail "round robin never used the east inserter ($east)"
[ "$south" -ge 5 ] || fail "round robin never used the south inserter ($south)"
[ $(( east + south )) -ge 18 ] || fail "round robin lost items (east $east, south $south)"
say "xnet mode 37 100 1 0 priority"
ctl wait 3
expect_info 37 100 1 "channel 0 item, 3 connector(s), priority"
fresh_chest 36 0
fresh_chest 41 0
fresh_chest 38 2
refill 36 100 0 20
ctl wait 200
east=$(count 41 100 0 minecraft:stone)
south=$(count 38 100 2 minecraft:stone)
echo "  priority: east $east, south $south"
[ $(( east + south )) -ge 18 ] || fail "priority lost items (east $east, south $south)"
[ "$east" = 0 ] || [ "$south" = 0 ] || fail "priority used both inserters (east $east, south $south)"

echo "== F6: an unknown stack mode is refused and changes nothing =="
say "xnet stack 37 100 1 0 37 100 0 west sideways"
ctl wait 3
expect_chat "the stack mode is single, stack or count"
expect_info 37 100 1 "37,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single"

# Leave a non-default set behind for D: count 16, round robin.
say "xnet stack 37 100 1 0 37 100 0 west count"
ctl wait 2
say "xnet amount 37 100 1 0 37 100 0 west 16"
ctl wait 2
say "xnet mode 37 100 1 0 roundrobin"
ctl wait 3

echo "== G: the controller's FE buffer, the jar's cost, drain-to-0 and recharge =="
# chest(43) - connector(44) - cable(45) - connector(46) - chest(47) on z=6,
# controller at (44,100,7) touching connector (44,100,6).
block_at 43 6 minecraft:chest
block_at 44 6 xnet:connector
block_at 45 6 xnet:netcable
block_at 46 6 xnet:connector
block_at 47 6 minecraft:chest
block_at 44 7 xnet:controller
ctl wait 8
refill 43 100 6 64
# A known buffer while no channel is enabled: no tick cost can move it.
charge_xnet 44 100 7 600
expect_info 44 100 7 "energy 600/100000 FE"
# No extractor exists yet, so the destination is still empty here; after
# enabling, an operation can fire within the setup ticks themselves.
[ "$(count 47 100 6 minecraft:stone)" = 0 ] || fail "the destination held stone before the channel ever ran"
say "xnet channel 44 100 7 0 item"
ctl wait 2
say "xnet connector 44 100 7 0 44 100 6 west ext"
ctl wait 2
say "xnet connector 44 100 7 0 46 100 6 east ins"
ctl wait 3
read -r held0 ops0 tick0 <<< "$(snap_energy 44 100 7)"
ctl wait 200
read -r held1 ops1 tick1 <<< "$(snap_energy 44 100 7)"
dest1=$(count 47 100 6 minecraft:stone)
delta=$(( held0 - held1 ))
ticks=$(( tick1 - tick0 ))
ops=$(( ops1 - ops0 ))
expected=$(( ticks + ops * 2 ))
echo "  buffer $held0 -> $held1 FE over $ticks ticks with $ops paid operation(s): drop $delta FE, jar formula $ticks*1 + $ops*2 = $expected; destination holds $dest1 stone"
if [ "$SELFTEST" = energy ]; then
    fail "SELFTEST: the observed buffer drop was $delta FE over $ticks ticks and $ops operations (the jar formula demands $expected), so the check is alive"
fi
[ "$delta" = "$expected" ] || fail "the buffer drop $delta FE is not the jar formula over $ticks ticks and $ops operations ($expected)"
[ "$ops" -ge 10 ] || fail "only $ops operations were paid in $ticks ticks at one per 10 ticks"
# The destination is read just after the second snapshot. It differs from
# the paid total (ops1, every attempt since enable) by at most one either
# way: an operation that fires between registering the extractor and the
# inserter pays 2 FE but moves nothing (no destination yet), and one more
# may fire between the snapshot and the count read. The source is fed
# throughout, so no other paid operation can fail to move its one item.
[ "$dest1" -ge $(( ops1 - 1 )) ] && [ "$dest1" -le $(( ops1 + 1 )) ] \
    || fail "the destination holds $dest1 stone but $ops1 operations were paid in total (single mode moves one per operation)"

echo "== G2: drained to zero the channel stops and the source keeps its stone =="
drained=0
for _ in $(seq 1 80); do
    read -r held1 ops1 tick1 <<< "$(snap_energy 44 100 7)"
    if [ "$held1" = 0 ]; then drained=1; break; fi
    ctl wait 10 >/dev/null
done
[ "$drained" = 1 ] || fail "the buffer never drained to 0 (still $held1 FE)"
ops_drained=$ops1
src_drained=$(count 43 100 6 minecraft:stone)
dest_drained=$(count 47 100 6 minecraft:stone)
echo "  drained: buffer 0, $ops_drained paid operation(s), source $src_drained, destination $dest_drained"
ctl wait 50
read -r held1 ops1 tick1 <<< "$(snap_energy 44 100 7)"
echo "  50 ticks unpowered: buffer $held1, $ops1 operation(s), source $(count 43 100 6 minecraft:stone), destination $(count 47 100 6 minecraft:stone)"
[ "$held1" = 0 ] || fail "an unpowered controller's buffer moved to $held1 FE"
[ "$ops1" = "$ops_drained" ] || fail "operations were paid with an empty buffer ($ops_drained -> $ops1)"
[ "$(count 43 100 6 minecraft:stone)" = "$src_drained" ] || fail "the source lost stone with an empty buffer"
[ "$(count 47 100 6 minecraft:stone)" = "$dest_drained" ] || fail "items moved with an empty buffer"

echo "== G3: a recharge through the energy capability resumes movement =="
charge_xnet 44 100 7 500
ctl wait 50
dest2=$(count 47 100 6 minecraft:stone)
read -r held1 ops1 tick1 <<< "$(snap_energy 44 100 7)"
echo "  recharged 500 FE: destination $dest_drained -> $dest2, buffer $held1 FE, $ops1 operation(s)"
[ "$dest2" -gt "$dest_drained" ] || fail "movement did not resume after the recharge"
[ "$ops1" -gt "$ops_drained" ] || fail "no operation was paid after the recharge"
[ "$held1" -gt 0 ] || fail "the recharged buffer is already empty"
[ "$held1" -lt 500 ] || fail "the recharged buffer did not pay for the resumed movement ($held1 FE)"

echo "== H0: an extractor on a charged xnet controller moves nothing (receive-only) =="
# controllerB(49,8) - connector(50,8) - cable(51,8) - connector(52,8) -
# flux storage(53,8); controllerA(50,9) touches connector (50,8). A's
# energy channel extracts west from B and inserts east into the storage.
block_at 49 8 xnet:controller
block_at 50 8 xnet:connector
block_at 51 8 xnet:netcable
block_at 52 8 xnet:connector
block_at 53 8 fluxnetworks:basic_flux_storage
block_at 50 9 xnet:controller
ctl wait 8
state=$(ctl block 53 100 8 | jq -r '.state // .name // "unknown"')
echo "  sink block at 53,100,8: $state"
# Sibling-pin gate (0.2.7 recut at 7ec3f5b): the energy pair leg runs only
# when the fluxnetworks sibling registers in this game; its package pins
# 11cd443 while the game is at 7ec3f5b, so the leg is stated
# blocked(parent-pin) instead of failing the run (single-package legs and
# the logic pair leg still prove the recut bytes).
FLUX_OK=0
case "$state" in fluxnetworks:basic_flux_storage*) FLUX_OK=1 ;; esac
if [ "$FLUX_OK" = 1 ]; then
say "fluxnetworks network 20 53 100 8"
ctl wait 2 >/dev/null
say "fluxnetworks energy 0 53 100 8"
ctl wait 2 >/dev/null
charge_xnet 49 100 8 100000
charge_xnet 50 100 9 100000
say "xnet channel 50 100 9 0 energy"
ctl wait 2 >/dev/null
say "xnet connector 50 100 9 0 50 100 8 west ext"
ctl wait 2 >/dev/null
say "xnet connector 50 100 9 0 52 100 8 east ins"
ctl wait 3 >/dev/null
expect_info 50 100 9 "channel 0 energy, 2 connector(s)"
expect_info 50 100 9 "50,100,8 west extract, 10000 FE/tick, priority 0"
ctl wait 30 >/dev/null
read -r sink_amt sink_tick <<< "$(snap_flux 53 100 8)"
read -r b_held b_ops b_tick <<< "$(snap_energy 49 100 8)"
echo "  extractor on the charged controller: sink $sink_amt FE, source controller $b_held FE"
[ "$sink_amt" = 0 ] || fail "the energy channel extracted $sink_amt FE from a receive-only controller"
[ "$b_held" = 100000 ] || fail "the receive-only controller's buffer moved to $b_held FE"

echo "== H: the energy channel moves exact FE, minus the exact G costs =="
# flux storage(43,8) - connector(44,8) - cable(45,8) - cable(46,8) -
# connector(47,8) - flux storage(48,8); controller(44,9) on connector (44,8).
block_at 43 8 fluxnetworks:basic_flux_storage
block_at 44 8 xnet:connector
block_at 45 8 xnet:netcable
block_at 46 8 xnet:netcable
block_at 47 8 xnet:connector
block_at 48 8 fluxnetworks:basic_flux_storage
block_at 44 9 xnet:controller
ctl wait 8
for pos in "44 8" "47 8"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in xnet:connector*) ;; *) fail "the connector at $1,100,$2 did not register: $state" ;; esac
done
state=$(ctl block 43 100 8 | jq -r '.state // .name // "unknown"')
case "$state" in fluxnetworks:basic_flux_storage*) ;; *) fail "the source storage did not register: $state" ;; esac
say "fluxnetworks network 10 43 100 8"
ctl wait 2 >/dev/null
say "fluxnetworks network 20 48 100 8"
ctl wait 2 >/dev/null
say "fluxnetworks energy 100000 43 100 8"
ctl wait 3 >/dev/null
say "fluxnetworks energy 0 48 100 8"
ctl wait 2 >/dev/null
read -r src0 src_t0 <<< "$(snap_flux 43 100 8)"
read -r sink0 sink_t0 <<< "$(snap_flux 48 100 8)"
echo "  source known FE: $src0 (parsed), sink $sink0"
[ "$src0" = 100000 ] || fail "the source did not hold the known 100000 FE ($src0)"
[ "$sink0" = 0 ] || fail "the sink was not empty ($sink0 FE)"
charge_xnet 44 100 9 600
say "xnet channel 44 100 9 0 energy"
ctl wait 2 >/dev/null
say "xnet connector 44 100 9 0 44 100 8 west ext"
ctl wait 2 >/dev/null
# Set the extractor's 100 FE/tick rate before the inserter exists, so no
# setup tick moves at the fresh-connector default rate (10,000 FE/tick).
say "xnet rate 44 100 9 0 44 100 8 west 100"
ctl wait 2 >/dev/null
say "xnet connector 44 100 9 0 47 100 8 east ins"
ctl wait 2 >/dev/null
say "xnet rate 44 100 9 0 47 100 8 east 100"
ctl wait 3 >/dev/null
expect_info 44 100 9 "channel 0 energy, 2 connector(s)"
expect_info 44 100 9 "44,100,8 west extract, 100 FE/tick, priority 0"
expect_info 44 100 9 "47,100,8 east insert, 100 FE/tick, priority 0"
expect_info 44 100 8 "channel 0 44,100,8 west extract, 100 FE/tick"
# Burn the 600 FE budget to a frozen 0 (200 paid ticks), then snapshot the
# frozen state: source, sink and the paid-operation counter all static.
drain_frozen 44 100 9
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 44 100 9)"
read -r s_amt0 s_t0 <<< "$(snap_flux 43 100 8)"
read -r k_amt0 k_t0 <<< "$(snap_flux 48 100 8)"
[ "$c_held0" = 0 ] || fail "the frozen snapshot was not at 0 FE ($c_held0)"
echo "  frozen: source $s_amt0 FE, sink $k_amt0 FE, $c_ops0 paid operation(s), buffer 0"
# A 150 FE window at 1 (channel) + 2 (operation) per tick is exactly 50
# paid energy ticks; at 100 FE/tick both ends it moves exactly 5000 FE.
charge_xnet 44 100 9 150
drain_frozen 44 100 9
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 44 100 9)"
read -r s_amt1 s_t1 <<< "$(snap_flux 43 100 8)"
read -r k_amt1 k_t1 <<< "$(snap_flux 48 100 8)"
ops_delta=$(( c_ops1 - c_ops0 ))
moved_src=$(( s_amt0 - s_amt1 ))
moved_sink=$(( k_amt1 - k_amt0 ))
expected_moved=$(( 100 * ops_delta ))
echo "  window: $ops_delta paid energy tick(s) at 100 FE/tick: source lost $moved_src FE, sink gained $moved_sink FE, expected $expected_moved; buffer 0 + 150 charge - (1+2)*$ops_delta = $(( 150 - 3 * ops_delta )) (held $c_held1)"
if [ "$SELFTEST" = energychannel ]; then
    fail "SELFTEST: the energy channel moved $moved_sink FE into the sink (source lost $moved_src FE) in $ops_delta paid ticks at 100 FE/tick, so the check is alive"
fi
[ "$ops_delta" = 50 ] || fail "the 150 FE window paid $ops_delta energy ticks, expected exactly 50"
[ "$moved_src" = "$expected_moved" ] || fail "the source lost $moved_src FE in $ops_delta paid ticks at 100 FE/tick, expected $expected_moved"
[ "$moved_sink" = "$expected_moved" ] || fail "the sink gained $moved_sink FE in $ops_delta paid ticks at 100 FE/tick, expected $expected_moved"
[ "$moved_src" = "$moved_sink" ] || fail "transport was not conserved: source lost $moved_src FE, sink gained $moved_sink FE"
[ "$c_held1" = 0 ] || fail "the controller buffer did not end the window at 0 FE ($c_held1)"

echo "== H2: a drained source stops the sink; a capability recharge resumes =="
# Frozen at buffer 0: set the source to exactly 250 FE and let a 300 FE
# window (100 paid ticks) drain it: 100 + 100 + 50, then the sink stops.
say "fluxnetworks energy 250 43 100 8"
ctl wait 3 >/dev/null
read -r s_amt0 s_t0 <<< "$(snap_flux 43 100 8)"
read -r k_amt0 k_t0 <<< "$(snap_flux 48 100 8)"
[ "$s_amt0" = 250 ] || fail "the source was not set to the known 250 FE ($s_amt0)"
charge_xnet 44 100 9 300
drain_frozen 44 100 9
read -r s_amt1 s_t1 <<< "$(snap_flux 43 100 8)"
read -r k_amt1 k_t1 <<< "$(snap_flux 48 100 8)"
echo "  drained window: source $s_amt0 -> $s_amt1 FE, sink gained $(( k_amt1 - k_amt0 )) FE"
[ "$s_amt1" = 0 ] || fail "the source did not drain to 0 FE ($s_amt1)"
[ $(( k_amt1 - k_amt0 )) = 250 ] || fail "the sink gained $(( k_amt1 - k_amt0 )) FE from a 250 FE source, expected exactly 250"
ctl wait 20 >/dev/null
read -r k_amt2 k_t2 <<< "$(snap_flux 48 100 8)"
[ "$k_amt2" = "$k_amt1" ] || fail "the sink kept gaining at a drained source ($k_amt1 -> $k_amt2 FE)"
echo "  sink stopped at $k_amt2 FE with the source drained"
# Recharge the source through its ENERGY capability (the harness charge
# surface a generator would use) and watch movement resume exactly.
say "xnet charge 43 100 8 250"
ctl wait 3 >/dev/null
expect_chat "charged 43,100,8 with 250 FE (250 FE stored)"
read -r s_amt0 s_t0 <<< "$(snap_flux 43 100 8)"
read -r k_amt0 k_t0 <<< "$(snap_flux 48 100 8)"
[ "$s_amt0" = 250 ] || fail "the capability recharge did not store 250 FE in the source ($s_amt0)"
charge_xnet 44 100 9 150
drain_frozen 44 100 9
read -r s_amt1 s_t1 <<< "$(snap_flux 43 100 8)"
read -r k_amt1 k_t1 <<< "$(snap_flux 48 100 8)"
echo "  recharged window: source $s_amt0 -> $s_amt1 FE, sink gained $(( k_amt1 - k_amt0 )) FE"
[ "$s_amt1" = 0 ] || fail "the recharged source did not drain again ($s_amt1 FE left)"
[ $(( k_amt1 - k_amt0 )) = 250 ] || fail "movement did not resume exactly after the recharge (sink gained $(( k_amt1 - k_amt0 )) FE)"
else
echo "  BLOCKED(parent-pin): energy legs H0/H/H2 skipped — the fluxnetworks storage did not register in this game (sibling package pins 11cd443, game at 7ec3f5b)"
fi

echo "== Q: the fluid channel moves exact mB, minus the exact G costs =="
# rancher(56,8) - connector(57,8) - cable(58,8) - cable(59,8) -
# connector(60,8) - rancher(61,8); controller(57,9) on connector (57,8).
block_at 56 8 industrialforegoing:animal_rancher
block_at 57 8 xnet:connector
block_at 58 8 xnet:netcable
block_at 59 8 xnet:netcable
block_at 60 8 xnet:connector
block_at 61 8 industrialforegoing:animal_rancher
block_at 57 9 xnet:controller
ctl wait 8
for pos in "57 8" "60 8"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in xnet:connector*) ;; *) fail "the connector at $1,100,$2 did not register: $state" ;; esac
done
state=$(ctl block 56 100 8 | jq -r '.state // .name // "unknown"')
echo "  source block at 56,100,8: $state"
# Sibling-pin gate, as for H above: the fluid pair leg runs only when the
# industrialforegoing sibling registers in this game.
IF_OK=0
case "$state" in industrialforegoing:animal_rancher*) IF_OK=1 ;; esac
if [ "$IF_OK" = 1 ]; then
state=$(ctl block 61 100 8 | jq -r '.state // .name // "unknown"')
case "$state" in industrialforegoing:animal_rancher*) ;; *) fail "the sink rancher did not register: $state" ;; esac
# Seed the source tank to a known 8,000 mB through its own setter, read
# back parsed (capability amount and fluid) before any channel exists.
say "industrialforegoing milk 56 100 8 8000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 56 100 8)"
read -r sink0 sinkf0 sink_t0 <<< "$(snap_rancher 61 100 8)"
echo "  source known mB: $src0 (parsed, $srcf0), sink $sink0"
[ "$src0" = 8000 ] || fail "the source did not hold the known 8000 mB ($src0)"
[ "$srcf0" = "industrialforegoing:milk" ] || fail "the source fluid was not milk ($srcf0)"
[ "$sink0" = 0 ] || fail "the sink was not empty ($sink0 mB)"
# Both entries are added while the controller buffer is 0, so no tick cost
# or operation cost can be paid (and nothing can move) before the window.
say "xnet channel 57 100 9 0 fluid"
ctl wait 2 >/dev/null
say "xnet connector 57 100 9 0 60 100 8 east ins"
ctl wait 2 >/dev/null
say "xnet connector 57 100 9 0 57 100 8 west ext"
ctl wait 3 >/dev/null
expect_info 57 100 9 "channel 0 fluid, 2 connector(s)"
expect_info 57 100 9 "57,100,8 west extract, 1000 mB per operation every 20 ticks, priority 0"
expect_info 57 100 9 "60,100,8 east insert, 1000 mB per operation every 20 ticks, priority 0"
expect_info 57 100 8 "channel 0 57,100,8 west extract, 1000 mB per operation"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 57 100 9)"
[ "$c_held0" = 0 ] || fail "the fluid controller was not at 0 FE before the window ($c_held0)"
# An 88 FE window is exactly 4 due operations: 80 paid ticks at 1 FE plus
# 4 operations at 2 FE (one operation every 20 ticks at the default speed,
# 1,000 mB per operation at the default rate). Burn it to a frozen 0 and
# snapshot the frozen state, as H does.
charge_xnet 57 100 9 88
drain_frozen 57 100 9
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 57 100 9)"
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 56 100 8)"
read -r sink1 sinkf1 sink_t1 <<< "$(snap_rancher 61 100 8)"
ops_delta=$(( c_ops1 - c_ops0 ))
moved_src=$(( src0 - src1 ))
moved_sink=$(( sink1 - sink0 ))
expected_moved=$(( 1000 * ops_delta ))
tick_cost=$(( 88 - 2 * ops_delta ))
echo "  window: $ops_delta paid fluid operation(s) at 1000 mB per operation: source lost $moved_src mB, sink gained $moved_sink mB, expected $expected_moved; buffer 0 + 88 charge - ($tick_cost*1 + $ops_delta*2) = $(( 88 - tick_cost - 2 * ops_delta )) (held $c_held1)"
if [ "$SELFTEST" = fluidchannel ]; then
    fail "SELFTEST: the fluid channel moved $moved_sink mB into the sink (source lost $moved_src mB) in $ops_delta paid operations at 1000 mB per operation, so the check is alive"
fi
[ "$ops_delta" = 4 ] || fail "the 88 FE window paid $ops_delta fluid operations, expected exactly 4"
[ "$tick_cost" = 80 ] || fail "the 88 FE window paid $tick_cost channel ticks, expected exactly 80"
[ "$moved_src" = "$expected_moved" ] || fail "the source lost $moved_src mB in $ops_delta paid operations at 1000 mB per operation, expected $expected_moved"
[ "$moved_sink" = "$expected_moved" ] || fail "the sink gained $moved_sink mB in $ops_delta paid operations at 1000 mB per operation, expected $expected_moved"
[ "$moved_src" = "$moved_sink" ] || fail "transport was not conserved: source lost $moved_src mB, sink gained $moved_sink mB"
[ "$srcf1" = "industrialforegoing:milk" ] || fail "the source fluid changed in transport ($srcf1)"
[ "$sinkf1" = "industrialforegoing:milk" ] || fail "the sink fluid was not the transported milk ($sinkf1)"
[ "$c_held1" = 0 ] || fail "the controller buffer did not end the window at 0 FE ($c_held1)"

echo "== Q2: a drained source stops the sink; reseeding resumes exactly =="
# Frozen at buffer 0: set the source to exactly 250 mB and let a 200 FE
# window drain it: the first due operation moves 250 (its rate capped by
# what the source holds), then the sink stops at the drained source.
say "industrialforegoing milk 56 100 8 250"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 56 100 8)"
read -r sink0 sinkf0 sink_t0 <<< "$(snap_rancher 61 100 8)"
[ "$src0" = 250 ] || fail "the source was not set to the known 250 mB ($src0)"
charge_xnet 57 100 9 200
drain_frozen 57 100 9
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 56 100 8)"
read -r sink1 sinkf1 sink_t1 <<< "$(snap_rancher 61 100 8)"
echo "  drained window: source $src0 -> $src1 mB, sink gained $(( sink1 - sink0 )) mB"
[ "$src1" = 0 ] || fail "the source did not drain to 0 mB ($src1)"
[ $(( sink1 - sink0 )) = 250 ] || fail "the sink gained $(( sink1 - sink0 )) mB from a 250 mB source, expected exactly 250"
ctl wait 20 >/dev/null
read -r sink2 sinkf2 sink_t2 <<< "$(snap_rancher 61 100 8)"
[ "$sink2" = "$sink1" ] || fail "the sink kept gaining at a drained source ($sink1 -> $sink2 mB)"
echo "  sink stopped at $sink2 mB with the source drained"
# Reseed the source through its own setter and watch movement resume exactly.
say "industrialforegoing milk 56 100 8 1000"
ctl wait 3 >/dev/null
read -r src0 srcf0 src_t0 <<< "$(snap_rancher 56 100 8)"
read -r sink0 sinkf0 sink_t0 <<< "$(snap_rancher 61 100 8)"
[ "$src0" = 1000 ] || fail "the reseed did not store 1000 mB in the source ($src0)"
charge_xnet 57 100 9 44
drain_frozen 57 100 9
read -r src1 srcf1 src_t1 <<< "$(snap_rancher 56 100 8)"
read -r sink1 sinkf1 sink_t1 <<< "$(snap_rancher 61 100 8)"
echo "  reseeded window: source $src0 -> $src1 mB, sink gained $(( sink1 - sink0 )) mB"
[ "$src1" = 0 ] || fail "the reseeded source did not drain again ($src1 mB left)"
[ $(( sink1 - sink0 )) = 1000 ] || fail "movement did not resume exactly after reseeding (sink gained $(( sink1 - sink0 )) mB)"
else
echo "  BLOCKED(parent-pin): fluid legs Q/Q2 skipped — the industrialforegoing rancher did not register in this game (sibling package pins 11cd443, game at 7ec3f5b)"
fi

echo "== R: the logic channel thresholds a boolean (sink = redstoneOut, never the source) =="
# variablestore(54,0) - ID cable[part_east=writer](55,0) - connector(56,0) -
# cable(57,0) - cable(58,0) - connector(59,0) - ID cable[part_west=reader](60,0);
# controller(56,1) on connector (56,0). The store seeds the source cable's
# network a known level exact; the writer emits it toward the sensor side.
block_at 54 0 integrateddynamics:variablestore
block_at 55 0 "integrateddynamics:cable[part_east=writer]"
block_at 56 0 xnet:connector
block_at 57 0 xnet:netcable
block_at 58 0 xnet:netcable
block_at 59 0 xnet:connector
block_at 60 0 "integrateddynamics:cable[part_west=reader]"
block_at 56 1 xnet:controller
ctl wait 8
for pos in "56 0" "59 0"; do
    set -- $pos
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in xnet:connector*) ;; *) fail "the connector at $1,100,$2 did not register: $state" ;; esac
done
state=$(ctl block 55 100 0 | jq -r '.state // .name // "unknown"')
echo "  source cable at 55,100,0: $state"
case "$state" in integrateddynamics:cable*) ;; *) fail "the source cable did not register in the four-native game: $state" ;; esac
state=$(ctl block 60 100 0 | jq -r '.state // .name // "unknown"')
echo "  sink cable at 60,100,0: $state"
case "$state" in integrateddynamics:cable*) ;; *) fail "the sink cable did not register: $state" ;; esac
id_variable 54 100 0 12
ctl wait 20 >/dev/null
src_cable=$(id_cable_value 55 100 0)
src_probe=$(id_probe 56 100 0)
echo "  source known level: $src_probe (parsed probe at the sensor connector; cable value $src_cable)"
[ "$src_cable" = 12 ] || fail "the source cable value is $src_cable, expected the seeded 12"
[ "$src_probe" = 12 ] || fail "the probe at the sensor connector reads $src_probe, expected the seeded 12"
sink0=$(id_cable_value 60 100 0)
echo "  sink before the channel: $sink0"
[ "$sink0" = 0 ] || fail "the sink was not dark before the channel ($sink0)"
# Both entries are added while the controller buffer is 0, so no tick can
# pay (and nothing can emit) before the window: sensor gt 5 on the west
# side of (56,0), DIRECT output configured 7 on the east side of (59,0).
say "xnet channel 56 100 1 0 logic"
ctl wait 2 >/dev/null
say "xnet connector 56 100 1 0 56 100 0 west sensor"
ctl wait 2 >/dev/null
say "xnet threshold 56 100 1 0 56 100 0 west 5"
ctl wait 2 >/dev/null
say "xnet connector 56 100 1 0 59 100 0 east output"
ctl wait 2 >/dev/null
say "xnet redstoneout 56 100 1 0 59 100 0 east 7"
ctl wait 3 >/dev/null
expect_info 56 100 1 "channel 0 logic, 2 connector(s)"
expect_info 56 100 1 "56,100,0 west sensor gt 5"
expect_info 56 100 1 "59,100,0 east output 7 direct"
expect_info 59 100 0 "channel 0 59,100,0 east output 7 direct"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 56 100 1)"
[ "$c_held0" = 0 ] || fail "the logic controller was not at 0 FE before the window ($c_held0)"
[ "$c_ops0" = 0 ] || fail "the logic controller already counted $c_ops0 paid operations"
# A 50 FE window is exactly 50 paid logic ticks at 1 FE/tick and no
# operation cost: two snapshots inside the window prove the rate (drop ==
# tick delta x 1) with the paid-operation counter unmoved.
charge_xnet 56 100 1 50
read -r c_heldA c_opsA c_tickA <<< "$(snap_energy 56 100 1)"
ctl wait 10 >/dev/null
read -r c_heldB c_opsB c_tickB <<< "$(snap_energy 56 100 1)"
rate_drop=$(( c_heldA - c_heldB ))
rate_ticks=$(( c_tickB - c_tickA ))
echo "  window rate: buffer $c_heldA -> $c_heldB FE over $rate_ticks ticks (drop $rate_drop FE at 1 FE/tick), $c_opsB paid operation(s)"
[ "$c_opsB" = "$c_opsA" ] || fail "the paid-operation counter moved during logic ticks ($c_opsA -> $c_opsB)"
[ "$rate_ticks" -gt 0 ] || fail "the two window snapshots read the same tick ($c_tickA)"
[ "$rate_drop" = "$rate_ticks" ] || fail "the buffer dropped $rate_drop FE over $rate_ticks ticks, expected exactly 1 FE a tick"
[ "$c_heldB" -gt 0 ] || fail "the window buffer emptied inside $rate_ticks ticks (a lump cost, not 1 FE a tick)"
drain_frozen 56 100 1
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 56 100 1)"
[ "$c_held1" = 0 ] || fail "the logic controller buffer did not end the window at 0 FE ($c_held1)"
[ "$c_ops1" = "$c_ops0" ] || fail "logic transport paid operations ($c_ops0 -> $c_ops1), expected no operation cost"
sink1=""
for _ in $(seq 1 10); do
    sink1=$(id_cable_value 60 100 0)
    [ "$sink1" = 7 ] && break
    ctl wait 10 >/dev/null
done
echo "  sink parsed level above threshold: $sink1 (configured redstoneOut 7; source level 12)"
if [ "$SELFTEST" = logicchannel ]; then
    fail "SELFTEST: the logic channel drove the sink to parsed level $sink1 (configured redstoneOut 7, source level 12 over threshold gt 5), so the check is alive"
fi
[ "$sink1" = 7 ] || fail "the sink parsed level is $sink1, expected the configured redstoneOut 7 (not the source level 12)"

echo "== R2: below threshold the sink falls to 0; restoring resumes =="
# Frozen at buffer 0: drop the source to 3 (under gt 5), then any paid tick
# drives the output to 0.
id_variable 54 100 0 3
ctl wait 20 >/dev/null
src_below=$(id_probe 56 100 0)
echo "  source below threshold: $src_below (parsed probe)"
[ "$src_below" = 3 ] || fail "the probe reads $src_below after seeding 3, expected 3"
charge_xnet 56 100 1 10
drain_frozen 56 100 1
sink2=""
for _ in $(seq 1 10); do
    sink2=$(id_cable_value 60 100 0)
    [ "$sink2" = 0 ] && break
    ctl wait 10 >/dev/null
done
echo "  sink parsed level below threshold: $sink2"
[ "$sink2" = 0 ] || fail "the sink parsed level is $sink2 below threshold, expected 0"
read -r c_held2 c_ops2 c_tick2 <<< "$(snap_energy 56 100 1)"
[ "$c_ops2" = "$c_ops0" ] || fail "logic transport paid operations below threshold ($c_ops0 -> $c_ops2)"
# Restore the source above threshold: the sink resumes at redstoneOut.
id_variable 54 100 0 12
ctl wait 20 >/dev/null
src_back=$(id_probe 56 100 0)
[ "$src_back" = 12 ] || fail "the probe reads $src_back after restoring 12, expected 12"
charge_xnet 56 100 1 10
drain_frozen 56 100 1
sink3=""
for _ in $(seq 1 10); do
    sink3=$(id_cable_value 60 100 0)
    [ "$sink3" = 7 ] && break
    ctl wait 10 >/dev/null
done
echo "  sink parsed level restored: $sink3 (source level $src_back)"
[ "$sink3" = 7 ] || fail "the sink parsed level is $sink3 on restore, expected the configured redstoneOut 7"
read -r c_held3 c_ops3 c_tick3 <<< "$(snap_energy 56 100 1)"
[ "$c_ops3" = "$c_ops0" ] || fail "logic transport paid operations on restore ($c_ops0 -> $c_ops3)"

echo "== V: the advanced connector runs at the 5-tick floor (normal floors at 10) =="
# advanced net: chest(50,2) - advanced connector(51,2) - cable(52,2) -
# cable(53,2) - connector(54,2) - chest(55,2); controller(51,3) on the
# advanced connector. Normal net mirrors it at x=57..62, controller(58,3).
# Both single mode, both seeded 64 stone; the advanced extractor is set to
# the advanced list head (5 ticks), the normal extractor asks for 5 too and
# is clamped to its list head (10) — the differential, parsed in the info
# readout before any window runs.
block_at 50 2 minecraft:chest
block_at 51 2 xnet:advanced_connector
block_at 52 2 xnet:netcable
block_at 53 2 xnet:netcable
block_at 54 2 xnet:connector
block_at 55 2 minecraft:chest
block_at 51 3 xnet:controller
block_at 57 2 minecraft:chest
block_at 58 2 xnet:connector
block_at 59 2 xnet:netcable
block_at 60 2 xnet:netcable
block_at 61 2 xnet:connector
block_at 62 2 minecraft:chest
block_at 58 3 xnet:controller
ctl wait 8
state=$(ctl block 51 100 2 | jq -r '.state // .name // "unknown"')
echo "  advanced connector at 51,100,2: $state"
case "$state" in xnet:advanced_connector*) ;; *) fail "the advanced connector did not register: $state" ;; esac
refill 50 100 2 64
refill 57 100 2 64
# Both entries are added while the controllers' buffers are 0 (frozen).
say "xnet channel 51 100 3 0 item"
ctl wait 2 >/dev/null
say "xnet connector 51 100 3 0 51 100 2 west ext"
ctl wait 2 >/dev/null
say "xnet speed 51 100 3 0 51 100 2 west 5"
ctl wait 2 >/dev/null
say "xnet connector 51 100 3 0 54 100 2 east ins"
ctl wait 2 >/dev/null
say "xnet channel 58 100 3 0 item"
ctl wait 2 >/dev/null
say "xnet connector 58 100 3 0 58 100 2 west ext"
ctl wait 2 >/dev/null
say "xnet speed 58 100 3 0 58 100 2 west 5"
ctl wait 2 >/dev/null
say "xnet connector 58 100 3 0 61 100 2 east ins"
ctl wait 3 >/dev/null
expect_info 51 100 3 "51,100,2 west extract, 1 item every 5 ticks"
expect_info 58 100 3 "58,100,2 west extract, 1 item every 10 ticks"
# A 140 FE frozen window is exactly 100 paid ticks at the advanced floor:
# 100 x 1 FE channel cost + 20 due operations x 2 FE = 140, moving exactly
# 20 stone. The normal net's 120 FE window is the same 100 ticks at its
# 10-tick floor: 100 + 10 x 2, moving exactly 10.
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 51 100 3)"
[ "$c_held0" = 0 ] || fail "the advanced controller was not at 0 FE before the window ($c_held0)"
charge_xnet 51 100 3 140
drain_frozen 51 100 3
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 51 100 3)"
adv_ops=$(( c_ops1 - c_ops0 ))
adv_moved=$(count 55 100 2 minecraft:stone)
echo "  advanced window: $adv_moved stone moved in $adv_ops paid operation(s) at 5 ticks each (buffer $c_held1 FE)"
if [ "$SELFTEST" = advanced ]; then
    fail "SELFTEST: the advanced extractor moved $adv_moved stone in $adv_ops paid operations at the 5-tick floor, so the check is alive"
fi
[ "$adv_ops" = 20 ] || fail "the 140 FE window paid $adv_ops advanced operations, expected exactly 20"
[ "$adv_moved" = 20 ] || fail "the advanced extractor moved $adv_moved stone in the 100-tick window, expected exactly 20"
[ "$(count 50 100 2 minecraft:stone)" = 44 ] || fail "the advanced source did not lose exactly 20 stone ($(count 50 100 2 minecraft:stone) left)"
read -r c_held0 c_ops0 c_tick0 <<< "$(snap_energy 58 100 3)"
[ "$c_held0" = 0 ] || fail "the normal controller was not at 0 FE before the window ($c_held0)"
charge_xnet 58 100 3 120
drain_frozen 58 100 3
read -r c_held1 c_ops1 c_tick1 <<< "$(snap_energy 58 100 3)"
norm_ops=$(( c_ops1 - c_ops0 ))
norm_moved=$(count 62 100 2 minecraft:stone)
echo "  normal window (differential): $norm_moved stone moved in $norm_ops paid operation(s) at the 10-tick floor (buffer $c_held1 FE)"
[ "$norm_ops" = 10 ] || fail "the 120 FE window paid $norm_ops normal operations, expected exactly 10"
[ "$norm_moved" = 10 ] || fail "the normal extractor moved $norm_moved stone in the 100-tick window, expected exactly 10"

echo "== V2: the advanced connector's own FE buffer holds exactly its capacity =="
# Charge past capacity through its ENERGY capability: exactly 500000 FE
# goes in (`Config.maxRfAdvancedConnector`), the readout parses it back,
# and one more FE is refused (stored stays 500000).
say "xnet charge 51 100 2 600000"
ctl wait 5 >/dev/null
expect_chat "charged 51,100,2 with 500000 FE (500000 FE stored)"
say "xnet info 51 100 2"
ctl wait 3 >/dev/null
lines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,100,2:" | head -8)
echo "$lines" | sed 's/^/  /'
echo "$lines" | grep -q "energy 500000/500000 FE" || fail "the advanced connector buffer did not parse at exactly 500000/500000 FE"
say "xnet charge 51 100 2 1"
ctl wait 3 >/dev/null
expect_chat "charged 51,100,2 with 0 FE (500000 FE stored)"
echo "  advanced buffer: 500000/500000 FE parsed, overcharge refused"

echo "== W: red and blue networks touch without joining (colours) =="
# red net: chest(50,4) - connector_red(51,4) - netcable_red(52,4) -
# netcable_red(53,4) - connector_red(54,4) - chest(55,4); controller
# above the west connector at (51,101,4) — (51,100,3) is the V
# advanced controller, so the red controller must not sit there.
# blue net directly south, its cables adjacent to the red ones:
# chest(50,5) - connector(51,5) - netcable(52,5) - netcable(53,5) -
# connector(54,5) - chest(55,5); controller(51,6). Upstream's blob rule
# (`ChunkBlob.java:260`) joins only equal colours, so the touching runs
# stay two networks owned by two controllers.
block_at 50 4 minecraft:chest
block_at 51 4 xnet:connector_red
block_at 52 4 xnet:netcable_red
block_at 53 4 xnet:netcable_red
block_at 54 4 xnet:connector_red
block_at 55 4 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 51 101 4 xnet:controller" >/dev/null
block_at 50 5 minecraft:chest
block_at 51 5 xnet:connector
block_at 52 5 xnet:netcable
block_at 53 5 xnet:netcable
block_at 54 5 xnet:connector
block_at 55 5 minecraft:chest
block_at 51 6 xnet:controller
ctl wait 8
for spec in "51 4 xnet:connector_red" "54 4 xnet:connector_red" "52 4 xnet:netcable_red" "51 5 xnet:connector" "52 5 xnet:netcable"; do
    set -- $spec
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,100,$2 did not register as $3: $state" ;; esac
done
say "xnet info 51 101 4"; ctl wait 3 >/dev/null
rlines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,101,4:" | head -8)
echo "$rlines" | sed 's/^/  /'
echo "$rlines" | grep -q "colour red" || fail "the red controller did not inherit the red colour: $rlines"
echo "$rlines" | grep -q "52,100,5" && fail "the red controller's network includes the touching blue cable: $rlines"
say "xnet info 51 100 6"; ctl wait 3 >/dev/null
blines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,100,6:" | head -8)
echo "$blines" | sed 's/^/  /'
echo "$blines" | grep -q "colour blue" || fail "the blue controller did not inherit the blue colour: $blines"
echo "$blines" | grep -q "52,100,4" && fail "the blue controller's network includes the touching red cable: $blines"
refill 50 100 4 64
refill 50 100 5 64
say "xnet channel 51 101 4 0 item"
ctl wait 2 >/dev/null
say "xnet connector 51 101 4 0 51 100 4 west ext"
ctl wait 2 >/dev/null
say "xnet connector 51 101 4 0 54 100 4 east ins"
ctl wait 2 >/dev/null
say "xnet channel 51 100 6 0 item"
ctl wait 2 >/dev/null
say "xnet connector 51 100 6 0 51 100 5 west ext"
ctl wait 2 >/dev/null
say "xnet connector 51 100 6 0 54 100 5 east ins"
ctl wait 3 >/dev/null
expect_info 51 101 4 "51,100,4 west extract, 1 item every 10 ticks"
expect_info 51 100 6 "51,100,5 west extract, 1 item every 10 ticks"
# Frozen windows like V: 120 FE = 100 paid ticks x 1 + 10 ops x 2 at the
# default 10-tick rate. Red moves exactly 10 into its own sink and none
# into the touching blue sink; then blue moves exactly 10 into its own.
charge_xnet 51 101 4 120
drain_frozen 51 101 4
red_moved=$(count 55 100 4 minecraft:stone)
blue_count=$(count 55 100 5 minecraft:stone)
echo "  red window: red sink $red_moved stone, blue sink $blue_count stone (touching networks)"
if [ "$SELFTEST" = colours ]; then
    fail "SELFTEST: the red channel moved $red_moved stone into its own sink while the blue sink held $blue_count stone in the same window, so the check is alive"
fi
[ "$red_moved" = 10 ] || fail "the red extractor moved $red_moved stone in the 100-tick window, expected exactly 10"
[ "$blue_count" = 0 ] || fail "the blue sink gained $blue_count stone from the red channel (networks joined across colours)"
[ "$(count 50 100 4 minecraft:stone)" = 54 ] || fail "the red source did not lose exactly 10 stone"
[ "$(count 50 100 5 minecraft:stone)" = 64 ] || fail "the blue source lost stone to the red channel ($(count 50 100 5 minecraft:stone) left)"
charge_xnet 51 100 6 120
drain_frozen 51 100 6
blue_moved=$(count 55 100 5 minecraft:stone)
echo "  blue window: blue sink $blue_moved stone, red sink still $(count 55 100 4 minecraft:stone) stone"
[ "$blue_moved" = 10 ] || fail "the blue extractor moved $blue_moved stone in the 100-tick window, expected exactly 10"
[ "$(count 55 100 4 minecraft:stone)" = 10 ] || fail "the red sink changed during the blue window ($(count 55 100 4 minecraft:stone))"
[ "$(count 50 100 5 minecraft:stone)" = 54 ] || fail "the blue source did not lose exactly 10 stone"

echo "== X: yellow touches blue, green touches red, routing stands alone (colours2) =="
# Yellow z=10 x50-55 against blue z=11 x50-55; green z=10 x57-62 against
# red z=11 x57-62; routing z=12 x50-55 against the blue row. Controllers
# sit above their west connectors (y=101), touching only that connector.
# Frozen windows like W: 120 FE = 100 paid ticks + 10 ops at the default
# 10-tick rate; exactly 10 move in the yellow, then the green, sink.
block_at 50 10 minecraft:chest
block_at 51 10 xnet:connector_yellow
block_at 52 10 xnet:netcable_yellow
block_at 53 10 xnet:netcable_yellow
block_at 54 10 xnet:connector_yellow
block_at 55 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 51 101 10 xnet:controller" >/dev/null
block_at 50 11 minecraft:chest
block_at 51 11 xnet:connector
block_at 52 11 xnet:netcable
block_at 53 11 xnet:netcable
block_at 54 11 xnet:connector
block_at 55 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 51 101 11 xnet:controller" >/dev/null
block_at 57 10 minecraft:chest
block_at 58 10 xnet:connector_green
block_at 59 10 xnet:netcable_green
block_at 60 10 xnet:netcable_green
block_at 61 10 xnet:connector_green
block_at 62 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 58 101 10 xnet:controller" >/dev/null
block_at 57 11 minecraft:chest
block_at 58 11 xnet:connector_red
block_at 59 11 xnet:netcable_red
block_at 60 11 xnet:netcable_red
block_at 61 11 xnet:connector_red
block_at 62 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 58 101 11 xnet:controller" >/dev/null
block_at 50 12 minecraft:chest
block_at 51 12 xnet:connector_routing
block_at 52 12 xnet:netcable_routing
block_at 53 12 xnet:netcable_routing
block_at 54 12 xnet:connector_routing
block_at 55 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 51 101 12 xnet:controller" >/dev/null
ctl wait 8
for spec in "51 10 xnet:connector_yellow" "52 10 xnet:netcable_yellow" "58 10 xnet:connector_green" "59 10 xnet:netcable_green" "51 12 xnet:connector_routing" "52 12 xnet:netcable_routing"; do
    set -- $spec
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,100,$2 did not register as $3: $state" ;; esac
done
say "xnet info 51 101 10"; ctl wait 3 >/dev/null
ylines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,101,10:" | head -8)
echo "$ylines" | sed 's/^/  /'
echo "$ylines" | grep -q "colour yellow" || fail "the yellow controller did not inherit the yellow colour: $ylines"
echo "$ylines" | grep -q "52,100,11" && fail "the yellow controller's network includes the touching blue cable: $ylines"
say "xnet info 51 101 11"; ctl wait 3 >/dev/null
blines2=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,101,11:" | head -8)
echo "$blines2" | sed 's/^/  /'
echo "$blines2" | grep -q "colour blue" || fail "the new blue controller did not inherit the blue colour: $blines2"
echo "$blines2" | grep -q "52,100,10" && fail "the new blue controller's network includes the touching yellow cable: $blines2"
say "xnet info 58 101 10"; ctl wait 3 >/dev/null
glines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 58,101,10:" | head -8)
echo "$glines" | sed 's/^/  /'
echo "$glines" | grep -q "colour green" || fail "the green controller did not inherit the green colour: $glines"
echo "$glines" | grep -q "59,100,11" && fail "the green controller's network includes the touching red cable: $glines"
say "xnet info 51 101 12"; ctl wait 3 >/dev/null
rtlines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 51,101,12:" | head -8)
echo "$rtlines" | sed 's/^/  /'
echo "$rtlines" | grep -q "colour routing" || fail "the routing controller did not inherit the routing colour: $rtlines"
echo "$rtlines" | grep -q "network 51,100,12 52,100,12 53,100,12 54,100,12" || fail "the routing controller's network is not exactly the routing run: $rtlines"
refill 50 100 10 64
refill 50 100 11 64
refill 57 100 10 64
refill 57 100 11 64
say "xnet channel 51 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 51 101 10 0 51 100 10 west ext"
ctl wait 2 >/dev/null
say "xnet connector 51 101 10 0 54 100 10 east ins"
ctl wait 2 >/dev/null
say "xnet channel 58 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 58 101 10 0 58 100 10 west ext"
ctl wait 2 >/dev/null
say "xnet connector 58 101 10 0 61 100 10 east ins"
ctl wait 3 >/dev/null
expect_info 51 101 10 "51,100,10 west extract, 1 item every 10 ticks"
expect_info 58 101 10 "58,100,10 west extract, 1 item every 10 ticks"
charge_xnet 51 101 10 120
drain_frozen 51 101 10
yellow_moved=$(count 55 100 10 minecraft:stone)
blue2_count=$(count 55 100 11 minecraft:stone)
echo "  yellow window: yellow sink $yellow_moved stone, blue sink $blue2_count stone (touching networks)"
if [ "$SELFTEST" = colours2 ]; then
    fail "SELFTEST: the yellow channel moved $yellow_moved stone into its own sink while the blue sink held $blue2_count stone in the same window, so the check is alive"
fi
[ "$yellow_moved" = 10 ] || fail "the yellow extractor moved $yellow_moved stone in the 100-tick window, expected exactly 10"
[ "$blue2_count" = 0 ] || fail "the blue sink gained $blue2_count stone from the yellow channel (networks joined across colours)"
[ "$(count 50 100 10 minecraft:stone)" = 54 ] || fail "the yellow source did not lose exactly 10 stone"
[ "$(count 50 100 11 minecraft:stone)" = 64 ] || fail "the blue source lost stone to the yellow channel ($(count 50 100 11 minecraft:stone) left)"
charge_xnet 58 101 10 120
drain_frozen 58 101 10
green_moved=$(count 62 100 10 minecraft:stone)
red2_count=$(count 62 100 11 minecraft:stone)
echo "  green window: green sink $green_moved stone, red sink $red2_count stone (touching networks)"
[ "$green_moved" = 10 ] || fail "the green extractor moved $green_moved stone in the 100-tick window, expected exactly 10"
[ "$red2_count" = 0 ] || fail "the red sink gained $red2_count stone from the green channel (networks joined across colours)"
[ "$(count 57 100 10 minecraft:stone)" = 54 ] || fail "the green source did not lose exactly 10 stone"
[ "$(count 57 100 11 minecraft:stone)" = 64 ] || fail "the red source lost stone to the green channel ($(count 57 100 11 minecraft:stone) left)"

echo "== Y: the advanced yellow connector touches blue (advancedcolours) =="
# Advanced-yellow z=10 x14-19 against blue z=11 x14-19; an advanced
# routing run z=12 x14-19 touching the blue row. Controllers sit above
# their west connectors. The advanced extractor runs at the 5-tick
# floor: a frozen 140 FE window (100 paid ticks + 20 ops x 2) moves
# exactly 20 stone into the yellow sink and none into blue.
block_at 14 10 minecraft:chest
block_at 15 10 xnet:advanced_connector_yellow
block_at 16 10 xnet:netcable_yellow
block_at 17 10 xnet:netcable_yellow
block_at 18 10 xnet:connector_yellow
block_at 19 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 15 101 10 xnet:controller" >/dev/null
block_at 14 11 minecraft:chest
block_at 15 11 xnet:connector
block_at 16 11 xnet:netcable
block_at 17 11 xnet:netcable
block_at 18 11 xnet:connector
block_at 19 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 15 101 11 xnet:controller" >/dev/null
block_at 14 12 minecraft:chest
block_at 15 12 xnet:advanced_connector_routing
block_at 16 12 xnet:netcable_routing
block_at 17 12 xnet:netcable_routing
block_at 18 12 xnet:connector_routing
block_at 19 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 15 101 12 xnet:controller" >/dev/null
ctl wait 8
for spec in "15 10 xnet:advanced_connector_yellow" "18 10 xnet:connector_yellow" "15 12 xnet:advanced_connector_routing" "16 12 xnet:netcable_routing"; do
    set -- $spec
    state=$(ctl block "$1" 100 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,100,$2 did not register as $3: $state" ;; esac
done
say "xnet info 15 101 10"; ctl wait 3 >/dev/null
aylines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 15,101,10:" | head -8)
echo "$aylines" | sed 's/^/  /'
echo "$aylines" | grep -q "colour yellow" || fail "the advanced yellow controller did not inherit the yellow colour: $aylines"
echo "$aylines" | grep -q "16,100,11" && fail "the advanced yellow network includes the touching blue cable: $aylines"
say "xnet info 15 101 12"; ctl wait 3 >/dev/null
artlines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 15,101,12:" | head -8)
echo "$artlines" | sed 's/^/  /'
echo "$artlines" | grep -q "colour routing" || fail "the advanced routing controller did not inherit the routing colour: $artlines"
echo "$artlines" | grep -q "network 15,100,12 16,100,12 17,100,12 18,100,12" || fail "the advanced routing network is not exactly its own run: $artlines"
refill 14 100 10 64
refill 14 100 11 64
say "xnet channel 15 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 15 101 10 0 15 100 10 west ext"
ctl wait 2 >/dev/null
say "xnet speed 15 101 10 0 15 100 10 west 5"
ctl wait 2 >/dev/null
say "xnet connector 15 101 10 0 18 100 10 east ins"
ctl wait 3 >/dev/null
expect_info 15 101 10 "15,100,10 west extract, 1 item every 5 ticks"
charge_xnet 15 101 10 140
drain_frozen 15 101 10
adv_yellow_moved=$(count 19 100 10 minecraft:stone)
blue3_count=$(count 19 100 11 minecraft:stone)
echo "  advanced yellow window: yellow sink $adv_yellow_moved stone in 20 paid operations at 5 ticks, blue sink $blue3_count stone (touching networks)"
if [ "$SELFTEST" = advancedcolours ]; then
    fail "SELFTEST: the advanced yellow extractor moved $adv_yellow_moved stone at the 5-tick floor while the blue sink held $blue3_count stone in the same window, so the check is alive"
fi
[ "$adv_yellow_moved" = 20 ] || fail "the advanced yellow extractor moved $adv_yellow_moved stone in the 100-tick window, expected exactly 20"
[ "$blue3_count" = 0 ] || fail "the blue sink gained $blue3_count stone from the advanced yellow channel (networks joined across colours)"
[ "$(count 14 100 10 minecraft:stone)" = 44 ] || fail "the yellow source did not lose exactly 20 stone"
[ "$(count 14 100 11 minecraft:stone)" = 64 ] || fail "the blue source lost stone to the advanced yellow channel ($(count 14 100 11 minecraft:stone) left)"
# The advanced yellow connector's own buffer holds exactly its capacity.
say "xnet charge 15 100 10 600000"
ctl wait 5 >/dev/null
expect_chat "charged 15,100,10 with 500000 FE (500000 FE stored)"
say "xnet info 15 100 10"
ctl wait 3 >/dev/null
alines=$(ctl messages 12 | jq -r '.chat[]' | grep "at 15,100,10:" | head -8)
echo "$alines" | sed 's/^/  /'
echo "$alines" | grep -q "energy 500000/500000 FE" || fail "the advanced yellow buffer did not parse at exactly 500000/500000 FE"
say "xnet charge 15 100 10 1"
ctl wait 3 >/dev/null
expect_chat "charged 15,100,10 with 0 FE (500000 FE stored)"
echo "  advanced yellow buffer: 500000/500000 FE parsed, overcharge refused"

echo "== Z: a router bridges routing to the published colour (routers) =="
# Blue z=10 and red z=12 networks each hold only an inserter entry;
# the routing network z=11 holds only the extractor. Routers above the
# west cables publish: blue pair blue, red pair red. With the routing
# router publishing blue, the routing channel's routed inserter is the
# blue sink: a frozen 120 FE window moves exactly 10 there and none to
# red. Switching the routing router to red moves the next window to
# the red sink exactly, blue unchanged.
block_at 20 10 minecraft:chest
block_at 21 10 xnet:connector
block_at 22 10 xnet:netcable
block_at 23 10 xnet:netcable
block_at 24 10 xnet:connector
block_at 25 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 21 101 10 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 22 101 10 xnet:router" >/dev/null
block_at 20 11 minecraft:chest
block_at 21 11 xnet:connector_routing
block_at 22 11 xnet:netcable_routing
block_at 23 11 xnet:netcable_routing
block_at 24 11 xnet:connector_routing
block_at 25 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 21 101 11 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 22 101 11 xnet:router" >/dev/null
block_at 20 12 minecraft:chest
block_at 21 12 xnet:connector_red
block_at 22 12 xnet:netcable_red
block_at 23 12 xnet:netcable_red
block_at 24 12 xnet:connector_red
block_at 25 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 21 101 12 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 22 101 12 xnet:router" >/dev/null
ctl wait 8
for spec in "22 10 xnet:router" "22 11 xnet:router" "22 12 xnet:router"; do
    set -- $spec
    state=$(ctl block "$1" 101 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,101,$2 did not register as $3: $state" ;; esac
done
state=$(ctl block 21 100 11 | jq -r '.state // .name // "unknown"')
case "$state" in xnet:connector_routing*) ;; *) fail "the routing connector did not register: $state" ;; esac
say "xnet channel 21 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 21 101 10 0 24 100 10 east ins"
ctl wait 2 >/dev/null
say "xnet channel 21 101 12 0 item"
ctl wait 2 >/dev/null
say "xnet connector 21 101 12 0 24 100 12 east ins"
ctl wait 2 >/dev/null
say "xnet channel 21 101 11 0 item"
ctl wait 2 >/dev/null
say "xnet connector 21 101 11 0 21 100 11 west ext"
ctl wait 3 >/dev/null
say "xnet publish 22 101 10 blue"
ctl wait 2 >/dev/null
say "xnet publish 22 101 11 blue"
ctl wait 2 >/dev/null
say "xnet publish 22 101 12 red"
ctl wait 3 >/dev/null
expect_info 22 101 11 "published blue"
expect_info 22 101 10 "published blue"
expect_info 22 101 12 "published red"
refill 20 100 11 64
charge_xnet 21 101 11 120
drain_frozen 21 101 11
routed_blue=$(count 25 100 10 minecraft:stone)
routed_red=$(count 25 100 12 minecraft:stone)
echo "  routed window (blue published): blue sink $routed_blue stone, red sink $routed_red stone"
if [ "$SELFTEST" = routers ]; then
    fail "SELFTEST: the routing channel published blue moved $routed_blue stone into the blue sink while the red sink held $routed_red stone in the same window, so the check is alive"
fi
[ "$routed_blue" = 10 ] || fail "the routed blue sink gained $routed_blue stone, expected exactly 10 through routing"
[ "$routed_red" = 0 ] || fail "the red sink gained $routed_red stone while blue was published (bridge crossed colours)"
[ "$(count 20 100 11 minecraft:stone)" = 54 ] || fail "the routing source did not lose exactly 10 stone"
[ "$(count 20 100 10 minecraft:stone)" = 0 ] || fail "the blue source chest was touched ($(count 20 100 10 minecraft:stone) stone)"
say "xnet publish 22 101 11 red"
ctl wait 3 >/dev/null
expect_info 22 101 11 "published red"
charge_xnet 21 101 11 120
drain_frozen 21 101 11
switched_red=$(count 25 100 12 minecraft:stone)
echo "  routed window (switched to red): red sink $switched_red stone, blue sink still $(count 25 100 10 minecraft:stone) stone"
[ "$switched_red" = 10 ] || fail "after the switch the red sink gained $switched_red stone, expected exactly 10"
[ "$(count 25 100 10 minecraft:stone)" = 10 ] || fail "the blue sink changed after the switch ($(count 25 100 10 minecraft:stone))"
[ "$(count 20 100 11 minecraft:stone)" = 44 ] || fail "the routing source did not lose exactly 10 more stone"

echo "== AA: wireless publish bridges routing with no wired path (wireless) =="
# Blue z=10 and red z=12 networks hold only inserter entries and NO
# wired router; each has a wireless router above its west cable with a
# tier-1 antenna stack (base + one antenna, range 100). The routing
# network z=11 holds only the extractor, a wired router, and a wireless
# router publishing alongside it. Publishing blue on both wireless
# routers bridges the routing channel to the blue sink: exactly 10 in
# a frozen window, red 0. Switching the routing-side wireless router
# (and the wired router) to red moves the next window exactly to red.
block_at 26 10 minecraft:chest
block_at 27 10 xnet:connector
block_at 28 10 xnet:netcable
block_at 29 10 xnet:netcable
block_at 30 10 xnet:connector
block_at 31 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 27 101 10 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 101 10 xnet:wireless_router" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 102 10 xnet:antenna_base" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 103 10 xnet:antenna" >/dev/null
block_at 26 11 minecraft:chest
block_at 27 11 xnet:connector_routing
block_at 28 11 xnet:netcable_routing
block_at 29 11 xnet:netcable_routing
block_at 30 11 xnet:connector_routing
block_at 31 11 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 27 101 11 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 101 11 xnet:router" >/dev/null
ctl command "execute in minecraft:the_end run setblock 29 101 11 xnet:wireless_router" >/dev/null
ctl command "execute in minecraft:the_end run setblock 29 102 11 xnet:antenna_base" >/dev/null
ctl command "execute in minecraft:the_end run setblock 29 103 11 xnet:antenna" >/dev/null
block_at 26 12 minecraft:chest
block_at 27 12 xnet:connector_red
block_at 28 12 xnet:netcable_red
block_at 29 12 xnet:netcable_red
block_at 30 12 xnet:connector_red
block_at 31 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 27 101 12 xnet:controller" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 101 12 xnet:wireless_router" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 102 12 xnet:antenna_base" >/dev/null
ctl command "execute in minecraft:the_end run setblock 28 103 12 xnet:antenna" >/dev/null
ctl wait 8
for spec in "28 10 xnet:wireless_router" "29 11 xnet:wireless_router" "28 12 xnet:wireless_router" "28 11 xnet:router"; do
    set -- $spec
    state=$(ctl block "$1" 101 "$2" | jq -r '.state // .name // "unknown"')
    case "$state" in "$3"*) ;; *) fail "the block at $1,101,$2 did not register as $3: $state" ;; esac
done
state=$(ctl block 28 103 10 | jq -r '.state // .name // "unknown"')
case "$state" in xnet:antenna*) ;; *) fail "the antenna did not register: $state" ;; esac
say "xnet channel 27 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 27 101 10 0 30 100 10 east ins"
ctl wait 2 >/dev/null
say "xnet channel 27 101 12 0 item"
ctl wait 2 >/dev/null
say "xnet connector 27 101 12 0 30 100 12 east ins"
ctl wait 2 >/dev/null
say "xnet channel 27 101 11 0 item"
ctl wait 2 >/dev/null
say "xnet connector 27 101 11 0 27 100 11 west ext"
ctl wait 3 >/dev/null
# The Z routers still publish blue/red on their nets; unpublish them so
# this phase's sinks are the only routed destinations (plan order would
# otherwise send every item to the Z sinks first).
say "xnet publish 22 101 10 none"
ctl wait 2 >/dev/null
say "xnet publish 22 101 12 none"
ctl wait 2 >/dev/null
say "xnet publish 28 101 10 blue"
ctl wait 2 >/dev/null
say "xnet publish 29 101 11 blue"
ctl wait 2 >/dev/null
say "xnet publish 28 101 11 blue"
ctl wait 2 >/dev/null
say "xnet publish 28 101 12 red"
ctl wait 3 >/dev/null
expect_info 28 101 10 "published blue, antenna range 100"
expect_info 29 101 11 "published blue, antenna range 100"
refill 26 100 11 64
charge_xnet 27 101 11 120
drain_frozen 27 101 11
wireless_blue=$(count 31 100 10 minecraft:stone)
wireless_red=$(count 31 100 12 minecraft:stone)
echo "  wireless window (blue published): blue sink $wireless_blue stone, red sink $wireless_red stone"
if [ "$SELFTEST" = wireless ]; then
    fail "SELFTEST: the wirelessly published blue bridge moved $wireless_blue stone into the blue sink while the red sink held $wireless_red stone in the same window, so the check is alive"
fi
[ "$wireless_blue" = 10 ] || fail "the wirelessly bridged blue sink gained $wireless_blue stone, expected exactly 10"
[ "$wireless_red" = 0 ] || fail "the red sink gained $wireless_red stone while blue was published wirelessly"
[ "$(count 26 100 11 minecraft:stone)" = 54 ] || fail "the routing source did not lose exactly 10 stone"
[ "$(count 26 100 10 minecraft:stone)" = 0 ] || fail "the blue source chest was touched ($(count 26 100 10 minecraft:stone) stone)"
say "xnet publish 29 101 11 red"
ctl wait 2 >/dev/null
say "xnet publish 28 101 11 red"
ctl wait 3 >/dev/null
expect_info 29 101 11 "published red, antenna range 100"
charge_xnet 27 101 11 120
drain_frozen 27 101 11
wireless_red2=$(count 31 100 12 minecraft:stone)
echo "  wireless window (switched to red): red sink $wireless_red2 stone, blue sink still $(count 31 100 10 minecraft:stone) stone"
[ "$wireless_red2" = 10 ] || fail "after the wireless switch the red sink gained $wireless_red2 stone, expected exactly 10"
[ "$(count 31 100 10 minecraft:stone)" = 10 ] || fail "the blue sink changed after the wireless switch ($(count 31 100 10 minecraft:stone))"
[ "$(count 26 100 11 minecraft:stone)" = 44 ] || fail "the routing source did not lose exactly 10 more stone"

echo "== AB: a facaded cable still routes its colour (facades) =="
# Blue z=10 x32-37 against an inert red row z=11; the west cable is
# facaded (colour kept, mimic saved, rendering not modelled). A frozen
# 120 FE window moves exactly 10 into the blue sink, red sink 0.
block_at 32 10 minecraft:chest
block_at 33 10 xnet:connector
block_at 34 10 xnet:netcable
block_at 35 10 xnet:netcable
block_at 36 10 xnet:connector
block_at 37 10 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 33 101 10 xnet:controller" >/dev/null
block_at 32 11 minecraft:chest
block_at 33 11 xnet:connector_red
block_at 34 11 xnet:netcable_red
block_at 35 11 xnet:netcable_red
block_at 36 11 xnet:connector_red
block_at 37 11 minecraft:chest
ctl wait 8
say "xnet channel 33 101 10 0 item"
ctl wait 2 >/dev/null
say "xnet connector 33 101 10 0 33 100 10 west ext"
ctl wait 2 >/dev/null
say "xnet connector 33 101 10 0 36 100 10 east ins"
ctl wait 3 >/dev/null
say "xnet facade 34 100 10 blue minecraft:stone"
ctl wait 3 >/dev/null
expect_chat "facade at 34,100,10 fitted for colour blue mimicking minecraft:stone"
expect_info 34 100 10 "colour blue mimicking minecraft:stone"
state=$(ctl block 34 100 10 | jq -r '.state // .name // "unknown"')
echo "  facaded cable at 34,100,10: $state"
case "$state" in xnet:facade*) ;; *) fail "the facade did not fit at 34,100,10: $state" ;; esac
expect_info 33 101 10 "network 33,100,10 34,100,10 35,100,10 36,100,10, colour blue"
refill 32 100 10 64
charge_xnet 33 101 10 120
drain_frozen 33 101 10
facade_moved=$(count 37 100 10 minecraft:stone)
facade_red=$(count 37 100 11 minecraft:stone)
echo "  facade window: blue sink $facade_moved stone, red sink $facade_red stone"
if [ "$SELFTEST" = facades ]; then
    fail "SELFTEST: the facaded blue cable moved $facade_moved stone into its sink while the red sink held $facade_red stone in the same window, so the check is alive"
fi
[ "$facade_moved" = 10 ] || fail "the facaded cable moved $facade_moved stone, expected exactly 10"
[ "$facade_red" = 0 ] || fail "the red sink gained $facade_red stone through the facaded blue cable"
[ "$(count 32 100 10 minecraft:stone)" = 54 ] || fail "the blue source did not lose exactly 10 stone"

echo "== AC: a redstone proxy drives a neighbour lamp (proxy) =="
# Proxy (updating variant) above a redstone lamp; a second lamp under a
# plain stone block is the dark differential. Level 7 lights the first
# lamp exactly; clearing to 0 darkens it; the stone lamp never lights.
block_at 48 10 minecraft:redstone_lamp
ctl command "execute in minecraft:the_end run setblock 48 101 10 xnet:redstone_proxy_upd" >/dev/null
block_at 49 10 minecraft:redstone_lamp
ctl command "execute in minecraft:the_end run setblock 49 101 10 minecraft:stone" >/dev/null
ctl wait 6
ls1=$(ctl block 48 100 10 | jq -r '.state // .name // "unknown"')
case "$ls1" in *lit=false*) ;; *) fail "the lamp started lit: $ls1" ;; esac
say "xnet proxy 48 101 10 7"
ctl wait 12 >/dev/null
expect_info 48 101 10 "level 7"
ls1=$(ctl block 48 100 10 | jq -r '.state // .name // "unknown"')
ls2=$(ctl block 49 100 10 | jq -r '.state // .name // "unknown"')
echo "  proxy level 7: lamp $ls1 ; stone-differential lamp $ls2"
case "$ls1" in *lit=true*) ;; *) fail "the proxy at level 7 did not light its lamp: $ls1" ;; esac
case "$ls2" in *lit=false*) ;; *) fail "the stone differential lamp lit: $ls2" ;; esac
say "xnet proxy 48 101 10 0"
ctl wait 12 >/dev/null
expect_info 48 101 10 "level 0"
ls1=$(ctl block 48 100 10 | jq -r '.state // .name // "unknown"')
echo "  proxy cleared: lamp $ls1"
case "$ls1" in *lit=false*) ;; *) fail "the cleared proxy left its lamp lit: $ls1" ;; esac

echo "== AD: the controller screen lists channels and cycles a kind (screens) =="
# Dedicated net z=12 x44-49, controller above the west connector.
# Channel 0 is configured item/ext+ins by command first; the screen
# must parse exactly that, and one click on slot 0 cycles it to energy
# (info then shows the change, menu redraws to the redstone slot).
block_at 44 12 minecraft:chest
block_at 45 12 xnet:connector
block_at 46 12 xnet:netcable
block_at 47 12 xnet:netcable
block_at 48 12 xnet:connector
block_at 49 12 minecraft:chest
ctl command "execute in minecraft:the_end run setblock 45 101 12 xnet:controller" >/dev/null
ctl wait 8
say "xnet channel 45 101 12 0 item"
ctl wait 2 >/dev/null
say "xnet connector 45 101 12 0 45 100 12 west ext"
ctl wait 2 >/dev/null
say "xnet connector 45 101 12 0 48 100 12 east ins"
ctl wait 3 >/dev/null
expect_info 45 101 12 "channel 0 item, 2 connector(s)"
ctl command "execute in minecraft:the_end run tp @s 45.5 102 12.5" >/dev/null
ctl wait 10
ctl look-at block 45 101 12 >/dev/null
ctl wait 5
ctl interact 45 101 12 >/dev/null
ctl wait 15
screen_json=$(ctl screen)
echo "  screen: $screen_json"
case "$screen_json" in *"XNet Controller"*) ;; *) fail "the controller screen did not open with its title (screen: $screen_json)" ;; esac
slot_item() { ctl screen | jq -r --argjson n "$1" '[.slots[] | select(.slot >= 300)] | sort_by(.slot)[$n].item // "none"'; }
s0=$(slot_item 0); s1=$(slot_item 1)
echo "  menu slots[0..1]: $s0 $s1"
[ "$s0" = "xnet:connector_blue" ] || fail "slot0 is $s0, expected xnet:connector_blue (channel 0 item)"
[ "$s1" = "none" ] || fail "slot1 is $s1, expected none (channel 1 unused)"
ctl screenshot "$(dirname "$SOCK")/xnet-screens.png" >/dev/null
echo "  screenshot: $(dirname "$SOCK")/xnet-screens.png"
ch0_slot=$(ctl screen | jq -r '[.slots[] | select(.item == "xnet:connector_blue")] | first | .slot // -1')
[ "$ch0_slot" != "-1" ] || fail "no channel-0 item slot to click in the controller screen"
ctl click-slot "$ch0_slot" >/dev/null
ctl wait 15
s0_after=$(slot_item 0)
echo "  menu slot0 after click: $s0_after"
if [ "$SELFTEST" = screens ]; then
    fail "SELFTEST: after the slot click the screen slot0 shows $s0_after, so the check is alive"
fi
[ "$s0_after" = "minecraft:redstone" ] || fail "the menu did not redraw after the cycle click (slot0=$s0_after, expected minecraft:redstone for energy)"
expect_info 45 101 12 "channel 0 energy, 0 connector(s)"
ctl close >/dev/null
ctl wait 5

echo "== D: the channel, its sides and its interval survive a relaunch =="
ctl quit >/dev/null
sleep 2
launch
expect_info 1 100 1 "channel 0 item, 2 connector(s)"
expect_info 1 100 1 "1,100,0 west extract, 1 item every 10 ticks"
expect_info 1 100 1 "4,100,0 east insert, 1 item every 10 ticks"
before=$(count 5 100 0 minecraft:stone)
refill 0 100 0 4
for _ in $(seq 1 60); do
    [ "$(count 5 100 0 minecraft:stone)" = $(( before + 4 )) ] && break
    ctl wait 20 >/dev/null
done
echo "  after the relaunch: target $(count 5 100 0 minecraft:stone) (expected $(( before + 4 )))"
[ "$(count 5 100 0 minecraft:stone)" = $(( before + 4 )) ] || fail "the channel did not keep working across the relaunch"

# Slice 2's settings survive the same relaunch: 16 an operation, round robin.
expect_info 37 100 1 "channel 0 item, 3 connector(s), roundrobin"
expect_info 37 100 1 "37,100,0 west extract, 16 items every 10 ticks, priority 0, filter all, count"
before=$(( $(count 41 100 0 minecraft:stone) + $(count 38 100 2 minecraft:stone) ))
refill 36 100 0 4
for _ in $(seq 1 60); do
    [ $(( $(count 41 100 0 minecraft:stone) + $(count 38 100 2 minecraft:stone) )) = $(( before + 4 )) ] && break
    ctl wait 20 >/dev/null
done
after=$(( $(count 41 100 0 minecraft:stone) + $(count 38 100 2 minecraft:stone) ))
echo "  after the relaunch the count-mode channel moved $(( after - before )) (expected 4)"
[ "$after" = $(( before + 4 )) ] || fail "the count-mode channel did not keep working across the relaunch"

# The energy channel's kind, sides and rates survive the same relaunch
# (only when its pair leg ran: the sibling-pin gate above).
if [ "${FLUX_OK:-0}" = 1 ]; then
expect_info 44 100 9 "channel 0 energy, 2 connector(s)"
expect_info 44 100 9 "44,100,8 west extract, 100 FE/tick, priority 0"
expect_info 44 100 9 "47,100,8 east insert, 100 FE/tick, priority 0"
fi

# The fluid channel's kind, sides, rates and interval survive it too.
if [ "${IF_OK:-0}" = 1 ]; then
expect_info 57 100 9 "channel 0 fluid, 2 connector(s)"
expect_info 57 100 9 "57,100,8 west extract, 1000 mB per operation every 20 ticks, priority 0"
expect_info 57 100 9 "60,100,8 east insert, 1000 mB per operation every 20 ticks, priority 0"
fi

# The logic channel's kind, sides, threshold and configured level survive it too.
expect_info 56 100 1 "channel 0 logic, 2 connector(s)"
expect_info 56 100 1 "56,100,0 west sensor gt 5"
expect_info 56 100 1 "59,100,0 east output 7 direct"

# The advanced connector's channel, its 5-tick floor and its FE buffer survive it too.
expect_info 51 100 3 "channel 0 item, 2 connector(s)"
expect_info 51 100 3 "51,100,2 west extract, 1 item every 5 ticks"
expect_info 51 100 2 "energy 500000/500000 FE"

# The two colours' controllers, networks and inheritance survive it too.
expect_info 51 101 4 "colour red"
expect_info 51 101 4 "channel 0 item, 2 connector(s)"
expect_info 51 101 10 "colour yellow"
expect_info 51 101 10 "channel 0 item, 2 connector(s)"
expect_info 58 101 10 "colour green"
expect_info 51 101 12 "colour routing"
expect_info 15 101 10 "colour yellow"
expect_info 15 101 10 "15,100,10 west extract, 1 item every 5 ticks"
expect_info 15 100 10 "energy 500000/500000 FE"
expect_info 15 101 12 "colour routing"
expect_info 22 101 11 "published red"
expect_info 21 101 11 "colour routing"
expect_info 29 101 11 "published red, antenna range 100"
expect_info 28 101 10 "published blue, antenna range 100"
expect_info 34 100 10 "colour blue mimicking minecraft:stone"
expect_info 48 101 10 "level 0"
expect_info 45 101 12 "channel 0 energy, 0 connector(s)"
expect_info 51 100 6 "colour blue"
expect_info 51 100 6 "channel 0 item, 2 connector(s)"

echo "== P: the carried ids, recipes, loot and tags (the parity rule) =="
echo "  every carried item is give-able and reads back"
ctl command "clear @s" >/dev/null
for id in xnet:controller xnet:connector_blue xnet:netcable_blue xnet:advanced_connector_blue xnet:netcable_red xnet:connector_red xnet:netcable_yellow xnet:connector_yellow xnet:netcable_green xnet:connector_green xnet:netcable_routing xnet:connector_routing xnet:advanced_connector_red xnet:advanced_connector_yellow xnet:advanced_connector_green xnet:advanced_connector_routing xnet:router xnet:wireless_router xnet:antenna xnet:antenna_base xnet:antenna_dish xnet:facade xnet:redstone_proxy xnet:redstone_proxy_upd; do
    ctl give "$id" 1 >/dev/null || fail "give $id failed"
done
ctl wait 4
for id in xnet:controller xnet:connector_blue xnet:netcable_blue xnet:advanced_connector_blue xnet:netcable_red xnet:connector_red xnet:netcable_yellow xnet:connector_yellow xnet:netcable_green xnet:connector_green xnet:netcable_routing xnet:connector_routing xnet:advanced_connector_red xnet:advanced_connector_yellow xnet:advanced_connector_green xnet:advanced_connector_routing xnet:router xnet:wireless_router xnet:antenna xnet:antenna_base xnet:antenna_dish xnet:facade xnet:redstone_proxy xnet:redstone_proxy_upd; do
    [ "$(item_count "$id")" -ge 1 ] || fail "$id did not arrive in the inventory"
done
echo "  24/24 items give and read back"

# The blue cable blocks declare no item of their own (upstream's netcable and
# connector blocks are colourless; the blue ITEM carries the colour): a give
# of those block ids must be refused. The red blocks are the opposite shape
# by construction here: block_item names the item with the same id
# (xnet:netcable_red / xnet:connector_red), so those ids are give-able and
# place their blocks in the red place leg below.
for id in xnet:netcable xnet:connector xnet:advanced_connector; do
    if ctl give "$id" 1 >/dev/null 2>&1; then
        fail "$id is give-able, but the blue block declares no item"
    fi
done
echo "  xnet:netcable and xnet:connector have no item, as their blocks declare"
if ctl give xnet:not_an_item 1 >/dev/null 2>&1; then
    fail "an unknown item id was give-able"
fi
echo "  an unknown id is refused"

# The controller's item places its block.
ctl command "clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 44.5 100 2.5" >/dev/null
ctl wait 3
ctl give xnet:controller 1 >/dev/null || fail "give xnet:controller failed"
ctl wait 3
ctl select 1 >/dev/null || true
ctl wait 2
ctl place 44 100 0 --item xnet:controller >/dev/null || fail "cannot place xnet:controller"
ctl wait 3
state=$(ctl block 44 100 0 | jq -r '.state // .name // "unknown"')
echo "  placed xnet:controller: $state"
case "$state" in xnet:controller*) ;; *) fail "the controller item placed $state" ;; esac
# At pin 11cd443 the blue items name their block (`"block"` in the item JSONs,
# upstream's BaseBlockItem colour items), so each places its block; a plain
# paper item (their template) places nothing, as the differential. The cable
# and connector blocks use the chorus_plant template, whose survival rule
# (pin `block_survival.rs`, Rule::ChorusPlant) requires a
# `minecraft:supports_chorus_plant` support below (end stone family), so the
# two cells get end-stone supports — the template artefact recorded in
# notes.md, not the item link under test. The player stands clear of the
# target cells (z=5) so no placement lands in the player's own cell.
ctl command "execute in minecraft:the_end run tp @s 44.5 100 4.5" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 2 minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 3 minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 1 minecraft:end_stone" >/dev/null
ctl wait 3
for spec in "advanced_connector_blue:xnet:advanced_connector:1" "connector_blue:xnet:connector:2" "netcable_blue:xnet:netcable:3"; do
    item=xnet:${spec%%:*}
    rest=${spec#*:}
    block=${rest%%:*}
    z=${rest##*:}
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl place 44 100 "$z" --item "$item" >/dev/null || fail "cannot place $item"
    ctl wait 3
    state=$(ctl block 44 100 "$z" | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "$block"*) ;; *) fail "the $item item placed $state, expected $block" ;; esac
done
# The red pair places its own blocks south of the player (own tp + supports,
# the chorus-plant template's survival rule as above). Cells z=10/11: z=7 is
# the G-phase controller and z=8 an H-phase connector, both still standing.
ctl command "execute in minecraft:the_end run tp @s 44.5 100 12.5" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 10 minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock 44 99 11 minecraft:end_stone" >/dev/null
ctl wait 3
for spec in "netcable_red:xnet:netcable_red:11" "connector_red:xnet:connector_red:10"; do
    item=xnet:${spec%%:*}
    rest=${spec#*:}
    block=${rest%%:*}
    z=${rest##*:}
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl place 44 100 "$z" --item "$item" >/dev/null || fail "cannot place $item"
    ctl wait 3
    state=$(ctl block 44 100 "$z" | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "$block"*) ;; *) fail "the $item item placed $state, expected $block" ;; esac
done
# The yellow, green and routing pairs place their own blocks the same way,
# one column east each (x=45 yellow, x=46 green, x=47 routing) so no cell
# collides with the red pair at x=44 or the colours2 networks.
for xspec in "45:yellow" "46:green" "47:routing"; do
    xpos=${xspec%%:*}
    cname=${xspec#*:}
    ctl command "execute in minecraft:the_end run setblock $xpos 99 10 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run setblock $xpos 99 11 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $xpos.5 101 12.5" >/dev/null
    ctl wait 2
    for spec in "netcable_$cname:xnet:netcable_$cname:11" "connector_$cname:xnet:connector_$cname:10"; do
        item=xnet:${spec%%:*}
        rest=${spec#*:}
        block=${rest%%:*}
        z=${rest##*:}
        ctl command "clear @s" >/dev/null
        ctl give "$item" 1 >/dev/null || fail "give $item failed"
        ctl wait 3
        ctl place "$xpos" 100 "$z" --item "$item" >/dev/null || fail "cannot place $item"
        ctl wait 3
        state=$(ctl block "$xpos" 100 "$z" | jq -r '.state // .name // "unknown"')
        echo "  placed $item: $state"
        case "$state" in "$block"*) ;; *) fail "the $item item placed $state, expected $block" ;; esac
    done
done
# The advanced colour pairs place their own blocks the same way, one
# column east each (x=39 red, x=40 yellow, x=41 green, x=42 routing;
# x48-51 at z=10 would collide with the X yellow run).
for xspec in "39:red" "40:yellow" "41:green" "42:routing"; do
    xpos=${xspec%%:*}
    cname=${xspec#*:}
    ctl command "execute in minecraft:the_end run setblock $xpos 99 10 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $xpos.5 100 12.5" >/dev/null
    ctl wait 3
    item=xnet:advanced_connector_$cname
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl place "$xpos" 100 10 --item "$item" >/dev/null || fail "cannot place $item"
    ctl wait 3
    state=$(ctl block "$xpos" 100 10 | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "xnet:advanced_connector_$cname"*) ;; *) fail "the $item item placed $state, expected xnet:advanced_connector_$cname" ;; esac
done
# The router item places its block the same way, one column east.
ctl command "execute in minecraft:the_end run setblock 43 99 10 minecraft:end_stone" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 43.5 100 12.5" >/dev/null
ctl wait 3
ctl command "clear @s" >/dev/null
ctl give xnet:router 1 >/dev/null || fail "give xnet:router failed"
ctl wait 3
ctl place 43 100 10 --item xnet:router >/dev/null || fail "cannot place xnet:router"
ctl wait 3
state=$(ctl block 43 100 10 | jq -r '.state // .name // "unknown"')
echo "  placed xnet:router: $state"
case "$state" in xnet:router*) ;; *) fail "the xnet:router item placed $state" ;; esac
# The wireless family places its blocks the same way (x=33..36).
for xspec in "52:wireless_router" "53:antenna" "54:antenna_base" "56:antenna_dish"; do
    xpos=${xspec%%:*}
    cname=${xspec#*:}
    ctl command "execute in minecraft:the_end run setblock $xpos 99 9 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $xpos.5 100 11.5" >/dev/null
    ctl wait 3
    item=xnet:$cname
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl place "$xpos" 100 9 --item "$item" >/dev/null || fail "cannot place $item"
    ctl wait 3
    state=$(ctl block "$xpos" 100 9 | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "xnet:$cname"*) ;; *) fail "the $item item placed $state, expected xnet:$cname" ;; esac
done
# Facade and proxies place their blocks the same way (z=9 row; tp one
# row south at y=101 so the place ray clears the row in between).
for xspec in "58:facade" "59:redstone_proxy" "60:redstone_proxy_upd"; do
    xpos=${xspec%%:*}
    cname=${xspec#*:}
    ctl command "execute in minecraft:the_end run setblock $xpos 99 9 minecraft:end_stone" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $xpos.5 101 10.5" >/dev/null
    ctl wait 3
    item=xnet:$cname
    ctl command "clear @s" >/dev/null
    ctl give "$item" 1 >/dev/null || fail "give $item failed"
    ctl wait 3
    ctl place "$xpos" 100 9 --item "$item" >/dev/null || fail "cannot place $item"
    ctl wait 3
    state=$(ctl block "$xpos" 100 9 | jq -r '.state // .name // "unknown"')
    echo "  placed $item: $state"
    case "$state" in "xnet:$cname"*) ;; *) fail "the $item item placed $state, expected xnet:$cname" ;; esac
done
ctl command "clear @s" >/dev/null
ctl give minecraft:paper 1 >/dev/null || fail "give minecraft:paper failed"
ctl wait 3
if ctl place 44 100 4 --item minecraft:paper >/dev/null 2>&1; then
    echo "  plain paper placed something at 44,100,4 (read back below)"
fi
ctl wait 3
state=$(ctl block 44 100 4 | jq -r '.state // .name // "unknown"')
echo "  plain paper at 44,100,4: $state"
case "$state" in minecraft:air*) ;; *) fail "a plain paper item placed $state where air was expected" ;; esac

echo "  the block and item tags match at runtime, with negatives"
ctl command "clear @s" >/dev/null
ctl give xnet:netcable_blue 1 >/dev/null
ctl give xnet:connector_blue 1 >/dev/null
ctl give xnet:advanced_connector_blue 1 >/dev/null
ctl give xnet:netcable_red 1 >/dev/null
ctl give xnet:netcable_yellow 1 >/dev/null
ctl give xnet:connector_yellow 1 >/dev/null
ctl give xnet:netcable_green 1 >/dev/null
ctl give xnet:connector_green 1 >/dev/null
ctl give xnet:netcable_routing 1 >/dev/null
ctl give xnet:connector_routing 1 >/dev/null
ctl give xnet:advanced_connector_red 1 >/dev/null
ctl give xnet:advanced_connector_yellow 1 >/dev/null
ctl give xnet:advanced_connector_green 1 >/dev/null
ctl give xnet:advanced_connector_routing 1 >/dev/null
ctl wait 3
ctl command "execute if items entity @s container.* #xnet:cables run say TAG_CABLE" >/dev/null
ctl command "execute if items entity @s container.* #xnet:connectors run say TAG_CONNECTOR" >/dev/null
ctl command "execute if items entity @s container.* #xnet:advanced_connectors run say TAG_ADVANCED" >/dev/null
ctl command "execute in minecraft:the_end if block 44 100 0 #minecraft:mineable/pickaxe run say TAG_PICKAXE" >/dev/null
ctl command "execute in minecraft:the_end run setblock 46 100 0 minecraft:dirt" >/dev/null
ctl command "execute in minecraft:the_end if block 46 100 0 #minecraft:mineable/pickaxe run say TAG_DIRT" >/dev/null
ctl wait 3
expect_chat TAG_CABLE
expect_chat TAG_CONNECTOR
expect_chat TAG_ADVANCED
expect_chat TAG_PICKAXE
if ctl messages 20 | jq -r '.chat[]' | grep -q TAG_DIRT; then
    fail "dirt matched #minecraft:mineable/pickaxe"
fi
ctl command "clear @s" >/dev/null
ctl give minecraft:dirt 1 >/dev/null
ctl wait 2
ctl command "execute if items entity @s container.* #xnet:cables run say TAG_DIRT_IS_CABLE" >/dev/null
ctl wait 2
if ctl messages 20 | jq -r '.chat[]' | grep -q TAG_DIRT_IS_CABLE; then
    fail "dirt matched #xnet:cables"
fi
echo "  xnet:cables, xnet:connectors, xnet:advanced_connectors and #minecraft:mineable/pickaxe match what they list"

echo "  the carried recipes craft in a real crafting table"
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
block_at 20 4 minecraft:crafting_table
ctl wait 5
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" 20 100 4 || fail "the recipe check failed"
ctl command "clear @s" >/dev/null
ctl wait 3

echo "  every loot table drops what it declares"
for spec in "netcable:xnet:netcable_blue" "connector:xnet:connector_blue" "controller:xnet:controller" "advanced_connector:xnet:advanced_connector_blue" "netcable_red:xnet:netcable_red" "connector_red:xnet:connector_red" "netcable_yellow:xnet:netcable_yellow" "connector_yellow:xnet:connector_yellow" "netcable_green:xnet:netcable_green" "connector_green:xnet:connector_green" "netcable_routing:xnet:netcable_routing" "connector_routing:xnet:connector_routing" "advanced_connector_red:xnet:advanced_connector_red" "advanced_connector_yellow:xnet:advanced_connector_yellow" "advanced_connector_green:xnet:advanced_connector_green" "advanced_connector_routing:xnet:advanced_connector_routing" "router:xnet:router" "wireless_router:xnet:wireless_router" "antenna:xnet:antenna" "antenna_base:xnet:antenna_base" "antenna_dish:xnet:antenna_dish" "facade:xnet:facade" "redstone_proxy:xnet:redstone_proxy" "redstone_proxy_upd:xnet:redstone_proxy_upd"; do
    table=${spec%%:*}
    item=${spec#*:}
    ctl command "clear @s" >/dev/null
    ctl command "loot give @s loot xnet:blocks/$table" >/dev/null || fail "the $table loot table failed"
    ctl wait 3
    [ "$(item_count "$item")" -ge 1 ] || fail "the $table loot table dropped no $item"
done
echo "  24/24 loot tables drop their item"

echo "== E: one package — the .hmod carries the content and the code =="
[ ! -e "$PORT/xnet.hnmod" ] || fail "the retired .hnmod is still in the port"
python3 - "$PORT/xnet.hmod" "$PORT/src/runtime.rs" <<'PY'
import hashlib
import sys
import zipfile

package, source = sys.argv[1], sys.argv[2]
required = (
    "horizon-mod.toml",
    "Cargo.toml",
    "src/lib.rs",
    "src/network.rs",
    "src/runtime.rs",
    "assets/xnet/blockstates/controller.json",
    "data/xnet/horizon/block/controller.json",
    "data/xnet/tags/item/cables.json",
    "data/xnet/tags/item/connectors.json",
    "data/c/tags/item/dyes/blue.json",
    "data/c/tags/item/chests.json",
    "data/c/tags/item/ingots/gold.json",
    "data/c/tags/item/ingots/iron.json",
    "data/c/tags/item/nuggets/gold.json",
    "data/xnet/horizon/item/connector_blue.json",
    "data/xnet/horizon/item/netcable_blue.json",
)
with zipfile.ZipFile(package) as archive:
    names = archive.namelist()
    missing = [name for name in required if name not in names]
    if missing:
        raise SystemExit(f"  FAIL: {package} does not carry {', '.join(missing)}")
    packed = hashlib.sha256(archive.read("src/runtime.rs")).hexdigest()
on_disk = hashlib.sha256(open(source, "rb").read()).hexdigest()
if packed != on_disk:
    raise SystemExit(f"  FAIL: the packaged runtime.rs is {packed}, the source {on_disk}")
print(f"  {package}: {len(names)} entries, src/runtime.rs sha256 {packed}")
PY

echo "PASS: an item channel moved 20 stone through a cable run from one connector to the other at the jar's default one item per 10 ticks, /xnet speed 40 slowed it to one per 40 ticks, a whitelist and a blacklist filter each decided what it took, the higher-priority inserter took the items and the lower one only after the priorities changed, stack mode moved a whole slot in one operation where single moves one, count mode 16 moved sixteen an operation, a stock of 5 capped the destination and a keep of 5 held the source, round robin used both inserters while priority filled one, an unknown stack mode was refused, the controller's buffer dropped by exactly one FE a tick plus two FE a paid operation over a tick-stamped window at one enabled channel, stopped at zero with the source keeping its stone and resumed after a 500 FE charge through its energy capability, the channel and its stack and distribution modes survived a relaunch, an energy channel moved exactly 100 FE per paid tick from a charged flux storage to an empty one (source lost equals sink gained, the controller buffer dropping only its 1+2 FE per tick), stopped at a drained source and resumed on a capability recharge while an extractor on a charged receive-only controller moved nothing, a fluid channel moved exactly 1000 mB per paid operation (one every 20 ticks at the default speed) from a seeded industrialforegoing rancher tank to an empty one (source lost equals sink gained, an 88 FE window paying exactly 80 channel ticks plus 4 operations), stopped at a drained 250 mB source and resumed exactly on reseeding, a logic channel drove its sink to the configured redstoneOut 7 parsed from the reader cable with the source at level 12 over a gt 5 sensor (the buffer dropping only 1 FE a tick and the paid-operation counter unmoved), fell to 0 below threshold and resumed on restore, an advanced connector extractor at the 5-tick floor moved exactly 20 stone in a 100-tick window where the normal connector at its 10-tick floor moved exactly 10 (a request for 5 on the normal side clamped to 10 in its readout), and its own FE buffer held exactly 500000/500000 FE with an overcharge refused, red and blue networks whose cables touch each other stayed separate (each controller inheriting its own colour, exactly 10 stone moved in each colour's own sink and none across), yellow touching blue and green touching red did the same with exact windows and distinct colour info lines while a routing run inherited only colour routing on its own positions, an advanced yellow extractor touching blue moved exactly 20 stone in 20 paid operations at the 5-tick floor with its buffer holding exactly 500000/500000 FE and an advanced routing run inheriting only colour routing, a router publishing blue bridged a routing channel to exactly 10 stone into the blue sink with none to red and switching the published colour moved the next window exactly to red, and blue published wirelessly with tier-1 antennas and no wired path did the same exactly with the switch following to red, a facaded cable still routed exactly 10 in its colour and a redstone proxy set to level 7 lit its lamp exactly while a stone differential stayed dark and clearing it darkened the lamp, the controller screen listed its configured channel kind in slot 0 and one click cycled it to energy with the menu redrawn and the readout changed exactly, a network with no controller / a controller that touches only a cable / a full destination moved nothing and lost nothing, the three carried items gave and read back while the two cable blocks refused an item id and an unknown id was refused, the controller item placed its block, the item, block and vanilla tags matched what they list with dirt negatives, every carried recipe crafted with its declared id and count and its ingredients consumed, the controller included in the two-package game (rftoolsbase content as the second --dev-mod) crafting x1 from rftoolsbase:machine_frame with every ingredient consumed to zero while a stone centre and a stick crafted nothing, the blue items placed their connector and cable blocks where a plain paper item placed nothing, every loot table dropped the item it declares, and the one delivered .hmod carried the content and the code together, with the packaged runtime.rs byte-identical to its source"
