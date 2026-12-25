# XNet → Horizon

> **Current package: 0.2.42** - the controller screen's indexed filter ghost slots (a third row,
> four slots: a click with an item adds it to that slot's indexed filter, a right click clears it,
> and an entry whose `filterindex` names the slot matches only what it holds), hosted at pin
> `7ec3f5b` (run 50759228483 PASS + `SELFTEST=screenindex` EXIT:1 in run 50773216772; section
> [`## Screenindex`](#screenindex---the-controller-screens-indexed-filter-ghost-slots-0242) at the end).
> 0.2.41 (the screen's channel remove, middle click; run 50731747511) and 0.2.40 (the screen's
> channel copy/paste, shift-right; run 50681800814) are the two sections below it. 0.2.39 (the
> controller screen's filter ghost slots (a second row, one
> filter slot per channel: a click with an item on the cursor or in the main hand writes it on
> every item side of the channel, a right click or an empty hand clears them), hosted at pin
> `7ec3f5b` (run 50644933760 PASS + `SELFTEST=screenfilter` EXIT:1 in run 50653525487; section
> [`## Screenfilter`](#screenfilter---the-controller-screens-filter-ghost-slots-0239) at the
> end). 0.2.38 (the controller screen's distribution-mode switch (a
> shift click on a channel's slot flips its `priority`/`roundrobin` mode), hosted at pin
> `7ec3f5b` (run 50620904803 PASS + `SELFTEST=screenmode` EXIT:1; section
> [`## Screenmode`](#screenmode---the-controller-screens-distribution-mode-switch-0238) at the end).
> 0.2.37 (the controller screen's channel switch (a
> right click on a channel's slot flips the channel's own on/off toggle; the
> left click keeps cycling its kind, the button the click carries deciding
> between them), hosted at pin `7ec3f5b` (run 50613185210 PASS +
> `SELFTEST=screentoggle` EXIT:1; section
> [`## Screentoggle`](#screentoggle---the-controller-screens-channel-switch-0237) below).
> 0.2.36 (the controller's `facing` block state, the placer's horizontal
> direction at placement, the jar's model rotated for all six faces) is the
> section below it, hosted at pin `7ec3f5b` (run 50597280486 PASS +
> `SELFTEST=controllerfacing` EXIT:1). 0.2.35 (the controller's `error` state, a second provider on its blob) is the
> section below it, hosted at pin `7ec3f5b` (runs 50586238079 PASS + 50588650722
> `SELFTEST=controllererror` EXIT:1). 0.2.34 (a channel's own name
> (`ChannelInfo.channelName`, the saved string shown by the readout)) was
> hosted at pin `7ec3f5b` (run 50576936421 PASS + `SELFTEST=channelname` EXIT:1).
> 0.2.33 (a channel's own enabled toggle
> (`ChannelInfo.enabled`, the saved boolean that skips a channel before its
> tick cost)) was hosted at pin `7ec3f5b` (run 50568814592 PASS +
> `SELFTEST=channelenabled` EXIT:1).
> 0.2.32 (the connector's enabled sides
> (`ConnectorData.enabled`, six bits, the saved mask that gates
> `isConnectable`)) was hosted at pin `7ec3f5b` (run 50550900868 PASS +
> `SELFTEST=connectorside` EXIT:1).
> 0.2.31 (the connector colour mask
> (`context.matchColor`, the other half of `checkRedstone`)) was hosted at pin
> `7ec3f5b` (run 50504454746 PASS + `SELFTEST=colourmask` EXIT:1; section
> [`## Colormask`](#colormask---the-connector-colour-mask-0231) below).
> 0.2.28 (the item channel's extract-mode slot cursor
> (`ExtractMode.FIRST/RND/ORDER`, the saved `extractIndices`)) was hosted at pin
> `7ec3f5b` (run 50439481644 PASS + `SELFTEST=extractmode` EXIT:1; section
> [`## Extractmode`](#extractmode---the-item-channels-extract-mode-slot-cursor-0228) below).
> 0.2.27 (the redstone gate every channel kind's entry shares, `checkRedstone`:
> ignored/off/on/pulse) was hosted at pin `7ec3f5b`
> (run 50286828289 PASS + `SELFTEST=redstonegate` EXIT:1; section
> [`## Redstonegate`](#redstonegate---the-shared-redstone-gate-0227) below).
> 0.2.26 (the logic channel's stateful filters (LATCH,
> COUNTER, TIMER) and the impulse modifier, hosted at pin `7ec3f5b` (run
> 50214807949 PASS + `SELFTEST=logicstate` EXIT:1; section
> [`## Logicstate`](#logicstate---the-logic-channels-stateful-filters-and-the-impulse-modifier-0226)
> below). 0.2.25 (the logic channel's sixteen colour bits and its
> non-DIRECT boolean filters) was hosted at pin `7ec3f5b` (run 50142794599
> PASS + `SELFTEST=logicfilter` EXIT:1; section
> [`## Logicfilter`](#logicfilter---the-logic-channels-colour-bits-and-boolean-filters-0225)
> below): a true sensor sets the bit of its output colour, an output
> reads the two channel colours it names and combines them through its
> filter, and the level is parsed back from the reader cable. 0.2.24 (the
> logic channel's item and fluid sensors and the sensor's ghost filter) was
> hosted at pin `7ec3f5b` (runs 50056634321 and 50066371592 PASS +
> `SELFTEST=logicsitem`/`logicsfluid` EXIT:1; section
> [`## Sensormodes2`](#sensormodes2---the-logic-channels-item-and-fluid-sensors-0224)
> below): a sensor in item or fluid mode counts the container or tanks
> behind its connector through its filter, driving the DIRECT output to its
> configured level or 0, parsed back from the reader cable. 0.2.23 (the logic
> channel's energy sensor) was hosted at pin `7ec3f5b` (run 50034142207 PASS
> + `SELFTEST=logicsenergy` EXIT:1; section
> [`## Sensormodes`](#sensormodes---the-logic-channels-energy-sensor-0223)
> below): it thresholds the FE stored behind its connector the same way.
> 0.2.22 (the energy channel's `minmax` stock level) is below it, hosted at
> pin `7ec3f5b` (run 50006009222 PASS + `SELFTEST=energyminmax`
> EXIT:1; section
> [`## Energyminmax`](#energyminmax---the-energy-channels-stock-level-0222)
> below). The dispatch's "energy filter" half has no referent: the jar's energy
> connector offers mode, priority, rate and minmax only, so there is no filter
> to port and `/xnet filter` refuses on an energy channel.
> 0.2.21 (the advanced connector's access side, then the inserter arm of the
> same rule in the same package) was hosted at pin `7ec3f5b` (runs 49944017592
> and 49970367073, `SELFTEST=accessside` / `accessside-insert` EXIT:1; the first
> is [`## Accessside`](#accessside---the-advanced-connectors-access-side-0221)
> below, the second evidence-only one
> [`## Accessside-inserter`](#accessside-inserter---the-advanced-inserters-access-side-no-bump-0221-stays)).
> 0.2.20 (the fluid channel's filter and `minmax` stock
> levels) was hosted at pin `7ec3f5b` (run 49900366045 PASS + `SELFTEST=fluidfilter`
> EXIT:1). 0.2.19 (the fluid channel's round-robin distribution and speed setter)
> is the next section down; it was hosted at pin `7ec3f5b` (run 49857720470 PASS
> + `SELFTEST=fluidroundrobin` EXIT:1). 0.2.18 (the advanced connector's rate
> ceilings) is below it. 0.2.17 (the connector name) is below that; it was hosted at pin `7ec3f5b`:
> `/xnet name` saves a connector's name on its block entity, `/xnet info`
> reads it back (`name Main Intake` / `name none`), and D proves it survives
> the relaunch while a second connector stays unnamed; the text entry through
> the server-built menu is `blocked(no text entry on the server-built menu)`
> (see [`## Namefield`](#namefield--the-connector-name-0217) at the end;
> hosted run 49790881784 PASS + SELFTEST=name EXIT:1). 0.2.16 (the connector
> screen) is below it, 0.2.15 (the controller screen)
> is below it, 0.2.14 (facades and proxies) below that, 0.2.13
> (wireless routers) below that, 0.2.12 (routers)
> below that, 0.2.11 (advanced
> connectors in every colour) below that,
> 0.2.10 (yellow, green and routing cables) below that, 0.2.9 (the red
> cable colour) below that, 0.2.8
> (the advanced connector, recut at `7ec3f5b`) below that, 0.2.7 (logic
> channel, pin `11cd443`) below that, 0.2.6 (fluid-channel transport)
> below that, 0.2.5 (energy-channel transport) below that, 0.2.4 (the
> controller's FE buffer and cost) below that, and 0.2.3 (the recut at
> pin `11cd443`) below that.
>
> **Format: the SDK package (2026-11-18), version 0.2.0.** This port was migrated from the
> retired `.hnmod` container to one flat `.hmod` (content and code together) after Horizon's
> mod-API merge; see [`## Migration to the SDK format`](#migration-to-the-sdk-format) at the end
> of this file for the file map, the hook mapping, the ladder and the gaps. Everything above that
> section is the 0.1.0 slice record and stays valid as history.

Port of **XNet 1.21-7.0.7** (`McJtyMods/XNet`, **MIT**), Minecraft 1.21.1 NeoForge,
from the exact ATM10 jar `xnet-1.21-7.0.7.jar`, **611,577 B**, SHA-256
`0f393a4bff91a90e0665ec6d66ff649e45f9c33311dc038e4a5df0b154ea9d80`.

**Class + tier:** `content` / **`machines`** (`ports/ledger.csv`; provenance
`ports/_shared/source-map/atm10-sources.csv` row `xnet`, core, P0). Approach per Horizon's
`docs/modpacks.md`: a machines mod is a block entity plus a capability-style transfer on its own
tick, so this is a native slice with a content half (a controller, a cable, a connector, their
items, models, textures, lang, recipes, loot and tags) rather than a data-only carry.

**Licence:** **MIT → rank 0** (permissive). Read from the jar's own
`META-INF/neoforge.mods.toml` (`license="MIT License
https://github.com/McJtyMods/XNet/blob/1.21_neo/LICENCE"`); the upstream `LICENSE` at the analysed
commit is the MIT text, carried verbatim in [`LICENSE`](LICENSE) with
[`LICENSE-NOTICE.md`](LICENSE-NOTICE.md). Local-only until the maintainer approves publishing
(ARCHITECTURE.md §8); a published port travels under MIT with this licence and its complete
source.

**Why now:** the licence-first queue puts a rank-0 mechanics mod ahead of copyleft and
unknown-licence work. XNet is core (its required parents are `rftoolsbase`, our
`ported-partial`, and `mcjtylib`, a library mapped to the pin), and its item transfer needs no API
the pin does not already have: `native_container_slots` and `native_move_items` (API 48) are
exactly the "move one item, refuse it back" primitives a connector needs.

**Upstream analysis:** repository <https://github.com/McJtyMods/XNet>, branch `1.21_neo`, commit
`559b1d959811cf04021b51810f353d8c048cd65e` (`gradle.properties`: `version=1.21-7.0.7`; shallow
clone in `ports/_shared/upstream/xnet`, deleted after the findings were written). The behaviour
extracted — the network, the eight channels, the connector/side settings, the rate, the priority
order, the filters and the controller's power cost — is in [`FINDINGS.md`](FINDINGS.md) with the
file and line each number comes from. No Java was copied or translated and the jar was not
decompiled.

## What slice 1 does

- **The controller** (`xnet:controller`). A block entity that saves **eight channels**
  (`ChannelInfo.MAX_CHANNELS`). A channel is `none` or `item` and holds connector/side entries,
  each with a mode (insert/extract), a tick interval, a priority and a filter — upstream's
  `ItemConnectorSettings` reduced to the fields this slice operates.
- **The network.** The controller owns the contiguous run of cable and connector blocks through
  the **connector it touches**, exactly as upstream's `findNeighbourConnector` does (it scans its
  six neighbours for a `ConnectorBlock`). A controller beside a bare cable therefore has no
  network and its channels never run — one of the e2e controls.
- **The connector** (`xnet:connector`) is the block that reaches an inventory: a channel entry
  names the connector **and the side that faces the container**, which is upstream's
  `SidedConsumer`. One connector can serve two inventories on two sides.
- **The transfer.** After the level's tick each item channel runs its extractors that are due:
  the first matching stack in the inventory on the extractor's side is handed to the channel's
  inserters **highest priority first**, one item per operation (`StackMode.SINGLE`). An item no
  destination accepts stays where it is, and the next matching slot is tried, as upstream's
  `tickItemHandler` does.
- **The rate.** A fresh connector moves **one item every 10 ticks**: upstream's
  `ItemConnectorSettings.speed = 2` with the screen's `speed * 5` ticks (`Constants.SPEEDS` starts
  at 10). `/xnet speed` sets it from 5 to 200 ticks in fives, exactly the screen's list.
- **The filter.** Upstream's 18 ghost slots reduced to an item-id list: empty accepts everything,
  a list is a whitelist, and the `blacklist` toggle inverts it (`getMatcher`).
- **The readout and the settings path.** `/xnet info <x> <y> <z>` prints a controller's network,
  its channels and every connector side (side, mode, rate, priority, filter) or a connector's
  network and the channels that use it. `/xnet channel|connector|remove|speed|priority|filter|
  unfilter|blacklist` stand in for the controller screen, which is a gap; they are operator-only
  (level 2), like a command that changes a machine's settings.

### Deliberate deviations

| Upstream | Here | Why |
|---|---|---|
| The controller burns 1 RF/t per enabled channel and 2 RF per operation from a 100,000 FE buffer (`setup/Config.java:125-133` at the analysed commit, `TileEntityController.tickServer:290-300`) | **powered since 0.2.4**: the controller declares the pin's energy buffer (100,000 FE, receive-only), pays 1 FE/tick per enabled channel before it ticks and 2 FE per candidate operation attempt, and stops at 0 — see `## Energychannel` | the pin's default buffer (`Registrar::block_energy`) keeps its amount in the block entity's saved `energy` int, which is exactly upstream's store; charging in the harness goes through that capability (`/xnet charge`) |
| A channel ticks on a saved `delay` counter (`ItemChannelSettings.tick:188-195`) | the phase is derived from the connector's position and side (`phase_of`) | a block-entity write inside its own tick is reverted at this pin (ARCHITECTURE.md §3). The rate is identical: one operation every `5 × speed` ticks |
| Five cable colours, which never join across colours | one colour: the network is the contiguous cable/connector run | a second block state and the colour on the item are content work, not behaviour; the slice's control ("no controller") is what the brief asked to prove |
| The controller has `facing` and `error` states and the cables have per-side `none/cable/block` arms and `waterlogged` | the controller has no state; the cable and connector join their neighbours through `connects_to` (a `chorus_plant` template) | the states are visual; the functional connection is the block adjacency the network walk uses. The error state marks a controller on more than one network, which this slice does not detect |
| `StackMode.STACK`/`COUNT`, `extractAmount`, `count` (stock keeping), `ExtractMode.RANDOM`/`ORDER`, `ROUNDROBIN` channel mode, the tag/meta/component filter toggles, redstone gates | `SINGLE`, first slot, `PRIORITY`, item-id filters | later slices; the data model keeps the entry per connector/side, so they are additive |
| The connector's enabled sides (`ConnectorData`, all six on) | modelled since 0.2.32: the six-bit mask is saved on the connector's block entity, `/xnet side` toggles it, the visual arm follows it and a new channel entry is refused on a disabled side | upstream gates the *visual* arm and `isConnectable` (not a running entry's tick, which the port reproduces); a channel entry's side comes from the controller screen either way |
| The controller and connector screens, the advanced connector, energy/fluid/logic channels, routers, wireless routers, antennas, facades, redstone proxies | absent | recorded in the gap list below |

### API gaps used, and how

- **A block entity cannot be ticked from outside, and a write inside its tick is reverted** → the
  transfer runs in `level_tick_post` (API 23) and the settings are written from the command hook,
  never during the controller's own tick.
- **No network/graph helper** (ARCHITECTURE.md §3) → the port walks its own adjacency, as
  `moderndynamics` and `laserio` do; it is a dozen lines and needs no capability.
- **No helper to move a stack atomically** → `native_move_items` moves one item at a time and puts
  a refused item back, which is exactly `ItemHandlerHelper.insertItem`'s contract for
  `StackMode.SINGLE`.

## Slice boundary and gaps

Implemented: the controller, cable and connector blocks and their items with carried content; the
eight-channel model saved in the controller's block entity; the connector/side entries with mode,
interval, priority and filter; the network walk and the controller's connector rule; the item
operation (first matching slot, priority order, one item, refused items stay); the default
10-tick rate and `/xnet speed`; the whitelist/blacklist filter; `/xnet info`; persistence across a
relaunch; one `.hnmod` that installs both halves.

Not implemented (planned slices):

1. **The other channel kinds' remaining settings** (filters and stock levels
   on energy/fluid entries, the logic channel's other sensor modes, colour
   bits and boolean filters). The controller's own buffer and RF cost landed
   in 0.2.4 (`## Energychannel`), energy-channel transport in 0.2.5
   (`## Energytransport`), fluid-channel transport in 0.2.6
   (`## Fluidchannel2`) and logic-channel transport in 0.2.7
   (`## Logicchannel2`) — all four channel kinds now move their payload. The
   fluid channel's filter and `minmax` stock levels landed in 0.2.20
   (`## Fluidfilter`) and the energy entries' stock level in 0.2.22
   (`## Energyminmax`); the energy connector has **no filter** in the jar, so
   nothing there is a gap. Remainder: the logic channel's other sensor modes,
   colour bits and boolean filters.
2. **The advanced connector's remaining surfaces** (its energy/fluid rate
   caps and the advanced access-side rule). The block, item, FE buffer and
   5-tick floor landed in 0.2.8 (`## Advancedconnector`); the per-colour
   advanced pairs landed in 0.2.11 (`## Advancedcolours` below).
3. **The full widget screens** (controller edit panels, the connector editor's
   per-entry settings). Reduced controller screen landed
   in 0.2.15 and the reduced connector screen in 0.2.16
   (`## Screens`, `## Connectorscreen` below); its filter, copy/paste,
   remove and indexed-filter ghost slots landed as screen gestures in
   0.2.39-0.2.42, and the connector screen's per-side filter, mode and
   priority in 0.2.46-0.2.48 (`## Connectorfilter`, `## Connectormode`,
   `## Connectorpriority` at the end).
4. **Wireless routers' full subsystem** (owner-private pairing, the
   global registry, antenna FE costs). All five cable colours landed
   in 0.2.9/0.2.10, wired routers in 0.2.12 and wireless routers
   (reduced model) in 0.2.13 (`## Colours`, `## Colours2`, `## Routers`,
   `## Wireless` below).
5. **Facade rendering and the terminal** (gap-5 remainder). Antennas
   landed in 0.2.13, facades (functional cover) and both redstone
   proxies in 0.2.14 (`## Facadesproxy` below); facade mimic rendering
   is `blocked(no facade render surface)` and the terminal is
   `blocked(no-terminal-registration)` there.
6. **`StackMode.STACK`/`COUNT`, `extractAmount`, `count` (stock keeping), `ExtractMode.RANDOM`/`ORDER`,
   `ROUNDROBIN` channel mode**, the tag/meta/component filter toggles and the redstone gates.
   The redstone gates landed in 0.2.27 (`## Redstonegate`), the extract-mode slot cursor
   (`ExtractMode.FIRST/RND/ORDER`) in 0.2.28 (`## Extractmode`) and the filter's tag/meta/NBT
   matching toggles in 0.2.29 (`## Filtermode`).
7. **The recipe unlock advancements** (`data/xnet/advancement/recipes/misc/*`, 38 files) — the
   recipes craft, the recipe book does not unlock them.
8. **The controller recipe's `rftoolsbase:machine_frame`** resolves only with our `rftoolsbase`
   port loaded; alone, that recipe cannot match (upstream has the same mandatory dependency).

Known limits: the controller's `facing` state follows the placer's horizontal direction only (the jar's near-vertical override needs the placer's eye position, which the pin's placement context does not carry) and the cable/connector draw no arm
towards the inventory they serve (only towards cables and the controller); the connector's model
is a plain 6-pixel core rather than upstream's custom cable loader model; the controller's screen
texture animates (carried `.mcmeta`) but the block has no screen to draw.

Cost of the network model: every tick, `level_tick_post` scans the level's block entities for
controllers, walks each controller's network (a flood fill over its cables) and decodes its eight
channels from NBT. Upstream keeps the network in a maintained blob and caches the channel
settings, so a network of hundreds of cables pays a walk per tick here. For this slice's sizes
(one controller, a handful of cables) that is nothing; a later slice should cache the walk per
controller and invalidate it when the network's blocks change.

## Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- The `netcable`/`connector` loot tables drop the item matching the block's `color` state
  (`data/xnet/loot_table/blocks/netcable.json`); with one colour the port drops its item
  unconditionally — a simplification of an unreachable branch, not a fix.
- `ItemConnectorSettings.setSpeed` turns a stored `0` into `4` (`:307-309`), which the screen
  cannot produce (its list starts at 10, the advanced list at 5) — unreachable, so the port clamps
  to 5..200 instead of inventing a fourth behaviour.
- `ItemChannelSettings.tick` resets `delay` to `1200` and acts when `delay % 5 == 0`
  (`:188-195`); the first tick acts, and `d = delay / 5` falls by one every five ticks, so the
  interval is `5 × speed` as the screen says. Consistent, so it is reproduced (as a
  position-derived phase).
- The controller recipe's `rftoolsbase:machine_frame` is a declared mandatory dependency
  (`neoforge.mods.toml`), not a broken reference.

## Skills

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Migration to the SDK format

*Recipe followed from `ports/imfast/notes.md` → `## Migration to the SDK format` (the first
migration) and `ports/integratedtunnels/notes.md` → the same section (the first content + native
one), 2026-11-18. Version **0.1.0 → 0.2.0**; **PR #903** (the `.hnmod`) is superseded.*

**Pins.** SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (surface + api-source cached
at `ports/_shared/sdk/0b14f8a/`), mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`** (was
`5a64af93…`), launcher 0.2.78, `package_format` 6, `content_api` 0.2. The old campaign pin
`1d63e0a` does not apply to a package build.

**Why.** Horizon's mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`, and the registry
closed every `.hnmod` submission on 2026-11-18 with one reason ("republish this as a native
`.hmod` with the SDK from the next Nightly"). The new unit is **one flat `.hmod`** — content,
native code, or both — so this port no longer needs the AE2 embedded-content trick: `assets/` and
`data/` sit beside `src/`, and one package installs both halves.

**The tool is run directly in the port.** `ports/tools/build-slot.sh` speaks the retired staging
tool (`tools/horizon.py`, `mixins/`), which this layout no longer has, so every command below ran
in `ports/xnet` with `CARGO_INCREMENTAL=0` and no `--target-dir` (only the lease wrapper
`BUILD_LOCAL=1 build-slot.sh run … -- bash -c '…'` was used, so the machine's slot accounting still
sees the job). This is a deliberate, format-forced exception to the build-slot rule and should end
when the runner learns the SDK layout.

### 1. Files created

| Path | What it is |
|---|---|
| `horizon-mod.toml` | the only manifest and the only identity: `id = "xnet"`, `version = "0.2.0"`, `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`, and `[native]` pinned to `0b14f8a` / `e59da90` |
| `Cargo.toml` | one crate; its only dependency is `horizon-mod-api` from `.horizon/sdk/` |
| `src/lib.rs` | the one `#[mod_api::horizon_mod] impl Hooks`: `register`, `level_tick_post`, `register_commands`, `run_mod_command` |
| `src/network.rs` | the game glue (the old `support.rs`): the controller's block-entity **Part**, the per-tick queue, the network walk, the item pass, the readouts and the command handlers |
| `src/runtime.rs` | copied byte-for-byte from `mixins/xnet/runtime.rs` (`cp`, then `cmp`); sha256 `83c29c26e0f3911248d9c6c07f9d599c476ac2fb148f9382f232650f34217d2f` |
| `.gitignore` | `/target`, `/.horizon`, `/Cargo.lock` |
| `assets/xnet/`, `data/xnet/` | the carried content, moved from `content/` (same files, no separate build) |
| `README.md` | rewritten: it described `content/` and the `.hnmod` (trap 25: a stale root document is packed) |

### 2. Files deleted (and where the evidence went)

| Deleted | Why | Kept as evidence |
|---|---|---|
| `mixins/xnet/` (plan, 5 helpers, `support.rs`, `runtime.rs`, `data/xnet-content.hmod`) | the container is retired; `runtime.rs` moved to `src/` | `ports/_shared/evidence/xnet/retired-hnmod-0.1.0/mixins/` |
| `xnet.hnmod` (34,383 B) | unloadable on launcher ≥ 0.2.70 | same folder |
| `content/horizon-mod.toml`, `content/xnet.hmod` (29,775 B) | one manifest and one package now | same folder, `content-old/` |
| `compatibility.json` | `[native]` in the manifest is the pin now | same folder |
| `rust-toolchain.toml` | the pinned Horizon commit and the launcher decide the toolchain | same folder |
| `tools/horizon.py`, `tools/package.py`, `tools/package.sh`, `tools/carry_content.py`, `tools/hmod-load.sh`, `tools/audit/` | staging, `.hnmod` packaging, the content carry and the old content-load check are gone | same folder, `tools/` |
| `PLAN.md` (the mixin plan) | describes injections that no longer exist | same folder |
| `Cargo.lock` | not needed without registry deps, and it changes the artifact (trap 5) | not kept |

**Kept, rewritten:** `tools/e2e.sh` — the scenario and every assertion are format-independent; its
launch path now takes `GAME=<launcher-built horizon-client>` and has no `--dev-mod`, no embedded
copy and no `.horizon-cache` check (section E asserts the one package instead).

### 3. Manifest field mapping (this port)

| Old (`.hnmod` + `content/`) | New (one `.hmod`) |
|---|---|
| `horizon-mixin.toml` `[mod] id = "xnet"` | `id` (also the resource namespace) |
| `[mod] version = "0.1.0"` (bundle) and `0.1.0` (content) | `version = "0.2.0"` — one version for the one package |
| `[mod] priority = 100` | gone; ordering is `#[listener(priority = …)]` |
| `[compatibility] horizon_revision = "1d63e0a5…"` | `[native] horizon = "0b14f8ac…"` |
| mixins `5a64af938ec8…` | `[native] mixins = "e59da9094f0c…"` |
| `[[module]] runtime` + `[[module]] state` (`support.rs`) | `src/runtime.rs` and `src/network.rs` — ordinary Rust modules; no plan section, no support module |
| 5 `[[injection]]` entries | 2 `Hooks` methods for the tick and the commands + 1 Part (`BlockEntityPart`: `block_entity_ticks`, `block_entity_tick`) (table below) |
| `horizon-native.json` | gone (the manifest is the only one) |
| `content/horizon-mod.toml` | one `horizon-mod.toml` at the package root; `assets/` and `data/` beside it |
| — | `side = "both"` (the controller is placed and ticked by an integrated server, which belongs to the client installation), `capabilities = ["registries"]` (fixed shared value) |

### 4. Old injection → new surface

| Old injection (helper) | New surface | Notes |
|---|---|---|
| `embedded_content.rs` (`content_root` HEAD, `native_data!`) | **gone** | one package carries `assets/` + `data/`; nothing is written to `.horizon-cache` and no dev-list append is needed |
| `block_entity.rs` (`block_entity` HEAD → `Some(("xnet:controller", Compound::new()))`) | **gone** | `registrar.block_entity_type("controller").blocks(&["controller"]).build()` declares the type, and a declared type starts with an empty compound — which is all a fresh controller is. The Part is attached for the tick, not for initial data |
| `level_tick.rs` (`level_tick_post`, HEAD; scanned `game.world.block_entities`) | `BlockEntityPart::block_entity_ticks` (`event.ticks = true`) + `BlockEntityPart::block_entity_tick` (queue `event.pos`) + `Hooks::level_tick_post` (drain the level and run the pass) | there is no level-wide block-entity list in the SDK, so a controller queues itself from its own tick exactly as `integratedtunnels`' cable does |
| `register.rs` (`register_commands`, HEAD) | `Hooks::register_commands` → `Command::new(usage)` / `Command::op(usage, 2)` | real usages now: `xnet info <pos:block_pos>`, `xnet channel <pos:block_pos> <channel:integer> <kind:word>`, … (unchanged on the command line) |
| `perform.rs` (`perform_command`, HEAD, free-text `split_whitespace`) | `Hooks::run_mod_command` → `Flow` | `perform_command` no longer exists; the invocation carries parsed `literals` and typed `arguments` (`BlockPos`, `Integer`, `String`) |
| `support.rs` `game.native_block(pos)` | `level.block(host, pos) == Some(host.block_key("xnet:…"))` | `BlockKey` is the engine's identity; resolved once per pass into a `Keys` |
| `support.rs` `game.world.block_entities` scan (controllers, readout) | the port's own per-level set filled by the controller tick (`Controllers::known`) | see the behaviour notes below |
| `support.rs` `game.native_container_slots` + `native_move_items` | the `ITEMS` capability (`LevelRef::capability`) with `ResourceHandler::size/resource/extract/insert_any/insert`, in `host.transaction` | the side-filtered handler replaces the slot view; one transaction per operation |
| `support.rs` `game.native_feedback(Text)` | `host.commands().feedback(Text::literal(...))` | the command source's silence/track-output rules apply |
| `support.rs` `game.world.modified.insert((x>>4, z>>4))` | gone | `BlockEntityRef::merge_data` saves and tells clients, inside the caller's transaction |
| — | `Hooks::register` | `block_entity_type(...)` + `block_entity_part(&kind, ControllerEntity::new(Arc::clone(&…)))` |

### 5. What changed in the glue's behaviour (not in `runtime.rs`)

- **The pass is queued, not scanned.** 0.1.0 walked the level's block entities every tick to find
  controllers; the SDK has no such list, so a controller queues itself in its own block-entity
  tick and `level_tick_post` drains that level. Same cadence, less work (a controller in an
  unloaded chunk no longer re-walks a network), and no behaviour depends on the scan.
- **One transaction per item operation.** The extract, the insert into the destination and — on a
  refusal — the re-insert at the same slot share one transaction, and a source that cannot take
  the item back aborts it, so nothing leaves a container without arriving somewhere. Upstream's
  contract ("a refused item stays in its slot") is unchanged.
- **The stack moves, not just its id.** `native_move_items` took an item-id filter; the port now
  extracts the `ItemResource` it found and inserts that, so components travel with the stack. The
  filter is still by item id, as upstream's ghost slots are.
- **The readout's controller list is the tick's own knowledge.** `/xnet info <connector>` walks the
  controllers whose block entity has ticked at least once (checked against the level on read),
  because there is no level-wide list; before a controller's first tick the readout says "no
  channel uses it".
- **The level-tick pass waits rather than dropping work.** `LevelRef::capability` answers only for
  the level the server ticks now, so `level_tick_post` returns before draining when the level is
  not in place; the queue is drained on the next tick.
- **Commands are typed.** The game parses and permission-checks a usage before `run_mod_command`,
  so `/xnet channel 1 100 1 0 item` is unchanged but a malformed one is refused by the game's own
  usage message instead of XNet's line.
- **The settings write is a merge of all eight channel keys** (`none` for an unused channel), which
  cannot leave a removed channel behind; 0.1.0 mutated the entity and marked the chunk by hand.

### 6. Ladder measured for 0.2.0

Run in the port, `CARGO_INCREMENTAL=0`, in the order below (logs in
`ports/_shared/evidence/xnet/`):

| Step | Command | Result |
|---|---|---|
| Runtime unit tests | `cargo test` | **10 passed**, 0 failed (`sdk-test.log`) |
| Lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** (`sdk-clippy.log`) |
| Formatting | `rustfmt --check --config skip_children=true --edition 2024 src/lib.rs src/network.rs` | exit 0 (`sdk-fmt.log`); `cargo fmt --check` is **not** usable here — trap 27 |
| Package | `rm -f Cargo.lock; cargo horizon-mod build` | `target/horizon-mod/xnet.hmod`, exit 0 (`sdk-build.log`) |
| Registry check | `cargo horizon-mod check xnet.hmod` | `xnet 0.2.0 (native-mod, format native-1/0b14f8acfd97fa2c750e42795249dcc981178ca4/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)`, **57,572 B**, sha256 `22a8a691797197cda70edb65f34dae8f1dacd82ceb68fc721124207128a485d0`, **exit 0** (`sdk-check.log`, `sdk-check-json.log`) |
| What it uses | `unzip -p xnet.hmod uses.json` (the `--uses` flag prints only the summary in this build — trap 30) | **258 entries**, including `hook:level_tick_post`, `hook:register_commands`, `hook:run_mod_command`, `hook:block_entity_ticks`, `hook:block_entity_tick`, `part:block`, `part:block_entity`, `capability:horizon:items`, `handle:BlockEntityRef::merge_data`, `trait:HostTransaction`, `trait:ResourceHandler` |
| Fits the pinned build | `cargo horizon-mod fits xnet.hmod --build nightly` | `0b14f8a  made for`, exit 0 (`sdk-fits.log`) |
| Reproducible | `cargo horizon-mod build` again on the same sources | byte-identical: 57,572 B, same sha256 (`sdk-rebuild.log`) |
| Fresh clone | `.horizon/`, `target/` and `Cargo.lock` removed, then `cargo horizon-mod build` | the SDK fetched itself; same 57,572 B and sha256 (`sdk-fresh-clone.log`) |
| `runtime.rs` untouched | `cmp src/runtime.rs <retired>` and `unzip -p xnet.hmod src/runtime.rs \| sha256sum` | `83c29c26…17d2f` in all three places (`sdk-runtime-sha256.txt`) |
| Package contents | `unzip -l xnet.hmod` | **49 entries**: manifest, `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`, 40 content files under `assets/xnet/` + `data/xnet/`, `src/lib.rs`, `src/network.rs`, `src/runtime.rs`, `uses.json`. No `Cargo.lock`, no `.horizon/`, no retired path |
| In-game e2e | `GAME=<launcher-built> tools/e2e.sh` | **not run**: `horizon-launcher` is not installed here, so no game carries the package (`sdk-e2e-blocked.txt`); the scenario is kept and adapted |
| Skills line | `python3 ports/tools/check-skills.py --notes ports/xnet` | `Skills line present`, **SKILLS GATE: PASS** |

### 7. Traps, all hit in this migration (27–33 are new to this port)

The first fifteen are the reference's (`ports/imfast/notes.md` §6) and were all re-confirmed:
a leftover old path refuses the package, a 38-char pin reads as missing, `check` with no file
checks wasm, `fmt --all` formats the SDK, a packed `Cargo.lock` changes the artifact, `side` is the
installation side, `capabilities = ["registries"]` is mandatory, `runtime.rs` must be `pub mod`,
session state must be `Mutex`, `#[non_exhaustive]` wildcards, context types changed shape,
`commands()` is `WorldOnly`, no `rust-toolchain.toml`, `horizon-mod build` does pack a native
project, and the e2e needs a launcher-built game. `integratedtunnels`' 16–26 (host names are
backend methods, containers are the `ITEMS` capability, `JavaString` is not re-exported, a part is
a trait impl, one `Default` mod instance with `Arc<Mutex<…>>`, no level handle in a block-entity
tick, `set_block_property`, `perform_command` is gone, the embedded pattern is unnecessary, every
root document is packed) were all re-confirmed too. New here:

27. **`cargo fmt` (and `rustfmt src/lib.rs`) rewrites the byte-identical `src/runtime.rs`**, because
    rustfmt follows `mod` declarations. It did here, and `cmp` caught it (line 274). `cargo fmt
    --check` therefore fails on this crate with diffs **only in `runtime.rs`** — do not "fix" them:
    the campaign rule is byte-identical carry-over. Gate formatting with
    `rustfmt --check --config skip_children=true --edition 2024 src/lib.rs src/network.rs`, and if
    the carried file is ever rewritten, restore it from
    `ports/_shared/evidence/xnet/retired-hnmod-0.1.0/mixins/xnet/runtime.rs` and `cmp` it.
28. **`Compound` is `BTreeMap<JavaString, Tag>` and `JavaString: From<&str>` only.**
    `data.insert(key.into(), …)` with a `String` key does not compile (`From<String>` is not
    implemented): use `key.as_str().into()`. Reading a key is `nbt.get(&name.into())`, which
    allocates — a handful per tick here, and `Tag::get(&str)` avoids it on a `Tag`.
29. **No level-wide block-entity list.** `LevelRef` has no `block_entities()`; a port that used to
    scan `game.world.block_entities` must queue itself from its own block-entity tick, which needs
    a `BlockEntityPart` — and that needs the block entity type declared in `register`, because a
    content block JSON only declares the *block*.
30. **`cargo horizon-mod check <file> --uses` prints only the summary** in this build (0.2.78); the
    entry list is `uses.json` **inside** the package (`unzip -p xnet.hmod uses.json`).
31. **`block_entity_type(id).blocks(&[…])` names blocks by their bare name** (`"controller"`), not
    the namespaced id; the level side compares `BlockKey`s from `host.block_key("xnet:controller")`.
32. **A `run_mod_command` must check its literals before doing anything else.** Resolving the
    acting level first answered "no level to act in" to another mod's command (caught in review
    here, not in game): `if !matches!(literals.first(), Some(&"xnet")) { return Flow::Continue }`.
33. **Content moves to the package root.** `assets/` and `data/` must sit beside `src/`; a
    remaining `content/` is "unexpected package path" (the same refusal as trap 1, from the content
    side). Move the directories *before* the first build, not after.

### 8. Changelog / supersede text (for the resubmission that replaces #903)

> **0.2.0 — republished as a native `.hmod` (the SDK format).** Horizon's mod-API merge retired the
> `.hnmod` container, so this release replaces the closed submission **#903** with one flat `.hmod`
> that carries the controller, the cable, the connector, both items, their assets, recipes, loot and
> tags, and the channel code together — the embedded-content workaround of 0.1.0 (and its
> `.horizon-cache` write) is gone, and one file installs both halves. Built against SDK nightly
> `0b14f8a` (mixins `e59da90`, api 0.2, format native-1). Behaviour is unchanged: an item channel
> moves one item per operation at the jar's default of one every 10 ticks from the inventory behind
> an extractor to the one behind an inserter, highest priority first, and `/xnet info` reports a
> controller's network, channels and connector sides (or a connector's channels). The pass is now
> queued from each controller's block-entity tick instead of scanning the level, each item move is
> one transaction, and `/xnet …` is a set of typed command usages handled by `run_mod_command`.
> `src/runtime.rs` is byte-identical to 0.1.0 and keeps its 10 tests.

### 9. Gaps this migration adds to the slice's list

- **The in-game e2e is not re-run** (trap 15/26): a native package is compiled into the client by
  `horizon-launcher native-build <port> --instance <i> --trust-native-code`, and no launcher is
  installed here. The 0.1.0 run (`evidence/xnet/e2e.log`, `e2e-selftest.log`) stays the behaviour's
  evidence; `tools/e2e.sh` keeps every assertion and now takes `GAME=`. The old control leg
  ("the same binary with the embedded file made unavailable") has no equivalent — the package is
  compiled in, not loaded from a file — so section E asserts the one package instead.
- **The controller set the readout walks is per session and pruned only on read.** A controller
  removed from the world stays in the set (it is checked against the level before use, so it is
  never run and never listed); memory grows with the controllers ever seen in a session.
- **`/xnet info <connector>` sees only controllers that have ticked at least once** since the
  world opened (one tick after placement), where 0.1.0's scan saw every loaded block entity.
- Everything else in the 0.1.0 gap list (energy/fluid/logic channels, the advanced connector, both
  screens, the other four cable colours and the routers, antennas/facades/redstone proxy,
  stack/count modes, the recipe-unlock advancements, the `rftoolsbase` recipe) is unchanged.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Verification (0.1.0, the retired `.hnmod`)

Pin **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`**, mixins
**`5a64af938ec86b00d53d16a408aabc0038fb3e57`** (schema 6). Every build, test and e2e ran through
`ports/tools/build-slot.sh` (`CARGO_INCREMENTAL=0`, no bare cargo, no `--target-dir`); the in-game
runs used the pin-matched shared `horizon-ctl`
(`ports/_shared/bin/horizon-1d63e0a5/horizon-ctl`) and the port-built fast game, built and run in
**one** e2e lease. The last two e2e runs went local because the second machine was unreachable
(`build-slot.sh` said so in the log); the earlier ones forwarded.

### Ladder

| Step | Command (through the slot runner) | Result |
|---|---|---|
| runtime RED | `cargo test --locked --offline` (port) | `exit=101`, **151** `error[E…]` — the API did not exist yet (`evidence/xnet/runtime-red.log`) |
| runtime GREEN | `cargo fmt --all --check`, `cargo clippy --all-targets --locked --offline -- -D warnings`, `cargo test --locked --offline` | `fmt_exit=0`, `clippy_exit=0`, **10 passed**, 0 failed — `evidence/xnet/runtime-green.log` |
| stage | `python3 tools/horizon.py stage` | `stage_changed: true`, ~95 s, the plan's **2 modules / 5 injections** accepted by the planner |
| check | `python3 tools/horizon.py check` | `cargo_exit: 0`, **0 warnings** — `evidence/xnet/check.log` |
| embedded tests | `python3 tools/horizon.py test` (`--lib game::xnet::tests`) | **10 passed**, 0 failed, 1240 filtered — `target/horizon-test.log` |
| fast build | `python3 tools/horizon.py build` | `cargo_exit: 0` — `evidence/xnet/build.log` |
| content `.hmod` | `tools/package.sh` (`cargo-horizon-mod build` + `check`) | **29,775 B**, SHA-256 `35401f7a6698b5a9ce9f5b3d0b92aa7a2fbbfe0f6290585c18ebf35ab45c5a2c`, **41 entries**, `xnet 0.1.0 (mod, API 0.2, both)`, "no code: content only" — `evidence/xnet/package.log` |
| native `.hnmod` | `tools/package.sh` (`tools/package.py`) | **34,383 B**, SHA-256 `f7fd98c935b2d743e6aa6936ba294ae04da54afc4683d8dafbf56829579ea13c`, **12 entries**; re-packaging reproduces the same bytes; `horizon-native.json` pins `horizon` `1d63e0a5…`, `mixins` `5a64af93…`, `game` 26.3 — same log |
| native check | `cargo horizon-mod check xnet.hnmod --kind native-mod` | `xnet 0.1.0 (native-mod, format native-1/1d63e0a5…/5a64af93…, for 26.3)` — same log |
| content carry check | `python3 tools/carry_content.py --check` | `ok 40 files, 31074 bytes` |
| `.hmod` load check | `tools/hmod-load.sh` (shared game, `--dev-mod content/xnet.hmod`) | `PASS`: the package registers `xnet:controller`, `xnet:connector`, `xnet:netcable` and both items; the launch **without** `--dev-mod` says `Unknown block type 'xnet:controller'` / `Unknown item 'xnet:connector_blue'`; `EXIT:0` — `evidence/xnet/e2e-hmod.log` |
| e2e | `build-slot.sh e2e … -- tools/e2e.sh` (`EMBEDDED=1 CONTROL=1`) | **PASS**, `EXIT:0` — `evidence/xnet/e2e.log` |
| selftest | `SELFTEST=1 CONTROL=0 tools/e2e.sh`, same lease | **`FAIL: SELFTEST: the channel moved 16 stone in 160 ticks, so the check is alive`**, `EXIT:1` — `evidence/xnet/e2e-selftest.log` |
| e2e log audit | `python3 ports/tools/check-e2e-logs.py xnet --strict` | `logs=3 ok=3 missing-exit=0 bad-exit=0`, exit **0** |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/xnet` | `ok xnet/notes.md: Skills line present`, `SKILLS GATE: PASS`, exit **0** |
| submission gate | `python3 ports/tools/upstream_ready.py xnet` | **exit 1**, blocked on two things outside this port's tree: `status is pending, not ported` (the ledger row, which this job may not edit) and `add-on whose required parent(s) rftoolsbase are not in the registry` (the upstream `horizon-mods` registry, a submission question). Everything it can read from the port passes: `licence MIT reviewable`, `artifact: ports/xnet/xnet.hnmod`, `artifact built after its sources`, `notes.md has the Skills line`, `pinned to 1d63e0a5`, `e2e: e2e-hmod.log: PASS + EXIT:0` |

### In-game transcript, one file (quoted from `evidence/xnet/e2e.log`)

```
== launch (The End arena, native bundle with embedded content) ==
== control: the same game with no embedded content file ==
  launch: no --dev-mod; the bundle carries its own content
  setblock reply: {"chat":["Unknown block type 'xnet:controller'","...k 4 100 0 xnet:controller<--[HERE]"],"ok":true}
  give reply: {"chat":["Unknown item 'xnet:connector_blue'","give @s xnet:connector_blue 1<--[HERE]"],"ok":true}
  without the embedded file: no block, no item (block 4,100,0 = minecraft:air)
  launch: no --dev-mod; the bundle carries its own content
  embedded content: 29775 B at /tmp/opencode/xnet-home.x6fen8/.horizon-cache/xnet-embedded-content.hmod, identical to content/xnet.hmod
== build the networks ==
  cable at 2,100,0: xnet:netcable[down=false,east=true,north=false,south=false,up=false,west=true]
== A: the item channel moves 20 stone at the jar's default rate ==
  XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all
  XNet controller at 1,100,1: channel 0 item, 2 connector(s)
  XNet controller at 1,100,1: network 1,100,0 2,100,0 3,100,0 4,100,0, 1 channel(s) enabled
  XNet connector at 1,100,0: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all
  XNet connector at 1,100,0: network 1,100,0 2,100,0 3,100,0 4,100,0
  source before: 15, target before: 5
  160 ticks moved 15: source 0, target 20
== A2: /xnet speed 40 slows the same extractor to one item per 40 ticks ==
  XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all
  200 ticks at 40 ticks an operation moved 5 (expected about 5)
== A3: a filter decides what the extractor takes ==
  XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter minecraft:dirt minecraft:cobblestone
  XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter minecraft:dirt
  whitelist dirt over 100 ticks moved 0
  filter cleared: source 0, target 44
  blacklist stone over 100 ticks moved 0, source 4
== B: a cable with no controller moves nothing (control) ==
  source: 4, target: 0
== B2: a controller that touches only a cable has no network (control) ==
  XNet controller at 15,100,1: network none, 1 channel(s) enabled
  source: 4, target: 0
== C: a full destination refuses the items (control) ==
  XNet controller at 24,100,1: channel 0 27,100,0 east insert, 1 item every 10 ticks, priority 0, filter all
  source: 4, target stone: 0, target dirt: 1728
== C2: the higher-priority inserter takes the items ==
  XNet controller at 30,100,1: network 30,100,0 31,100,0 32,100,0 32,100,1 33,100,0, 1 channel(s) enabled
  XNet controller at 30,100,1: channel 0 32,100,1 south insert, 1 item every 10 ticks, priority 5, filter all
  XNet controller at 30,100,1: channel 0 33,100,0 east insert, 1 item every 10 ticks, priority 0, filter all
  priority 5 wins: south 4, east 0
  priority 9 wins: south 4, east 4
== D: the channel, its sides and its interval survive a relaunch ==
  after the relaunch: target 52 (expected 52)
== E: one file — the .hnmod carries the content, and it is the only content mod ==
  content mods in the run's home: /tmp/opencode/xnet-home.x6fen8/.horizon-cache/xnet-embedded-content.hmod
PASS: an item channel moved 20 stone through a cable run … the higher-priority inserter took the items and the lower one only after the priorities changed … and the content came from the embedded copy inside the one delivered .hnmod and was unknown when it could not be written
EXIT:0
```

The `PASS:` line is abridged with `…` because it is one long sentence; the log has it whole.

That is the fail-capable set this slice needs: **with** the one `.hnmod` installed and no
`--dev-mod` the blocks, the items and the transfer all work; **without** the embedded file (write
impossible) both ids are unknown; and `SELFTEST=1` flips the rate assertion so the same scenario
fails with a `FAIL:` verdict and `EXIT:1`.

## Review fixes (2026-11-18 review, rebuilt 2026-11-19 at 0.2.1)

Skills: superpowers/using-superpowers, systematic-debugging, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

**Findings and fixes** (`src/network.rs`):

1. **202 — unbounded, repeated cable walk.** `runtime::walk_network(start, budget, is_wire)` walks
   with a `BTreeSet` and stops at `MAX_NETWORK_VISITS = 4_096`; `run_controllers` reads the
   controller's channels **first** and skips a controller with no non-empty item channel, so a
   controller with nothing to transfer never walks its net.
2. **266 — stale destination.** `run_operation` re-checks `on_network(network, target.connector)` for
   every destination at transfer time (and `run_channel` for the source), so a saved connector whose
   cable was removed receives nothing.
3. **546 — remote diagnostics.** `runtime::diagnostics_permitted(permission, distance)` gates
   `/xnet info` (operator level 2 or the console anywhere, everyone else within `DIAGNOSTIC_REACH` = 6
   blocks), so a network's positions and filter settings are not readable from across the world.
4. **68 — controller positions accumulate.** `runtime::prune_known` drops positions whose block is no
   longer a controller and caps the set at `MAX_KNOWN_CONTROLLERS = 256`; `known_controllers` (the
   readout's only consumer) prunes while it reads.

**Tests.** `runtime::tests::{the_cable_walk_stops_at_its_budget,
a_destination_counts_only_while_it_is_on_the_network, the_known_controller_set_is_pruned_and_capped,
a_remote_diagnostic_needs_reach_or_permission}` — each was run against a stub of the old behaviour
(unbounded walk, always-on-network, no prune, always-allowed) and failed there.

**A harness-facing defect the in-game leg found (fixed here).** `<item:word>` cannot carry
`minecraft:dirt` (a `word` ends at `:`), so `/xnet filter`/`unfilter` never parsed; both now take
`<item:text>` (the usage's last argument). A3 (the filter phase) fails before this change and passes
after it.

**Ladder (0.2.1).** `cargo test` 14 passed · clippy `-D warnings` exit 0 · `fmt --check` exit 0 · two
builds byte-identical · `check` exit 0 (`xnet 0.2.1 …`) · `fits --build 0b14f8a` exit 0.

**In game.** `launcher-game.sh run xnet` → `PASS` + `E2E EXIT:0` (A–E, including the filter phase and
the one-package check); control → `FAIL: the connector … did not register` + `EXIT:1`. Evidence:
`ports/_shared/evidence/xnet-e2e/`.

**Package.** `xnet.hmod` **60,761 B**, sha256
`f0522c24886eef6fe18f3288b288fecf582be08815a41ef5f3e0719b8e6d341d`.

## Slice 2 — the item channel's amount and destination policy (0.2.2)

*The gap this closes*, quoted from [`## Slice boundary and gaps`](#slice-boundary-and-gaps) item 6:

> **`StackMode.STACK`/`COUNT`, `extractAmount`, `count` (stock keeping), `ExtractMode.RANDOM`/`ORDER`,
> `ROUNDROBIN` channel mode**, the tag/meta/component filter toggles and the redstone gates.

The slice takes the **amount one operation carries** (`StackMode.SINGLE`/`STACK`/`COUNT` with
`extractAmount`), the **stock-keeping `count`** on either end, and the **destination policy**
(`ChannelMode.PRIORITY`/`ROUNDROBIN`). The extract-mode slot cursor (`FIRST`/`RND`/`ORDER`), the
tag/meta/component filter toggles and the redstone gates stay gaps — the first needs a saved
per-connector slot cursor, which a block-entity write inside the tick loses at this pin.

**Why the `machines` tier fits it.** It is the item channel's own tick and its saved settings: no
block, item, model or menu is added, and the whole slice is the rules the existing controller,
cable and connector already run. Upstream's `ItemChannelSettings.tickItemHandler`, `insertStack`
and `fetchItem`, and `ItemConnectorSettings`' fields, are the behaviour; the parity legs add no
family the jar does not have.

**Pin.** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (Nightly 2026-11-20). `cargo horizon-mod update
--horizon 0a875da` reported **"none of the 261 items it uses changed"**, so the repin itself is
behaviour-free; the package's `[native]` block now names it.

### The rules, and where they come from

| Rule | Upstream | Here |
|---|---|---|
| `StackMode.SINGLE` | `fetchItem` s = 1 | one item per operation (0.2.1's behaviour) |
| `StackMode.STACK` | s = `stack.getMaxStackSize()`, capped by `fetchItem`'s `maxamount = 64` | `take_amount` = 64, capped by the slot |
| `StackMode.COUNT` | s = `extractAmount`, null → 1 | `extract_amount`, stored 1..=64 (`OPERATION_CAPACITY`) |
| extractor `count` | `tickItemHandler`: `countItems(handler, matcher)` must reach `count`, and only `amount - count` leaves | `take_amount` = min(wanted, slot, matching − count) |
| inserter `count` | `insertStack`: `toinsert = min(total, count - countItems(destination, matcher))` | `accept_amount` = min(amount, count − matching) |
| the count's matcher | `countItems` counts what `getMatcher` accepts; an empty filter accepts everything | `count_matching` counts what the settings' filter accepts (so a `count` with no filter limits the whole container, as upstream) |
| `ChannelMode.PRIORITY` | `insertStack` sets `roundRobinOffset = 0` | `destination_plan` ignores the offset |
| `ChannelMode.ROUNDROBIN` | offset advances once per destination that accepted an item | `next_offset` after the operation; the offset is session state, as upstream's field is in memory |

The saved entry string gained three fields after the priority (`stack`, `amount`, `count`, `-` for
none); `ItemSettings::load` recognises them by the fifth field naming a stack mode, so a 0.2.1 save
loads with the defaults instead of losing its connector settings. The channel's mode is a third
block-entity key (`chN.mode`), written by the same merge that writes the entries.

Commands (the controller screen is still a gap): `/xnet stack <pos> <ch> <conn> <side>
<single|stack|count>`, `/xnet amount … <1..64>`, `/xnet count … <n|->`, `/xnet mode <pos> <ch>
<priority|roundrobin>`. The readout appends the mode and the count: `…, priority 0, filter all,
single`, `…, count`, `…, single, keep 5`, `…, single, stock 5`. The channel line now ends with its
distribution mode (`channel 0 item, 3 connector(s), roundrobin`).

### Red → green

The four tests were written first and run against a stub that reproduced 0.2.1's behaviour (one
item per operation, no count, no rotation, the old save format), so the red is a behavioural
failure, not a missing symbol — `ports/_shared/evidence/xnet/slice2-test-red.log`:

```
test runtime::tests::a_stack_mode_says_how_much_one_operation_carries ... FAILED
test runtime::tests::the_stock_count_limits_both_ends ... FAILED
test runtime::tests::roundrobin_rotates_the_destination_order ... FAILED
test runtime::tests::the_amount_settings_round_trip_and_old_saves_still_load ... FAILED
---- a_stack_mode_says_how_much_one_operation_carries ----
panicked at src/runtime.rs:1109: assertion `left == right` failed
  left: 1
 right: 64
---- the_stock_count_limits_both_ends ----
panicked at src/runtime.rs:1149: assertion `left == right` failed
  left: 1
 right: 15
---- roundrobin_rotates_the_destination_order ----
panicked at src/runtime.rs:1220: assertion `left == right` failed
  left: [1, 2, 3]
 right: [2, 3, 1]
---- the_amount_settings_round_trip_and_old_saves_still_load ----
panicked at src/runtime.rs:1279: assertion `left == right` failed
  left:  Some(ItemSettings { …, filter minecraft:stone, stack_mode: Single, extract_amount: 1, count: None })
 right: Some(ItemSettings { …, filter minecraft:stone, stack_mode: Stack, extract_amount: 1, count: Some(5) })
test result: FAILED. 14 passed; 4 failed
```

Green: `18 passed; 0 failed` (`slice2-test.log`). The glue's new pieces are `count_matching`
(upstream's `countItems`), `move_up_to` (one transaction per operation: extract, insert across the
plan's destinations as far as each accepts, put back what did not arrive) and the per-level,
per-channel round-robin offsets in `Controllers` (pruned with the known-controller set).

### Ladder (0.2.2)

| Step | Command (through `build-slot.sh run --step …`) | Result |
|---|---|---|
| runtime RED | `cargo test` against the stub | 14 passed, **4 failed** — `slice2-test-red.log` |
| runtime GREEN | `cargo test` | **18 passed**, 0 failed — `slice2-test.log`, `sdk-test.log` |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings — `slice2-clippy.log` |
| formatting | `rustfmt --check --config skip_children=true --edition 2024 src/{lib,network,runtime}.rs` | `fmt_exit=0` — `slice2-fmt.log` (trap 27: `cargo fmt` follows `mod`s) |
| package | `rm -f Cargo.lock; cargo horizon-mod build` ×2 | `target/horizon-mod/xnet.hmod`, **`cmp` byte-identical**, **67,820 B**, sha256 `305e8976…b67`, 53 entries, no packed `Cargo.lock` — `slice2-build.log` |
| check | `cargo horizon-mod check xnet.hmod` | `xnet 0.2.2 (native-mod, format native-1/0a875da…/e59da909…, for 26.3)`, **67,820 B**, sha256 `305e8976…b67`, exit 0 — `slice2-check.log` |
| fits the pin | `cargo horizon-mod fits xnet.hmod --build 0a875da` | `0a875da  made for` |
| fits another build | `cargo horizon-mod fits xnet.hmod --build 0b14f8a` | `0b14f8a  fits` — `slice2-fits.log` |
| package audit | `python3 ports/tools/verify-sdk-package.py xnet` | **1/1** (package, runtime byte-identical, no `Cargo.lock`, 18 tests, 0 clippy warnings, check, fits, skills gate) |
| in game | `launcher-game.sh run xnet` (offscreen) | **PASS + `EXIT:0`** — `evidence/xnet-e2e/e2e-slice2.log` |
| control | `GAME=$CONTROL_GAME tools/e2e.sh` | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-slice2-control.log` |
| selftest (A) | `SELFTEST=1` | `FAIL: SELFTEST: the channel moved 16 stone in 160 ticks…`, `EXIT:1` — `e2e-slice2-selftest.log` |
| selftest (slice 2) | `SELFTEST=amount` (F1 with the stack mode left at single) | `FAIL: one operation moved 2 of 20 items, not the whole slot`, `EXIT:1` — `e2e-slice2-selftest-amount.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py xnet-e2e --strict` | `logs=6 ok=6 missing-exit=0 bad-exit=0`, exit 0 |
| skills gate | `python3 ports/tools/check-skills.py --notes ports/xnet` | `Skills line present`, PASS |

### In game (quoted from `e2e-slice2.log`)

```
== F: how much one operation carries, and where it goes ==
== F1: stack mode moves the whole slot in one operation ==
  XNet controller at 37,100,1: channel 0 37,100,0 west extract, 64 items every 200 ticks, priority 0, filter all, stack
  one operation at 200 ticks moved 20 of 20 (single would move 1)
== F2: count mode takes the configured amount per operation ==
  XNet controller at 37,100,1: channel 0 37,100,0 west extract, 16 items every 10 ticks, priority 0, filter all, count
  100 ticks at 16 an operation moved 160 (single would be about 10)
== F3: a stock count caps the destination ==
  XNet controller at 37,100,1: channel 0 40,100,0 east insert, 1 item every 10 ticks, priority 0, filter all, single, stock 5
  stock 5 over 200 ticks: target 5, source 15
== F4: a count on the extractor keeps items in the source ==
  XNet controller at 37,100,1: channel 0 37,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single, keep 5
  keep 5 over 200 ticks: source 5, target 15
== F5: round robin uses both inserters; priority fills one ==
  XNet controller at 37,100,1: channel 0 item, 3 connector(s), roundrobin
  round robin: east 10, south 10
  XNet controller at 37,100,1: channel 0 item, 3 connector(s), priority
  priority: east 0, south 20
== F6: an unknown stack mode is refused and changes nothing ==
== D: the channel, its sides and its interval survive a relaunch ==
  XNet controller at 37,100,1: channel 0 item, 3 connector(s), roundrobin
  XNet controller at 37,100,1: channel 0 37,100,0 west extract, 16 items every 10 ticks, priority 0, filter all, count
  after the relaunch the count-mode channel moved 4 (expected 4)
```

Each assertion can fail, and each has its pair: the whole default leg is the differential for the
control leg (a game without the package cannot register the connector), `SELFTEST=amount` is F1's
counterfactual (the same phase with the stack mode left at `single` moves 2, not 20), and F5's
priority half is the differential *inside* the passing run (the same three inserters, the same
20 items, all to one destination).

### Upstream defects fixed

The parity legs found three carried artefacts that could never work at this pin. Each was proved
from the game's own log, fixed minimally, and is proved by an in-game assertion:

1. **The recipes were in the vanilla ingredient form, which this pin does not parse.** The server
   logged `recipes: invalid ingredient (unresolved tag or malformed input): {"item":"minecraft:redstone"}`
   for every key of all three files: the pin's `Ingredient::parse` reads a string (`"minecraft:x"`)
   or `"#tag"`, not the 1.21.1 `{ "item": … }` / `{ "tag": … }` objects. Fixed by writing the three
   files in the pin's compact form; the declared patterns, keys and results are unchanged.
   A user would notice nothing but a recipe that never appeared in the recipe book.
2. **The `netcable` and `connector` loot tables dropped a block id that has no item** (`"item": false`
   on both blocks, as upstream declares), so breaking a cable dropped nothing. Fixed to drop
   `xnet:netcable_blue` and `xnet:connector_blue` — upstream's table drops the item of the block's
   colour, and this slice has one colour.
3. **The recipes name `c:` convention tags, which no mod at this pin declares** (`c:dyes/blue`,
   `c:chests`, `c:ingots/gold`, `c:nuggets/gold`), so even in the right form they could not match.
   Under NeoForge the loader supplies them. Fixed by declaring the four tags in this package with
   their vanilla members, which also makes them readable by other mods (the ruling's "declare it,
   so the ecosystem finds it under either name"). `c:chests` carries the chest, trapped chest and
   barrel; the game proves the tag is read, not one item: the connector crafts with either chest and
   not with stone.

### Coverage (the parity rule, 2026-11-20)

| Family | State |
|---|---|
| `xnet:controller` block + item | `tested` (P: give, place, loot; the readout in A/F) |
| `xnet:netcable`, `xnet:connector` blocks | `tested` (A/B/C setblock and read-back; P: both refuse an item id, as their files declare; loot drops the blue item) |
| `xnet:netcable_blue`, `xnet:connector_blue` items | `tested` (P: give and read back, craft, loot, and place — `connector_blue` places `xnet:connector` and `netcable_blue` places `xnet:netcable` on end-stone supports, a plain paper places nothing; the chorus_plant survival deviation is in the recut section) |
| recipe `netcable_blue` (16) | `tested` (P: crafted, id + count + string and gold nugget consumed; red dye control) |
| recipe `connector_blue` (1) | `tested` (P: crafted with a chest and with a trapped chest, chest consumed; stone and red-dye controls) |
| recipe `controller` | `tested` (P, two-package game: crafts x1 `xnet:controller` with every ingredient, `rftoolsbase:machine_frame` included, consumed to 0; a stone or stick centre crafts nothing; `SELFTEST=controller` fails naming the observed x1) |
| loot tables (`netcable`, `connector`, `controller`) | `tested` (P: `loot give` each, the declared item arrives) |
| tags `xnet:cables`, `xnet:connectors` | `tested` (P: `execute if items … #tag` with a dirt negative) |
| tag `minecraft:mineable/pickaxe` | `tested` (P: the placed controller matches, dirt does not) |
| tags `c:dyes/blue`, `c:chests`, `c:ingots/gold`, `c:nuggets/gold`, `c:ingots/iron` | `tested` via the recipes (a member matches, a non-member does not; `c:ingots/iron` is declared by this package since 0.2.3) |
| commands `/xnet info`, `channel`, `connector`, `remove`, `speed`, `priority`, `filter`, `unfilter`, `blacklist` | `tested` (A, A2, A3, C2, D) |
| commands `/xnet stack`, `amount`, `count`, `mode` | `tested` (F1–F6) |
| item channel: rate, filter, priority | `tested` (A, A2, A3, C2) |
| item channel: stack mode, count mode, stock/keep, round robin | `tested` (F1–F5, D) |
| item channel persistence | `tested` (D) |
| controller FE buffer + RF cost (1 FE/tick per enabled channel + 2 FE per paid attempt, drain-to-0 stop, recharge) | `tested` (G, G2, G3; buffer persists across the D relaunch) |
| energy channel: FE transport extractor→inserter at the entry rates (cost 1 FE/tick + 2 FE per energy tick, drain stop, capability recharge; receive-only controller extracts nothing) | `tested` (H, H0, H2; kind/sides/rates persist across the D relaunch) |
| energy channel: `minmax` stock level (extractor disabled under the count, inserter disabled at it) | `tested` (AK; `SELFTEST=energyminmax` inverted `EXIT:1`, see `## Energyminmax`) |
| fluid channel: mB transport extractor→inserter at the entry rates (cost 1 FE/tick + 2 FE per due operation every speed×10 ticks, drain stop, reseed resume; persisted across relaunch) | `tested` (Q, Q2, D; named pair: two industrialforegoing animal ranchers, see `## Fluidchannel2`) |
| fluid channel: round-robin distribution (the jar's default), the priority differential, and the `/xnet speed` setter for fluid entries | `tested` (Q3, Q3b, Q3c, D; `SELFTEST=fluidroundrobin`, see `## Fluidroundrobin`) |
| fluid channel: filter (extractor matcher, destination matcher) and `minmax` stock levels (keep on extract, stock on insert) | `tested` (Q4a–Q4d, D; `SELFTEST=fluidfilter`, see `## Fluidfilter`) |
| logic channel (transport on a channel) | `blocked(no SIGNAL-answering block pair in measured trees)` (gap 1 remainder; gate measured upstream threshold semantics instead of level transport — see `## Logicchannel gate`) |
| advanced connector | `tested` in parts since 0.2.8: block, item, FE buffer and 5-tick floor (`## Advancedconnector`), every colour (`## Advancedcolours`), energy/fluid rate ceilings (`## Advancedrate`); the access-side rule stays `not ported` (gap 2) |
| controller and connector screens | `not ported` (gap 3) |
| the other four cable colours, routers, wireless routers | `not ported` (gap 4) |
| antennas, facades, redstone proxy | `not ported` (gap 5) |
| `ExtractMode.RND`/`ORDER` | `tested` (0.2.28 AR; `SELFTEST=extractmode` inverted `EXIT:1`, see `## Extractmode`) |
| the item filter's tag/meta/component matching toggles (`tagsMode`, `metaMode`, `componentMode`) | `tested` (AS: a tags filter drained birch sharing `#minecraft:planks` while stone stayed; metadata and NBT matching each refused a damaged pickaxe a plain filter took, and a fresh pickaxe passed; `SELFTEST=filtermode` inverted `EXIT:1`, see `## Filtermode`) |
| redstone gate on every channel kind's entry (`checkRedstone`, `RSMode`) | `tested` (AQ: ON suppressed then passed the output's held 7, OFF was the inverse, PULSE opened once per rising edge, IGNORED ignored the power, the refusal and readout quoted; `SELFTEST=redstonegate` inverted `EXIT:1`, see `## Redstonegate`) |
| connector colour mask (`context.matchColor`, the other half of `checkRedstone`) | `tested` (0.2.31 AU: with the controller mask red the red-demanding inserter moved 8 stone and the blue-demanding one 0; with the mask blue the blue one 13 more and the red one no more; an empty mask moved nothing; `SELFTEST=colourmask` inverted `EXIT:1`, see `## Colormask`) |
| connector enabled sides (`ConnectorData`, six bits) | `tested` (0.2.32 AV: `/xnet side` off flips the readout and the arm, a new entry is refused, a running entry keeps moving, on accepts and moves again; the mask survives D's relaunch; `SELFTEST=connectorside` inverted `EXIT:1`, see `## Connectorsides`) |
| recipe unlock advancements | `not ported` (gap 7) |

### Limits this slice adds

- A round-robin offset lives in the port's session state, not in the controller's block entity (a
  write inside the tick is reverted at this pin). It restarts at the first destination when the
  world loads or the channel's kind/mode changes, which is what upstream's in-memory field does.
- `StackMode.STACK` takes up to 64, the operation cap; an item whose real max stack is 16 would be
  taken as one 16-stack from the slot, which is what the container allows anyway.
- `extract_amount` is stored 1..=64 (`fetchItem` caps at 64), so a `/xnet amount 100` behaves as 64
  instead of being rejected.
- The `count` is the matcher's total, and an empty filter matches everything: an inserter with
  `stock 5` and no filter stocks the whole destination to five items of any kind, as upstream's
  `countItems(destination, getMatcher())` does.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Recut to 11cd443 — controller recipe and blue place (0.2.3)

*Gap lines closed*, from the coverage table above: `recipe controller
blocked(rftoolsbase:machine_frame)` and the blue items' `blocked(no block-item link…)`.
The parent `rftoolsbase` package now carries `machine_frame`, so the slice re-gates both
surfaces at the new pin and proves them in a two-package game. Adoption note: three
predecessor spawns left the gate logs, the red TDD run, `tools/e2e.sh`/`craft_check.py`
and the content changes on disk; this finish re-verified each from the logs and the
current tree, re-ran the whole ladder fresh, and fixed one fmt hunk and one harness
support mistake (below). Parent tree read-only throughout.

**Pin.** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Census (gate logs
`evidence/xnet-recut-controller/repin-gate*.log`): the move is strictly additive
(hooks 749→819, handles 1,795→1,930, types 1,656→1,834, traits 219→231, functions
63→68, 0 removals; the one reshaped type, `PoseOp`, is not used by this port, and all
265 `uses` entries of 0.2.2 are present unchanged at the new pin).

**Gates.** Controller **OPEN**: `rftoolsbase:machine_frame` (item + recipe) is present
in the current parent package bytes, and this package now declares `c:ingots/iron`
itself (see the defect note). Blue place **OPEN** at `11cd443`: a content item naming
`"block"` places that block (pin `content-mods.md`:551–557; `bigreactors` ships the
same shape at this pin), and the blue item JSONs carry `block` with the blocks naming
`block_item` back. Both were then proved in game, not assumed.

**Parent bytes per leg.** The gate read parent 0.2.6 (`28fbc835…`, 74,391 B). The
parent was rebuilt mid-slice by its owner: every in-game leg below loaded parent
content from 0.2.7 (`9512263f…`, 78,162 B), whose sha the scenario logs once per run
(`PARENT content copy: … sha256=9512263f…`). `machine_frame` is present in both.

### Red → green

Adopted red (`evidence/xnet/repin-11cd443/red-test.log`): 19 passed, **4 failed** —
`the_controller_recipe_centres_on_the_parent_frame`,
`a_stone_centre_crafts_no_controller`, `xnet_declares_the_iron_ingot_tag_its_controller_recipe_names`,
`the_blue_items_place_their_blocks_at_the_new_pin` — against the pre-fix tree. Green
after the fix (content + `runtime.rs` rules): **23 passed** (`recut-test.log`,
forwarded). One fmt hunk in the new test (a collapsed `assert_eq!`) was fixed and
re-checked (`recut-fmt.log`, `FMT_EXIT:0`); no other source byte changed.

### Upstream defect fixed (this slice)

4. **`c:ingots/iron` was declared by no mod at this pin.** The controller recipe names
   `#c:ingots/iron` (and `#c:ingots/gold`, already declared here); under NeoForge the
   loader supplies the `c:` tags, here nothing did — the parent declaration was the
   only reason the pattern could match at all. Fixed by declaring
   `data/c/tags/item/ingots/iron.json` (`minecraft:iron_ingot`) in this package, as
   slice 2 did for the other four tags. A user crafting the controller now needs only
   the parent's `machine_frame`, not the parent's tag file.

### Deviation found in game: cable placement support

The first in-game run failed at `FAIL: cannot place xnet:connector_blue` (`EXIT:1`,
preserved as `evidence/xnet-e2e/e2e-recut-blueplace-fail.log`). Root cause, from the
pin source (not a guess): the cable/connector blocks use the `chorus_plant` template,
whose survival rule (`horizon-world/src/block_survival.rs`, `Rule::ChorusPlant`)
requires a `minecraft:supports_chorus_plant` support below (end-stone family) — the
item-link placement honours survival rules (pin `content-mods.md`:557), so on the
arena's stone floor the placement is refused. Upstream's `BaseBlockItem` places
against any face, so this is a template artefact, and no per-block survival override
for content blocks exists at this pin (`blocked(no content-block survival override
for content blocks at 11cd443)`). The harness therefore gives the two placement cells
end-stone supports with the player clear of the target cells; the item→block link
itself is what the leg asserts, and it passes (below). In a survival world a player
can currently place cables only on end-stone-family supports; creative/`setblock`
placement and the network logic are unaffected.

### Ladder (0.2.3)

Every compile step forwarded-first (`BUILD_LOCAL` unset; unit/clippy/fmt/build/check
all ran on the remote runner). The e2e legs are scoped-local: the forwarded attempt
failed `EXIT:127` (the remote cwd has no `ports/xnet/tools/e2e.sh`, and the script
launches `--offscreen` for its crafting phase, which the far box cannot render), so
each leg ran `BUILD_LOCAL=1 build-slot.sh e2e` in a local slot, as the runner
prescribes for offscreen scripts.

| Step | Command | Result |
|---|---|---|
| runtime RED (adopted) | `cargo test` pre-fix | 19 passed, **4 failed** — `evidence/xnet/repin-11cd443/red-test.log` |
| runtime GREEN | `cargo test --locked --offline` (forwarded) | **23 passed**, 0 failed; `TEST_EXIT:0` — `recut-test.log` |
| lints | `cargo clippy --all-targets --locked --offline -- -D warnings` (forwarded) | `CLIPPY_EXIT:0` — `recut-clippy.log` |
| formatting | `rustfmt --check --config skip_children=true --edition 2024 src/{lib,network,runtime}.rs` (forwarded) | `FMT_EXIT:0` after the one-hunk fix — `recut-fmt.log` |
| package | `rm -f Cargo.lock; cargo horizon-mod build` ×2 (forwarded) | **byte-identical**, 69,785 B (`cmp` clean) — `recut-build.log` |
| check + fits | `cargo horizon-mod check xnet.hmod`; `fits --build 11cd443` with `HORIZON_SDK_BASE` (forwarded) | `xnet 0.2.3 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, 69,785 B, `CHECK_EXIT:0`; `11cd443 made for`, `FITS_EXIT:0` — `recut-check.log` |
| package audit | `python3 ports/tools/verify-sdk-package.py xnet` | **1/1** — `recut-verify-package.log` |
| launcher | `launcher-game.sh build xnet` | `native-11cd443-aeaabcf9060f`; `xnet 0.2.3` compiled in — `recut-launcher-build.log` |
| in game (PASS) | `GAME=<launcher game> tools/e2e.sh` (local slot) | **PASS + `EXIT:0`** — `evidence/xnet-e2e/e2e-recut.log` |
| in game (first blue attempt) | same, before the support fix | `FAIL: cannot place xnet:connector_blue`, `EXIT:1` — `e2e-recut-blueplace-fail.log` |
| selftest (controller) | `SELFTEST=controller` | `FAIL: SELFTEST: the controller crafted xnet:controller x1 where the inverted check demanded nothing`, `EXIT:1` — `e2e-recut-selftest-controller.log` |
| control | `GAME=$CONTROL_GAME` (unmodded) | `FAIL: the connector at 1,100,0 did not register: minecraft:air` (`Unknown block type 'xnet:connector'`), `EXIT:1` — `e2e-recut-control.log` |

**Package.** `ports/xnet/xnet.hmod` **69,785 B**, sha256
`2b6da41cf0b3082c7ddbeb5d53effed458957b082512ff71df119e0f6560c6f7`, 54 entries, no
packed `Cargo.lock`; the packaged `src/runtime.rs` is byte-identical to the tree's.

### In game (quoted from `e2e-recut.log`)

```
PARENT content copy: …/rftoolsbase-content.hmod (38377 bytes, from …/rftoolsbase.hmod sha256=9512263f71b7daba167d7388817f8b015abd9eeaca1ea553d563549624617f3b)
  placed xnet:connector_blue: xnet:connector[down=false,east=false,north=false,south=false,up=false,west=false]
  placed xnet:netcable_blue: xnet:netcable[down=false,east=false,north=true,south=false,up=false,west=false]
  plain paper at 44,100,4: minecraft:air
  16 cables: 4 string + blue dye + gold nugget + 3 redstone -> {"count": 16, "item": "xnet:netcable_blue", "slot": 200}
  connector: 4 blue dye + chest + gold ingot + 3 redstone -> {"count": 1, "item": "xnet:connector_blue", "slot": 200}
  controller: 2 repeaters + comparator + 2 redstone + rftoolsbase:machine_frame + 2 iron ingots + gold ingot -> {"count": 1, "item": "xnet:controller", "slot": 200}
  controller with minecraft:stone instead of rftoolsbase:machine_frame -> nothing -> null
  controller with minecraft:stick instead of rftoolsbase:machine_frame -> nothing -> null
  every carried recipe crafts as declared, the controller included (two-package game)
```

Prior legs A, A2, A3, B, B2, C, C2, F1–F6 and D are green in the same run (the full
transcript is the log). The craft leg asserts the result id/count parsed from the
result slot and that every ingredient — `rftoolsbase:machine_frame` included — was
consumed to 0 in the inventory after the shift-click.

### Changelog (0.2.3, for the registry record)

> **0.2.3 — recut at Horizon 11cd443, and the controller recipe crafts.** The package
> is rebuilt against pin 11cd443 (mixins e59da90, api 0.2); behaviour of the item
> channel is unchanged. The controller recipe now crafts in a game that also loads
> the rftoolsbase package: from 2 repeaters, a comparator, 2 redstone, one
> rftoolsbase:machine_frame, 2 iron ingots and a gold ingot it makes one
> xnet:controller, consuming every ingredient (a stone or stick centre crafts
> nothing). The package also declares the c:ingots/iron tag its recipe names. At this
> pin the blue cable and connector items place their blocks (use them against a
> block; the cable blocks' chorus-plant template currently accepts only
> end-stone-family supports for survival placement).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Energychannel — the controller's FE buffer and cost (0.2.4)

*Gap line closed*, from the coverage table: `energy / fluid / logic channels, the
controller's RF cost — not ported (gap 1)` — the **cost half** of it. The channels
themselves (moving FE/fluids on a channel) stay gap 1's remainder. Full gate log:
`ports/_shared/evidence/xnet-energychannel/gate.log`. Slot status first: 5/5
running, 21 waiting, no orphan xnet lease. Parent `rftoolsbase` read-only: 0.2.7,
78,162 B, sha256 `9512263f…f3b` (logged per run), `machine_frame` present.

**Pin.** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The gate (jar semantics, then pin surfaces)

Upstream at the analysed commit `559b1d9` (shallow clone read, then deleted;
crate lines verified there, not in the brief's stale `Config.java:141-147`,
which at that commit is the antenna ranges):

| Rule | Upstream | Here |
|---|---|---|
| capacity / receive | `Config.java:75-77` 100,000 FE; `:78-80` 1,000/tick; storage `TileEntityController.java:134` receive-only, saved under NBT `energy` (`:417,444`) | `ModEnergyBuffer{100000, max_insert 1000, max_extract 0, insert all faces, extract none}` declared for `xnet:controller` in `register` |
| tick cost | `TileEntityController.java:290-300`: per **enabled** channel, `checkAndConsumeRF(1)` before its tick; `controllerRFT`=0 (`Config.java:125-127`) | same order in `run_controllers`: pay 1 per enabled channel, only paid channels run |
| refuse | `checkAndConsumeRF:316-326`: short buffer consumes **nothing**, channel does not tick | `runtime::consume` returns `None`; buffer untouched |
| enabled | `ChannelInfo.java:84-87,100-102,113-115`: enabled unless type `none` (entries or not; screen toggle not ported) | closed in 0.2.33 (`## Channelenabled`): the saved per-channel boolean gates the tick and its cost; `runtime::enabled_channels` counts non-`none` and enabled |
| operation cost | `ItemChannelSettings.java:304-316`: 2 FE paid **per candidate attempt** (a matching slot with something to take), before the insert, spent even when the insert moves nothing; unaffordable stops that extractor | paid in `run_operation` before `move_up_to`, per slot with `take > 0`; each payment bumps the session counter `/xnet info` reports |

Pin surfaces, all present at `11cd443`: `Registrar::block_energy` and the default
`ENERGY` capability (`horizon-mod-vocab` `energy_capability.rs:12-35`,
`containers.rs:233-251` — the amount lives in the entity's saved compound under
`energy`); the engine's buffer store and face/limit rules (pin
`native_energy.rs:12-89`); the fluxnetworks precedent for declaring a buffer
(`ports/fluxnetworks/src/lib.rs:129-156,1622`). Deductions merge that same
`energy` key once per tick at `level_tick_post` (a write inside the controller's
own tick is reverted at this pin); channel merges never touch it. Recharge in
the harness is `/xnet charge` (operator, like the other editors): capped
inserts through the controller's own `ENERGY` handler in one transaction — the
surface a generator or energy channel pushes into. No FE source block ships in
this package or the parent content, so no external charger leg exists yet.

### Red → green

Behavioural stub first (saturating consume, uncapped charge, entry-counted
enabled): **23 passed, 4 failed** forwarded (`red-test.log`). Green after the
real rules: **27 passed** (`test.log`, forwarded). Clippy `-D warnings` exit 0
after collapsing one nested `if` (`clippy.log`); fmt exit 0 after four hunks
(`fmt.log`). All forwarded-first (`BUILD_LOCAL` unset); the e2e legs are
scoped-local after a logged forwarded failure at the exact e2e step (EXIT:1,
`e2e-forwarded.log`: the remote cwd has no `ports/xnet/tools/e2e.sh` path the
guard expects, `GAME` does not forward, and the script is `--offscreen` —
the recut slice precedent). Two harness races were found and fixed in game,
each preserved: the first PASS attempt failed its destination tie-in
(`e2e-energy-fail.log`) while the formula itself was exact (245 = 205 + 20×2) —
the tie-in compared against the window delta instead of the counter total; the
first SELFTEST attempt failed a destination-empty guard placed after enabling
(`selftest-flake1.log`). Both were harness assertions, not port behaviour.

### In game (phase G, quoted from `e2e-energy.log`, EXIT:0)

```
  XNet: charged 44,100,7 with 600 FE (600 FE stored)
  XNet controller at 44,100,7: energy 600/100000 FE, 0 operation(s), tick 3012
  buffer 587 -> 336 FE over 209 ticks with 21 paid operation(s): drop 251 FE, jar formula 209*1 + 21*2 = 251; destination holds 22 stone
  drained: buffer 0, 50 paid operation(s), source 14, destination 50
  50 ticks unpowered: buffer 0, 50 operation(s), source 14, destination 50
  recharged 500 FE: destination 50 -> 55, buffer 435 FE, 55 operation(s)
```

The `(buffer, operations, tick)` snapshot is one `/xnet info` line, so the
window arithmetic is exact by construction and cross-checked against the
destination chest (22 stone = the counter's total within the one-operation
read window). The buffer also survives the D relaunch in the same run
(`energy 96441/100000 FE` after relaunch). Counterfactuals, each in its own
leased run: `SELFTEST=energy` → `FAIL: SELFTEST: the observed buffer drop was
246 FE over 206 ticks and 20 operations (the jar formula demands 246), so the
check is alive`, `EXIT:1` (`e2e-energy-selftest.log`); unmodded control →
`FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1`
(`e2e-energy-control.log`). Sight: the harness is headless `--offscreen` with
no screenshot asserted for this slice, so no visual check is claimed; every
number above is a parsed `ctl`/chat value.

### Ladder (0.2.4)

| Step | Result |
|---|---|
| runtime RED (stub) | 23 passed, **4 failed** — `evidence/xnet-energychannel/red-test.log` |
| runtime GREEN | **27 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` — `clippy.log`, `fmt.log` (forwarded) |
| build ×2 | byte-identical (`BUILD2_IDENTICAL`) — `build.log` (forwarded) |
| check + fits | `xnet 0.2.4 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, 73,852 B, `CHECK_EXIT:0`; `11cd443 made for`, `FITS_EXIT:0` — `check.log` (forwarded) |
| package audit | `verify-sdk-package.py xnet` **1/1** — `verify-package.log` |
| launcher | `native-11cd443-f3a30e488d46`, xnet 0.2.4 compiled in — `launcher-build.log` |
| in game (PASS) | **PASS + `EXIT:0`**, A–F, G–G3, D, P, E in one run — `evidence/xnet-e2e/e2e-energy.log` |
| selftest (energy) | `FAIL: SELFTEST: the observed buffer drop was 246 FE…`, `EXIT:1` — `e2e-energy-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-energy-control.log` |

**Package.** `ports/xnet/xnet.hmod` **73,852 B**, sha256
`136c6d485e4b4810c455a506219feba92cd558c27c2a74b718504748924e9b26`, 54 entries,
no packed `Cargo.lock`; packaged `src/runtime.rs` byte-identical to the tree.

### Changelog (0.2.4, for the registry record)

> **0.2.4 — the controller is powered.** The controller now carries its FE
> buffer (100,000 FE, charged from any side at up to 1,000 FE a tick) and pays
> the jar's cost: 1 FE per tick for each enabled channel plus 2 FE for each
> operation a channel attempts, so an unpowered controller's channels stop
> moving items while the source keeps them, and charging resumes movement.
> `/xnet info` reports the buffer, the paid-operation count and the tick;
> `/xnet charge` fills a controller through its energy capability (the path a
> generator or energy channel uses). Energy, fluid and logic channels that
> move FE, fluids or redstone on a channel are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Energytransport — moving FE on a channel (0.2.5)

*Gap line closed*, from the coverage table:
`energy / fluid / logic channels (transport on a channel) — not ported
(gap 1 remainder)` — the **energy** part of it. Fluid and logic channels
stay gap 1's remainder. Full gate log:
`ports/_shared/evidence/xnet-energytransport/gate.log`. Slot status
first: 5/5 running, ~20 waiting, no orphan xnet lease. Siblings
read-only throughout, sha logged per run in the e2e log: `rftoolsbase`
0.2.7 `9512263f…` (78,162 B) and `fluxnetworks` (188,574 B, sha256
`65bfdad0…4271`).

**Pin.** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The gate (upstream cost shape, then named pin surfaces)

Upstream at the analysed commit `559b1d9` (shallow clone read for this
gate, then deleted; file and line verified there):

| Rule | Upstream | Here |
|---|---|---|
| operation cost | `EnergyChannelSettings.tick:84-86`: `checkAndConsumeRF(controllerOperationRFT)` is the tick's first act — **2 FE paid once per energy-channel tick**, before distribution, spent whether or not a producer holds FE; unaffordable returns | paid in `run_energy_channel` before any transfer; the paid tick bumps the session counter `/xnet info` reports, so one enabled energy channel still reads `drop = ticks*1 + ops*2` (G formula), with `ops` = paid energy ticks |
| channel cost | `TileEntityController.tickServer:290-300`: 1 FE per enabled channel before its tick (0.2.4) | unchanged; an `energy` channel is enabled like `item` (`enabled_channels` counts every non-`none` kind) |
| rates | per-connector `rate` or `Config.maxRfRateNormal` = **10,000 FE/tick** (`Config.java:104-106`; `EnergyChannelSettings.java:288-296`); producers offer `min(rate, held)`, consumers take `min(rate, remaining)` (`:135,192`), producers debited only what consumers took (`:157-168`): FE is conserved per tick | `EnergySettings{mode, priority, rate = 10,000}`; one `move_energy` per extractor→inserter pair bounded by both rates, atomic in one transaction |
| settings | `EnergyConnectorSettings.java:38-42`: mode INS/EXT, priority (default 0), rate nullable, minmax nullable | mode/priority/rate kept; **minmax (stock level) stays a gap**, as the brief's minimum allows |

Pin surfaces, all present at `11cd443`: the `ENERGY` capability handler
(`amount/capacity/insert/extract`, sdk `energy_capability.rs:12-24`) and
`move_energy` (`:84-104`, one transaction) — the fluxnetworks precedent
(`ports/fluxnetworks/src/lib.rs:2744-2754`). **Source surface named:**
a fluxnetworks `basic_flux_storage` declares insert **and extract**
(`max_extract` 20,000/call, all faces; `buffer_of` lib.rs:144-157,
sizes runtime.rs:22-23), is set to a known FE by its operator command
`/fluxnetworks energy <amount> <pos>` (exact, clamped, lib.rs:3030-3046)
and read back parsed by `/fluxnetworks info` (`buffer/capacity FE … t=`,
lib.rs:1093-1107). The empty sink is a second storage (its own network,
its cycle inert with no plug placed: `plan_cycle` runtime.rs:185-243).
This package's own controller stays **receive-only** (`max_extract: 0`,
lib.rs:54) and rftoolsbase's machine buffer likewise — no extract is
invented on either; the e2e re-verifies the refusal in game (H0).
`/xnet charge` now also charges any `ENERGY`-answering block through its
capability (the recharge leg), its controller wording unchanged.

**Deviation (recorded):** upstream fills each extractor connector's own
buffer through its receive-only, allowance-gated handler
(`ConnectorTileEntity.java:263-294`, its `extractEnergy` returns 0 at
`:355`) — a source must *push* into the connector, and nothing in the
repo extracts from a source. The port pulls directly through the
`ENERGY` capability `extract`, per the gate's named surface. The
observable difference is only for pull-only sources (a passive storage
moves FE here and not upstream); rates, costs and conservation match.

### Red → green

Tests first for the missing surface (forwarded): **27 compile errors**
(`ChannelType::Energy`, `EnergySettings`, `EnergyEntry`, the order and
offer rules did not exist), exit 101 — `red-test.log`. Green after the
implementation: **32 passed** (`test.log`, forwarded). One stale
assertion in the older name test (`named("energy")` was `None`) was
updated to the landed truth in the same step. Clippy `-D warnings` exit
0 (`clippy.log`); fmt exit 0 forwarded after applying the forwarded
check's hunks locally — the forwarded fmt step does not sync source
back (verified: the local file was unchanged after the remote apply),
so the same rustfmt ran locally and the forwarded `--check` re-passed
(`fmt.log`). All compile steps forwarded-first (`BUILD_LOCAL` unset);
the e2e legs are scoped-local after a logged forwarded failure at the
exact e2e step (EXIT:1, `e2e-forwarded.log`: the remote has no `GAME` —
the energychannel slice precedent verbatim). Two harness artefacts were
found in game and preserved: the first PASS attempt failed F1
transiently (attempt 2, `e2e-energytransport-retry1.log`, passed with
no source change; attempt 3 is the clean PASS), and attempt 2's
pre-window sink (49,200 FE) included setup ticks at the
fresh-connector default rate before `/xnet rate` ran; the harness now
sets the extractor's rate before the inserter exists, and the clean
run's pre-window numbers are exact too (below).

### In game (phase H, quoted from `e2e-energytransport.log`, EXIT:0)

Two-native game: xnet 0.2.5 + fluxnetworks 0.2.15 launcher exports
merged (`native-mods.json` mods `[xnet 0.2.5, fluxnetworks 0.2.15]`,
identical `horizon-client`), rftoolsbase content as `--dev-mod` for P.
Sibling shas logged at the head of the run (`PARENT … 9512263f…`,
`FLUX … 65bfdad0…`).

```
  extractor on the charged controller: sink 0 FE, source controller 100000 FE
  source known FE: 100000 (parsed), sink 0
  frozen: source 80800 FE, sink 19200 FE, 198 paid operation(s), buffer 0
  window: 50 paid energy tick(s) at 100 FE/tick: source lost 5000 FE, sink gained 5000 FE, expected 5000; buffer 0 + 150 charge - (1+2)*50 = 0 (held 0)
  drained window: source 250 -> 0 FE, sink gained 250 FE
  sink stopped at 24450 FE with the source drained
  recharged window: source 250 -> 0 FE, sink gained 250 FE
```

The frozen snapshots are taken at a drained-to-0 controller buffer,
where no readout can move, so the window arithmetic is exact by
construction: the 600 FE burn is 198 paid ticks × 100 FE/tick = 19,200
FE in the sink (the last 6 FE pay channel-only ticks at the tail), the
150 FE window pays exactly 50 ticks (150 = 50×(1+2)) moving 5,000 FE
source→sink with the buffer ending at 0, the 250 FE drain moves
100+100+50 and stops, and the capability recharge (`/xnet charge` on
the storage: `charged 43,100,8 with 250 FE (250 FE stored)`) resumes
exactly 250 FE. H0 re-verifies the gate in game: an extractor facing a
charged 100,000 FE xnet controller moves 0 FE and leaves its buffer at
100,000. Counterfactuals, each its own leased run:
`SELFTEST=energychannel` →
`FAIL: SELFTEST: the energy channel moved 5000 FE into the sink (source
lost 5000 FE) in 50 paid ticks at 100 FE/tick, so the check is alive` +
`EXIT:1` (`e2e-energytransport-selftest.log`); unmodded control →
`FAIL: the connector at 1,100,0 did not register: minecraft:air`,
`EXIT:1` (`e2e-energytransport-control.log`). Legacy legs A–C2, F1–F6,
G–G3 (the 251 FE drop), D (including the energy channel's kind, sides
and rates across the D relaunch), P (controller craft on
`rftoolsbase:machine_frame`, blue place) and E are green in the same
run. Sight: the harness is headless `--offscreen` with no screenshot
asserted for this slice, so no visual check is claimed; every number
above is a parsed chat/`ctl` value.

### Ladder (0.2.5)

| Step | Result |
|---|---|
| runtime RED (tests first) | 27 compile errors, exit 101 — `evidence/xnet-energytransport/red-test.log` |
| runtime GREEN | **32 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` forwarded — `clippy.log`, `fmt.log` |
| build ×2 | byte-identical (`BUILD2_IDENTICAL`), 77,338 B — `build.log` (forwarded) |
| check | `xnet 0.2.5 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, `CHECK_EXIT:0` — `check.log` (forwarded) |
| fits | `11cd443 made for`, `FITS_EXIT:0` — `fits.log` (forwarded; `HORIZON_SDK_BASE` exported inside the command, after one logged attempt without it exited 2) |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 — `verify-package.log` |
| launcher | `native-11cd443-7b3bcc55f3ab` (xnet 0.2.5) + `native-11cd443-6b6ad2a8cbe7` (fluxnetworks 0.2.15), merged export `xnet-energytransport` — `launcher-build-*.log` |
| in game (PASS) | **PASS + `EXIT:0`**, A–C2, F, G–G3, H0, H, H2, D, P, E in one run — `evidence/xnet-e2e/e2e-energytransport.log` |
| selftest (energychannel) | `FAIL: SELFTEST: the energy channel moved 5000 FE…`, `EXIT:1` — `e2e-energytransport-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-energytransport-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (17 ok); `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.5**, **77,338 B**, sha256
`cd61d2dbdec71784ec26bed3d809691530d3fe4b37168d8590334f96b92d4d0a`, 54
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR); no registry
entry touched.

### Changelog (0.2.5, for the registry record)

> **0.2.5 — energy channels move FE.** A channel of kind `energy` now
> carries FE from the block behind an extractor connector to the block
> behind an inserter, at each side's rate in FE per tick (default
> 10,000, the jar's `maxRfRateNormal`; `/xnet rate` sets it), highest
> priority first. The controller pays the jar's energy-channel cost —
> 1 FE per tick for the enabled channel plus 2 FE once per energy tick
> before distribution — so an empty source stops the flow while the
> cost still runs, and `/xnet info`'s paid-operation count stays exact.
> `/xnet charge` fills any energy-answering block through its
> capability, the surface a generator uses. Fluid and logic channels
> are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Fluidchannel gate — audit-only, blocked (no bump; 0.2.5 stays)

*Gap line addressed*: `fluid / logic channels (transport on a channel) —
not ported (gap 1 remainder)` — the **fluid** part, gate-first. Full gate
log: `ports/_shared/evidence/xnet-fluidchannel/gate.log`. Slot status
first: 0/5 running, 0 waiting, no orphan xnet lease (provider-outage
batch checked, nothing to adopt). Siblings read-only throughout, sha
logged per run: `rftoolsbase` 0.2.7 (79,643 B, `f167aebc…`) and
`fluxnetworks` 0.2.15 (193,422 B, `35faaf79…`) — both rebuilt since the
0.2.5 slice, versions unchanged. Upstream clone read at the analysed
commit `559b1d9` for the gate, then deleted.

**Pin.** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The gate (upstream cost/tick shape, pin surface, named pair or blocked)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| tick shape | `FluidChannelSettings.java:105-121`: `delay` resets to 1200, acts when `delay % 10 == 0`, `d = delay/10`; extractor runs when `d % speed == 0`. `FluidConnectorSettings.java:69` speed default 2 → one operation every **20 ticks** | not implemented (blocked below) |
| operation cost | `FluidChannelSettings.java:139-145`: `checkAndConsumeRF(controllerOperationRFT)` is the handler's first act — **2 FE paid once per due extractor operation**, spent even when the source simulates empty; `Config.java:131-133` = 2 | would reuse the H ledger: 1 FE/tick channel cost (`TileEntityController.java:299`) + 2 FE per paid operation |
| rate / transfer | `FluidConnectorSettings.java:129-131` rate null → `Config.maxFluidRateNormal` = **1,000 mB** (`Config.java:110-112`); simulate drain of matcher at rate, fill consumers each capped by their own rate (`:217`), execute-drain only what was inserted, remainder stays (`:157-169,180-189`): source lost == sink gained per operation | `FLUIDS` extract/insert in one transaction would debit only what the sink accepted |
| settings | `FluidConnectorSettings.java:64-70`: mode INS default, priority 0, rate/minmax null, speed 2, filter empty (matcher null = any fluid, `:210-217`); channel mode default ROUNDROBIN (`FluidChannelSettings.java:49`) | mode/priority/rate/speed would mirror `EnergySettings` |

Pin surfaces, all present at `11cd443`: `FLUIDS` capability
(`horizon-mod-vocab` `fluid_capability.rs:236-244`) with
`ResourceHandler<FluidResource>` `size/resource/amount/capacity/
insert/extract` (`:248-298`); `Registrar::block_fluids`
(`default_capabilities.rs:38,43`). A vanilla cauldron also answers
`FLUIDS` by position, but whole levels only (game `native_fluids.rs:
41-43,61-63`) — not a package tank and not rate-exact mB; recorded in
the gate log, not used as the named pair.

**Named pair measurement (tree census, `FLUIDS|block_fluids|
FluidResource|tank|fluid`):** `ports/rftoolsbase/src+data+assets` —
0 hits; `ports/fluxnetworks/src+data+assets` — 0 hits (its `.horizon/
sdk` vendored copies are SDK, not port code); `ports/xnet/src` — 0
except the gap assertions (`runtime.rs:1424-1426,1871`). Neither
sibling nor this package ships a tank block answering `FLUIDS`
extract+insert, and the jar carries none to invent. Own controller
fluid refusal re-verified: `src/lib.rs:49-58` declares only the
receive-only `block_energy` (`max_extract: 0`, extract faces none),
no `block_fluids` for `xnet:controller` anywhere — `FLUIDS` at the
controller answers none, so nothing extracts from it by construction.

**Verdict: `blocked(no FLUIDS tank block answering extract+insert in
rftoolsbase/fluxnetworks trees)`** — audit-only per the brief. No
version bump (0.2.6 not used), no source change; the 0.2.5 ladder and
legs were re-run green instead (below). Context for a re-scoped gate:
other campaign ports do declare `block_fluids` (census in the gate
log: actuallyadditions, enderstorage, industrialforegoing, …) — naming
one as the second package is an orchestrator re-scope, not this slice.

### Ladder (0.2.5 unchanged, kept green)

Forwarded-first (`BUILD_LOCAL` unset) for every compile step; e2e
scoped-local after the logged forwarded failure at the exact e2e step
(EXIT:1, `evidence/xnet-fluidchannel/e2e-forwarded.log`: remote has no
local GAME/CTL — the energytransport precedent verbatim).

| Step | Result |
|---|---|
| unit | **32 passed**, `TEST_EXIT:0` — `evidence/xnet-fluidchannel/test.log` (one logged retry: my first forwarded attempt passed `--locked`, which the remote copy cannot satisfy without a synced lockfile, exit 101 → corrected unlocked run, same log) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` |
| build ×2 | byte-identical (`BUILD2_IDENTICAL`), 77,338 B, sha256 `cd61d2db…4d0a` |
| check / fits | `xnet 0.2.5`, `CHECK_EXIT:0`; `11cd443 made for`, `FITS_EXIT:0` (build+check chained in one lease: the remote copy carries no `target/`) |
| verify-package | 1/1, exit 0 |
| launcher | xnet `native-11cd443-7b3bcc55f3ab` + fluxnetworks (fresh builds), merged export `xnet-fluidchannel` (mods `[xnet, fluxnetworks]`, `horizon-client` sha `61560ea7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–C2, F, G–G3, H0, H, H2, D, P, E in one run — `evidence/xnet-e2e/e2e-fluidchannel-keepgreen.log` |
| selftest (energychannel) | `FAIL: SELFTEST: the energy channel moved 5000 FE into the sink (source lost 5000 FE) in 50 paid ticks at 100 FE/tick, so the check is alive`, `EXIT:1` — `e2e-fluidchannel-selftest.log` (first attempt hit the pre-existing G read-window race, 20 stone vs 22 ops; re-run clean, no source change) |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-fluidchannel-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (20 ok); `check-slice.py xnet --strict` exit 0; `check-skills.py --notes` PASS |

In-game H this run: frozen source 80,700 / sink 19,300 at 199 paid
operations; window 50 paid ticks at 100 FE/tick, source lost 5,000 =
sink gained 5,000, buffer `0 + 150 − (1+2)×50 = 0`; drain window 250 →
0 with sink gaining exactly 250 then stopping at 24,550; capability
recharge resumes exactly 250. H0 re-verifies the receive-only
controller moves nothing. Sight: headless `--offscreen`, no screenshot
asserted; every number is a parsed `ctl`/chat value.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Fluidchannel2 — moving fluid on a channel (0.2.6)

*Gap line closed*, from the coverage table: `fluid channel (transport on
a channel) — blocked(no FLUIDS tank block answering extract+insert in
rftoolsbase/fluxnetworks trees)` — the **fluid** part of gap 1. The
logic channel stays gap 1's remainder. Full gate log:
`ports/_shared/evidence/xnet-fluidchannel2/gate-census.log`. Slot status
first: 1/5 running (another port), 0 waiting, no orphan xnet lease
(provider-outage batch checked, nothing to adopt). Siblings read-only
throughout, sha logged per run in the e2e log: `rftoolsbase` 0.2.7
(79,643 B, `f167aebc…`), `fluxnetworks` 0.2.15 (193,422 B,
`35faaf79…`), `industrialforegoing` 0.2.37 (742,179 B, `f5450535…` —
the census read 0.2.36 `eaaee5f7…` (726,961 B); the sibling was rebuilt
mid-slice by its owner and the rancher surface lines below were
re-verified unchanged in the new tree).

**Pin.** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The re-scoped gate (census first, then the named pair)

All three candidates were censused read-only for `block_fluids`
declarations (block id, faces, capacities, insert/extract lists, and a
known-mB set/read route), file and line in the gate log:

| Candidate | Surface measured | Verdict |
|---|---|---|
| `actuallyadditions` 0.2.38 (`90a3354e…`, 522,524 B) | `canola_press` press.rs:87,130-137 output-only 2,000 mB; `coffee_machine` coffee.rs:78,127-134 fill-only 4,000; `fermenting_barrel` barrel.rs:89,106-116 tank0 in / tank1 out, 2,000 ea; `oil_generator` oil.rs:86,116-122 fill-only 2,000; `fluid_collector` fluid.rs:77,104-110 drain-only 8,000; `fluid_placer` fluid.rs:79,114-120 fill-only 8,000; `/actuallyadditions fill` support.rs:2699-2700 | pair exists in principle (collector→placer, barrel tank1→coffee/placer) but every source is seeded only by its own process tick — no exact known-mB setter for a source tank, and the placer spends 1,000 mB a firing when its front cell is replaceable |
| `enderstorage` 0.2.10 (`57e9c3ad…`, 74,865 B) | `ender_tank` support.rs:47,898,932-939: one 16,000 mB tank (`runtime.rs:893`), every face, inputs and outputs `[0]`; readout `/enderstorage info` support.rs:2648-2662 parsed mB | bidirectional with a parsed readout, but no setter command (freq/info only, support.rs:949-956), bucket fill is its recorded pin gap (`notes.md:904` of that port), seeding needs a `data merge`, and same-frequency tanks share one store so the pair needs two frequencies |
| `industrialforegoing` 0.2.36→0.2.37 (`eaaee5f7…`→`f5450535…`) | `animal_rancher` animalrancher.rs:46, `tanks()` :100-115: one 8,000 mB tank (`rancher.rs:36`), every face, inputs and outputs `[0]` (Titanium BOTH); `/industrialforegoing milk` setter (lib.rs:699 in 0.2.37, :687 in 0.2.36) writes the tank exact, clamped; `/industrialforegoing info` readout animalrancher.rs:656 parses `capability {fluid} {mB} mB`; its own `drain` extracts through the declared capability (:584-611) | **named pair** (below) |

**Named pair: source = `industrialforegoing:animal_rancher` seeded to a
known mB by its own `/industrialforegoing milk` command (milk fluid
declared at dissolution.rs:66-68, lib.rs:338-339), sink = a second
`animal_rancher`, empty.** Two measured facts make the insert side safe
at this pin: the engine `horizon:fluids` handler takes a mod tank for
any fluid without components (the actuallyadditions barrel header,
`barrel.rs:11-16`, citing the pin's `game_holds`), and the rancher's own
tick rewrites its tank only when its own work changed it
(animalrancher.rs:287-288) while an unpowered rancher with no animal
behind it is inert (`rancher.rs:285-290`), so neither tank moves except
through the channel. No tank was invented in this package (the jar
carries none) and no vanilla cauldron was used.

### The rules, and where they come from

| Rule | Upstream @559b1d9 (prior gate) | Here |
|---|---|---|
| tick shape | `FluidChannelSettings.java:105-121`: acts every 10 ticks, extractor due when the quotient is a multiple of its speed; speed default 2 (`FluidConnectorSettings.java:69`) → one operation every **20 ticks** | `fluid_interval(speed) = speed×10`; due by the extractor's phase (`phase_of`, as the item channel) |
| operation cost | `FluidChannelSettings.java:139-145`: 2 FE paid once per due extractor operation, before the transfer, spent even when the source simulates empty | paid in `run_fluid_channel` per due extractor before any transfer; each payment bumps the session counter `/xnet info` reports |
| channel cost | 1 FE/tick per enabled channel (`TileEntityController.java:299`, 0.2.4) | unchanged; a `fluid` channel is enabled like `item`/`energy` |
| rate / transfer | rate null → `Config.maxFluidRateNormal` **1,000 mB** (`Config.java:110-112`); simulate-drain, fill consumers each capped by their own rate, execute-drain only what was inserted: source lost == sink gained | `FluidSettings{mode, priority, rate = 1,000, speed = 2}`; one `move_resources` per extractor→inserter pair over `FLUIDS`, bounded by both rates, atomic in one transaction |
| settings | `FluidConnectorSettings.java:64-70`: mode, priority, rate, speed, empty filter (any fluid), minmax; channel mode default ROUNDROBIN (`FluidChannelSettings.java:49`) | mode/priority/rate/speed kept (`/xnet rate` sets the mB rate); **filter, minmax and round-robin distribution stay gaps** (below) |

### Red → green

Tests first for the missing surface (forwarded): **42 compile errors**
(`ChannelType::Fluid`, `FluidSettings`, `FluidEntry`, `fluid_interval`,
`fluid_offer`, the order rules did not exist), `TEST_EXIT:101` —
`red-test.log`. Green after the implementation: **38 passed**
(`test.log`, forwarded; re-run after the fmt hunks on the final tree).
Two stale assertions that `fluid` was unnamed were updated to the landed
truth in the same step. Clippy `-D warnings` exit 0 forwarded
(`clippy.log`); fmt exit 0 forwarded after applying its four hunks
locally (`fmt.log`). All compile steps forwarded-first
(`BUILD_LOCAL` unset); the e2e legs are scoped-local after a logged
forwarded failure at the exact e2e step (EXIT:1, `e2e-forwarded.log`:
the remote has no local GAME/CTL — the energychannel, energytransport
and fluidchannel precedents verbatim).

### In game (phase Q, quoted from `e2e-fluidchannel2.log`, EXIT:0)

Three-native game: xnet 0.2.6 + fluxnetworks 0.2.15 +
industrialforegoing 0.2.37 launcher exports merged (`native-mods.json`
mods `[xnet 0.2.6, fluxnetworks 0.2.15, industrialforegoing 0.2.37]`,
identical `horizon-client`), rftoolsbase content as `--dev-mod` for P.
Sibling shas logged at the head of the run (`PARENT … f167aebc…`,
`FLUX … 35faaf79…`, `IF … f5450535…`).

```
  source known mB: 8000 (parsed, industrialforegoing:milk), sink 0
  window: 4 paid fluid operation(s) at 1000 mB per operation: source lost 4000 mB, sink gained 4000 mB, expected 4000; buffer 0 + 88 charge - (80*1 + 4*2) = 0 (held 0)
  drained window: source 250 -> 0 mB, sink gained 250 mB
  sink stopped at 4250 mB with the source drained
  reseeded window: source 1000 -> 0 mB, sink gained 1000 mB
```

The window is frozen H-style: both entries were added while the buffer
was 0 (nothing can pay, so nothing moves), then exactly 88 FE was
charged. Any 20 consecutive paid ticks contain exactly one due
operation, so 88 FE = 80 channel ticks × 1 FE + 4 due operations × 2 FE
at the jar defaults (1,000 mB, every 20 ticks) — the buffer ending at 0
with 4 paid operations proves the tick count, and each paid operation
moved exactly 1,000 mB source→sink with the transported fluid read back
as milk on both tanks. Resets: a 250 mB seed drains exactly 250 and the
sink stops at 4,250 mB; reseeding to 1,000 mB resumes exactly 1,000 mB.
Counterfactuals, each its own leased run: `SELFTEST=fluidchannel` →
`FAIL: SELFTEST: the fluid channel moved 4000 mB into the sink (source
lost 4000 mB) in 4 paid operations at 1000 mB per operation, so the check
is alive` + `EXIT:1` (`e2e-fluidchannel2-selftest.log`); unmodded
control → `FAIL: the connector at 1,100,0 did not register:
minecraft:air`, `EXIT:1` (`e2e-fluidchannel2-control.log`). Legacy legs
A–C2, F1–F6, G–G3, H0, H, H2 (frozen source 80,700 / sink 19,300 FE at
199 paid operations; 50-tick window 5,000 FE conserved), D (including
the fluid channel's kind, sides, rates and interval across the D
relaunch), P (controller craft on `rftoolsbase:machine_frame`, blue
place) and E are green in the same run. Sight: the harness is headless
`--offscreen` with no screenshot asserted for this slice, so no visual
check is claimed; every number above is a parsed chat/`ctl` value.

**Gaps this slice leaves:** the fluid filter (an empty upstream filter
accepts any fluid, which is all that moves), `minmax` stock levels on
fluid entries, round-robin distribution on a fluid channel (upstream's
default; the pass always uses priority order, as the energy channel
does), a `/xnet speed` setter for fluid entries (speed is stored and
defaults to 2; the speed command still serves item intervals), and
multi-tank sources/sinks beyond what `move_resources` index order
reaches from the connector's face (proven here on the rancher's single
tank). The logic channel stays gap 1's remainder.

### Ladder (0.2.6)

| Step | Result |
|---|---|
| runtime RED (tests first) | 42 compile errors, `TEST_EXIT:101` — `evidence/xnet-fluidchannel2/red-test.log` |
| runtime GREEN | **38 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` forwarded |
| build ×2 | byte-identical (`BUILD2_IDENTICAL`), 80,100 B |
| check | `xnet 0.2.6 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `11cd443 made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 38 passed / clippy 0) |
| launcher | xnet `native-11cd443-22916449c8fd`, fluxnetworks `native-11cd443-6b6ad2a8cbe7`, industrialforegoing `native-11cd443-55143ca0b425`, merged export `xnet-fluidchannel2` (mods `[xnet 0.2.6, fluxnetworks 0.2.15, industrialforegoing 0.2.37]`, `horizon-client` sha `61560ea7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–C2, F, G–G3, H0, H, H2, Q, Q2, D, P, E in one run — `evidence/xnet-e2e/e2e-fluidchannel2.log` |
| selftest (fluidchannel) | `FAIL: SELFTEST: the fluid channel moved 4000 mB…`, `EXIT:1` — `e2e-fluidchannel2-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-fluidchannel2-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (23 ok); `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.6**, **80,100 B**, sha256
`d73819db9ed7f1cf216b448445013e194ca392fd109188bf6fbd953017f1296f`, 54
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR; 0.2.5 stands
on PR #2124); no registry entry touched.

### Changelog (0.2.6, for the registry record)

> **0.2.6 — fluid channels move fluid.** A channel of kind `fluid` now
> carries fluid from the tank behind an extractor connector to the tank
> behind an inserter, at each side's rate in mB per operation (default
> 1,000, the jar's fluid rate; `/xnet rate` sets it), highest priority
> first, one operation every 20 ticks at the default speed. The
> controller pays the jar's fluid-channel cost — 1 FE per tick for the
> enabled channel plus 2 FE once per due operation before the transfer —
> so an empty source stops the flow while the cost still runs, and
> `/xnet info`'s paid-operation count stays exact. Proven against two
> industrialforegoing rancher tanks (seeded and read back by parsed mB):
> source lost equals sink gained, exact, and a drained source stops the
> sink until reseeded. The logic channel is still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Logicchannel gate — audit-only, blocked (no bump; 0.2.6 stays)

*Gap line addressed*: `logic channel (transport on a channel) — not
ported (gap 1 remainder)`, gate-first. Full gate log:
`ports/_shared/evidence/xnet-logicchannel/gate-census.log`. Slot status
first: 2/5 running (other ports), 0 waiting, no orphan xnet lease or
process to adopt (provider-outage batch checked before any leg).
Siblings read-only throughout, sha logged per run: `rftoolsbase` 0.2.7
(79,643 B, `f167aebc…`), `fluxnetworks` 0.2.15 (193,422 B,
`35faaf79…`), `industrialforegoing` 0.2.37 (742,179 B, `f5450535…`).
Upstream clone read at the analysed commit `559b1d9` for the gate,
then deleted.

**Pin.** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The gate (upstream measured shape, pin surface, census, verdict)

| Rule | Upstream @559b1d9 (measured, file+line in gate log) |
|---|---|
| tick shape | `LogicChannelSettings.java:84-135`: sensors then outputs run **every** controller tick the channel is enabled and paid (`TileEntityController.java:297-302`), no delay divisor (contrast item 5×speed, fluid 10×speed) |
| operation cost | **none**: 0 `checkAndConsumeRF` hits in `apiimpl/logic/`; only the 1 FE/tick enabled-channel cost (`Config.java:128-130`) is paid before the tick. The 2 FE operation cost (`Config.java:131-133`) is paid by item/energy/fluid ticks, never by the logic tick |
| what a signal is | a **boolean colour bit**, not a transported level: an RS sensor thresholds `world.getSignal(pos, facing)` against its amount with an operator (`RSSensor.java:177-180`, `Operator.java:44-46`; sensor modes ITEM/FLUID/ENERGY/RS/OFF at `RSSensor.java:147-186`) and sets its output-colour bit (`LogicChannelSettings.java:103-110`); an output emits its **configured** `redstoneOut` (default 0, GUI 0..15 — `RSOutput.java:28,220`) or 0 by a boolean logic filter (`LogicChannelSettings.java:129`, `logic/LogicOperations.java:8-17`; impulse pulse is advanced-only). The connector emits it via `powerOut` (`ConnectorTileEntity.java:105-115`, `ConnectorBlock.java:186-208`) |

Pin surface at `11cd443`: reads via `LevelRef::signal` and siblings
(`SignalGetter.getSignal`, 0..15, mods' `block_signal` answers
included); emission via a `BlockPart::block_signal` /
`is_signal_source` pair (per-block Part answers, no capability
declaration). Census of the brief's candidate trees for a
SIGNAL-answering pair with a parsed level set/read route:
`rftoolsbase` 0 hits (its `level` command sets an infuser's infused
level, not a signal); `fluxnetworks` 0; `actuallyadditions` 0
`block_signal` declarations — boolean `has_neighbor_signal` powered
reads only, no level emission; `enderstorage` 0;
`industrialforegoing` 0; this package 0 (the connector answers no
`block_signal` today). Supplementary census outside the brief's
candidate list, recorded for a re-scope decision: `morered` and
`integrateddynamics` do declare `block_signal` (ID's variable-store
integer even gives an exact level setter with a parsed probe
readout) — but the brief's acceptance assertion (sink level equals
source by a transported delta) has no faithful referent in any of
them, because upstream transports a boolean and the sink level is
the configured `redstoneOut` or 0. A level passthrough would invent
semantics the jar does not carry.

**Verdict: `blocked(no SIGNAL-answering block pair in measured
trees)`** — audit-only per the brief. No version bump (0.2.7 not
used; an audit-only slice is not a version), no source change; the
0.2.6 ladder and legs were re-run green instead (below). A re-scoped
gate (faithful threshold semantics over an integrateddynamics or
morered pair) is an orchestrator decision, mirroring the
fluidchannel → fluidchannel2 precedent.

### Ladder (0.2.6 unchanged, kept green)

Forwarded-first (`BUILD_LOCAL` unset) for unit/clippy/fmt/build/
check; fits scoped-local after the logged forwarded failure at the
exact fits step (`FITS_EXIT:2`, remote channel signature mismatch —
`check.log`); the build step's first forwarded attempts failed at
the exact step too (404 with no SDK base, then the same signature
mismatch), so the SDK was fetched by one scoped-local build and the
forwarded steps then synced its `.horizon` (`build-local.log`).
E2e legs scoped-local after the logged forwarded failure at the
exact e2e step (EXIT:1, `e2e-forwarded.log`: remote has no local
GAME/CTL — the energychannel, energytransport and fluidchannel
precedents verbatim).

| Step | Result |
|---|---|
| unit | **38 passed**, `TEST_EXIT:0` — `evidence/xnet-logicchannel/test.log` (forwarded; first attempt `TEST_EXIT:101` on the missing remote SDK fetch, same log's predecessor `build1.log`) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (forwarded) |
| build ×2 | byte-identical (`BUILD2_IDENTICAL`), 80,100 B, sha256 `d73819db…296f` (forwarded) |
| check / fits | `xnet 0.2.6`, `CHECK_EXIT:0` (forwarded); `11cd443 made for`, `FITS_EXIT:0` (scoped-local after forwarded `FITS_EXIT:2`) |
| verify-package | 1/1, exit 0 |
| launcher | the existing merged export `xnet-fluidchannel2` (xnet 0.2.6 + fluxnetworks 0.2.15 + industrialforegoing 0.2.37, `horizon-client` sha `61560ea7…`) — package bytes unchanged, so no rebuild |
| in game (PASS) | **PASS + `EXIT:0`**, A–C2, F, G–G3, H0, H, H2, Q, Q2, D, P, E in one run — `evidence/xnet-e2e/e2e-logicchannel-keepgreen.log` |
| selftest (fluidchannel) | `FAIL: SELFTEST: the fluid channel moved 4000 mB…`, `EXIT:1` — `e2e-logicchannel-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-logicchannel-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

In-game this run: energy H frozen source 80,700 / sink 19,300 FE at
199 paid operations; 50-tick window source lost 5,000 = sink gained
5,000, buffer `0 + 150 − (1+2)×50 = 0`; fluid Q window: source lost
4,000 mB = sink gained 4,000 mB in 4 paid operations, buffer
`0 + 88 − (80×1 + 4×2) = 0`; controller craft on
`rftoolsbase:machine_frame` and blue place green in the same run.
Sibling shas logged at the head of the run (`PARENT f167aebc…`,
`FLUX 35faaf79…`, `IF f5450535…`). Sight: headless `--offscreen`, no
screenshot asserted; every number is a parsed `ctl`/chat value.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

## Logicchannel2 — moving a boolean on a channel (0.2.7)

*Gap line closed*, from the coverage table: `logic channel (transport on a
channel) — blocked(no SIGNAL-answering block pair in measured trees)` —
the **logic** part of gap 1, the last channel kind. Full gate log:
`ports/_shared/evidence/xnet-logicchannel2/gate.log`. Local queue at
slice start: 5/5 running, 8 waiting, no orphan xnet lease (compile steps
forwarded per the placement ruling; the launcher game build and the
merged-export assembly are named below). Siblings read-only throughout,
sha logged per run in the e2e log: `rftoolsbase` 0.2.7 (`f13c1f79…`,
38,300 B content copy), `fluxnetworks` 0.2.15 (193,422 B, `35faaf79…`),
`industrialforegoing` 0.2.38 (760,256 B, `95a5f795…` — rebuilt mid-slice
by its owner; the rancher surface was re-verified in the new tree), and
`integrateddynamics` — the game carried its **0.2.8** build (85,225 B
package `9a0958bc…` is the 0.2.9 tree at pin `7ec3f5b`, rebuilt by its
owner mid-slice; the 11cd443 export built this morning from the 0.2.8
tree is what ran, its writer/reader/variable surfaces re-verified
unchanged in the 0.2.9 tree at `support.rs:907-908,1074,1216`).

**Pin.** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The re-scoped gate (upstream shape re-verified, then the named pair)

Upstream's real shape, re-verified from the logicgate citations
(`evidence/xnet-logicchannel/gate-census.log`, commit `559b1d9`):

| Rule | Upstream | Here |
|---|---|---|
| tick shape | `LogicChannelSettings.java:84-135`: sensors then outputs **every** enabled, paid controller tick (`TileEntityController.java:297-302`), no delay divisor | `run_logic_channel` runs on every paid tick of an enabled logic channel |
| operation cost | **none**: 0 `checkAndConsumeRF` in `apiimpl/logic/`; only the 1 FE/tick enabled-channel cost (`Config.java:128-130`) | no consume and no paid-operation note in the logic tick; the 1 FE is the caller's per-channel cost (0.2.4) |
| sensor | RS mode thresholds `world.getSignal(pos, facing)` against its amount with an operator (`RSSensor.java:177-180`, `Operator.java:44-46`); a true sensor sets its colour bit (`LogicChannelSettings.java:103-110`) | `SensorOperator` (all six) + amount; `channel_logic_bit` ORs the sensors (one implicit colour) |
| output | emits its **configured** `redstoneOut` (default 0, GUI 0..15 — `RSOutput.java:28,220`) or 0 by boolean filter (`LogicChannelSettings.java:129`; DIRECT carried here) | `output_level(bit)`; `/xnet redstoneout` sets it, clamped 0..15 |
| emission | `ConnectorTileEntity.setPowerOut(side, ..)` per side (`:105-115`); `ConnectorBlock.java:186-208` isSignalSource=true, getSignal/getDirectSignal answer `powerOut` | connector `BlockPart` (`block_signal` + `is_signal_source` always true) answering a session mirror, per emitting face, weak and direct alike |

**Named pair: source = an integrateddynamics writer cable** (its network
fed by a Variable Store holding an exact integer — `/integrateddynamics
variable … integer 12` — whose `redstone_level` clamp feeds the channel
the writer emits weak on its east face; parsed back by `info` value 12
and `probe` 12 at the sensor connector), **sink = an integrateddynamics
reader cable** (its west reader samples the xnet connector's signal into
its channel value; parsed back by `info` value). Measured read-only,
file+line in the gate log. `morered` measured and not chosen: plates/wire
answer `block_signal` but have no exact-level setter with a parsed
readout. No level passthrough was implemented — the jar transports a
boolean, and the sink level is the configured `redstoneOut` or 0.

**Direction, measured in game (the first PASS attempt read sink 0):**
`signal(pos, direction)` takes the direction *from the reader toward
pos* (the pin's `best_neighbor_signal` reads `signal(rel(pos, d), d)`,
`level/redstone.rs:1438-1448`), and the part hook is handed the flipped
emitting face (`native_level_signals.rs:21`). The sensor therefore reads
`signal(target, entry.side)`; the opposite direction read a permanent 0
from a cable whose probe read 12 (diagnostic legs in
`evidence/xnet-logicchannel2/diag1.log`, `diag2.log`).

**Deviation (recorded):** the sink reader at this pin queries the flipped
face — it passes `signal(target, opposite(face))`
(integrateddynamics `support.rs:907-908`), so the hook is handed the face
opposite the entry side and a per-side-only mirror (upstream's shape)
reads 0 there. The connector's mirror therefore also carries the
opposite face of each output entry, which a correctly-reading neighbour
on that side would not see upstream; per-side-only emission stays a gap.
`/xnet info <connector>` prints the mirror (`power west=7,east=7` /
`power none`), the readout that isolated the fault.

**Gaps this slice leaves:** the sensor's ITEM/FLUID/ENERGY modes (RS
mode only), upstream's sixteen colour bits (one implicit colour, ORed),
the non-DIRECT boolean filters and the advanced impulse pulse, the
sensor's upstream default operator/amount (the harness sets `gt 5`
explicitly; the fresh-sensor default here is `gt 0`), and logic-entry
priority (meaningless for one colour). Re-kinding a channel away from
`logic` silences its last driven outputs (`silence_logic_outputs`).

### Red → green

Tests first for the missing surface (forwarded): **54 compile errors**
(`ChannelType::Logic`, `LogicSettings`, `LogicEntry`, `SensorOperator`,
`channel_logic_bit` did not exist), `TEST_EXIT:101` — `red-test.log`.
Green after the implementation: **42 passed** (`test.log`, forwarded;
re-run after the direction fix). Clippy `-D warnings` exit 0 forwarded
(`clippy.log`, after four `clone_on_copy` fixes); fmt exit 0 forwarded
(`fmt.log`, hunks applied locally — the forwarded fmt step does not sync
source back). All compile steps forwarded-first (`BUILD_LOCAL` unset);
the local queue was saturated (5/5, 18 waiting at the launcher decision
point) and every compile step still forwarded. The launcher game build:
forwarded attempts with the shared `launcher-game.sh` and the
11cd443-pinned variant failed at the exact step (launcher 0.2.109's
Nightly is `7ec3f5b`; its SDK-index seed compares against the 7ec3f5b
mirror), so the xnet/fluxnetworks/industrialforegoing exports were built
forwarded with a scratch copy in this port's `tools/` pinned to the
installed launcher 0.2.92 (sha-checked, no download) — now kept at
`evidence/xnet-logicchannel2/tools/launcher-game-11cd443-local.sh`;
integrateddynamics' tree had moved to pin `7ec3f5b` mid-slice, so its
11cd443 library + package dir were rsynced from the local 0.2.8 export
(the `remote-build.md` sanctioned route) and the four exports merged
far-side (`tools/merge-logicchannel-export.py`, since moved to the
evidence dir). A first merged launch failed `EXIT:3` (the merge had
missed `horizon-native-mods/<id>` package dirs — `e2e-diag-forwarded.log`);
after the merge fix the diagnostic launch and all three legs ran
**forwarded** (far-side launcher env eval inside the forwarded command,
offscreen on the remote Xvfb).

### In game (phase R, quoted from `e2e-logicchannel2.log`, EXIT:0)

Four-native game: xnet 0.2.7 + fluxnetworks 0.2.15 +
industrialforegoing 0.2.38 + integrateddynamics 0.2.8 launcher exports
merged (`native-mods.json` mods `[xnet 0.2.7, fluxnetworks 0.2.15,
industrialforegoing 0.2.38, integrateddynamics 0.2.8]`, identical
`horizon-client` sha `61560ea7…`), rftoolsbase content as `--dev-mod` for
P. Sibling shas logged at the head of the run (`PARENT … f13c1f79…`,
`FLUX … 35faaf79…`, `IF … 95a5f795…`, `ID … 9a0958bc…` — the ID package
file on disk; the game carried the 0.2.8 build, see above).

```
  source known level: 12 (parsed probe at the sensor connector; cable value 12)
  sink before the channel: 0
  window rate: buffer 46 -> 31 FE over 15 ticks (drop 15 FE at 1 FE/tick), 0 paid operation(s)
  sink parsed level above threshold: 7 (configured redstoneOut 7; source level 12)
  source below threshold: 3 (parsed probe)
  sink parsed level below threshold: 0
  sink parsed level restored: 7 (source level 12)
```

The window is frozen-style at 1 FE/tick provable exactly: inside a 50 FE
charge, two tick-stamped `/xnet info` snapshots drop held−held == tick−tick
× 1 with the paid-operation counter unmoved, and the counter stays 0
across the whole phase (above, below, restored) — no 2 FE operation cost
exists to pay. The sink parsed level is the reader cable's channel value
(`info` `value 7`), exactly the configured `redstoneOut` and never the
source level 12; below threshold (variable reseeded to 3, probe parses
3) one paid window drives it to 0; restoring 12 resumes 7.
Counterfactuals, each its own run: `SELFTEST=logicchannel` →
`FAIL: SELFTEST: the logic channel drove the sink to parsed level 7
(configured redstoneOut 7, source level 12 over threshold gt 5), so the
check is alive` + `EXIT:1` (`e2e-logicchannel2-selftest.log`); unmodded
control → `FAIL: the connector at 1,100,0 did not register:
minecraft:air`, `EXIT:1` (`e2e-logicchannel2-control.log`). Legacy legs
A–C2, F1–F6, G–G3, H0, H, H2, Q, Q2, D (including the logic channel's
kind, sides, threshold and configured level across the relaunch), P
(controller craft on `rftoolsbase:machine_frame`, blue place) and E are
green in the same run. Sight: the harness is `--offscreen` with no
screenshot asserted for this slice, so no visual check is claimed; every
number above is a parsed chat/`ctl` value.

### Ladder (0.2.7)

| Step | Result |
|---|---|
| runtime RED (tests first) | 54 compile errors, `TEST_EXIT:101` — `evidence/xnet-logicchannel2/red-test.log` |
| runtime GREEN | **42 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` forwarded |
| build ×2 | byte-identical (`BUILD2_IDENTICAL`), 88,590 B |
| check | `xnet 0.2.7 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `11cd443 made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 42 passed / clippy 0) |
| launcher | xnet `native-11cd443-8a772c4e757a` + fluxnetworks `native-11cd443-6b6ad2a8cbe7` + industrialforegoing `native-11cd443-9d792c51f57c` built forwarded; integrateddynamics 0.2.8 library rsynced from the local export; merged export `xnet-logicchannel2` (mods `[xnet 0.2.7, fluxnetworks 0.2.15, industrialforegoing 0.2.38, integrateddynamics 0.2.8]`, `horizon-client` sha `61560ea7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–C2, F, G–G3, H0, H, H2, Q, Q2, R, R2, D, P, E in one run — `evidence/xnet-e2e/e2e-logicchannel2.log` |
| selftest (logicchannel) | `FAIL: SELFTEST: the logic channel drove the sink to parsed level 7…`, `EXIT:1` — `e2e-logicchannel2-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-logicchannel2-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.7**, **88,590 B**, sha256
`1015ee636fa463990cbc1edb24717acb6f8078a3af3450d31ce08a10b79e121e`, 54
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator appends
the bump via the publisher onto the retained MR; 0.2.6 stands on PR
#2130); no registry entry touched. Own `target/` and `.horizon` cleaned
after verification; delivered package in the port root.

### Changelog (0.2.7, for the registry record)

> **0.2.7 — logic channels move a boolean.** A channel of kind `logic`
> now thresholds the signal behind a sensor connector (all six
> comparison operators against a configured amount; `/xnet threshold`,
> `/xnet operator`) and drives each output connector to its configured
> `redstoneOut` level or 0 by the boolean (`/xnet redstoneout`), every
> tick. The controller pays only the jar's 1 FE per tick for the enabled
> channel — there is no operation cost, and `/xnet info`'s
> paid-operation count does not move for logic transport. Proven against
> an integrateddynamics writer→reader pair: source level 12 over a gt 5
> sensor parses at the sink as exactly the configured 7 (never the
> source level), 0 below threshold, resuming on restore. What a logic
> channel still cannot do: the ITEM/FLUID/ENERGY sensor modes, colour
> bits beyond the one implicit channel, and filters beyond DIRECT.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Advancedconnector — recut at `7ec3f5b` and the advanced connector (0.2.8)

*Gap lines closed/addressed*: the recut of the 0.2.7 package
(88,590 B, sha256 `1015ee636fa463990cbc1edb24717acb6f8078a3af3450d31ce08a10b79e121e`
at pin `11cd443`) to the campaign pin `7ec3f5b`, and gap 2, `the advanced
connector (faster interval list from 5 ticks, 500,000 FE)` — the block,
its item, its FE buffer and the 5-tick floor. Full logs:
`ports/_shared/evidence/xnet-advancedconnector/` (`recut-gate.log`,
`gate.log`). Queue checked first: local 5/5 running, 14 waiting — every
compile step forwarded; no orphan xnet lease. Siblings read-only, sha
logged per run: `rftoolsbase` content `9f8ddb07…` (38,320 B),
`fluxnetworks` 0.2.15 (`35faaf79…`, 193,422 B), `industrialforegoing`
0.2.38 (`95a5f795…`, 760,256 B), `integrateddynamics` 0.2.9
(`9a0958bc…`, 85,225 B at pin `7ec3f5b`).

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged). The repin's
breaking subset (`var/migration/repin-7ec3f5b.md` §3) touches no surface
this port uses; the recut needed **zero code adaptations** — 42 runtime
tests green at the new pin before any advanced edit (`recut-test.log`),
and the package build/check/fits followed on the same sources.

### The recut + parent gate (executed FIRST, logged)

Manifests moved `11cd443` → `7ec3f5b` (version stays 0.2.7 for the recut
proof; the landed advanced work bumps to 0.2.8 below). Parent pins
measured read-only: **integrateddynamics 0.2.9 @7ec3f5b agrees** — the
logic pair legs (R) ran at the new pin. **fluxnetworks 0.2.15 and
industrialforegoing 0.2.38 still pin `11cd443`** — their pair legs are
`blocked(parent-pin)` at `7ec3f5b`, stated in the run itself
(`BLOCKED(parent-pin): energy legs H0/H/H2 skipped…` /
`BLOCKED(parent-pin): fluid legs Q/Q2 skipped…`, e2e log) and gated in
the harness by sibling registration, so the legs re-enable unchanged
when those siblings recut. Order deviation, recorded: the local
launcher-export queue was ~17 deep, so the advanced implementation
proceeded while the scoped-local launcher builds queued; the recut
behavioral legs are therefore proven on the final 0.2.8 bytes (a superset
run: A–G, R, V, D, P, E all green at `7ec3f5b`), with the recut runtime
green (42 tests) recorded before any advanced edit.

### The advanced gate (upstream measured, file+line in gate.log)

Cloned `McJtyMods/XNet` branch `1.21_neo` shallow for the gate (tip
`4873d52`, version 1.21-7.0.10; every cited value identical in the pack
jar's 7.0.7 findings), then deleted:

| Rule | Upstream | Here |
|---|---|---|
| capacity | `AdvancedConnectorTileEntity.getMaxEnergy()` → `Config.maxRfAdvancedConnector` = **500,000** (`AdvancedConnectorTileEntity.java:12-15`, `Config.java:101-103`); normal connector 50,000 (`:98-100`) | declared `block_energy` buffer (500,000, receive-only) + BE type + minimal non-ticking BE part (fluxnetworks buffer precedent); `/xnet info` reads it back parsed |
| speed list | `ADVANCED_SPEEDS` 5..200 step 5 vs `SPEEDS` 10..200 step 10 (`Constants.java:6-14`); GUI picks by connector kind (`ItemConnectorSettings.java:181-182`) | `speed_floor`/`clamp_speed` (normal floor 10, advanced 5); `/xnet speed` clamps by the block standing at the connector |
| rates (gap) | `maxRfRateAdvanced` 100,000, `maxFluidRateAdvanced` 5,000 (`Config.java:107-115`) | not carried: energy/fluid entries keep normal rates on advanced connectors (recorded gap) |
| access side (gap) | advanced uses `settings.getFacing()` as access side (`ItemChannelSettings.java:548-554`) | sided access kept for all connectors (observable only on side-sensitive containers) |
| recipe/loot | blue: connector + diamond + `c:ender_pearls` + redstone; loot drops the colour item | mirrored (one colour, unconditional drop) |

### Red → green

Tests first (forwarded): **15 compile errors** (`ADVANCED_CONNECTOR_CAPACITY_FE`,
`speed_floor`, `clamp_speed` missing), `TEST_EXIT:101` — `red-test.log`.
Green: **44 passed** (`test.log`, forwarded; re-run after the BE-part
addition). Clippy exit 0 forwarded; fmt exit 0 forwarded (hunks applied
locally). Content mirrored from the connector: block/item JSON,
blockstate (same core/arm models), recipe, loot, `#xnet:advanced_connectors`
tag, `cable_connects` membership, lang lines — regenerated text, zero
jar-derived bytes.

### In game (phase V/V2, quoted from `e2e-advancedconnector.log`, EXIT:0)

Two-native game at `7ec3f5b`: xnet 0.2.8 + integrateddynamics 0.2.9
launcher exports merged (`native-mods.json` mods `[xnet 0.2.8,
integrateddynamics 0.2.9]`, identical `horizon-client` sha
`93cfa1e7…`), rftoolsbase content as `--dev-mod` for P; exports built
scoped-local with the pinbuilt launcher override (forwarded attempts
logged: shared launcher refuses pin `11cd443` data on the remote;
`launcher-build-xnet.log`), merged locally and rsynced far-side;
prepared resources rsynced far-side; legs forwarded. Sibling shas
logged at the head of the run (`PARENT … 9f8ddb07…`, `FLUX …
35faaf79…`, `IF … 95a5f795…`, `ID … 9a0958bc…`).

```
  advanced window: 20 stone moved in 20 paid operation(s) at 5 ticks each (buffer 0 FE)
  normal window (differential): 10 stone moved in 10 paid operation(s) at the 10-tick floor (buffer 0 FE)
  advanced buffer: 500000/500000 FE parsed, overcharge refused
```

Frozen windows are exact by construction: a 140 FE charge is 100 paid
ticks × 1 FE + 20 due operations × 2 FE at the 5-tick floor; the
normal net's 120 FE is the same 100 ticks at its 10-tick floor (its
request for 5 clamped to 10 in the parsed readout before the window).
The buffer leg charges 600,000 FE through the connector's ENERGY
capability: exactly 500,000 stored (parsed reply + `info` line
`energy 500000/500000 FE`), one more FE refused (0 moved). Both survive
the D relaunch in the same run. Counterfactuals: `SELFTEST=advanced` →
`FAIL: SELFTEST: the advanced extractor moved 20 stone in 20 paid
operations at the 5-tick floor, so the check is alive`, `EXIT:1`
(`e2e-advancedconnector-selftest.log`); unmodded control →
`FAIL: the connector at 1,100,0 did not register: minecraft:air`,
`EXIT:1` (`e2e-advancedconnector-control.log`). Legacy legs A–C2, F,
G–G3, R, R2, D, P (advanced item give/place, recipe craft, loot drop,
tag match all green), E green in the same run; H/Q print their
BLOCKED(parent-pin) lines above. Sight: `--offscreen`, no screenshot
asserted; every number is a parsed value.

### Ladder (0.2.8)

| Step | Result |
|---|---|
| recut runtime @7ec3f5b | **42 passed**, `TEST_EXIT:0` — `recut-test.log` (forwarded, zero adaptations) |
| runtime RED (advanced tests first) | 15 compile errors, `TEST_EXIT:101` — `red-test.log` |
| runtime GREEN | **44 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` forwarded |
| build ×2 | byte-identical (`BUILD2_IDENTICAL`), 92,073 B |
| check | `xnet 0.2.8 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 44 passed / clippy 0) |
| launcher | xnet `native-7ec3f5b-87202aba64e2` + integrateddynamics `native-7ec3f5b-e5af723233e5` (scoped-local, pinbuilt override; forwarded attempts logged), merged export `xnet-advancedconnector` (mods `[xnet 0.2.8, integrateddynamics 0.2.9]`, `horizon-client` sha `93cfa1e7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–C2, F, G–G3, R, R2, V, V2, D, P, E in one run; H0/H/H2 and Q/Q2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-advancedconnector.log` |
| selftest (advanced) | `FAIL: SELFTEST: the advanced extractor moved 20 stone…`, `EXIT:1` — `e2e-advancedconnector-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-advancedconnector-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.8**, **92,073 B**, sha256
`1d8f6d4b8e14e5f3024ee71412f092f42d5cd2594927b107f1c0636153fa047c`, 60
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator appends
the bump via the publisher onto the retained MR; 0.2.7 stands on PR
#2130 at the old pin); no registry entry touched. Own `target/` and
`.horizon` cleaned after verification; delivered package in the port
root.

### Changelog (0.2.8, for the registry record)

> **0.2.8 — recut at the new pin, and the advanced connector.** The
> package is rebuilt against Horizon `7ec3f5b` (launcher 0.2.109); the
> item, energy and logic channels behave as in 0.2.7. New: the advanced
> connector block and blue item, with its own 500,000 FE buffer
> (receive-only, read back parsed by `/xnet info`) and the advanced speed
> list — an extractor on an advanced connector runs at the 5-tick floor
> where a normal connector floors at 10 ticks (`/xnet speed` clamps each
> connector kind to its own list). Proven in game: exactly 20 stone
> moved in a 100-tick window at the advanced floor against 10 on the
> normal differential, and the buffer holding exactly 500,000/500,000 FE
> with an overcharge refused. Still to come: the advanced energy/fluid
> rate caps, the other cable colours, routers and the screens.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Colours — red and blue networks touch without joining (0.2.9)

*Gap line addressed*: gap 4 first half, the other cable colours. Full
logs: `ports/_shared/evidence/xnet-colours/` (`gate.log`, `red-test.log`,
`test-finish.log`, `clippy-finish.log`, `fmt-finish.log`,
`build-finish.log`, `check-finish.log`, `verify-package-finish.log`,
launcher forwarded and local logs) and
`ports/_shared/evidence/xnet-e2e/e2e-colours.log`. Queue checked first:
local 5/5 running with 11 waiting at the first attempt (compile steps
forwarded, no orphan xnet lease), and 1/5 running with 0 waiting at the
resume (the offscreen e2e stays local by design). The predecessor agent
built this slice and died provider-denied before the in-game legs; the
finish-only respawns adopted its gate, tree and package after
re-verifying every verdict from the logs, and redid the ladder steps
whose logs were missing or stale. A campaign pause (STOPPED.md in the
evidence folder) interrupted the first finish attempt mid-e2e; its
partial log is kept as `e2e-colours-partial-stopped.log` there.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged from 0.2.8).

### The gate (upstream measured, file and line in gate.log)

Cloned `McJtyMods/XNet` branch `1.21_neo` shallow for the gate (tip
`4873d525d602616cb17f451bb60894bf21491dc2`, version 1.21-7.0.10; values
identical in the pack jar 7.0.7 findings), then deleted:

| Rule | Upstream | Here |
|---|---|---|
| colour enum | `CableColor` BLUE, RED, YELLOW, GREEN, ROUTING (`modules/cables/CableColor.java:7-12`) | `runtime::CableColor`, all five variants, names round-trip (`cable_colours_round_trip_their_names`) |
| where the colour lives | blocks are colourless; the item carries the colour and placement creates the segment with it (`CableModule.java:66-70` and the netcable/connector items) | per-colour blocks beside the blue pair (`netcable_red`, `connector_red` with same-id items), mirroring the one-colour precedent |
| blob rule | `ChunkBlob.createCableSegment` joins neighbour blobs only when the blob colour equals the segment colour (`multiblock/ChunkBlob.java:246-300`, test at `:260`); a new colour starts its own blob adjacent without merging | pure rule `same_network_colour` (equal colours join, every other pairing incl. routing does not; `a_segment_joins_only_blobs_of_its_own_colour`) and the walk predicate is same-colour wire (`a_network_walk_stays_inside_its_colour`) |
| controller inheritance | `TileEntityController.findNeighbourConnector` scans neighbours for a connector and the controller segment takes that neighbour blob's colour (`:1082-1112`, `:1098-1102`); beside a bare cable there is no colour and no network | the walk starts at the touched connector, so its colour is the controller's; `/xnet info` network line prints it (`colour red` / `colour blue`) |
| routing | ROUTING segments join only ROUTING blobs; routing means something only through routers and wireless routers publishing channel colours (`getColors:262-298`) | enum variant and predicate only this slice; routing blocks, items and routers stay gaps (below) |

Scope stated by the gate and kept: red and blue networks, advanced
connector stays blue-only (an advanced red pair is a gap), yellow and
green stay gaps. **Upstream defects found in the colour model: none.**

### Parents measured (read-only, per run)

| Sibling | Package on disk | Pin | Verdict this run |
|---|---|---|---|
| integrateddynamics 0.2.10 | 86,253 B, sha256 `ae7f4486…0505c` | `7ec3f5b` agrees | R logic pair leg green |
| industrialforegoing 0.2.39 | 777,537 B, sha256 `7dfd74ad…80cc` | `7ec3f5b` agrees (recut since the gate measure, where it still pinned `11cd443`) | Q fluid pair leg green |
| fluxnetworks 0.2.15 | 193,422 B, sha256 `35faaf79…7140` | `11cd443` | H energy pair leg `blocked(parent-pin)`, printed in the run |
| rftoolsbase (parent content) 0.2.11 | sha256 `3271e855…8758` (harness head line) | `7ec3f5b` | P controller craft leg green |

### Red to green

Tests first (forwarded): **42 compile errors** (`CableColor` and
`same_network_colour` missing), exit 101 — `red-test.log`. Green: **47
passed** (`test-finish.log`, forwarded; the three new colour tests among
them). Clippy exit 0 forwarded; fmt exit 0 forwarded. Content mirrored
from blue: red block and item JSON (the red blocks declare their
same-id item via `block_item`), blockstates, lang, recipes (`c:dyes/red`
mirror of the blue cable and connector), loot, cable/connector tags —
regenerated text, zero jar-derived bytes. **No product code changed in
the finish respawns** (the package bytes below are the predecessor's,
reproduced identical); every change below is harness-only in
`tools/e2e.sh` and `tools/craft_check.py`, which are not packed.

### Harness defects found and fixed in game (each reproduced first)

1. W placed its red controller at (51,100,3), the still-standing V
   advanced controller: setblock refused and `/xnet info` answered with
   the advanced blue network (`e2e-colours-fail-pos.log`). The red
   controller now sits above its west connector at (51,101,4), touching
   nothing else.
2. P placed the red connector at (44,100,7), the still-standing G
   controller (`e2e-colours-fail-p2.log`). The red place cells moved to
   the free (44,100,10) and (44,100,11) with their end-stone supports.
3. P demanded a give refusal for `xnet:netcable_red` and
   `xnet:connector_red`, whose blocks declare their same-id item
   (`e2e-colours-fail-p.log`). The refusal loop is now blue-only; the red
   place leg asserts the red items place their blocks.
4. `craft_check.py` still carried the pre-red control "cable with red
   dye crafts nothing" above the new red recipe check with the identical
   pattern, which correctly crafts 16 red cables
   (`e2e-colours-fail-p3.log`). The control now uses green dye.
5. G read the destination before the paid-operations snapshot and
   flaked twice under load (lag 2, then a genuinely paid-but-unmoved
   setup operation between registering extractor and inserter). The
   snapshot reads first now and the count assertion brackets the paid
   total by one either way, with the reason stated in the harness; the
   exact buffer formula assertion is untouched
   (`e2e-colours-fail-g.log`, `e2e-colours-fail-g2.log`).

### In game (phase W, quoted from `e2e-colours.log`, EXIT:0)

Three-native game at `7ec3f5b`: xnet 0.2.9 + integrateddynamics 0.2.10 +
industrialforegoing 0.2.39 launcher exports merged (mods `[xnet 0.2.9,
integrateddynamics 0.2.10, industrialforegoing 0.2.39]`,
`horizon-client` sha256 `93cfa1e7…f019`), rftoolsbase content as
`--dev-mod` for P. The xnet export was built scoped-local with the
pinbuilt launcher override after the forwarded attempt failed
(`launcher-build-xnet-forwarded.log` exit 7,
`launcher-build-xnet-local.log` success). Sibling shas logged at the
head of the run (`PARENT … 3271e855…`, `FLUX … 35faaf79…`,
`IF … 7dfd74ad…`, `ID … ae7f4486…`).

```
  XNet controller at 51,101,4: network 51,100,4 52,100,4 53,100,4 54,100,4, colour red, 1 channel(s) enabled
  XNet controller at 51,100,6: network 51,100,5 52,100,5 53,100,5 54,100,5, colour blue, 1 channel(s) enabled
  red window: red sink 10 stone, blue sink 0 stone (touching networks)
  blue window: blue sink 10 stone, red sink still 10 stone
```

The two runs are directly adjacent (red z=4, blue z=5): each network
line lists only its own colour's four positions, each controller
inherited its own colour, and the frozen windows (120 FE = 100 paid
ticks + 10 ops at the 10-tick default) moved exactly 10 stone into the
red sink with the blue sink at 0 and the blue source untouched at 64,
then exactly 10 into the blue sink with the red sink still at 10 and
both sources at 54. Counterfactuals: `SELFTEST=colours` ->
`FAIL: SELFTEST: the red channel moved 10 stone into its own sink while
the blue sink held 0 stone in the same window, so the check is alive`,
`EXIT:1` (`e2e-colours-selftest.log`); unmodded control ->
`FAIL: the connector at 1,100,0 did not register: minecraft:air`,
`EXIT:1` (`e2e-colours-control.log`). Legacy legs A–C2, F, G–G3, Q, Q2,
R, R2, V, V2, D (both colours' inheritance and channels survive the
relaunch), P (red items give, place, craft and drop; red recipes craft
with ingredients consumed) and E are green in the same run. H0/H/H2
print `BLOCKED(parent-pin)` above. Sight: the harness is `--offscreen`
with no screenshot asserted for this slice, so no visual check is
claimed; every number above is a parsed value.

### Ladder (0.2.9)

| Step | Result |
|---|---|
| runtime RED (colour tests first) | 42 compile errors, exit 101 — `red-test.log` |
| runtime GREEN | **47 passed**, `TEST_EXIT:0` — `test-finish.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (both forwarded) |
| build x2 | byte-identical (`BUILD2_IDENTICAL`), 97,123 B |
| check | `xnet 0.2.9 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; the fresh forwarded runs above show 47 passed / clippy 0) |
| launcher | forwarded attempt exit 7 logged; xnet `native-7ec3f5b-caa3afe8923d` built scoped-local with the pinbuilt override; merged export `xnet-colours` (mods `[xnet 0.2.9, integrateddynamics 0.2.10, industrialforegoing 0.2.39]`, `horizon-client` sha `93cfa1e7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–C2, F, G–G3, Q, Q2, R, R2, V, V2, W, D, P, E in one run; H0/H/H2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-colours.log` |
| selftest (colours) | `FAIL: SELFTEST: the red channel moved 10 stone into its own sink while the blue sink held 0 stone…`, `EXIT:1` — `e2e-colours-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-colours-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.9**, **97,123 B**, sha256
`2ba7ce59cc25d7397be206fd8b30aa08fe89c4283b7feca9a79f59f45ddeda68`, 71
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator appends
the bump via the publisher onto the retained MR); no registry entry
touched. Own `target/` and `.horizon` cleaned after verification;
delivered package in the port root.

### Coverage for gap 4

| Family in the jar | State |
|---|---|
| blue cable + connector (blocks, items, recipes, loot, tags) | tested (legacy phases, W blue window, P craft/place/loot) |
| red cable + connector (blocks, items, recipes, loot, tags) | tested (phase W, P give/place/craft/loot, D relaunch) |
| colour separation (blob rule, controller inheritance) | tested (W exact windows and info lines both colours, SELFTEST=colours) |
| yellow and green cable + connector | not ported (gap 4 remainder; same mirror pattern proven by red) |
| routing colour (enum and join predicate) | tested as pure rules only (`CableColor::Routing` round-trip, `same_network_colour` routing pairs) |
| routing cable/connector blocks and items, routers, wireless routers | not ported (gap 4 remainder; routing is inert without routers publishing channels) |
| advanced connector in non-blue colours | not ported (advanced stays blue-only this slice) |

### Changelog (0.2.9, for the registry record)

> **0.2.9 — the red cable colour, and networks never join across colours.** The red cable and red connector blocks and items join the blue pair, with recipes, loot and tags mirrored from blue. A controller inherits its colour from the connector it touches, and a network walk stays inside one colour, so a red run and a blue run whose cables touch remain two networks. Proven in game: each controller's info line names its own colour and lists only its own colour positions, and frozen windows move exactly 10 stone into each colour's own sink and none across. The colour model carries all five upstream colours as pure rules; yellow, green, the routing blocks and the routers are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Colours2 — yellow, green and routing touch nothing else (0.2.10)

*Gap line addressed*: gap 4 remainder (yellow, green, routing cable and
connector pairs; routers excluded). Full logs:
`ports/_shared/evidence/xnet-colours2/` (`gate.log`, `red-test.log`,
`test.log`, `clippy.log`, `fmt.log`, `build.log`, `check.log`,
`verify-package.log`, launcher forwarded and local logs) and
`ports/_shared/evidence/xnet-e2e/e2e-colours2.log`. Queue checked
first: local 2/5 running, 0 waiting — compile steps forwarded; no
orphan xnet lease.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged from 0.2.9).

### The gate (upstream measured, file and line in gate.log)

Shallow clone of `McJtyMods/XNet` branch `1.21_neo` at
`4873d525d602616cb17f451bb60894bf21491dc2`, read then deleted:

| Rule | Upstream | Here |
|---|---|---|
| enum | `CableColor` BLUE, RED, YELLOW, GREEN, ROUTING with dye names `dyeYellow`/`dyeGreen`, routing dye null (`modules/cables/CableColor.java:7-23`) | enum already carried all five since 0.2.9; nothing new needed pure |
| items | one colourless cable and connector block; per-colour items for every colour incl. routing (`CableModule.java:51-63`) | per-colour blocks with same-id items, the red mirror |
| blob + inheritance | `ChunkBlob.java:246` equality `:260`; `findNeighbourConnector` (`TileEntityController.java:1082-1112`) inherits the touched connector's colour | re-verified, unchanged |
| yellow/green recipes | shaped cable `s1s/rgr/srs` with `#c:dyes/yellow` / `#c:dyes/green` → cable x16; connector `1C1/rgr/1r1` with `#c:chests` → connector x1 (`data/xnet/recipe/netcable_yellow.json` etc.) | mirrored from red with the dye tag swapped; `c:dyes/yellow` and `c:dyes/green` tags declared |
| routing cable recipe | same cable pattern but `#c:dyes/black` → `netcable_routing` **x32** | carried as measured, x32 asserted in game |
| routing connector recipe | `rrr/gCg/rrr` with `C` = `#xnet:connectors` (any connector item), gold nuggets, redstone → `connector_routing` x1 | carried as measured; crafts from a blue connector in game |
| tags / loot | `xnet:cables` and `xnet:connectors` list all five colours; loot drops the colour item per colour state | both tags extended to all five; loot tables mirrored |

Scope: yellow, green and routing pairs landed (blocks, items, recipes,
loot, tags, lang). Routing movement is **not** claimed: without routers
publishing channels (`getColors:262-298`) a routing run is proven by
inheritance and separation only. Shapeless dye-recolour recipes
(`*_dye`) stay a gap, as they already were for blue and red. Advanced
connectors stay blue-only. **Upstream defects found: none.**

### Parents measured (read-only, per run)

| Sibling | At gate | At the PASS leg (harness head lines) | Verdict |
|---|---|---|---|
| integrateddynamics | 0.2.11 @`7ec3f5b`, 87,101 B `f983bac4…` | package file 88,956 B `6cb138a7…` (sibling mid-bump; the export merged carried its 0.2.11 build) | agrees — R green |
| industrialforegoing 0.2.39 | 777,537 B `7dfd74ad…` @`7ec3f5b` | same | agrees — Q green |
| fluxnetworks 0.2.15 | 193,422 B `35faaf79…` @`11cd443` | same | H `blocked(parent-pin)`, printed in the run |
| rftoolsbase (parent content) | — | `68be73e1…` (harness head line) | P craft green |

### Red to green

Tests first (forwarded): **47 passed, 2 failed** — the new
yellow/green/routing recipe-shape test (files missing) and the
four-colour walk test (its routing row was miscoped in the test itself;
fixed in the test, still red overall on the recipes) —
`red-test.log`. Green: **49 passed** (`test.log`, forwarded). Clippy
exit 0 and fmt exit 0 forwarded. Glue: six new block keys, `is_wire`,
`colour_at` arms and connector-touch matches extended to the new
colours in `src/network.rs`; versions bumped to 0.2.10 in both
manifests (verified unused for xnet first).

### In game (phase X, quoted from `e2e-colours2.log`, EXIT:0)

Three-native game at `7ec3f5b`: xnet 0.2.10 + integrateddynamics 0.2.11
export + industrialforegoing 0.2.39 merged (mods `[xnet 0.2.10,
integrateddynamics 0.2.11, industrialforegoing 0.2.39]`,
`horizon-client` sha256 `93cfa1e7…f019`), rftoolsbase content as
`--dev-mod` for P. The xnet export was built scoped-local with the
pinbuilt launcher override after the forwarded attempt failed
(`launcher-build-xnet-forwarded.log` exit 7,
`launcher-build-xnet-local.log` success, build
`native-7ec3f5b-a8401f7805b7`). Yellow (z=10) touches blue (z=11) at
x50-55, green (z=10) touches red (z=11) at x57-62, routing (z=12)
touches the new blue row; controllers sit above their west connectors.

```
  XNet controller at 51,101,10: network 51,100,10 52,100,10 53,100,10 54,100,10, colour yellow, 1 channel(s) enabled
  XNet controller at 51,101,11: network 51,100,11 52,100,11 53,100,11 54,100,11, colour blue, 0 channel(s) enabled
  XNet controller at 58,101,10: network 58,100,10 59,100,10 60,100,10 61,100,10, colour green, 1 channel(s) enabled
  XNet controller at 51,101,12: network 51,100,12 52,100,12 53,100,12 54,100,12, colour routing, 0 channel(s) enabled
  yellow window: yellow sink 10 stone, blue sink 0 stone (touching networks)
  green window: green sink 10 stone, red sink 0 stone (touching networks)
```

Frozen windows (120 FE = 100 paid ticks + 10 ops): yellow sink exactly
10 with blue sink 0, yellow source 54 and blue source untouched 64;
green sink exactly 10 with red sink 0, green source 54 and red source
untouched 64 (all asserted in the harness). Routing asserts the info
line above exactly (own positions only) and no movement claim. All six
new items give, place, craft (routing cable x32 and routing connector
from a blue connector included) and drop their loot; tags match at
12/12; yellow/green/routing inheritance survives the D relaunch.
Counterfactuals: `SELFTEST=colours2` → `FAIL: SELFTEST: the yellow
channel moved 10 stone into its own sink while the blue sink held 0
stone in the same window, so the check is alive`, `EXIT:1`
(`e2e-colours2-selftest.log`); unmodded control →
`FAIL: the connector at 1,100,0 did not register: minecraft:air`,
`EXIT:1` (`e2e-colours2-control.log`). Legacy legs A–G3, Q, Q2, R, R2,
V, V2, W, D, P and E are green in the same run; H0/H/H2 print
`BLOCKED(parent-pin)` above. One harness defect fixed en route: the
new place loop's routing connector at x=47 was out of reach from the
shared teleport point (`e2e-colours2-fail-place.log`); the loop now
teleports per column. Sight: `--offscreen`, no screenshot asserted;
every number is parsed.

### Ladder (0.2.10)

| Step | Result |
|---|---|
| runtime RED (colour2 tests first) | 47 passed, **2 failed**, `TEST_EXIT:101` — `red-test.log` |
| runtime GREEN | **49 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (both forwarded) |
| build x2 | byte-identical (`BUILD2_IDENTICAL`), 108,526 B |
| check | `xnet 0.2.10 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 49 passed / clippy 0) |
| launcher | forwarded attempt exit 7 logged; xnet `native-7ec3f5b-a8401f7805b7` built scoped-local with the pinbuilt override; merged export `xnet-colours2` (mods `[xnet 0.2.10, integrateddynamics 0.2.11, industrialforegoing 0.2.39]`, `horizon-client` sha `93cfa1e7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V, V2, W, X, D, P, E in one run; H0/H/H2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-colours2.log` |
| selftest (colours2) | `FAIL: SELFTEST: the yellow channel moved 10 stone into its own sink while the blue sink held 0 stone…`, `EXIT:1` — `e2e-colours2-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-colours2-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.10**, **108,526 B**, sha256
`938239dce7d254f473a094b044ff883e7a03816b1d9671621a476939fcea4bbe`, 104
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR); no registry
entry touched. Own `target/` and `.horizon` cleaned after
verification; delivered package in the port root.

### Coverage for gap 4 after this slice

| Family in the jar | State |
|---|---|
| blue, red cable + connector | tested (legacy, W, P) |
| yellow, green cable + connector | tested (phase X windows and info lines, P give/place/craft/loot, D relaunch) |
| routing cable + connector (blocks, items, recipes incl. x32 cable and connector upgrade, loot, tags) | tested (P give/place/craft/loot) |
| routing inheritance and separation | tested (X info line exactly its own run, touching blue) |
| routing movement through routers / wireless routers | not ported (gap 4 remainder: routers publishing channels) |
| shapeless dye-recolour recipes (`*_dye`) | not ported (gap carried since blue; shaped recipes only) |
| advanced connector in non-blue colours | not ported (advanced stays blue-only) |

### Changelog (0.2.10, for the registry record)

> **0.2.10 — yellow, green and routing cables complete the colour set.** The yellow, green and routing cable and connector blocks and items join blue and red, with recipes, loot and tags for each colour (the routing cable crafts 32 from black dye, and the routing connector upgrades any connector). Networks still never join across colours: proven in game with yellow touching blue and green touching red each moving exactly 10 stone in their own sink and none across, distinct colour lines in the controller readout, and a routing run inheriting only its own colour. Routers, wireless routers, the dye-recolour recipes and advanced connectors in other colours are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Advancedcolours — the advanced connector in every colour (0.2.11)

*Gap line addressed*: the advanced connector in red, yellow, green and
routing (gap 2 colour remainder; its energy/fluid rate caps and access
side stay gaps). Full logs:
`ports/_shared/evidence/xnet-advancedcolours/` (`gate.log`,
`red-test.log`, `test.log`, `clippy.log`, `fmt.log`, `build.log`,
`check.log`, `verify-package.log`, launcher forwarded and local logs)
and `ports/_shared/evidence/xnet-e2e/e2e-advancedcolours.log`. Queue
checked first: local 5/5 running with 6 waiting — compile steps
forwarded; no orphan xnet lease.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged from 0.2.10).

### The gate (upstream measured, file and line in gate.log)

Shallow clone of `McJtyMods/XNet` branch `1.21_neo` at
`4873d525d602616cb17f451bb60894bf21491dc2`, read then deleted:

| Rule | Upstream | Here |
|---|---|---|
| advanced items | one colourless `AdvancedConnectorBlock`; per-colour items `ADVANCED_CONNECTOR_BLUE/RED/GREEN/YELLOW/ROUTING` (`CableModule.java:65-70`) | per-colour blocks with same-id items, the established mirror |
| recipes | uniform shaped `Co`/`dr`: same-colour normal connector + diamond + `#c:ender_pearls` + redstone → advanced x1, all five colours (generated `advanced_connector_<colour>.json`) | mirrored per colour, connector ingredient asserted in game |
| BE type sharing | one `TYPE_ADVANCED_CONNECTOR` for the one block (`CableModule.java:72`) | **verdict: share one type** — the pin's `block_entity_type(...).blocks(Vec<String>)` takes a block list (`parts/block_entities.rs:507-525`), so one `advanced_connector` type lists all five blocks; buffer and signal part declared per block |
| buffer / floor | 500,000 FE (`Config.maxRfAdvancedConnector`), `ADVANCED_SPEEDS` head 5 vs `SPEEDS` head 10 | unchanged pure rules (`clamp_speed`, capacity const); glue judges advanced by any advanced block key (`Keys::is_advanced`) |
| colour | advanced segment colour = its item's colour (blob rule as normal cable) | `colour_at` arms per advanced colour; blue advanced stays the Blue arm |

Scope: all four colours landed (red, yellow, green, routing advanced
blocks, items, recipes, loot, tags, lang). Movement proven for yellow;
routing advanced proven by inheritance only (no routing movement
without routers, as before). Red and green advanced are proven by
give/place/craft/loot. **Upstream defects found: none.**

### Parents measured (read-only, per run)

| Sibling | At gate | At the PASS leg | Verdict |
|---|---|---|---|
| integrateddynamics | 0.2.12 @`7ec3f5b`, 88,956 B `6cb138a7…` | merged export carried its 0.2.13 build; package file then 89,987 B `6fc0eb24…` (harness head line) | agrees — R green |
| industrialforegoing 0.2.39 | 777,537 B `7dfd74ad…` @`7ec3f5b` | same | agrees — Q green |
| fluxnetworks 0.2.15 | 193,422 B `35faaf79…` @`11cd443` | same | H `blocked(parent-pin)`, printed in the run |
| rftoolsbase (parent content) | — | `918b32c5…` (harness head line) | P craft green |

### Red to green

Tests first (forwarded): **50 passed, 1 failed**, `TEST_EXIT:101` — the
new advanced-colour recipe/content test (files missing); the floor test
passed pure rules as expected. Green: **51 passed** (`test.log`,
forwarded). Clippy and fmt exit 0 forwarded. Glue: four new advanced
block keys, `Keys::is_advanced`, `colour_at`/`is_wire`/touch-match arms,
info and speed-clamp sites generalised; `lib.rs` registers one shared
advanced BE type over the five blocks with per-block 500,000 FE buffers
and signal parts. Versions bumped to 0.2.11 (verified unused for xnet).

### In game (phase Y, quoted from `e2e-advancedcolours.log`, EXIT:0)

Three-native game at `7ec3f5b`: xnet 0.2.11 + integrateddynamics 0.2.13
export + industrialforegoing 0.2.39 merged (mods `[xnet 0.2.11,
integrateddynamics 0.2.13, industrialforegoing 0.2.39]`,
`horizon-client` sha256 `93cfa1e7…f019`), rftoolsbase content as
`--dev-mod` for P; xnet export built scoped-local with the pinbuilt
override after the forwarded attempt failed (exit 7 logged; build
`native-7ec3f5b-b31db437b50b`). Advanced yellow (z=10) touches blue
(z=11) at x14-19; an advanced routing run (z=12) touches the blue row;
controllers sit above their west connectors.

```
  XNet controller at 15,101,10: network 15,100,10 16,100,10 17,100,10 18,100,10, colour yellow, 1 channel(s) enabled
  XNet controller at 15,101,10: channel 0 15,100,10 west extract, 1 item every 5 ticks, priority 0, filter all, single
  advanced yellow window: yellow sink 20 stone in 20 paid operations at 5 ticks, blue sink 0 stone (touching networks)
  advanced yellow buffer: 500000/500000 FE parsed, overcharge refused
  XNet controller at 15,101,12: network 15,100,12 16,100,12 17,100,12 18,100,12, colour routing, 0 channel(s) enabled
```

Frozen window: 140 FE = 100 paid ticks + 20 ops x 2 at the advanced
5-tick floor; yellow sink exactly 20, blue sink 0, yellow source 44,
blue source untouched 64 (asserted). The buffer leg charges the
advanced yellow connector past capacity: exactly 500,000 stored parsed,
one more FE refused. All four advanced colour items give, place, craft
(from their same-colour normal connector) and drop loot at 16/16 in P;
advanced yellow floor, buffer and routing inheritance survive the D
relaunch. Counterfactuals: `SELFTEST=advancedcolours` → `FAIL:
SELFTEST: the advanced yellow extractor moved 20 stone at the 5-tick
floor while the blue sink held 0 stone in the same window, so the
check is alive`, `EXIT:1` (`e2e-advancedcolours-selftest.log`);
unmodded control → `FAIL: the connector at 1,100,0 did not register:
minecraft:air`, `EXIT:1` (`e2e-advancedcolours-control.log`). Legacy
legs A–G3, Q, Q2, R, R2, V, V2, W, X, D, P and E are green in the same
run; H0/H/H2 print `BLOCKED(parent-pin)` above. One harness defect
fixed en route: the advanced place columns x48-51 at z=10 collided with
the X yellow run (`e2e-advancedcolours-fail-place.log`); moved to
x39-42. Sight: `--offscreen`, no screenshot asserted; every number is
parsed.

### Ladder (0.2.11)

| Step | Result |
|---|---|
| runtime RED (advanced-colour tests first) | 50 passed, **1 failed**, `TEST_EXIT:101` — `red-test.log` |
| runtime GREEN | **51 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (both forwarded) |
| build x2 | byte-identical (`BUILD2_IDENTICAL`), 116,312 B |
| check | `xnet 0.2.11 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 51 passed / clippy 0) |
| launcher | forwarded attempt exit 7 logged; xnet `native-7ec3f5b-b31db437b50b` built scoped-local with the pinbuilt override; merged export `xnet-advancedcolours` (mods `[xnet 0.2.11, integrateddynamics 0.2.13, industrialforegoing 0.2.39]`, `horizon-client` sha `93cfa1e7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V, V2, W, X, Y, D, P, E in one run; H0/H/H2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-advancedcolours.log` |
| selftest (advancedcolours) | `FAIL: SELFTEST: the advanced yellow extractor moved 20 stone at the 5-tick floor while the blue sink held 0 stone…`, `EXIT:1` — `e2e-advancedcolours-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-advancedcolours-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.11**, **116,312 B**, sha256
`930d2ab186107bc90fac429b512e1dd2bcee7574d0a9bee78c37ca597e5e815d`, 124
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR; 0.2.10 stands
on the published chain); no registry entry touched. Own `target/` and
`.horizon` cleaned after verification; delivered package in the port
root.

### Coverage for advanced colours

| Family in the jar | State |
|---|---|
| advanced connector blue (block, item, recipe, loot, tag) | tested (legacy V/V2, P) |
| advanced connector yellow | tested (phase Y window, buffer, info; P give/place/craft/loot; D relaunch) |
| advanced connector red, green | tested (P give/place/craft/loot/tags) |
| advanced connector routing | tested (Y info inheritance on its own run; P give/place/craft/loot) |
| advanced energy/fluid rate caps, advanced access-side rule | not ported (gap 2 remainder, recorded since 0.2.8) |
| advanced movement in red/green/routing networks | not separately window-proven (yellow proves the shared floor/buffer/colour path; routing movement needs routers) |

### Changelog (0.2.11, for the registry record)

> **0.2.11 — the advanced connector in every colour.** Red, yellow, green and routing advanced connectors join the blue one, each crafted from its own colour's normal connector with a diamond, an ender pearl and redstone, each with the same 500,000 FE buffer and the advanced 5-tick speed floor. Proven in game: an advanced yellow extractor touching a blue network moves exactly 20 stone in 20 paid operations at the 5-tick floor with nothing crossing to the blue sink, its buffer holds exactly 500,000/500,000 FE with an overcharge refused, and an advanced routing run inherits only its own colour. The advanced energy and fluid rate caps, the advanced access-side rule, routers and the screens are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Routers — publishing a colour onto a routing network (0.2.12)

*Gap line addressed*: gap 4 remainder, routers first half. Wireless
routers are `blocked(wireless-router-subsystem)` (below). Full logs:
`ports/_shared/evidence/xnet-routers/` (`gate.log`, `red-test.log`,
`test.log`, `clippy.log`, `fmt.log`, `build.log`, `check.log`,
`verify-package.log`, launcher forwarded and local logs) and
`ports/_shared/evidence/xnet-e2e/e2e-routers.log`. Queue checked
first: local 5/5 running with 14 waiting — compile steps forwarded;
no orphan xnet lease.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged from 0.2.11).

### The gate (upstream measured, file and line in gate.log)

Shallow clone of `McJtyMods/XNet` branch `1.21_neo` at
`4873d525d602616cb17f451bb60894bf21491dc2`, read then deleted:

| Part | Upstream | Verdict |
|---|---|---|
| router block/item/recipe | `xnet:router` block+item (`RouterModule.java:48-53`); recipe `ICI/rFr/ioi` frame+powered rails+comparator+redstone+iron+ender pearl (generated `router.json`) | landed (block, item, recipe, loot, lang) |
| BE + saved state | `TileEntityRouter` BE; `RouterData` = channelCount + publishedChannels map `(controllerPos, channel) -> publishedName`; placement creates a ROUTING provider segment | landed reduced: BE type `router` with passive part (advanced precedent); saved `published` colour name in the BE compound |
| publishing | controller `getRoutedConnectorsByLevel` (`TileEntityController.java:360-375`): for each router on the controller's network, its published (controller, channel) name pulls same-name same-type connectors from routers reached through the routing network (`LogicTools.forEachRouter/forEachConnector/findRoutingConnector`) | landed reduced (below) |
| wireless router | `xnet:wireless_router` + antenna/base/dish blocks (`WirelessRouterModule.java:57-69`), ticking tile publishing into the global `XNetWirelessChannels` registry by name, public or owner-private | `blocked(wireless-router-subsystem)`: antenna family, pairing rules, global registry and owner identity are not the same shape as the wired router |

Port deviations, stated: published **names** become published
**colours** (one per router, `/xnet publish <pos> <colour|none>` stands
in for the router screen, which stays a gap); matching is by channel
index + item type instead of name+type; bridging runs only **from**
routing networks (a coloured controller does not pull routed
connectors in the port); energy/fluid/logic routed pools are not
bridged (item only); the `maxPublishedChannels` error state (default
32, `Config.java:117-119`) is not modelled. **Upstream defects found:
none.**

### Parents measured (read-only, per run)

| Sibling | At gate | At the PASS leg | Verdict |
|---|---|---|---|
| integrateddynamics | 0.2.13 @`7ec3f5b`, 89,987 B `6fc0eb24…` | package file 94,311 B `0c2bf017…` (harness head line; merged export carried its 0.2.13 build) | agrees — R green |
| industrialforegoing 0.2.39 | 777,537 B `7dfd74ad…` @`7ec3f5b` | same | agrees — Q green |
| fluxnetworks 0.2.15 | 193,422 B `35faaf79…` @`11cd443` | same | H `blocked(parent-pin)`, printed in the run |
| rftoolsbase (parent content) | — | `9fd1007a…` (harness head line) | P craft green |

### Red to green

Tests first (forwarded): compile errors, `TEST_EXIT:101` —
`parse_published`/`routes_through` missing (`red-test.log`). Green:
**54 passed** (`test.log`, forwarded; the three router tests among
them). Clippy and fmt exit 0 forwarded. Glue: `Keys.router`,
`published_at`/`routers_on_network` reads, `routed_entries` bridge in
the item pass (routed entries and their network positions join the
routing channel's pools only when a router on the routing network and
a router on the remote network publish the same colour), `/xnet
publish` command and router `/xnet info` readout. Versions bumped to
0.2.12 in both manifests (verified unused for xnet first).

### In game (phase Z, quoted from `e2e-routers.log`, EXIT:0)

Three-native game at `7ec3f5b`: xnet 0.2.12 + integrateddynamics 0.2.13
export + industrialforegoing 0.2.39 merged (mods `[xnet 0.2.12,
integrateddynamics 0.2.13, industrialforegoing 0.2.39]`,
`horizon-client` sha256 `93cfa1e7…f019`), rftoolsbase content as
`--dev-mod` for P; xnet export built scoped-local with the pinbuilt
override after the forwarded attempt failed (exit 7 logged; build
`native-7ec3f5b-b636f45af302`). Blue (z=10) and red (z=12) networks
hold only inserter entries; the routing network (z=11) holds only the
extractor; routers sit above the west cables.

```
  XNet router at 22,101,11: published blue
  routed window (blue published): blue sink 10 stone, red sink 0 stone
  XNet router at 22,101,11: published red
  routed window (switched to red): red sink 10 stone, blue sink still 10 stone
```

Frozen windows (120 FE = 100 paid ticks + 10 ops): blue published →
blue sink exactly 10, red 0, routing source 54, blue source chest
untouched; switched to red → red exactly 10 (from 0), blue still 10,
routing source 44 (all asserted). The router item gives, places,
crafts and drops loot in P at 17/17; published colour and routing
inheritance survive the D relaunch. Counterfactuals:
`SELFTEST=routers` → `FAIL: SELFTEST: the routing channel published
blue moved 10 stone into the blue sink while the red sink held 0 stone
in the same window, so the check is alive`, `EXIT:1`
(`e2e-routers-selftest.log`); unmodded control → `FAIL: the connector
at 1,100,0 did not register: minecraft:air`, `EXIT:1`
(`e2e-routers-control.log`). Legacy legs A–G3, Q, Q2, R, R2, V, V2, W,
X, Y, D, P and E are green in the same run; H0/H/H2 print
`BLOCKED(parent-pin)` above. No harness defect was hit this slice.
Sight: `--offscreen`, no screenshot asserted; every number is parsed.

### Ladder (0.2.12)

| Step | Result |
|---|---|
| runtime RED (router tests first) | compile errors (`parse_published`/`routes_through` missing), `TEST_EXIT:101` — `red-test.log` |
| runtime GREEN | **54 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (both forwarded) |
| build x2 | byte-identical (`BUILD2_IDENTICAL`), 120,212 B |
| check | `xnet 0.2.12 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 54 passed / clippy 0) |
| launcher | forwarded attempt exit 7 logged; xnet `native-7ec3f5b-b636f45af302` built scoped-local with the pinbuilt override; merged export `xnet-routers` (mods `[xnet 0.2.12, integrateddynamics 0.2.13, industrialforegoing 0.2.39]`, `horizon-client` sha `93cfa1e7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V, V2, W, X, Y, Z, D, P, E in one run; H0/H/H2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-routers.log` |
| selftest (routers) | `FAIL: SELFTEST: the routing channel published blue moved 10 stone into the blue sink while the red sink held 0 stone…`, `EXIT:1` — `e2e-routers-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-routers-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.12**, **120,212 B**, sha256
`4a0c88a95e0f7e14e58e19dd9652a532679451c416b9a0071c6b30aca32d443a`, 129
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR; 0.2.11 stands
published); no registry entry touched. Own `target/` and `.horizon`
cleaned after verification; delivered package in the port root.

### Coverage for gap 4 after this slice

| Family in the jar | State |
|---|---|
| router block, item, recipe, loot | tested (P give/place/craft/loot) |
| router publishing a colour, routing bridge (item channel) | tested (phase Z windows both directions, switch, D relaunch) |
| router published names (arbitrary names, per-channel map), GUI | not ported (reduced to one published colour per router + `/xnet publish`; screens gap) |
| maxPublishedChannels error state | not ported (single published colour per router) |
| routed energy/fluid/logic connectors | not ported (item bridge only) |
| wireless router + antennas + global pairing | `blocked(wireless-router-subsystem)` |
| coloured controllers pulling routed connectors | not ported (bridge runs from routing networks only) |

### Changelog (0.2.12, for the registry record)

> **0.2.12 — routers bridge a routing network to a published colour.** The router block joins the mod: it publishes one cable colour (set with the publish command, read back in the readout), and a routing network whose router publishes that colour reaches the matching colour network's connectors when both sides have a router publishing it. Proven in game: with blue published, a frozen window moves exactly 10 stone from the routing source into the blue sink and none to red; switching the published colour to red moves the next window exactly to red and leaves blue untouched. Published names per channel, the router screen, wireless routers and antennas are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Wireless — publishing without a wire (0.2.13)

*Gap line addressed*: gap 4 remainder, wireless routers (reduced
model; full subsystem gaps below). Full logs:
`ports/_shared/evidence/xnet-wireless/` (`gate.log`, `red-test.log`,
`test.log`, `clippy.log`, `fmt.log`, `build.log`, `build2.log`,
`check.log`, `verify-package.log`, launcher forwarded and released
local logs) and `ports/_shared/evidence/xnet-e2e/e2e-wireless.log`.
Queue checked first: local 5/5 running with 9 waiting — compile steps
forwarded; no orphan xnet lease.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged from 0.2.12).
Launcher: released **0.2.110 primary** — the forwarded attempt failed
on the remote's missing nightly install (logged), the scoped-local
released build succeeded with no override (build
`native-7ec3f5b-c733b03063a2`).

### The gate (upstream measured, file and line in gate.log)

Shallow clone of `McJtyMods/XNet` branch `1.21_neo` at
`4873d525d602616cb17f451bb60894bf21491dc2`, read then deleted:

| Part | Upstream | Verdict |
|---|---|---|
| wireless router block/item/recipe | `xnet:wireless_router` (`WirelessRouterModule.java:57-62`); recipe `oCo/rFr/oro` ender pearls+comparator+frame+redstone | landed |
| antenna family | `xnet:antenna` (iron bars `IiI/IiI/" i "`), `xnet:antenna_base` (iron block `" i "/" i "/"iIi"`), `xnet:antenna_dish` (iron trapdoor `III/IoI/" i "`) (`:64-69`, datagen recipes inverted from generated files incl. implicit iron/pearl keys) | landed (content: blocks, items, recipes, loot, lang) |
| antenna tiers/range | stack above router: base +1 required; dish at +2 = infinite; antenna at +2 and +3 = tier 2 (500); antenna alone = tier 1 (100) (`TileEntityWirelessRouter.java:149-175`, `Config.java:138-143`); `inRange`: both ranges, same dimension, distSq ≤ min² (`:177-196`) | landed as pure rules `antenna_range`/`wireless_in_range` + stack read in glue |
| global registry | `XNetWirelessChannels` (per-world saved data) keyed `(name, type, owner)`; ticking tile republishes every 10 ticks paid per channel (20/50/200 RF) from a 100,000 FE buffer (`:123-148`, `Config.java:81-96`) | **not modelled**: no registry store, no tick, no FE costs — the saved published colour on each wireless router BE is read directly |
| owner public/private | `WirelessRouterData(publicAccess)`; broadcast owner = null if public else placer UUID; pull tries public then owner (`:198-258`) | not modelled: every wireless publication is effectively public |

Port deviations, stated: the wired-router reduced model extends —
published colours instead of names, channel index+type matching,
bridge from routing networks only, item channels only. The wireless
addition: a colour-P network with a wireless router publishing P
(antenna tier valid) bridges to a routing network with a wireless
router publishing P when the two wireless routers are in antenna
range of each other. **Upstream defects found: none.**

### Parents measured (read-only, per run)

| Sibling | At gate | At the PASS leg | Verdict |
|---|---|---|---|
| integrateddynamics | 0.2.14 @`7ec3f5b`, 94,311 B `0c2bf017…` | merged export carried its 0.2.15 build; package file then 104,806 B `d786809a…` (harness head line) | agrees — R green |
| industrialforegoing 0.2.39 | 777,537 B `7dfd74ad…` @`7ec3f5b` | same | agrees — Q green |
| fluxnetworks 0.2.15 | 193,422 B `35faaf79…` @`11cd443` | same | H `blocked(parent-pin)`, printed in the run |
| rftoolsbase (parent content) | — | `5d61ee20…` (harness head line) | P craft green |

### Red to green

Tests first (forwarded): compile errors, `TEST_EXIT:101` —
`antenna_range`/`wireless_in_range` missing (`red-test.log`). Green:
**57 passed** (`test.log`, forwarded). Clippy and fmt exit 0
forwarded. Glue: wireless router BE type with passive part, antenna
keys, stack range read, wireless bridge path in `routed_entries`,
`/xnet publish` accepts wireless routers, `/xnet info` wireless
readout (`published <colour>, antenna range <n>`). Versions bumped to
0.2.13 (verified unused for xnet). One content defect fixed en route:
antenna blocks on the chorus template popped off their stack in game
(`e2e-wireless-fail-antenna.log`); they now use the solid iron_block
template, package rebuilt x2 on the new bytes.

### In game (phase AA, quoted from `e2e-wireless.log`, EXIT:0)

Three-native game at `7ec3f5b`: xnet 0.2.13 + integrateddynamics 0.2.15
export + industrialforegoing 0.2.39 merged (mods `[xnet 0.2.13,
integrateddynamics 0.2.15, industrialforegoing 0.2.39]`,
`horizon-client` sha256 `93cfa1e7…f019`), rftoolsbase content as
`--dev-mod` for P. Blue (z=10) and red (z=12) networks have **no wired
router**; each has a wireless router with a tier-1 stack. The routing
network (z=11) has a wired router, a wireless router, and only the
extractor entry. The Z-phase wired routers are unpublished first so
their sinks cannot steal the routed pool
(`e2e-wireless-fail-steal.log`).

```
  XNet wireless router at 28,101,10: published blue, antenna range 100
  XNet wireless router at 29,101,11: published blue, antenna range 100
  wireless window (blue published): blue sink 10 stone, red sink 0 stone
  XNet wireless router at 29,101,11: published red, antenna range 100
  wireless window (switched to red): red sink 10 stone, blue sink still 10 stone
```

Frozen windows (120 FE): blue sink exactly 10, red 0, routing source
54, blue source untouched; switched → red exactly 10, blue still 10,
routing source 44 (all asserted). All four wireless-family items give,
place, craft and drop loot at 21/21 in P; wireless published colours
and ranges survive the D relaunch. Counterfactuals:
`SELFTEST=wireless` → `FAIL: SELFTEST: the wirelessly published blue
bridge moved 10 stone into the blue sink while the red sink held 0
stone in the same window, so the check is alive`, `EXIT:1`
(`e2e-wireless-selftest.log`); unmodded control → `FAIL: the connector
at 1,100,0 did not register: minecraft:air`, `EXIT:1`
(`e2e-wireless-control.log`). Legacy legs A–G3, Q, Q2, R, R2, V, V2, W,
X, Y, Z, D, P and E are green in the same run; H0/H/H2 print
`BLOCKED(parent-pin)` above. One timing flake in legacy F1 (0 ops in
its window under load, `e2e-wireless-fail-f1.log`) passed on rerun
unchanged. Sight: `--offscreen`, no screenshot asserted; every number
is parsed.

### Ladder (0.2.13)

| Step | Result |
|---|---|
| runtime RED (wireless tests first) | compile errors (`antenna_range`/`wireless_in_range` missing), `TEST_EXIT:101` — `red-test.log` |
| runtime GREEN | **57 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (both forwarded) |
| build x2 | byte-identical on final bytes (`BUILD2_IDENTICAL`), 128,339 B — `build2.log` (first build attempt failed exit 2 on antenna thickness, fixed) |
| check | `xnet 0.2.13 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 57 passed / clippy 0) |
| launcher | released **0.2.110** primary: forwarded attempt exit 7 logged (remote nightly absent); scoped-local released build `native-7ec3f5b-c733b03063a2` succeeded with **no override**; merged export `xnet-wireless` (mods `[xnet 0.2.13, integrateddynamics 0.2.15, industrialforegoing 0.2.39]`, `horizon-client` sha `93cfa1e7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V, V2, W, X, Y, Z, AA, D, P, E in one run; H0/H/H2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-wireless.log` |
| selftest (wireless) | `FAIL: SELFTEST: the wirelessly published blue bridge moved 10 stone into the blue sink while the red sink held 0 stone…`, `EXIT:1` — `e2e-wireless-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-wireless-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.13**, **128,339 B**, sha256
`72e6e45910df37e3d94a0307409708ebaf31da449d29edb290d54e55ea6d006a`, 149
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR; 0.2.12 stands
published); no registry entry touched. Own `target/` and `.horizon`
cleaned after verification; delivered package in the port root.

### Coverage for the wireless family

| Family in the jar | State |
|---|---|
| wireless router block, item, recipe, loot | tested (P give/place/craft/loot) |
| antenna, antenna base, antenna dish (blocks, items, recipes, loot) | tested (P give/place/craft/loot) |
| antenna tiers and range (tier 1 proven in game; tier 2/infinite pure rules) | tested (`antenna_range`/`wireless_in_range` unit tests; AA info parses range 100; D relaunch) |
| wireless publishing bridge (no wired path) + colour switch | tested (phase AA windows exact, SELFTEST=wireless) |
| global registry, tick publishing, per-channel FE costs | not ported (saved-colour pass reads directly; no tick/FE) |
| owner public/private pairing | not ported (all wireless publications effectively public) |
| antenna range enforcement across dimensions / unloaded chunks | not ported (same-level distance only) |

### Changelog (0.2.13, for the registry record)

> **0.2.13 — wireless routers publish without a wire.** The wireless router joins with its antenna family (antenna, antenna base and antenna dish): the stack above the router sets its range (100 blocks for one antenna, 500 for two, infinite with a dish), and a routing network bridges to a same-colour network whose wireless router publishes that colour when both wireless routers are in range. Proven in game with no wired path: blue published wirelessly moves exactly 10 stone into the blue sink with red at zero, and switching the publication to red follows exactly. The global channel registry, owner-private pairing and wireless power costs are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Facadesproxy — a facaded cable and a driving proxy (0.2.14)

*Gap lines addressed*: gap 5 remainder per part — facades (functional
cover landed, rendering blocked), redstone proxies (landed reduced),
terminal (`blocked(no-terminal-registration)`). Full logs:
`ports/_shared/evidence/xnet-facadesproxy/` (`gate.log`,
`red-test.log`, `test.log`, `clippy.log`, `fmt.log`, `build.log`,
`check.log`, `verify-package.log`, launcher forwarded and
released local logs) and `ports/_shared/evidence/xnet-e2e/e2e-facadesproxy.log`.
Queue checked first: local 5/5 running with 17 waiting — compile
steps forwarded; no orphan xnet lease.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged from 0.2.13).

### The gate (upstream measured per part, file and line in gate.log)

Shallow clone of `McJtyMods/XNet` branch `1.21_neo` at
`4873d525d602616cb17f451bb60894bf21491dc2`, read then deleted; the
pack jar 7.0.7 asset inventory was re-read for the terminal verdict.

| Part | Upstream | Verdict |
|---|---|---|
| facade block/item | `xnet:facade` one block + `FacadeBlockItem` (`FacadeModule.java:35-37`); item right-click copies a block as mimic, right-click a cable replaces it keeping colour, breaking restores cable + drops facade item (`FacadeBlockItem.java`, `FacadeBlock.java`) | landed reduced (below) |
| facade recipe | `pwp/wGw/pwp` paper+wool+`#c:glass_blocks` → x16 (generated `facade.json`) | landed |
| facade rendering | delegated baked model draws mimic faces | `blocked(no facade render surface)`: upstream's own render overrides are commented `@todo 1.14/1.15` too; the port's static blockstates cannot draw a per-instance mimic |
| redstone proxy | `xnet:redstone_proxy` + `_upd` plain blocks with items (`VariousModule.java:28-31`); connectable targets for logic outputs (`ConnectorBlock.java:278-281`); upd forwards neighbour updates; set-level source upstream is the facing logic connector's `powerOut` | landed reduced (below) |
| proxy recipes | proxy `rrr/rFr/rrr` frame+redstone; upd shapeless proxy+torch (generated recipes) | landed |
| terminal | no registration, no lang, no recipe at the tip or in jar 7.0.7 — only orphan blockstate/model/texture assets | `blocked(no-terminal-registration)` |

Port deviations, stated: the facade cover is fitted by `/xnet facade
<pos> <colour> <mimic>` (converting or refitting the cable at the
position, colour+mimic saved in its BE, info readback); breaking a
facade back to cable and connector facading are not modelled; the
mimic is saved but never rendered. The proxy level is set by
`/xnet proxy <pos> <level>` (the logic-output source is a gap: the
level is command-set, clamped 0..15 by `clamp_proxy_level`), saved in
its BE and mirrored into the same session power map logic outputs
use, with neighbour notification on change; both variants share one
BE type. **Upstream defects found: none** (the proxy's inert vanilla
signal behaviour upstream is its documented connectable-target role,
not a defect claim here).

### Parents measured (read-only, per run)

| Sibling | At gate | At the PASS leg | Verdict |
|---|---|---|---|
| integrateddynamics 0.2.15 | 104,806 B `d786809a…` @`7ec3f5b` | same package file (harness head line) | agrees — R green |
| industrialforegoing 0.2.39 | 777,537 B `7dfd74ad…` @`7ec3f5b` | same | agrees — Q green |
| fluxnetworks 0.2.15 | 193,422 B `35faaf79…` @`11cd443` | same | H `blocked(parent-pin)`, printed in the run |
| rftoolsbase (parent content) | — | `a5985529…` (harness head line) | P craft green |

### Red to green

Tests first (forwarded): compile errors, `TEST_EXIT:101` —
`clamp_proxy_level` missing (`red-test.log`). Green: **59 passed**
(`test.log`, forwarded). Clippy and fmt exit 0 forwarded. Glue:
facade/proxy keys, facade+proxy BE types (passive + ticking mirror
part), `colour_at` facade arm reading the saved colour, `/xnet
facade` fit (block replacement via `LevelRef::set_block`) and
`/xnet proxy` level commands, proxy info readout, neighbour
notification on proxy changes (logic pass precedent). Versions bumped
to 0.2.14 (verified unused for xnet). No content defect was hit this
slice; the harness defects are listed under In game below.

### In game (phases AB/AC, quoted from `e2e-facadesproxy.log`, EXIT:0)

Three-native game at `7ec3f5b`: xnet 0.2.14 + integrateddynamics 0.2.15
+ industrialforegoing 0.2.39 merged (mods `[xnet 0.2.14,
integrateddynamics 0.2.15, industrialforegoing 0.2.39]`,
`horizon-client` sha256 `93cfa1e7…f019`), rftoolsbase content as
`--dev-mod` for P. Launcher: released **0.2.110 primary** — forwarded
attempt logged (exit 7, remote nightly absent), scoped-local released
build `native-7ec3f5b-3943aea3f093` succeeded with **no override**.

```
  XNet facade at 34,100,10: colour blue mimicking minecraft:stone
  facaded cable at 34,100,10: xnet:facade[down=false,east=false,north=false,south=false,up=false,west=false]
  facade window: blue sink 10 stone, red sink 0 stone
  XNet redstone proxy at 48,101,10: level 7
  proxy level 7: lamp minecraft:redstone_lamp[lit=true] ; stone-differential lamp minecraft:redstone_lamp[lit=false]
  XNet redstone proxy at 48,101,10: level 0
  proxy cleared: lamp minecraft:redstone_lamp[lit=false]
```

The facaded cable is the west cable of the AB blue network: after
fitting, the controller info network line still lists it under
`colour blue`, and the frozen 120 FE window moves exactly 10 into the
blue sink (red sink 0, blue source 54 — all asserted). The proxy
(updating variant) sits above its lamp: level 7 parsed in the info
readout and the lamp `lit=true` parsed, stone-differential lamp
`lit=false`; cleared to 0 parsed and lamp `lit=false` again. All
three new items give, place, craft and drop loot at 24/24 in P;
facade fit and proxy level survive the D relaunch.
Counterfactuals: `SELFTEST=facades` → `FAIL: SELFTEST: the facaded
blue cable moved 10 stone into its sink while the red sink held 0
stone in the same window, so the check is alive`, `EXIT:1`
(`e2e-facadesproxy-selftest.log`); unmodded control → `FAIL: the
connector at 1,100,0 did not register: minecraft:air`, `EXIT:1`
(`e2e-facadesproxy-control.log`). Legacy legs A–G3, Q, Q2, R, R2, V,
V2, W, X, Y, Z, AA, D, P and E are green in the same run; H0/H/H2
print `BLOCKED(parent-pin)` above. Harness defects fixed en route,
each reproduced first: P wireless place columns collided with the AB
network (moved to x52-56 z9), the dish column needed x56, and the
facade place ray clipped the AB sink chest (tp geometry finalised at
x58-60 z9 from one row south) — logs `e2e-facadesproxy-fail-*.log`.
Sight: `--offscreen`, no screenshot asserted (facade mimic rendering
is blocked, so no visual claim); every number is parsed.

### Ladder (0.2.14)

| Step | Result |
|---|---|
| runtime RED (facade/proxy tests first) | compile errors (`clamp_proxy_level` missing), `TEST_EXIT:101` — `red-test.log` |
| runtime GREEN | **59 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (both forwarded) |
| build x2 | byte-identical (`BUILD2_IDENTICAL`), 135,888 B |
| check | `xnet 0.2.14 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 59 passed / clippy 0) |
| launcher | released **0.2.110 primary**: forwarded attempt exit 7 logged; scoped-local released build `native-7ec3f5b-3943aea3f093` with **no override**; merged export `xnet-facadesproxy` (mods `[xnet 0.2.14, integrateddynamics 0.2.15, industrialforegoing 0.2.39]`, `horizon-client` sha `93cfa1e7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V, V2, W, X, Y, Z, AA, AB, AC, D, P, E in one run; H0/H/H2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-facadesproxy.log` |
| selftest (facades) | `FAIL: SELFTEST: the facaded blue cable moved 10 stone into its sink while the red sink held 0 stone…`, `EXIT:1` — `e2e-facadesproxy-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-facadesproxy-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.14**, **135,888 B**, sha256
`8bf0b9d30b4d35829f9158144a81e46c6012341489d6c372395934756d10eae2`, 164
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR; 0.2.13 stands
published); no registry entry touched. Own `target/` and `.horizon`
cleaned after verification; delivered package in the port root.

### Coverage for gap 5 after this slice

| Family in the jar | State |
|---|---|
| facade block/item/recipe/loot | tested (P give/place/craft/loot) |
| facade fitting a cable (colour kept, mimic saved+readback, routing preserved) | tested (phase AB window + info, D relaunch) |
| facade mimic rendering | `blocked(no facade render surface)` |
| facade break-to-cable, connector facading | not ported (stated deviations) |
| redstone proxy + upd blocks/items/recipes/loot | tested (P give/place/craft incl. shapeless upd/loot) |
| proxy drives a neighbour lamp to its set level, cleared to 0 | tested (phase AC lit/dark parsed, stone differential, D relaunch) |
| proxy level from a logic output connector | not ported (command-set level; upstream source is connector powerOut) |
| terminal | `blocked(no-terminal-registration)` |

### Changelog (0.2.14, for the registry record)

> **0.2.14 — facades and redstone proxies.** A cable can now be fitted with a facade (set with the facade command): it keeps its colour and still routes items, and the mimic block it saves is read back in the readout, though the mimic faces are not rendered yet. The redstone proxy and its updating variant join too: set a level on one and it drives its neighbours, lighting a redstone lamp at exactly that level and darkening it when cleared. Proven in game with a facaded cable moving exactly 10 stone in its colour and a proxy at level 7 lighting its lamp while a stone neighbour stays dark. The terminal block upstream ships assets for was never registered, so there is nothing to carry there.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Screens — the controller screen lists and cycles (0.2.15)

*Gap line addressed*: gap 3, controller screen first (reduced model);
connector screen `blocked(no connector editor surface)`. Full logs:
`ports/_shared/evidence/xnet-screens/` (`gate.log`, `red-test.log`,
`test.log`, `clippy.log`, `fmt.log`, `build.log`, `check.log`,
`verify-package.log`, launcher forwarded and released local logs,
`screenshot-controller.png`) and
`ports/_shared/evidence/xnet-e2e/e2e-screens.log`. Queue checked
first: local 5/5 running with 14 waiting — compile steps forwarded;
no orphan xnet lease. Placement correction honoured: remaining legs
were re-issued forwarded first via `build-slot.sh e2e` (two logged
forwarded failures: relative-path 127 and ensure-export exit 10 on a
shared-instance race, single-mod export cannot carry the merged
ID/IF game), then the merged local leg ran as licensed; screenshots
were taken inside that same default leg after the parsed assertions,
per the 2026-12-15 owner ruling, and read-opened in-run.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged from 0.2.14).

### The gate (upstream measured per part, file and line in gate.log)

Shallow clone of `McJtyMods/XNet` branch `1.21_neo` at
`4873d525d602616cb17f451bb60894bf21491dc2`, read then deleted:

| Part | Upstream | Verdict |
|---|---|---|
| controller screen | `GuiController` (769 lines, mcjtylib widgets) on `GenericContainer` type `controller` (`GuiController.java`, `ControllerModule.java:49`), opened from the tile's MenuProvider; 8 channel toggles, connector/channel edit panels, copy/paste, filter slots, all writing via server commands | landed reduced (below) |
| connector screen | `GuiConnector` (138 lines) on container type `connector` (`CableModule.java:75`), per-connector settings editor | `blocked(no connector editor surface)` this slice (commands stand in) |
| pin menu surface | server-built menus: `host.open_menu(uuid, rows, title, items, replace)` (clicks move nothing), `menu_clicked` hook, `host.menu`/`menu_set_items` redraw — the elevatorid options-menu pattern (`ports/elevatorid/src/support.rs`) | landed on this route |

Port deviations, stated: no mcjtylib widget GUI; the screen is a
1-row server menu whose 8 slots encode channel kinds as items
(none=empty, item=`xnet:connector_blue`, energy=redstone,
fluid=water bucket, logic=comparator); a click cycles the kind
none→item→energy→fluid→logic→none (`cycle_channel_kind`) through the
same save path `/xnet channel` uses. No channel names, filter-slot
editing, copy/paste or connector editing. **Upstream defects found:
none.**

### Parents measured (read-only, per run)

| Sibling | At gate | At the PASS leg | Verdict |
|---|---|---|---|
| integrateddynamics | 0.2.15 @`7ec3f5b`, 104,806 B `d786809a…` | same package file (harness head line `d786809a…`); merged export carried its 0.2.15 build | agrees — R green |
| industrialforegoing 0.2.39 | 777,537 B `7dfd74ad…` @`7ec3f5b` | same | agrees — Q green |
| fluxnetworks 0.2.15 | 193,422 B `35faaf79…` @`11cd443` | same | H `blocked(parent-pin)`, printed in the run |
| rftoolsbase (parent content) | — | `b1622931…` (harness head line) | P craft green |

### Red to green

Tests first (forwarded): compile errors, `TEST_EXIT:101` —
`cycle_channel_kind`/`channel_slot_item`/`screen_channel` missing
(`red-test.log`). Green: **62 passed** (`test.log`, forwarded).
Clippy and fmt exit 0 forwarded. Glue: controller click part
(`use_item_on`/`use_without_item`) opens the menu, sneak allowance in
`right_click_block`, menu binding in session state, click cycles and
redraws, close forgets the binding. Versions bumped to 0.2.15
(verified unused for xnet). No content files changed (164 entries,
same as 0.2.14).

### In game (phase AD, quoted from `e2e-screens.log`, EXIT:0)

Three-native game at `7ec3f5b`: xnet 0.2.15 + integrateddynamics 0.2.15
+ industrialforegoing 0.2.39 merged (mods `[xnet 0.2.15,
integrateddynamics 0.2.15, industrialforegoing 0.2.39]`,
`horizon-client` sha256 `93cfa1e7…f019`), rftoolsbase content as
`--dev-mod` for P. Launcher: released **0.2.110 primary** — forwarded
attempt logged exit 7 (remote nightly absent), scoped-local released
build `native-7ec3f5b-831c25011665` succeeded with **no override**;
forwarded e2e attempts logged (127 relative-path, then
EXPORT_BUILD_EXIT:10 shared-instance race; ensure-export is
single-mod and cannot carry the merged ID/IF game), so the PASS leg
ran scoped-local merged as licensed. A dedicated net (z=12, x44-49)
has channel 0 configured item/ext+ins by command first.

```
  screen: {"slots":[…,{"count":1,"item":"xnet:connector_blue","slot":300},…],"title":[{"text":"XNet Controller"}]}
  menu slots[0..1]: xnet:connector_blue none
  menu slot0 after click: minecraft:redstone
  XNet controller at 45,101,12: channel 0 energy, 0 connector(s), priority
```

One click on slot 0 cycles channel 0 item→energy: the menu redraws
to redstone in slot 0 (parsed) and `/xnet info` shows exactly
`channel 0 energy` (parsed), surviving the D relaunch. Vision (same
leg, screenshot after the parsed assertions, read-opened in-run):
the PNG shows the chest-style menu titled “XNet Controller” with the
connector item in slot 0 and the rest empty — agreeing with the
parsed slots; kept at `evidence/xnet-screens/screenshot-controller.png`.
Counterfactuals: `SELFTEST=screens` → `FAIL: SELFTEST: after the slot
click the screen slot0 shows minecraft:redstone, so the check is
alive`, `EXIT:1` (`e2e-screens-selftest.log`); unmodded control →
`FAIL: the connector at 1,100,0 did not register: minecraft:air`,
`EXIT:1` (`e2e-screens-control.log`). Legacy legs A–G3, Q, Q2, R, R2,
V, V2, W, X, Y, Z, AA, AB, AC, D, P and E are green in the same run;
H0/H/H2 print `BLOCKED(parent-pin)` above. Harness defects fixed en
route, each reproduced first: info expectation for the cycled energy
channel, legacy F1 timing flake (passed rerun unchanged), P place-ray
geometry (farthest-first blue places; tp raised over the AD row) —
logs `e2e-screens-fail-*.log`.

### Ladder (0.2.15)

| Step | Result |
|---|---|
| runtime RED (screen tests first) | compile errors (screen rules missing), `TEST_EXIT:101` — `red-test.log` |
| runtime GREEN | **62 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (both forwarded) |
| build x2 | byte-identical (`BUILD2_IDENTICAL`), 140,612 B |
| check | `xnet 0.2.15 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 62 passed / clippy 0) |
| launcher | released **0.2.110 primary**: forwarded attempt exit 7 logged; scoped-local released build `native-7ec3f5b-831c25011665` with **no override**; forwarded e2e attempts logged (127 + EXPORT_BUILD_EXIT:10), merged local leg as licensed; merged export `xnet-screens` (mods `[xnet 0.2.15, integrateddynamics 0.2.15, industrialforegoing 0.2.39]`, `horizon-client` sha `93cfa1e7…`) |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V, V2, W, X, Y, Z, AA, AB, AC, AD, D, P, E in one run; H0/H/H2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-screens.log` |
| selftest (screens) | `FAIL: SELFTEST: after the slot click the screen slot0 shows minecraft:redstone…`, `EXIT:1` — `e2e-screens-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-screens-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.15**, **140,612 B**, sha256
`3e89fd3105f492a2f09eb16b6de916d5e02a559fa7b80d58807e3e3a5bf5006e`, 164
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR; 0.2.14 stands
published); no registry entry touched. Own `target/` and `.horizon`
cleaned after verification; delivered package in the port root.

### Coverage for the screens

| Family in the jar | State |
|---|---|
| controller screen opens from the controller block | tested (phase AD interact → parsed title/slots, screenshot read-opened agreeing) |
| controller screen lists configured channel kinds per slot | tested (slot0 connector_blue, slot1 empty, parsed) |
| controller screen action changes a setting (kind cycle) + redraw + info readback | tested (click → redstone slot + `channel 0 energy` info, D relaunch) |
| full controller GUI (edit panels, filter slots, copy/paste, search, names) | not ported (reduced 8-slot cycle menu; commands remain for the rest) |
| connector screen | `blocked(no connector editor surface)` |

### Changelog (0.2.15, for the registry record)

> **0.2.15 — the controller screen.** Right-clicking a controller now opens its screen: one slot per channel showing its kind as an item, and clicking a slot cycles that channel's kind (none, item, energy, fluid, logic), with the menu redrawing and the setting saved. Proven in game offscreen: the parsed screen shows channel 0 as an item connector with the other slots empty, one click cycles it to energy (redstone in the slot, readout changed by exactly that), and a screenshot of the open screen agrees with the parsed slots. The full widget GUI, filter-slot editing and the connector screen are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Connectorscreen — side toggles on a connector (0.2.16)

*Gap line addressed*: gap 3 remainder, connector screen (reduced
model). Full logs: `ports/_shared/evidence/xnet-connectorscreen/`
(`gate.log`, `red-test.log`, `test.log`, `clippy.log`, `fmt.log`,
`build.log`, `check.log`, `verify-package.log`, pipeline log,
launcher forwarded and released local logs, `screenshot-connector.png`)
and `ports/_shared/evidence/xnet-e2e/e2e-connectorscreen.log`. Queue
checked first: local 2/5 running, 0 waiting — compile steps forwarded.
Placement: GH-primary was attempted manually (test branch
`test/github-actions-xnet` pushed with sibling-merge adaptation;
GitHub API rate-limited during this slice, sparse `gh` checks only —
see the report for the run state at recording), forwarded launcher
build succeeded remotely, and the merged game leg ran locally as the
licensed vision leg after the slot runners were removed mid-slice
(forwarded attempts logged: exit 127 relative-path, EXPORT_BUILD_EXIT:10
shared-instance race; single-mod ensure-export cannot carry the
merged ID/IF game). Screenshots taken inside the same PASS leg after
the parsed assertions and read-opened in-run.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged from 0.2.15).

### The gate (upstream measured, file and line in gate.log)

Shallow clone of `McJtyMods/XNet` branch `1.21_neo` at
`4873d525d602616cb17f451bb60894bf21491dc2`, read then deleted:

| Part | Upstream | Verdict |
|---|---|---|
| connector screen | `GuiConnector` (138 lines) on container type `connector` (`CableModule.java:75`), opened from `ConnectorTileEntity` SCREEN_CAP (`:76`): a NAME text field plus six direction toggle buttons (DOWN/UP/NORTH/SOUTH/WEST/EAST) showing each neighbour block; toggle state = arm `ConnectorType != NONE` (`GuiConnector.java:96-122`) | landed reduced (below) |
| toggle write | `CMD_ENABLE(facing, enabled)` → `ConnectorTileEntity.setEnabled` (`:117-130`): `ConnectorData.enabled` bitmask in the BE, then block arms recalculated | landed reduced: arm block property is the saved state (`set_block_property`) |
| entry mode editing | not in this screen (insert/extract lives in the controller GUI's connector panel) | upstream-true scope kept: side enables only |

Port deviations, stated: no connector name field; enabled bits gate
nothing in the port walk (arms are readback state only, upstream
gates sided access); screen slots encode state as lime/gray dye. The
landed controller-screen route (0.2.15 `open_menu` + `menu_clicked`)
is reused unchanged. **Upstream defects found: none.**

### Parents measured (read-only, per run)

| Sibling | At gate | At the PASS leg | Verdict |
|---|---|---|---|
| integrateddynamics | 0.2.15 @`7ec3f5b`, 104,844 B `194340fc…` | package file 104,806 B `d786809a…` (harness head line; merged export carried its 0.2.15 build) | agrees — R green |
| industrialforegoing 0.2.39 | 777,537 B `7dfd74ad…` @`7ec3f5b` | same | agrees — Q green |
| fluxnetworks | tree 0.2.16 but packaged bytes still 0.2.15 @`11cd443` (verified inside the .hmod) | package file recut landed mid-slice: 0.2.17 @`7ec3f5b`, 194,391 B `083064d9…` (harness head line), but not merged into this run's export | H prints `blocked(parent-pin)` (harness gate: storage did not register in this game); rejoin is next-slice material, not redone here per brief |

### Red to green

Tests first (forwarded): compile errors, `TEST_EXIT:101` —
`toggle_side`/`side_slot_item`/`screen_side` missing (`red-test.log`).
Green: **65 passed** (`test.log`, forwarded; pipeline unit also green).
Clippy initially failed in the pipeline run (dead helper + range
loop, fixed) and fmt needed one application pass; final forwarded
fmt/clippy both exit 0 (`fmt.log`, `clippy.log`). Glue: connector
click part on all ten connector blocks, side-state readback in
`connector_info`, toggle write via `set_block_property`, menu redraw.
Versions bumped to 0.2.16 (verified unused for xnet).

### In game (phase AE, quoted from `e2e-connectorscreen.log`, EXIT:0)

Merged game at `7ec3f5b`: xnet 0.2.16 (forwarded-built export
`native-7ec3f5b-a19ac98291b2`, pulled back and merged locally) +
integrateddynamics 0.2.15 + industrialforegoing 0.2.39 (mods `[xnet
0.2.16, integrateddynamics 0.2.15, industrialforegoing 0.2.39]`,
`horizon-client` sha256 `93cfa1e7…f019`), rftoolsbase content as
`--dev-mod` for P. Launcher: released **0.2.110 primary** — forwarded
build succeeded remotely (exit 0 logged); the scoped-local build then
hit the GH-primary removal stub (exit 77, logged), so the merged
export was assembled from the forwarded-built xnet export plus the
local sibling exports. The A-phase west connector (1,100,0, channel 0
west extract by command) is the screen target.

```
  west arm before: false
  menu slots[0..1]: minecraft:gray_dye …
  screen: {"title":"XNet Connector", slots 300-305: gray,gray,gray,lime,gray,lime}
  after toggle: slot4=minecraft:lime_dye west=true
  XNet connector at 1,100,0: sides down=false up=false north=false south=true west=true east=true
  after toggle-back: west=false
```

Parsed screen before the click: slots in face order
down/up/north/south/west/east = gray/gray/gray/lime/gray/lime,
matching the block arms (south controller, east cable enabled).
One click on the west slot: redrawn lime, block state `west=true`,
info sides line changed by exactly `west=false`→`west=true`; a second
click restores `west=false` (all asserted). Vision (same leg,
screenshot after the toggle, read-opened in-run): the PNG shows the
“XNet Connector” menu with gray, gray, gray, lime, lime, lime across
the six side slots — agreeing with the parsed redraw; kept at
`evidence/xnet-connectorscreen/screenshot-connector.png`.
Counterfactuals: `SELFTEST=connector-screen` → `FAIL: SELFTEST: after
the west-slot click the connector screen slot shows
minecraft:lime_dye with west=true, so the check is alive`, `EXIT:1`
(`e2e-connectorscreen-selftest.log`); unmodded control → `FAIL: the
connector at 1,100,0 did not register: minecraft:air`, `EXIT:1`
(`e2e-connectorscreen-control.log`). Legacy legs A–G3, Q, Q2, R, R2,
V, V2, W, X, Y, Z, AA, AB, AC, AD, D, P and E are green in the same
run; H0/H/H2 print `BLOCKED(parent-pin)` above. Harness defects fixed
en route, each reproduced first: P place-ray geometry (farthest-first
blue places, tp raised over the AD row, wireless columns moved off
the AB/X rows) — logs `e2e-connectorscreen-fail-*.log`.

### Ladder (0.2.16)

| Step | Result |
|---|---|
| runtime RED (connector-screen tests first) | compile errors (screen rules missing), `TEST_EXIT:101` — `red-test.log` |
| runtime GREEN | **65 passed**, `TEST_EXIT:0` — `test.log` (forwarded) |
| clippy / fmt | `CLIPPY_EXIT:0`; `FMT_EXIT:0` (both forwarded; one pipeline fail+fix cycle recorded in `pipeline.log`) |
| build x2 | byte-identical (`BUILD2_IDENTICAL`), 142,060 B |
| check | `xnet 0.2.16 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT:0` |
| fits | `7ec3f5b made for`, `FITS_EXIT:0` |
| package audit | `verify-sdk-package.py xnet` **1/1**, exit 0 (its test/clippy pointers are older logs; fresh forwarded runs above show 65 passed / clippy 0) |
| launcher | released **0.2.110 primary**: forwarded build succeeded remotely (`native-7ec3f5b-a19ac98291b2`, exit 0 logged); scoped-local released attempt hit the GH-primary removal stub (exit 77, logged); merged export assembled from the forwarded xnet export + local ID/IF exports, client sha `93cfa1e7…` |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V, V2, W, X, Y, Z, AA, AB, AC, AD, AE, D, P, E in one run; H0/H/H2 print `BLOCKED(parent-pin)` — `evidence/xnet-e2e/e2e-connectorscreen.log` |
| selftest (connector-screen) | `FAIL: SELFTEST: after the west-slot click the connector screen slot shows minecraft:lime_dye with west=true…`, `EXIT:1` — `e2e-connectorscreen-selftest.log` |
| control | `FAIL: the connector at 1,100,0 did not register: minecraft:air`, `EXIT:1` — `e2e-connectorscreen-control.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0; `check-slice.py xnet --strict` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.16**, **142,060 B**, sha256
`579b8d2f62e069c329d14650766326a88ab7e72f924d0ee53da2f4656280c9c1`, 164
entries, no packed `Cargo.lock`; packaged `src/runtime.rs`
byte-identical to the tree. Not published here (the orchestrator
appends the bump via the publisher onto the retained MR; 0.2.15 stands
published); no registry entry touched. Own `target/` and `.horizon`
cleaned after verification; delivered package in the port root.
Build artefacts created/used by this slice (merged export cache
`xnet-connectorscreen` + pulled `xnet-fwd016` under
`~/.cache/horizon-e2e/7ec3f5b/`, far-side `xnet` export cache) are
deleted after the gates per the 2026-12-15 artefact ruling — listed
in the slice report.

### Coverage for the connector screen

| Family in the jar | State |
|---|---|
| connector screen opens from a configured connector | tested (phase AE interact → parsed title/slots, screenshot read-opened agreeing) |
| six side toggles listed by arm state | tested (parsed slots before click exact) |
| side toggle write + redraw + info readback | tested (west false→true→false parsed at slot, block state and info sides line) |
| connector name field | not ported (upstream name text field; no name state in port) |
| disabled-side sided-access gating | not ported (arms are readback state; walk unaffected — deviation) |
| full widget GUI / controller edit panels / filter slots | not ported (reduced menus; commands remain) |

### Changelog (0.2.16, for the registry record)

> **0.2.16 — the connector screen.** Right-clicking a connector now opens its screen: six slots list the connector's sides by their enabled state, and clicking a slot toggles that side, redrawing the menu with the new state saved on the block and shown in the readout. Proven in game offscreen: the parsed screen matches the connector's arms exactly, one click flips the west side on (slot, block state and readout all change by exactly that), a second click restores it, and a screenshot of the open screen agrees with the parsed slots. The connector name field and the full widget editing surfaces are still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Repop — the energy H rejoin, hosted (no bump; 0.2.16 stays)

*Scoped goal (notes-tail Next slice, quoted verbatim in the gate log
`evidence/xnet-repop/gate1.log`): the energy channel H rejoin —
fluxnetworks' recut package merged into the export, H0/H/H2 green in
the same full run, `SELFTEST=energychannel` naming the observed FE.*
Gate verdicts, all logged first: licence MIT rank 0 (`licence-gate`
exit 0, dispatchable); `dispatch-gate` exit 0 — ours on main (Update
route if ever bumped; this slice is evidence-only, so **no bump** and
the delivered package is byte-unchanged: 142,060 B, sha256
`579b8d2f…c9c1`, re-measured identical at gate and close); manifest
already names campaign pin `7ec3f5b46c…`/`e59da909…` at 0.2.16, so
**not retired, no recut**; merge state checked (`Update xnet 0.2.16`
PR #2321 MERGED 2026-12-15T13:55:10Z, main entry head 0.2.16);
author repo `AdLf0208/xnet` exists with test branch
`test/github-actions-xnet` whose src/tools/manifest were diff-identical
to this port before the workflow-only edits below.

**Hosted proof (Tier G primary, manual template fallback — the generic
`gh-slice prepare` workflow cannot merge siblings, so the previous
slice's adapted workflow was kept and extended).** Route decision
quoted: `ROUTE_BACKEND=github … full: GH primary (GH core 95%, Circle
remaining 29631/30000)`. Workflow adaptations on the test branch only
(never main): fluxnetworks sibling checkout/build/merge added beside
ID/IF/rftoolsbase; sibling checkouts moved to `$RUNNER_TEMP/siblings`
before native-build (run 49598318317: `unexpected package path:
.siblings/…/Cargo.toml`); siblings native-built at real paths, not
symlinks (run 49600363971: `unsupported file type in a content mod`);
SELFTEST leg scoped to `SELFTEST=energychannel`; F1 harness poll fix
(run 49607487077: single due operation missed on the hosted runner —
the known F1 flake; the harness now polls for the exact 20, which
cannot overshoot since the source holds exactly 20; harness-only,
product bytes unchanged, the same fix is in `tools/e2e.sh` here).

Final run **49611143258** (`success`, head `55908de`), five-native
merged game: xnet 0.2.16 + fluxnetworks (194,391 B, `083064d9…`,
author-main 0.2.17 @`7ec3f5b` built in-workflow) +
industrialforegoing (777,537 B, `7dfd74ad…`) + integrateddynamics
(94,311 B, `0c2bf017…`), rftoolsbase content (38,361 B, `b1622931…`)
as `--dev-mod` for P. Ladder: unit **65 passed** `EXIT:0`, clippy
`EXIT:0`, fmt `EXIT:0`, package build `EXIT:0` (in-workflow
`.hmod` build), native-build released 0.2.110 `EXIT:0` for xnet and
all four siblings. In game, PASS + `EXIT:0`, zero `BLOCKED` lines —
the H leg for the first time at this pin:

```
  extractor on the charged controller: sink 0 FE, source controller 100000 FE
  source known FE: 100000 (parsed), sink 0
  frozen: source 80700 FE, sink 19300 FE, 199 paid operation(s), buffer 0
  window: 50 paid energy tick(s) at 100 FE/tick: source lost 5000 FE, sink gained 5000 FE, expected 5000; buffer 0 + 150 charge - (1+2)*50 = 0 (held 0)
  drained window: source 250 -> 0 FE, sink gained 250 FE
  sink stopped at 24550 FE with the source drained
  recharged window: source 250 -> 0 FE, sink gained 250 FE
```

Counterfactual in the same workflow: `SELFTEST=energychannel` →
`FAIL: SELFTEST: the energy channel moved 5000 FE into the sink
(source lost 5000 FE) in 50 paid ticks at 100 FE/tick, so the check is
alive`, `EXIT:1`. Legacy legs A–G3, Q, Q2, R, R2, V–AE, D, P, E green
in the same run. Sight: the harness took its in-run screenshots
(xnet-screens/xnet-connectorscreen) and asserted the parsed
title/slots/sides textually in the log; the exported `e2e-shots`
artifact captured no files (its runner-temp glob missed the scratch
PNGs), so no read-opened frame claim is made this slice — parsed
assertions only, stated honestly. Gates on final bytes:
`check-e2e-logs.py xnet-e2e --strict` exit 0 (84 ok, incl.
`e2e-repop.log` PASS+EXIT:0 and `e2e-repop-selftest.log` FAIL+EXIT:1);
`check-slice.py xnet --strict` exit 0; `check-skills.py --notes` PASS.
Artefacts: this slice created none locally (hosted-only); idle-checked
local same-port export caches (8 × ~275 MB under
`~/.cache/horizon-e2e/7ec3f5b/xnet*`, no run active) and scratch clones
deleted — listed in the slice report.

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Namefield — the connector name (0.2.17)

*Gap line addressed*, from `## Slice boundary and gaps` item 3 and the
0.2.16 coverage row `connector name field | not ported (upstream name text
field; no name state in port)`:

> 3. **The full widget screens** (controller edit panels, filter slots,
>    copy/paste, connector name field). Reduced controller screen landed in
>    0.2.15 and the reduced connector screen in 0.2.16

The notes-tail Next slice named this as the smallest honest first part.
Full gate log: `ports/_shared/evidence/xnet-namefield/gate.log`.
Resume-check first: no in-flight namefield work on the port; the last
recorded slice is Repop (above), and the 0.2.16 hosted run 49611143258 is
adopted as the workflow baseline only (this slice changes product bytes).

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` — already the manifest's pin,
so **no recut and no pin change**. Licence MIT rank 0 (`licence-gate` exit
0); `dispatch-gate` exit 0 (ours on main → Update route). Merge state
checked: `Update xnet 0.2.16` PR #2321 MERGED 2026-12-15T12:23:13Z, main
entry head 0.2.16; **0.2.17 unused**. Author repo `AdLf0208/xnet` (public)
with `test/github-actions-xnet`.

### The gate (upstream measured, pin surface per part)

Upstream at `559b1d9` (the pack jar's 7.0.7 commit; shallow clone read,
then deleted):

| Rule | Upstream | Here |
|---|---|---|
| the field | `GuiConnector.java:80-88` `TextField nameField = new TextField().name(TAG_NAME)…`, pre-filled from `getConnectorName`; `:131` `window.bind(TAG_NAME, connector, TAG_NAME)`; `:55` requests `CMD_GET_NAME` | no field: the pin's server-built menu carries clicks only (below) |
| the write | `ConnectorTileEntity.java:66` `VALUE_NAME`; `:237-246` `setConnectorName`/`getConnectorName` over `ConnectorData`; `:325-327` `CMD_GET_NAME` reads/writes `PARAM_NAME` | `/xnet name <pos:block_pos> <name:text>` writes the connector block entity's saved `name` (`-` clears) |
| the store | `ConnectorData.java:9` `record ConnectorData(String name, byte enabled)`, codec field `"name"`, default `""` | a `name` string key on the connector's block entity |
| the readout | the field shows it; the controller lists connector names (`TileEntityController.java:492,676`) | `/xnet info <connector>` prints `name <name>` / `name none` |

Pin surface per part (SDK `7ec3f5b`):
- **text entry through the server-built menu: absent** — `host/menus.rs:19-27`
  `open_menu` is a chest menu of `rows` and item slots, and
  `hooks/menu_clicked.rs:4-14` a click carries only `slot`, `button`, `mode`
  and `uuid`; no string can travel from the menu to the server. →
  **`blocked(no text entry on the server-built menu)`**, that part only.
- **text entry on a client screen: present, but a client half** —
  `client/widgets.rs:1-3,322` (`TextField` for a mod's own screen opened with
  `ClientHost::mod_screen_open`, driven by the screen input hooks) and
  `host/network.rs:54-62` (`send_chat`, the client→server transport).
  Recorded for a future client-half slice: this port has no client half and
  its connector screen is a server-built chest menu.
- the sign editor is read-only for a mod (`host/screens.rs:150`).
- the server-side store/write/readout: present (`merge_data`/`data`, as the
  facade and proxy already use).

### What landed, TDD red first

- `runtime::NameEdit` + `parse_name` (`-` clears, a greedy text sets, empty
  refused) and `name_line` (`name <name>` / `name none`), two tests. RED
  first: **8 compile errors** on the missing surface, `TEST_EXIT:101`
  (`evidence/xnet-namefield/red-test.log`); GREEN: **67 passed** (65
  baseline + 2) in the hosted `unit.log` (`test result: ok. 67 passed`,
  `EXIT:0`).
- Glue: a `ConnectorEntity` block-entity part on a new `connector`
  block-entity type (the five normal connector blocks) and on the advanced
  connector's type; `/xnet name <pos:block_pos> <name:text>` (operator,
  like every editor) with `-` clearing; the `/xnet info <connector>` line
  `XNet connector at x,y,z: name <name>` / `name none`.

### In game (phase AF + D, hosted run 49790881784, quoted from `e2e-namefield.log`, EXIT:0)

```
== AF: the connector name is saved and read back (name) ==
  XNet connector at 1,100,0: name Main Intake
  XNet connector at 4,100,0: name none
  name read back: XNet connector at 1,100,0: name Main Intake
  XNet connector at 1,100,0: name none
… D (relaunch) …
  XNet connector at 1,100,0: name Main Intake
  XNet connector at 4,100,0: name none
```

The set is read back exactly, the second connector is the unnamed
differential, `-` clears it, and the name set again before the D relaunch is
still there after it (the block entity saves it). Counterfactual in the same
workflow: `SELFTEST=name` → `FAIL: SELFTEST: the connector at 1,100,0 reads
back 'XNet connector at 1,100,0: name Main Intake' after /xnet name, so the
check is alive` + `EXIT:1` (`e2e-namefield-selftest.log`). Every earlier leg
(A–G3, Q, Q2, R, R2, V–AE, P, E) is green in the same run, H included.

### Ladder (0.2.17), hosted run 49790881784 (success)

| Step | Result |
|---|---|
| unit | **67 passed**, `EXIT:0` — `evidence/xnet-namefield/unit.log` |
| fmt / clippy | `EXIT:0` both — `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` — `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0` for xnet and all four siblings |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V–AE, AF, D, P, E in one run — `e2e-namefield.log` |
| selftest (name) | `FAIL: SELFTEST: the connector at 1,100,0 reads back …`, `EXIT:1` — `e2e-namefield-selftest.log` |
| routing | route said `circle` (spend-Circle-first, remaining 28169 > 25% of 30000); Circle dispatch produced no workflow (suspended token / unregistered project) → `ROUTE_DECISION backend=github kind=full override=--backend (route said circle)` |

**Package.** `ports/xnet/xnet.hmod` **0.2.17**, **143,607 B**, sha256
`ceb5941d83dcc5d0c0784ab4b1665714d99ca3113953e08d0614090f5d4bd1d2`, built
twice byte-identical (`cmp` clean), `check` exit 0
(`xnet 0.2.17 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`),
`fits --build 7ec3f5b` → `7ec3f5b  made for`. Not published here (the
orchestrator appends the bump via the publisher); no registry entry
touched. Own `target/` and `.horizon` cleaned after verification; the
delivered package is in the port root.

### Coverage for the name field

| Family in the jar | State |
|---|---|
| connector name stored, set by command, cleared | `tested` (AF: set/readback/clear, SELFTEST=name inverted `EXIT:1`) |
| connector name readout | `tested` (AF + D: parsed `name Main Intake` / `name none`) |
| connector name persistence | `tested` (D relaunch keeps it) |
| connector name text entry (the GUI text field) | `blocked(no text entry on the server-built menu)`; a client-half TextField route is measured in the gate log and not carried |
| connector name shown in the controller's connector list | `not ported` (upstream lists it in its controller GUI; the port's readout is on the connector) |

### Changelog (0.2.17, for the registry record)

> **0.2.17 — the connector name.** A connector can now be named: `/xnet name <x> <y> <z> <name>` saves the name on the connector's block entity and `-` clears it, and `/xnet info` reads it back (`name Main Intake`, or `name none` when it has none), the name surviving a world relaunch. Upstream sets the same `ConnectorData.name` from the connector screen's text field; the server-built menu this port opens carries clicks only, so the command stands in for the field (a client-screen text field is a recorded future route). Proven in a hosted run: the name read back exactly, a second connector stayed unnamed, clearing worked, and the inverted `SELFTEST=name` leg failed naming the observed line.

Skills: superpowers/using-superpowers,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Advancedrate — the advanced connector's rate ceilings (0.2.18)

*Gap line addressed*, from `## Slice boundary and gaps` item 2:

> 2. **The advanced connector's remaining surfaces** (its energy/fluid rate
>    caps and the advanced access-side rule). The block, item, FE buffer and
>    5-tick floor landed in 0.2.8 (## Advancedconnector); the per-colour
>    advanced pairs landed in 0.2.11 (## Advancedcolours below).

The 0.2.8 gate row recorded it (`rates (gap) | maxRfRateAdvanced 100,000,
maxFluidRateAdvanced 5,000 ... not carried`) and the 0.2.11 changelog ended
with "The advanced energy and fluid rate caps, the advanced access-side rule,
routers and the screens are still to come." Full gate log:
`ports/_shared/evidence/xnet-advancedrate/gate.log`.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` — already the manifest's pin, so
**no recut and no pin change**. Licence MIT rank 0 (`licence-gate` exit 0);
`dispatch-gate` exit 0 (ours on main -> Update route). Merge state checked:
`Update xnet 0.2.17` PR #2548 MERGED 2026-12-16T13:36:09Z, main entry head
0.2.17; **0.2.18 unused** (no open xnet PR). Author repo `AdLf0208/xnet`
(public) with `test/github-actions-xnet`.

### The gate (upstream measured, pin surface per part)

Upstream read at `4873d52` (`1.21_neo`, version 1.21-7.0.10; every cited value
identical in the pack jar's 7.0.7 findings), shallow clone deleted after:

| Rule | Upstream | Here |
|---|---|---|
| energy ceiling | `Config.java:104-109`: `maxRfRateNormal` 10,000 / `maxRfRateAdvanced` 100,000, read by `getMaxRfRate(isAdvanced)` `:55-57`; `EnergyChannelSettings.getRateOrMax` `:288-296` uses the kind's max when the entry's rate is null (`ConnectorBlock.isAdvancedConnector(world, pos)` `:367-371`) | `max_rate(Energy, advanced)`; `/xnet rate` clamps to it; a new energy entry on an advanced connector seeds 100,000 (`EnergySettings::new_for`) |
| fluid ceiling | `Config.java:110-115`: 1,000 / 5,000; `FluidConnectorSettings` uses `getMaxFluidRate(advanced)` for the rate tooltip `:156` and the speed list's max `:171`, but its `getRate` `:129-131` has **no** advanced branch (the default stays 1,000 on both kinds) | `max_rate(Fluid, advanced)`; `/xnet rate` clamps to it; the 1,000 default is unchanged, the 5,000 cap is an explicit rate |
| access-side rule | `ItemChannelSettings.java:548-554`: an advanced connector uses `settings.getFacing()` as its access side | **not this slice** (the notes-tail gate names it a separate part); still `not ported` |

Pin surface per part (SDK `7ec3f5b`): `move_energy`'s `max` is a `u32`
(`horizon-mod-vocab/src/item/energy_capability.rs:72-95`) and `move_resources`'
`max` too (`content/resource.rs:591-598`) — no ceiling below the endpoint's
own. Endpoint ceilings measured read-only: the fluxnetworks herculean storage
transfers **120,000 FE a call** (`ports/fluxnetworks/src/runtime.rs:21-31`),
at or above 100,000; the industrialforegoing rancher tank holds **8,000 mB**
both ways (`ports/industrialforegoing/src/animalrancher.rs:97-114`), above
5,000.

**Per-part verdicts:** energy rate cap **EXPRESSIBLE**; fluid rate cap
**EXPRESSIBLE**; the advanced access-side rule stays `not ported` (separate
part, not carried here).

### What landed, TDD red first

- `runtime`: `MAX_ENERGY_RATE_FE`/`ADVANCED_MAX_ENERGY_RATE_FE`,
  `MAX_FLUID_RATE_MB`/`ADVANCED_MAX_FLUID_RATE_MB`, `max_rate(kind, advanced)`
  and `clamp_rate(kind, advanced, requested)` (`None`/unchanged for a kind with
  no rate), and `EnergySettings::new_for(mode, advanced)` (`new` delegates with
  the normal kind).
- `network`: one `connector_is_advanced` helper (the `/xnet speed` arm now
  shares it instead of repeating the block read), `/xnet rate` clamps its
  amount to the connector kind's ceiling, and `/xnet connector` seeds energy
  entries by the connector's kind.
- RED first (hosted, Circle ladder): **17 compile errors** (`max_rate`,
  `clamp_rate`, `EnergySettings::new_for` did not exist), `EXIT:101` — Circle
  workflow `1779f6f2-8097-432a-b7f6-947d4613b273` (pipeline
  `1f8f9ba8-c066-4c5e-a6d6-6f66ae95b37e` #7), log
  `evidence/github-actions-probes/xnet/run-1779f6f2-.../unit.log`. Baseline quoted
  from the 0.2.17 ladder: **67 passed**.
- GREEN: **69 passed** (67 + 2) in hosted run **49823853091** (`unit.log`),
  `fmt` `EXIT:0`, `clippy -D warnings` `EXIT:0`.

### Routing, and the first hosted attempt

`ROUTE_DECISION`s quoted: the ladder route said Circle
(`ladder: budget 26773 > reserve 3000 and GH core 84% > 20%`) and **ran there**
(the red above). The full route also said Circle
(`full: spend-Circle-first remaining 26341 > 25% of 30000 (GH core 79%)`), but
the Circle config prepare writes is the generic template, which cannot merge
the four sibling packages the xnet harness needs (ID/IF/rftoolsbase/
fluxnetworks), so the full leg was dispatched with
`ROUTE_DECISION backend=github kind=full override=--backend (route said circle)`
on the same prepared branch. `.circleci/config.yml` is on the test branch
(`prepare --backend both`).

The first GH full run **49820754597** failed at the P craft leg with
`python3: can't open file '/home/runner/work/_temp/ws/tools/craft_check.py'`:
prepare's harness adaptation writes `PORT=${PORT:-$CLONE}` while the sibling
workspace keeps the port at `$WS/ports/xnet`. The workflow now pins
`PORT=$WS/ports/xnet` beside `CLONE=$WS` (harness-only; no product bytes
changed) and the re-run is green.

### In game (phase AG + AH, quoted from `e2e-advancedrate.log`, EXIT:0)

```
  energy source block at 0,100,7: fluxnetworks:herculean_flux_storage
  energy source known FE: 6000000 (parsed), sink 0
  XNet controller at 1,100,8: channel 0 1,100,7 west extract, 100000 FE/tick, priority 0
  XNet controller at 1,100,8: channel 0 4,100,7 east insert, 100000 FE/tick, priority 0
  advanced window: 50 paid energy tick(s) at 100000 FE/tick: source lost 5000000 FE, sink gained 5000000 FE, expected 5000000; buffer 0
  XNet controller at 1,100,8: channel 0 1,100,7 west extract, 10000 FE/tick, priority 0
  normal window (differential): 50 paid energy tick(s) at 10000 FE/tick: sink gained 500000 FE
  fluid source block at 0,100,3: industrialforegoing:animal_rancher[subfacing=north]
  fluid source known mB: 8000 (parsed, industrialforegoing:milk), sink 0
  XNet controller at 1,100,4: channel 0 1,100,3 west extract, 1000 mB per operation every 20 ticks, priority 0
  XNet controller at 1,100,4: channel 0 1,100,3 west extract, 5000 mB per operation every 20 ticks, priority 0
  advanced fluid window: 1 paid operation(s) at 5000 mB: source lost 5000 mB, sink gained 5000 mB
  normal fluid window (differential): 1 paid operation(s) at 1000 mB: sink gained 1000 mB
```

The 150 FE window is exactly 50 paid ticks (1 FE channel + 2 FE operation
each): 50 x 100,000 FE moved at the advanced ceiling, conserved between the
herculean ends, and the same window on the same lane after replacing the
extractor's block with a normal connector (whose `/xnet rate 100000` clamped
to 10,000 in the parsed info line) moved exactly 500,000 FE. The fluid lane
seeded 8,000 mB: the 22 FE window (20 channel ticks + one due operation)
moved exactly 5,000 mB at the advanced cap, then 1,000 after the same
replacement clamps the request. Counterfactual in the same workflow:
`SELFTEST=advancedrate` -> `FAIL: SELFTEST: the advanced energy connector
moved 5000000 FE into the sink (source lost 5000000 FE) in 50 paid ticks at
100000 FE/tick, so the check is alive` + `EXIT:1`
(`e2e-advancedrate-selftest.log`). Every earlier leg (A–G3, Q, Q2, R, R2,
V–AE, AF, D, P, E) is green in the same run. Sight: the harness runs
`--offscreen` with no screenshot asserted for this slice, so no visual check
is claimed; every number above is a parsed chat/`ctl` value.

### Ladder (0.2.18), hosted run 49823853091 (success)

| Step | Result |
|---|---|
| unit | **69 passed**, `EXIT:0` — `evidence/github-actions-probes/xnet/run-49823853091/unit.log` |
| fmt / clippy | `EXIT:0` both — `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` — `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0` for xnet and all four siblings |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, R, R2, V–AE, AF, AG, AH, D, P, E in one run — `e2e-advancedrate.log` |
| selftest (advancedrate) | `FAIL: SELFTEST: the advanced energy connector moved 5000000 FE…`, `EXIT:1` — `e2e-advancedrate-selftest.log` |

**Package.** `ports/xnet/xnet.hmod` **0.2.18**, **144,934 B**, sha256
`4d8567d7d03af8f8acf0d7b04ebf9b1024db0d7909a59d20236255ac523c827a`, built
twice byte-identical (`cmp` clean), `check` exit 0
(`xnet 0.2.18 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`),
`fits --build 7ec3f5b` -> `7ec3f5b  made for`, 164 entries, packaged
`src/runtime.rs` sha256 `9f21d043…c9f6f` identical to the tree's and to the
hosted run's E line. Not published here (the orchestrator appends the bump
via the publisher); no registry entry touched. Own `target/` and `.horizon`
cleaned after verification; the delivered package is in the port root.

### Coverage for the advanced connector's rate ceilings

| Family in the jar | State |
|---|---|
| advanced energy entry default rate (the kind's max) | `tested` (AG: parsed 100000 FE/tick on both sides) |
| advanced energy rate ceiling in transport | `tested` (AG: 5,000,000 FE in 50 paid ticks conserved; SELFTEST=advancedrate inverted `EXIT:1`) |
| normal energy ceiling (the differential) | `tested` (AG: the same request clamps to 10000 and the window moves 500,000) |
| advanced fluid rate ceiling | `tested` (AH: 5,000 mB in one operation, milk on both tanks) |
| normal fluid ceiling (the differential) | `tested` (AH: clamped to 1000, one operation moves 1,000) |
| advanced access-side rule (`settings.getFacing()`) | `not ported` (separate part, gated separately) |

### Changelog (0.2.18, for the registry record)

> **0.2.18 — the advanced connector's rate ceilings.** An energy entry on
> an advanced connector now starts at 100,000 FE a tick (the jar's
> maxRfRateAdvanced; a normal connector starts at 10,000), a fluid entry
> can be set to 5,000 mB an operation (maxFluidRateAdvanced; normal 1,000),
> and /xnet rate clamps a request to the ceiling of the connector kind it
> edits. Proven in a hosted run: a 150 FE window moved exactly 5,000,000 FE
> at 100,000 a paid tick between two herculean flux storages, the same
> window on the same lane moved 500,000 after the extractor became a
> normal connector (its 100,000 request parsed as 10,000), and the fluid
> lane moved exactly 5,000 mB in one operation before the same replacement
> clamped it to 1,000, with SELFTEST=advancedrate failing on the observed
> delta. The advanced access-side rule is still to come.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Fluidroundrobin — the fluid channel's round robin and speed setter (0.2.19)

*Gap lines closed*, from `## Fluidchannel2`, "Gaps this slice leaves":

> `round-robin distribution on a fluid channel (upstream's default; the pass always uses priority order, as the energy channel does), a `/xnet speed` setter for fluid entries (speed is stored and defaults to 2; the speed command still serves item intervals)`

and the notes-tail `## Next slice` named exactly these two with the
`SELFTEST=fluidroundrobin` inversion. Full logs:
`ports/_shared/evidence/github-actions-probes/xnet/run-49857720470/`
(success) and `ports/_shared/evidence/xnet-e2e/e2e-0.2.19-hosted{,-selftest}.log`.
Resume-check first: no in-flight work on the port (the last recorded slice is
Advancedrate, 0.2.18, delivered). Gate: licence MIT rank 0
(`licence-gate` exit 0); `dispatch-gate` exit 0 (ours on main → Update
route); merge state checked: main entry head 0.2.17, PR #2610
(`Update xnet 0.2.18`) OPEN, so **0.2.19 unused**; manifest already at pin
`7ec3f5b`, so no recut.

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` +
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged).

### The gate (upstream measured, file and line)

Upstream read at `4873d52` (`1.21_neo`, version 1.21-7.0.10; every cited value
identical in the pack jar's 7.0.7 findings), shallow clone
`ports/_shared/upstream/xnet`, deleted after the findings:

| Rule | Upstream | Here |
|---|---|---|
| channel's default mode | `FluidChannelSettings.java:49` `channelMode = ChannelMode.ROUNDROBIN`; the item channel starts `PRIORITY` (`ItemChannelSettings.java:86`) | `Channel::default_mode`: a fresh fluid channel is round robin, every other kind priority; the saved `chN.mode` key still wins for an existing channel |
| where a round-robin operation starts | `FluidChannelSettings.java:215-224`: priority resets the offset to 0, round robin starts at `roundRobinOffset` and iterates `(j + startOffset) % consumersSize` | `fluid_destination_plan` rotates the priority order by the channel's session offset (the same `Controllers.offsets` store the item channel uses) |
| advancing the offset | `:261-263`: after a target actually fills, `roundRobinOffset = (target.index() + 1) % fluidConsumers.size()` | `next_offset(offset, plan.len(), used)`, once per operation that moved fluid — the item channel's rule (a limit: skipped destinations are not counted, so the offset can differ from upstream by the number of skipped consumers) |
| speed list | `FluidConnectorSettings.java:169-170,178`: choices are `Constants.SPEEDS`/`ADVANCED_SPEEDS` x 10 ticks (normal 20..400 step 20, advanced 10..400 step 10), shown as `speed * 10` | `fluid_speed_for(ticks, advanced)`: snap to 10 ticks, clamp to 20..400 (normal) / 10..400 (advanced), store ticks / 10 |
| speed write | `:219-221` `setSpeed` turns a stored 0 into 2; `:231` the GUI stores the chosen ticks / 10 | `/xnet speed` on a fluid entry writes `FluidSettings.speed`; the readout already prints `every {speed*10} ticks` |

Pin surface per part: the channel's saved mode key and the fluid entry's saved
speed field are both already carried (runtime save/load), and the offset is
session state because a block-entity write inside the tick is reverted at this
pin (ARCHITECTURE §3) — both parts expressible. **Upstream defects found:
none.**

### Red → green

Tests first (hosted, Circle ladder per `ROUTE_DECISION backend=circle kind=ladder`;
baseline quoted from 0.2.18: **69 passed**): **13 compile errors** (E0425
`fluid_destination_plan`, `fluid_speed_for` not found), `EXIT:101` - Circle
workflow `7dd491d6-5f8e-4094-b9b2-899c490f9d24` (pipeline 15). Green after
the implementation: **72 passed** (69 + 3), `EXIT:0`; fmt `EXIT:0`; clippy
`-D warnings` `EXIT:0` - hosted run 49857720470.

### Routing

`ROUTE_DECISION`s quoted: the red ladder and the first full leg both routed
`backend=circle` (`ladder: budget … > reserve 3000 and GH core 91% > 20%`,
`full: spend-Circle-first remaining … > 25% of 30000`). The Circle full
workflow `11da41bc-da76-4fb1-9db2-1048db7b0ea3` (pipeline 18) failed compiling
the then-current branch bytes (`E0502` in `rotate_plan`, fixed afterwards), so
the final legs ran `ROUTE_DECISION backend=github kind=full override=--backend
(route said circle)` and then `(route said github)` as the ledger fell below the
reserve. GH never publishes; no PR was opened or touched.

### In game (phase Q3, quoted from `e2e-0.2.19-hosted.log`, EXIT:0)

Five-native hosted game at `7ec3f5b`: xnet 0.2.19 + fluxnetworks +
industrialforegoing + integrateddynamics + rftoolsbase built and merged by the
workflow, rftoolsbase content as `--dev-mod` for P. The Q3 lane:
source rancher(8,5) - connector(9,5) - cable(10,5) - cable(11,5) -
connector(12,5) - rancher A(13,5), branch cable(10,4) - cable(10,3) -
connector(10,2) - rancher B(10,1); controller(9,4) on connector (9,5).

```
  Q3 source known mB: 8000 (parsed, industrialforegoing:milk), sink A 0, sink B 0
  roundrobin window: 4 paid operation(s): source lost 4000 mB, sink A gained 2000 mB, sink B gained 2000 mB
  priority window: 4 paid operation(s): sink A gained 0 mB, sink B gained 4000 mB
  speed-40 window: 1 paid operation(s): sink A gained 0 mB, sink B gained 1000 mB
```

The 88 FE windows are exact by construction (80 paid ticks x 1 FE + 4 operations
x 2 FE at the 20-tick default); a fresh fluid channel split the four operations
evenly across the two sinks, `priority` filled one sink with all 4,000 (equal
priorities, lower block position first), and after `/xnet speed … 40` the same
44 FE window paid exactly one operation (42 ticks + 2 FE) where the default pays
two, moving exactly 1,000 mB. The D relaunch reads back the persisted mode and
speed:

```
  XNet controller at 9,100,4: channel 0 fluid, 3 connector(s), roundrobin
  XNet controller at 9,100,4: channel 0 9,100,5 west extract, 1000 mB per operation every 40 ticks, priority 0
```

Counterfactual in the same workflow: `SELFTEST=fluidroundrobin` →
`FAIL: SELFTEST: the roundrobin fluid channel split 2000/2000 mB across two
sinks in 4 paid operations, so the check is alive` + `EXIT:1`
(`e2e-0.2.19-hosted-selftest.log`). Every earlier leg (A–G3, Q, Q2, R, R2,
V–AE, AF, AG, AH, D, P, E) is green in the same run.

Visual: headless (the round-robin split and the speed interval are machine state with no rendered
surface: identical blocks render in both modes, so a frame cannot distinguish them; the only oracle
is the parsed readout), no frames, no visual claim

### Ladder (0.2.19), hosted run 49857720470 (success)

| Step | Result |
|---|---|
| runtime RED (tests first) | 13 compile errors, `EXIT:101` — Circle workflow `7dd491d6-5f8e-4094-b9b2-899c490f9d24` |
| runtime GREEN | **72 passed**, `EXIT:0` — `unit.log` |
| fmt / clippy | `EXIT:0` both — `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` — `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0` for xnet and the four siblings — `native-build*.log` |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q, Q2, Q3, Q3b, Q3c, R, R2, V–AE, AF, AG, AH, D, P, E in one run — `e2e-human.log` |
| selftest (fluidroundrobin) | `FAIL: SELFTEST: the roundrobin fluid channel split 2000/2000 mB …`, `EXIT:1` — `e2e-selftest.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (91 ok); `check-slice.py xnet --strict` exit 0; `check-skills.py --notes ports/xnet --strict` exit 0; `check-skills.py --vision` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.19**, **146,397 B**, sha256
`ee00c5962ab9eaaf70d7ce09dc908cfd7bd4c178a24cfb7bfb4d8d405832e79e`, 164
entries, no packed `Cargo.lock`; built twice locally byte-identical (`cmp`
clean), `check` exit 0 (`xnet 0.2.19 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)`), `fits --build 7ec3f5b` →
`7ec3f5b  made for`. Not published here (the orchestrator appends the bump via
the publisher); no registry entry touched. Own `target/` and `.horizon`
cleaned after verification; the delivered package is in the port root.

### Coverage for the fluid channel's remaining settings

| Family in the jar | State |
|---|---|
| fluid channel distribution mode (round robin default, priority differential) | `tested` (Q3, Q3b; `SELFTEST=fluidroundrobin` inverted `EXIT:1`) |
| fluid speed setter and its saved interval | `tested` (Q3c parsed interval + exact one-operation window; D relaunch) |
| fluid filter (empty accepts any fluid) | `not ported` (gap; the pass has no matcher) |
| `minmax` stock level on fluid entries | `not ported` (gap) |
| multi-tank sources/sinks beyond `move_resources` index order | `not ported` (gap, proven only on the rancher's single tank) |

### Changelog (0.2.19, for the registry record)

> **0.2.19 — fluid channels round-robin by default, and their speed is settable.**
> A fluid channel now distributes its operations across its inserters round robin
> (the jar's default) instead of always filling the highest priority first;
> `/xnet mode` still switches it to priority. `/xnet speed` now also edits fluid
> entries, setting the ticks between a fluid extractor's operations (the fluid
> screen's own list, 20..400 ticks on a normal connector and 10..400 on an
> advanced one). Proven in a hosted run: four paid operations split exactly
> 2,000/2,000 mB across two rancher sinks where priority filled one with all
> 4,000, and after `/xnet speed 40` a 44 FE window paid exactly one operation
> moving 1,000 mB where the default pays two; both settings survive a relaunch,
> and SELFTEST=fluidroundrobin inverted the split assertion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the fluid channel's remaining settings (gap 1's fluid
  remainder): the fluid filter and the `minmax` stock level. Exact gap lines
  from `## Fluidchannel2`, "Gaps this slice leaves": `the fluid filter (an
  empty upstream filter accepts any fluid, which is all that moves)`,
  `minmax stock levels on fluid entries` (and multi-tank sources/sinks stay a
  limit of the named pair).
- **Why it fits the tier:** `machines` — the same fluid tick and saved settings
  (`FluidChannelSettings.tickFluidHandler`'s matcher and minmax), no new block,
  menu or capability; the Q/Q3 rancher pair is proven hosted, so the assertion
  is an increment of it.
- **Gate first:** `FluidChannelSettings.java:145-157` (matcher and minmax on
  extract) and `:272-294` (minmax on insert), `FluidConnectorSettings.java:210-217`
  (`getMatcher` = bucket-to-fluid of the ghost filter); pin surface: the
  `FLUIDS` capability's fluid id read from `ResourceHandler::resource`.
- **In-game assertion that proves it:** set a filter for the fluid the source
  holds and assert transport continues, then set a filter for a fluid it does
  not hold and assert the frozen window moves exactly 0 mB; set `minmax 5000`
  on the extractor with an 8,000 mB source and assert it keeps exactly 5,000
  after a drained window, with `SELFTEST=fluidfilter` failing on the observed
  kept amount and `EXIT:1`.
- **Recorded alternative (same family):** the advanced access-side rule
  (`ItemChannelSettings.java:548-554`), which needs a side-sensitive container.

## Fluidfilter — the fluid channel's filter and minmax stock levels (0.2.20)

*Gap lines closed*, from `## Fluidchannel2`, "Gaps this slice leaves":

> `the fluid filter (an empty upstream filter accepts any fluid, which is all that moves)`, `minmax stock levels on fluid entries`

and the notes-tail `## Next slice` named exactly these two with the
`SELFTEST=fluidfilter` inversion. Full logs: hosted run 49900366045 (success) at
`ports/_shared/evidence/github-actions-probes/xnet/run-49900366045/` and
`ports/_shared/evidence/xnet-e2e/e2e-0.2.20-hosted{,-selftest}.log`.
Resume-check: this slice was a respawn after an outage; the in-flight work
(branch head `e43e27a`, a queued hosted run) was adopted and the queued run
watched to its end - nothing verified was redone. Gate: licence MIT rank 0
(`licence-gate` exit 0); `dispatch-gate` exit 0 (ours on main → Update route);
merge state checked: registry `main` entry head **0.2.19** (published since the
brief was written; 0.2.20 absent from the entry), PR #2610 (`Update xnet
0.2.18`) **MERGED** at 2026-12-16T16:33:51Z, no open xnet PR, so **0.2.20
unused**; manifest already at pin `7ec3f5b`, so no recut.

CI: backend=github (ROUTE_DECISION backend=github kind=full - the slice's runs are GitHub Actions workflow runs on `test/github-actions-xnet`: red ladder 49877746685, full 49900366045; route at record time `ROUTE_BACKEND=github`, "github primary (pipeline order: 1 GitHub Actions, 2 Cloudflare Builds, 3 CircleCI; GH core 87%)"); single backend: no other backend tried

Visual: headless (the filter and minmax are machine state with no rendered
surface: identical blocks render in either mode, so a frame cannot
distinguish them; the only oracle is the parsed readout), no frames, no visual
claim

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` +
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged).

### The gate (upstream measured, file and line)

Upstream read at `4873d52` (`1.21_neo`, version 1.21-7.0.10), shallow clone
`ports/_shared/upstream/xnet`, with the pack jar's own version fetched into the
same clone for comparison: commit `559b1d9` is `version=1.21-7.0.7`, and the
matcher/minmax rules below are identical in both (the 7.0.10 refactor only split
simulate/execute drains and changed the round-robin advance; 7.0.7 cites in
parentheses). Clone deleted after the findings.

| Rule | Upstream | Here |
|---|---|---|
| extract matcher | `FluidChannelSettings.java:145` `extractMatcher = settings.getMatcher()`; `:202-208` drains at the rate with that matcher, or any fluid when it is null/empty | the extractor's filter resolved to a `FluidKey`; `move_resources`' predicate accepts only that fluid (any when unset) |
| extract minmax | `:149-157` `count = getMinmax()`; `amount = countFluid(handler, extractMatcher)`; `canextract = amount - count`; nothing at `<= 0`; `toextract = min(rate, canextract)` | `fluid_extract_limit(rate, matching, minmax)` |
| count | `:296-304` sums every non-empty tank matching the matcher (null = all) | `matching_fluid` over (`canonical id`, amount) pairs read from `ResourceHandler::resource`/`amount` |
| destination matcher | `:234-236` (7.0.7 `:208-211`) a consumer whose matcher is set and differs from the moved stack is skipped | a destination whose filter names another fluid is skipped |
| destination minmax | `:272-294` (7.0.7 `:217-227`) `toInsert = min(rate, amount)`, then `min(toInsert, count - countFluid(handler, settings.getMatcher()) - alreadyFilled)` | `fluid_insert_limit(rate, offered, matching, minmax)` |
| filter source | `FluidConnectorSettings.java:209-217` (7.0.7 `:210-217`) `getMatcher` = the ghost filter item converted to a fluid; `:133-136` `getMinmax`; `:242,259-262` saved under `TAG_MINMAX`/`TAG_FLT` | one fluid id in the entry's saved field list (`-` = none) and `Option<u32>` minmax; `/xnet filter` and `/xnet minmax` edit them |

Pin surfaces: the `FLUIDS` capability's `ResourceHandler<FluidResource>`
(`resource`/`amount`/`insert`/`extract`), and `FluidKey::id(host)` for the
canonical id text. Both parts expressible. **Upstream defects found: none.**

### Red → green

Tests first (hosted, GitHub Actions at branch head `0132bbd`; baseline quoted
from 0.2.19: **72 passed**): **29 compile errors** for the missing surface
(E0425 `fluid_matches`, `matching_fluid`, `fluid_extract_limit`,
`fluid_insert_limit`; E0599 `FluidSettings::with_filter`/`with_minmax`),
`EXIT:101` - run 49877746685. The first green attempt (run 49886679928) failed
to compile on `fluid_key_id` (E0599, no such method on `ServerHost`); the fix
commits `a43ec9f`, `fb4c21a` (manifest bump) and `e43e27a` (all name reads
through `FluidKey::id(host)`) followed. Green: **76 passed** (72 + 4),
`EXIT:0`; fmt `EXIT:0`; clippy `-D warnings` `EXIT:0` - hosted run 49900366045.

### In game (phase Q4, quoted from `e2e-0.2.20-hosted.log`, EXIT:0)

Five-native hosted game at `7ec3f5b`: xnet 0.2.20 + fluxnetworks +
industrialforegoing + integrateddynamics + rftoolsbase built and merged by the
workflow. The Q4 lane reuses the proven Q3 shape: source rancher(14,8) -
connector(15,8) - cable(16,8)/(17,8) - connector(18,8) - sink A rancher(19,8),
branch cable(16,7)/(16,6) - connector(16,5) - sink B rancher(16,4);
controller(15,7) on connector (15,8).

```
  matching-filter window: 4 paid operation(s): source lost 4000 mB, sinks gained 4000 mB
  nonmatching-filter window: 4 paid operation(s): source lost 0 mB, sinks gained 0 mB
  minmax window: 4 paid operation(s): source kept 5000 mB of 8000, sinks gained 3000 mB
  sink minmax window: sink A gained 500 mB, sink B gained 500 mB (both minmax 500)
```

Q4a: a filter naming `industrialforegoing:milk` (the source's fluid) kept the
channel moving - 4 paid operations moved 4,000 mB. Q4b: a filter naming
`minecraft:water` (not held) paid the same 4 operations (the 2 FE cost is paid
before the match) and moved exactly 0 mB. Q4c: `minmax 5000` on the extractor
kept exactly 5,000 of the reseeded 8,000 mB tank and delivered exactly 3,000.
Q4d: `minmax 500` on both inserters stocked each sink to exactly 500 mB. The D
relaunch reads the saved settings back:

```
  XNet controller at 15,100,7: channel 0 16,100,5 north insert, 1000 mB per operation every 20 ticks, priority 0, filter all, minmax 500
  XNet controller at 15,100,7: channel 0 18,100,8 east insert, 1000 mB per operation every 20 ticks, priority 0, filter all, minmax 500
```

Counterfactual in the same workflow: `SELFTEST=fluidfilter` →
`FAIL: SELFTEST: minmax 5000 kept 5000 mB of the 8000 mB source after 4 paid
operation(s), so the check is alive` + `EXIT:1`
(`e2e-0.2.20-hosted-selftest.log`; the message names the observed kept amount,
and the normal run's `[ "$src1" = 5000 ]` is what would go red had minmax
leaked). Every earlier leg (A–G3, Q–Q3c, R, R2, V–AH, D, P, E) is green in the
same run.

### Ladder (0.2.20), hosted run 49900366045 (success)

| Step | Result |
|---|---|
| runtime RED (tests first) | 29 compile errors, `EXIT:101` - run 49877746685 |
| runtime GREEN | **76 passed**, `EXIT:0` - `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` - `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0` for xnet and the four siblings - `native-build*.log` |
| in game (PASS) | **PASS + `EXIT:0`**, A–G3, Q–Q3c, Q4a–d, R, R2, V–AH, D, P, E in one run - `e2e-human.log` |
| selftest (fluidfilter) | `FAIL: SELFTEST: minmax 5000 kept 5000 mB of the 8000 mB source …`, `EXIT:1` - `e2e-selftest.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (93 ok); `check-slice.py xnet --strict` exit 0; `check-skills.py --notes ports/xnet --strict` exit 0; `check-skills.py --vision` exit 0; `check-skills.py --ci` exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.20**, **150,152 B**, sha256
`5a8ce3c372499caa78afb665ea5536f5233c8c5248f2e8c695a186cc1205462d`, 164
entries, no packed `Cargo.lock`; built twice locally byte-identical (`cmp`
clean), `check` exit 0, `fits --build 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
→ `7ec3f5b  made for`, packaged `src/runtime.rs` sha256 `af8a5333…6cd5`
identical to the tree's (and to the hosted E-phase quote). Not published here
(the orchestrator appends the bump via the publisher); no registry entry
touched. Own `target/` and `.horizon` cleaned after verification; the delivered
package is in the port root.

### Coverage for the fluid channel's remaining settings

| Family in the jar | State |
|---|---|
| fluid filter on an extractor (matcher of the drain and the count) | `tested` (Q4a matching keeps transport; Q4b nonmatching moves exactly 0 mB while still paying) |
| `minmax` on an extractor (keep the stock level) | `tested` (Q4c 5000 of 8000 kept exactly; `SELFTEST=fluidfilter` inverted `EXIT:1`) |
| `minmax` on inserters (stock the destination) | `tested` (Q4d both sinks stocked to exactly 500) |
| the filter and minmax saved settings across a relaunch | `tested` (D reads both inserter entries back with `minmax 500`) |
| multi-tank sources/sinks beyond `move_resources` index order | `not ported` (gap, proven only on the rancher's single tank) |

### Changelog (0.2.20, for the registry record)

> **0.2.20 — fluid filters and stock levels.** A fluid connector's filter now
> decides which fluid moves: naming the fluid the source holds keeps the
> channel running, and a filter for a fluid the source does not hold moves
> nothing while the jar's operation cost is still paid. The `minmax` stock
> level works on both ends: on an extractor it keeps that many mB in the
> source (minmax 5000 left exactly 5000 of an 8000 mB tank), and on an
> inserter it stocks the destination to that many (two sinks each stopped at
> exactly 500). `/xnet filter` and `/xnet minmax` edit the settings and
> `/xnet info` reads them back; proven in a hosted run with SELFTEST=fluidfilter
> inverting the kept-amount assertion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the advanced access-side rule (`ItemChannelSettings.java:548-554`),
  the recorded alternative from the last notes tail: an advanced connector's
  insert/extract access is restricted by the side the operation comes from.
- **Why it fits the tier:** `machines` - a rule inside the existing item tick
  and connector settings; no new block, menu or capability. The advanced
  connector and its rate ceilings are already proven hosted (`## Advancedrate`).
- **Gate first:** `ItemChannelSettings.java:548-554` (access side on
  insert/extract), `ConnectorSettings`' saved side fields; pin surface: the
  existing `SIDED` capability lookup the item channel already uses, plus a
  side-sensitive container fixture (a chest with a side-restricted handler, or
  two connectors on different sides of one inventory).
- **In-game assertion that proves it:** on an advanced extractor set to a
  restricted access side, assert a window moves items from that side only
  (moved count on the allowed side, exactly 0 on the refused side), with
  `SELFTEST=accessside` inverting the refused-side assertion and `EXIT:1`.

## Accessside - the advanced connector's access side (0.2.21)

*Gap line closed*, from `## Slice boundary and gaps` item 2 and the 0.2.18 coverage row:

> `the advanced connector's access-side rule stays not ported (gap 2)` / `| advanced access-side rule (`settings.getFacing()`) | `not ported` (separate part, gated separately) |`

and the notes-tail `## Next slice` named it with the `SELFTEST=accessside` inversion.
Full logs: hosted run 49944017592 (success) at
`ports/_shared/evidence/github-actions-probes/xnet/run-49944017592/` and
`ports/_shared/evidence/xnet-e2e/e2e-0.2.21-hosted{,-selftest}.log`.
Gate: licence MIT rank 0 (`licence-gate` exit 0); `dispatch-gate` exit 0 (ours on main ->
Update route); merge state checked: registry `main` entry head **0.2.19**, PR #2679
(`Update xnet 0.2.20`) **OPEN** (not merged), so **0.2.21 unused**; manifest already at
pin `7ec3f5b`, so no recut.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Visual: headless (the advanced access side is machine state: the same furnace and connector
blocks render identically whichever face is accessed, so a frame cannot show which face was
reached; the only oracle is the parsed container counts), no frames, no visual claim

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` +
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged).

### The gate (upstream measured, file and line)

Upstream read at `4873d52` (`1.21_neo`, version 1.21-7.0.10), shallow clone
`ports/_shared/upstream/xnet`, with the pack jar's own version fetched into the same
clone for comparison: commit `559b1d9` is `version=1.21-7.0.7`. The access-side rule
**differs** between the two: 7.0.10's `getAccessSide` returns the opposite face for a
normal connector and `getFacing()` for an advanced one; 7.0.7 has no `getAccessSide`
and both call sites read `settings.getFacing()`. `getFacing()` itself is the same in
the `rftoolsbase` helper: the saved `facingOverride` or the SidedConsumer side.
The port keeps the near face for normal connectors (its proven behaviour) and adds
the 7.0.10 advanced arm.

| Rule | Upstream | Here |
|---|---|---|
| access side | `ItemChannelSettings.java:548-554`: advanced -> `settings.getFacing()`, else `sidedConsumer().side().getOpposite()` | `access_side(advanced, side)` in runtime; both item capability lookups use it |
| call sites | `:226` (extractor handler), `:349` (destination handler) | `run_operation` (source), `move_up_to` (destination) |
| `getFacing` | `AbstractConnectorSettings.getFacing()` (rftoolsbase): `facingOverride == null ? side : facingOverride` | the entry side; the override is not carried (gap: no facing field in the settings or the server-built menu) |
| advanced check | `ConnectorBlock.isAdvancedConnector()` on the connector's block | `connector_is_advanced(host, level, connector)` (the same helper `/xnet speed` and `/xnet rate` use) |
| 7.0.7 comparison | both call sites read `getFacing()` | recorded: the normal arm is the 7.0.10 rule; the advanced arm (entry side) matches both versions |

Pin surface: the existing `ITEMS` capability lookup with a side
(`level.capability(host, &ITEMS, pos, Some(face))`) - expressible. **Upstream
defects found: none** (the 7.0.7/7.0.10 difference is a rule change, not an internal
inconsistency; the port follows the analysed 7.0.10 rule and records the difference).

### Red -> green

Tests first (hosted, baseline quoted from 0.2.20: **76 passed**): **6 compile errors**
for the missing surface (E0425 `access_side` not found in `src/runtime.rs`),
`error: could not compile xnet (lib test) due to 6 previous errors`, `EXIT:101` -
run 49923077811 (ladder job failed; the e2e job builds without `cfg(test)` so it is
not the red evidence). Green after the implementation: **77 passed** (76 + 1),
`EXIT:0`; fmt `EXIT:0`; clippy `-D warnings` `EXIT:0` - hosted run 49944017592.

### In game (phase AI, quoted from `e2e-0.2.21-hosted.log`, EXIT:0)

```
  extractor connector at 20,100,7: xnet:advanced_connector[down=false,east=true,north=false,south=true,up=false,west=false]
  side-sensitive fixture at 20,101,7: minecraft:furnace[facing=north,lit=false]
  furnace seeded: input 16 emerald, output 32 diamond
  advanced window: 10 paid operation(s): destination got 10 emerald (entry side), 0 diamond (refused side); furnace input 6, output 32
  normal window (differential): 10 paid operation(s): destination got 10 diamond, 0 emerald; furnace input 6, output 22
```

The fixture is a furnace, whose top face reaches only its input slot and whose
bottom face the output and fuel slots (`AbstractFurnaceBlockEntity.getSlotsForFace`
at the pin). With the connector below it and the entry side `up`, the advanced
extractor reached the top face: exactly 10 emerald moved, exactly 0 diamond, the
output untouched at 32. The same entry on a normal connector reached the opposite
(`down`) face: exactly 10 diamond, 0 emerald, the input untouched at 6. The
120 FE windows are exact by construction (100 paid ticks x 1 FE + 10 operations x 2 FE).

Counterfactual in the same workflow: `SELFTEST=accessside` ->
`FAIL: SELFTEST: the advanced extractor moved 10 emerald(s) from its entry side and 0 diamond(s) from the refused opposite face in 10 paid operation(s), so the check is alive`
+ `EXIT:1` (`e2e-0.2.21-hosted-selftest.log`).

### Ladder (0.2.21), hosted run 49944017592 (success)

| Step | Result |
|---|---|
| runtime RED (tests first) | 6 E0425 errors, `EXIT:101` - run 49923077811 |
| runtime GREEN | **77 passed**, `EXIT:0` - `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` - `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0` for xnet and the four siblings - `native-build*.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` |
| selftest (accessside) | `FAIL: SELFTEST: the advanced extractor moved 10 emerald(s) ...`, `EXIT:1` - `e2e-selftest.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (95 ok); `check-slice.py xnet --strict` exit 0; `check-skills.py --notes ports/xnet --strict` exit 0; `check-skills.py --vision` exit 0; `check-skills.py --ci` exit 0 |

Runs before the green, kept honestly: 49927353608 failed because the freshly
prepared workflow was the shared template, which lacks xnet's sibling-workspace
steps (the previous branch workflow carried them; `rftoolsbase`/ID/IF/fluxnetworks
packages were missing, so the ID leg failed at 1571). The proven branch workflow
was restored and the branch re-run: 49934004183 attempt 1 hit the documented F1
flake (`one operation at 200 ticks moved 0 of 20`; it has flaked in
49607487077 and the screens slice before), attempt 2 passed F1 but failed AI
because the controller sat between the extractor and the cable (network line
`20,100,7` only, so the inserter was off-network). The controller moved south of
the extractor and run 49944017592 is green.

**Package.** `ports/xnet/xnet.hmod` **0.2.21**, **150,639 B**, sha256
`8afc34e304a891500ba6df446bf77575ea55bab9d26401b57562fd25de51fe02`, built
twice locally byte-identical (`cmp` clean), `check` exit 0
(`xnet 0.2.21 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`),
`fits --build 7ec3f5b46c2cd06bff377e8080bffef3e7edff19` -> `7ec3f5b  made for`,
version inside 0.2.21. Not published here (the orchestrator appends the bump via
the publisher); no registry entry touched. Own `target/` and `.horizon` cleaned
after verification; the delivered package is in the port root.

### Coverage for the advanced access side

| Family in the jar | State |
|---|---|
| advanced extractor access side (entry side) | `tested` (AI: 10 emerald moved from the furnace top, exactly 0 diamond from the bottom; `SELFTEST=accessside` inverted `EXIT:1`) |
| normal connector access side (the differential) | `tested` (AI: the same entry moved 10 diamond from the furnace bottom and 0 emerald from the top) |
| advanced inserter access side (`:349`) | `tested` in the `## Accessside-inserter` section below (AJ: the destination call site proved in game; `SELFTEST=accessside-insert` inverted `EXIT:1`) |
| the GUI facing override (`TAG_FACING`) | `not ported` (no facing field in the settings or the server-built menu; the default arm is what this slice implements) |

### Changelog (0.2.21, for the registry record)

> **0.2.21 - the advanced connector's access side.** An item entry on an
> advanced connector now reaches the inventory on the connector's own side
> (upstream's `getFacing`, the entry side when no facing override is set),
> while a normal connector keeps reaching the opposite face. Proven in a
> hosted run on a furnace, whose faces answer different slots: the advanced
> extractor moved 10 emerald from the top face and exactly 0 diamond from the
> refused bottom face, and the same entry on a normal connector moved 10
> diamond from the bottom and 0 emerald from the top; `SELFTEST=accessside`
> inverted the assertion and exited 1.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the advanced inserter's access side (`ItemChannelSettings.java:349`,
  the destination call site of `getAccessSide`), the one arm of the rule AI could
  not observe: the destination connector was normal there.
- **Exact gap line:** the coverage row `advanced inserter access side (:349) | not ported separately`.
- **Why it fits the tier:** `machines` - the same rule in the same item tick; no new
  block, menu or capability. The furnace fixture and the side-sensitive capability
  read are already proven (AI).
- **Gate first:** `ItemChannelSettings.java:349` (`getItemHandlerAt(consumer.getConnectedEntity(), getAccessSide(consumer))`)
  and `:548-554`; pin surface: the `ITEMS` capability with a side (proven in AI).
- **In-game assertion that proves it:** on an advanced inserter whose entry side
  faces a furnace's top face, insert into the input slot and assert the item lands in
  the input (read back through `ctl container`), then assert exactly 0 arrived in the
  output/fuel slots reachable from the refused opposite face, with
  `SELFTEST=accessside-insert` inverting the refused-side assertion and `EXIT:1`.

## Accessside-inserter - the advanced inserter's access side (no bump; 0.2.21 stays)

*Gap line closed*, from the 0.2.21 coverage table above:

> `advanced inserter access side (:349) | not ported separately (same access_side rule; the destination in AI is a normal connector, so the advanced insert arm is unobserved in game)`

and the 0.2.21 notes-tail `## Next slice` named it with the `SELFTEST=accessside-insert` inversion.
Full logs: hosted run 49970367073 (success) at
`ports/_shared/evidence/github-actions-probes/xnet/run-49970367073/` and
`ports/_shared/evidence/xnet-e2e/e2e-0.2.21-hosted-inserter{,-selftest}.log`.
Gate: licence MIT rank 0 (`licence-gate` exit 0); `dispatch-gate` exit 0 (ours on main ->
Update route); merge state checked: registry `main` entry head **0.2.19**, PR #2679
(`Update xnet 0.2.21`) **OPEN** (not merged), so nothing was published for this evidence-only
slice; manifest already at pin `7ec3f5b`; delivered package re-measured **0.2.21**, 150,639 B,
sha256 `8afc34e304a891500ba6df446bf77575ea55bab9d26401b57562fd25de51fe02`.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Visual: headless (the advanced inserter's access side is machine state: the furnace and connector blocks render identically whichever face is reached, so a screenshot cannot show which face was used, and the run exported no frames), no frames, no visual claim

**Why no bump.** The destination call site (`network.rs` `move_up_to`) already used the
`access_side` rule 0.2.21 implemented for the extractor: no `src/` byte changed in this slice,
whose product is the in-game observation and the AJ harness phase. Per the ruling "an
evidence-only slice is not a version" (2026-11-21) 0.2.21 stays delivered and no package was
rebuilt.

### The gate (upstream measured, file and line)

Upstream read at `4873d52` (`1.21_neo`, 1.21-7.0.10) and at the pack jar's commit
`559b1d9` (1.21-7.0.7), shallow clone `ports/_shared/upstream/xnet` (deleted after the
findings): `ItemChannelSettings.getAccessSide` at `:548-554` returns `settings.getFacing()`
for an advanced connector and `sidedConsumer().side().getOpposite()` otherwise; its two call
sites are `:226` (extractor, proved in 0.2.21) and **`:349` (destination, this slice)**:
`getItemHandlerAt(consumer.getConnectedEntity(), getAccessSide(consumer))`. At `559b1d9`
both call sites read `settings().getFacing()` (`:220`, `:342`) - the rule 7.0.10 splits into
two arms. `getFacing()` is the saved facing override or the SidedConsumer side; the GUI
override is not carried (gap). The facing field is handled only for advanced connectors
(`ConnectorEditorPanel` imports `TAG_FACING`; `ItemConnectorSettings` gates it on `advanced`).
Pin surface: `level.capability(host, &ITEMS, pos, Some(face))` - expressible, and now proved
for the destination lookup.
**Upstream defects found: none.**

### In game (phase AJ, quoted from `e2e-0.2.21-hosted-inserter.log`, EXIT:0)

```
  inserter connector at 30,100,14: xnet:advanced_connector[down=false,east=true,north=false,south=true,up=false,west=false]
  side-sensitive fixture at 30,101,14: minecraft:furnace[facing=north,lit=false]
  furnace seeded: input empty, fuel 3 coal, output 7 gold; source chest 16 emerald
  furnace slots after seeding: [null,{"count":3,"item":"minecraft:coal"},{"count":7,"item":"minecraft:gold_ingot"}]
  furnace slots before the advanced window: [null,{"count":3,"item":"minecraft:coal"},{"count":7,"item":"minecraft:gold_ingot"}]
  furnace slots after the advanced window: [{"count":10,"item":"minecraft:emerald"},{"count":3,"item":"minecraft:coal"},{"count":7,"item":"minecraft:gold_ingot"}]
  fixture after the advanced window: minecraft:furnace[facing=north,lit=false]
  advanced window: 10 paid operation(s): furnace got 10 emerald (entry side), fuel 3 coal, output 7 gold (refused side), source left 6
  normal window (differential): 10 paid operation(s): furnace emerald 10 -> 10, source left 16 emerald
```

The fixture is the furnace from AI (top face = input slot only; bottom face = output and
fuel). The advanced inserter sat below it with entry side `up`; the 120 FE window paid 10
operations and delivered exactly 10 emerald into slot 0 (the raw dump), leaving the refused
side's 3 coal and 7 gold untouched. The same entry on a normal connector reached the
opposite (`down`) face, whose slots refuse emerald: 0 more arrived and the source kept its
16. 120 FE windows = 100 paid ticks x 1 FE + 10 operations x 2 FE.

Counterfactual in the same workflow: `SELFTEST=accessside-insert` ->
`FAIL: SELFTEST: the advanced inserter delivered 10 emerald(s) to the entry-side input and left 3 coal + 7 gold in the refused opposite-face slots in 10 paid operation(s), so the check is alive`
+ `EXIT:1` (`e2e-0.2.21-hosted-inserter-selftest.log`).

### Ladder (hosted run 49970367073, success)

| Step | Result |
|---|---|
| runtime unit | **77 passed**, `EXIT:0` - `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` - `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0` for xnet and the four siblings - `native-build.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` |
| selftest (accessside-insert) | `FAIL: SELFTEST: the advanced inserter delivered 10 emerald(s) ...`, `EXIT:1` - `e2e-selftest.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (97 ok); `check-slice.py xnet --strict` exit 0; `check-skills.py --notes ports/xnet --strict` exit 0; `check-skills.py --vision` exit 0; `check-skills.py --ci` exit 0; `verify-sdk-package.py xnet` 1/1 |

Runs before the green, kept honestly: 49952006605 failed at the R phase because prepare
regenerated the workflow from the shared template, which lacks xnet's sibling-workspace
steps (the ID/IF/rftoolsbase/fluxnetworks packages were absent: `Unknown block type
'integrateddynamics:variablestore'`, `FAIL: the source cable did not register in the
four-native game: minecraft:air`). The sibling steps were restored on the current template
and the branch re-run. 49961892686 reached AJ but read slot-indexed counts: the container
reply's slot entries carry no `slot` field in this readout, so `select(.slot == N)` matched
nothing (the seeded coal/gold read 0 while the source had lost exactly 10 emerald); AJ now
reads by item id (emerald is accepted only by the furnace's top face) and dumps the raw
slots.

### Coverage for the advanced inserter access side

| Family in the jar | State |
|---|---|
| advanced inserter access side (`:349`) | `tested` (AJ: 10 emerald into the furnace input from the entry side, 0 more from the refused bottom face, source 16 -> 6; `SELFTEST=accessside-insert` inverted `EXIT:1`) |
| normal connector destination (the differential) | `tested` (AJ: the same entry moved nothing; the source kept 16) |
| advanced extractor access side (`:226`) | `tested` in 0.2.21 (AI) |
| the GUI facing override (`TAG_FACING`) | `not ported` (no facing field in the settings or the server-built menu; the default arm is what this slice implements) |

### Changelog

None: evidence-only, no registry version (0.2.21 stays; PR #2679 carries 0.2.20 + 0.2.21).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the energy channel's filter and stock level (`EnergyConnectorSettings`'s
  filter slots and `count`/`minmax`), the same reduction the fluid channel got in 0.2.20.
- **Exact gap line:** from `## Slice boundary and gaps` item 1: "the energy entries'
  filter and stock level stay gaps".
- **Why it fits the tier:** `machines` - the entry settings the energy operation already
  reads; no new block, menu or capability. The flux-storage source/sink fixture and the
  FE readouts (`flux_energy`, `/xnet info` energy lines) are already proven (H, AG).
- **Gate first:** `EnergyChannelSettings` in the upstream clone (its `getMatcher` and
  stock fields) and the port's `EnergySettings`; pin surface: the existing
  `native_move_energy` path - expressible.
- **In-game assertion that proves it:** on the H energy fixture, a filter naming the
  source's block item keeps the channel moving FE while a filter for something the
  source does not hold moves exactly 0 FE in a window that still pays its operations;
  `minmax 500` on the sink stocks it to exactly 500 FE, read back from the flux status
  line, with `SELFTEST=energyfilter` inverting the kept-amount assertion and `EXIT:1`.

## Energyminmax - the energy channel's stock level (0.2.22)

*Gap line closed*, from `## Slice boundary and gaps` item 1:

> the energy entries' filter and stock level stay gaps

and the notes-tail `## Next slice` named the minmax with a `SELFTEST=energyfilter`
inversion. **The artefact corrects one half of that premise: the energy connector
has no filter to port.** At both analysed commits its GUI offers mode, priority,
rate and minmax only (`EnergyConnectorSettings.java:114-127`), its insert/extract
tag sets carry no `TAG_FLT` (`:129-130`), and the whole energy package has zero
"filter" hits - the item and fluid connectors are the ones with ghost-slot
filters. Nothing is invented to fill it: the slice is the `minmax` stock level,
the inversion is `SELFTEST=energyminmax`, and `/xnet filter`/`unfilter` now refuse
on an energy channel instead of editing another kind's entry. Full logs: hosted
run 50006009222 (success) at
`ports/_shared/evidence/github-actions-probes/xnet/run-50006009222/` and
`ports/_shared/evidence/xnet-e2e/e2e-0.2.22-hosted{,-selftest}.log`.

Resume-check: no in-flight work on the port (the last recorded slice is
Accessside-inserter, 0.2.21, delivered). The dispatch brief on disk
(`var/migration/brief-slice-xnet-topup.md`) was written for the earlier access-side
slice; the dispatch message was taken as authoritative, as the HANDOVER precedent
records for a stale brief.

Gate: licence MIT rank 0 (`licence-gate` exit 0); `dispatch-gate` exit 0 (ours on
main -> Update route); `precheck-mod` exit 3 ("already ported - not a new
dispatch" - the continuation-slice reading). Merge state checked with
`gh pr view 2679`: registry `main` entry head **0.2.19**; PR #2679 (`Update xnet
0.2.21`, head `submit/xnet-0.2.20`) **OPEN**, `mergedAt` null, so **0.2.22
unused**. Author repo `AdLf0208/xnet` is PUBLIC and `test/github-actions-xnet`
resolved; its `.circleci/config.yml`, `README.md`, `RECEIPT.md` and `notes.md` are
present (`CONTENT.md` does not exist in this campaign's repos - recorded, not
invented). Delivered package at the gate: 0.2.21, 150,639 B, sha256 `8afc34e3…`;
manifest already at pin `7ec3f5b`, no recut.

CI: backend=github (ROUTE_DECISION backend=github kind=full; GH core 90%); single backend: no other backend tried

Visual: screenshots read-open 2 frame(s), sha256 fba0f7ff25eefbe1c4b426e3435c6a0ee6093557327163abc009aaf44f5a54d9 (xnet-screens), 7f0c90520dc80cea249949f76c7fdebc0b9dc079c143f669b452ef90de924c63 (xnet-connectorscreen), verdict recorded, PNGs deleted

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` +
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged).

### The gate (upstream measured, file and line)

Upstream read at `4873d52` (`1.21_neo`, version 1.21-7.0.10) and at the pack jar's
commit `559b1d9` (1.21-7.0.7), shallow clone `ports/_shared/upstream/xnet`,
deleted after the findings. The minmax rules are identical in both; 7.0.7 line
numbers in parentheses.

| Rule | Upstream | Here |
|---|---|---|
| extract minmax | `EnergyChannelSettings.java:117-123` (7.0.7 `:116-122`): `count = settings.getMinmax()`; `level = getEnergyLevel(te, side.getOpposite())`; `level < count` -> `continue` (the extractor is disabled) | `energy_extract_limit(rate, level, minmax)`: 0 under the count, else the rate |
| insert minmax | `:184-190`: `level >= count` -> `continue` (the consumer is skipped); else `totransfer = min(consumer.rate(), energy)` (`:192`) | `energy_insert_limit(rate, offered, level, minmax)`: 0 at the count, else `min(rate, offered)` |
| the level | `getEnergyLevel` `:211-219` reads the connected block's `Capabilities.EnergyStorage.BLOCK` on the facing side | `source_cap.amount(host)` / `target_cap.amount(host)` through the same side-filtered `ENERGY` handler |
| settings | `EnergyConnectorSettings.java:42` field, `:158-160` getter, `:126` GUI, `:167,178,191` update/JSON/NBT | `EnergySettings.minmax` as the fourth saved settings field (`-` = unset), `with_minmax`/`without_minmax`, `/xnet minmax` edits energy and fluid entries, `/xnet info` reads it |
| filter | **none exists** (see the opening paragraph) | nothing ported; the command refuses |

**Semantics, recorded rather than "fixed":** the jar's own tooltip
(`xnet.energy.minmax.tooltip.formatted` in the pack jar's `en_us.json`) is
"Disable %s if energy|is too %s" - a disable gate, not a clamp. So an operation
may take the source below the count (600 with minmax 500 runs 600 -> 500 -> 400)
and the sink can overshoot if its rate is larger than the remainder. The fluid
channel clamps; the energy channel gates. That asymmetry is the mod's stated
design in both tooltips, not an internal inconsistency, so the port reproduces
each exactly (coverage row and limits below).

Pin surface: the `ENERGY` capability's `EnergyHandler::amount(host)`
(`horizon-mod-vocab` `item/energy_capability.rs:12-21`) - expressible.
**Upstream defects found: none.**

### Red -> green

Tests first (hosted, baseline quoted from 0.2.21: **77 passed**): **12 compile
errors** for the missing surface (E0425 `energy_extract_limit` /
`energy_insert_limit`, E0599 `EnergySettings::with_minmax` / `without_minmax` /
`minmax`), `error: could not compile xnet (lib test) due to 12 previous errors`,
`EXIT:101` - run 49985169733. Green after the implementation: **80 passed**
(77 + 3), `EXIT:0`; fmt `EXIT:0`; clippy `-D warnings` `EXIT:0` - hosted run
50006009222.

### In game (phase AK, quoted from `e2e-0.2.22-hosted.log`, EXIT:0)

Five-native hosted game at `7ec3f5b`: xnet 0.2.22 + fluxnetworks +
industrialforegoing + integrateddynamics + rftoolsbase, the H lane reused
(flux storage at 43,8 and 48,8; connectors 44,8 and 47,8; controller 44,9),
both storages reset to known values first.

```
  sink minmax window: sink 500 FE (minmax 500), source 99500 FE
  sink minmax second window: sink 500 -> 500 FE
  without minmax: sink 500 -> 10500 FE
  extractor minmax under the level: source 400 FE, sink +0
  extractor minmax at 600: source 600 -> 400 FE
```

The inserter's 100 FE/tick rate meets minmax 500 in exactly five operations, and
the next 100-tick paid window moves nothing (`500 -> 500`): the gate disables the
inserter at the count. Clearing it moves 10,000 FE again in the same window - the
differential inside one passing run. The extractor with minmax 500 and a 400 FE
source is disabled (0 FE moved while the channel paid its tick), and from 600 FE
it runs two 100 FE operations and stops under the count (the gate's threshold
semantics, as upstream). The readout matched each edit
(`44,100,8 west extract, 100 FE/tick, priority 0, minmax 500` /
`47,100,8 east insert, ... minmax 500`), and `/xnet filter` on the energy
channel answered `an energy connector has no filter` without touching the entry.

Counterfactual in the same workflow: `SELFTEST=energyminmax` ->
`FAIL: SELFTEST: minmax 500 stocked the sink to 500 FE (source 99500 FE), so the
check is alive (selftest: must fail)` + `EXIT:1`
(`e2e-0.2.22-hosted-selftest.log`). The normal run's `[ "$ak_k1" = 500 ]` is what
would go red had minmax leaked; the held second window and the clear-and-resume
differential are its internal controls. Every earlier leg (A-G3, Q-Q4d, R, R2,
V-AH, AI, AJ, D, P, E) is green in the same run.

Runs before the green, kept honestly: run 49996041673 had the e2e PASS and the
inversion failing, but the workflow refused it - the inverted leg must print its
marker (`(selftest: must fail)`, `(selftest, must fail)` for `SELFTEST=1`) and the
port's `fail` printed none. `fail()` now appends the marker to every SELFTEST
message, which fixes all 21 inversions at once instead of one message. Also:
`prepare` regenerates the workflow from the shared template, which carries none
of xnet's sibling-workspace steps and loses the root-package knob (phase E reads
`$PORT/xnet.hmod`); both were restored on the branch, as the 49927353608 and
49952006605 failures had shown before.

### Ladder (0.2.22), hosted run 50006009222 (success)

| Step | Result |
|---|---|
| runtime RED (tests first) | 12 compile errors, `EXIT:101` - run 49985169733 |
| runtime GREEN | **80 passed**, `EXIT:0` - `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` - `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0` for xnet and the four siblings - `native-build*.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` |
| selftest (energyminmax) | `FAIL: SELFTEST: minmax 500 stocked the sink to 500 FE ...`, `EXIT:1` - `e2e-selftest.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (99 ok); `check-slice.py xnet --strict` exit 0; `check-skills.py --notes ports/xnet --strict` exit 0; `check-skills.py --vision` exit 0; `check-skills.py --ci` exit 0; `verify-sdk-package.py xnet` 1/1 |

**Package.** `ports/xnet/xnet.hmod` **0.2.22**, **151,793 B**, sha256
`c90aebc93c41d4e86ee5f695d3d9b1ed9e2f059ed4b52e5c5f990a874110174e`, 164
entries, no packed `Cargo.lock`; built twice locally byte-identical (`cmp`
clean), `check` exit 0, `fits --build 7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
-> `7ec3f5b  made for`, version inside 0.2.22. Deployed to the port root. Not
published here (the orchestrator appends the bump via the publisher); no
registry entry touched.

### Coverage for the energy channel's settings

| Family in the jar | State |
|---|---|
| `minmax` on an extractor (disable under the count) | `tested` (AK: 400 FE moved 0 in a paid window, 600 FE ran to 400) |
| `minmax` on an inserter (stock to the count) | `tested` (AK: exactly 500, held in a second window, resumed after clearing; `SELFTEST=energyminmax` inverted `EXIT:1`) |
| the `minmax` saved setting across a channel edit | `tested` (the `/xnet info` readback after each edit; the D relaunch reads saved entries back) |
| the filter on energy entries | `not in the jar` (`EnergyConnectorSettings.java:114-127,129-130`: mode, priority, rate, minmax only; nothing to port, none invented) |
| multiple energy handlers behind one connector | `not ported` (gap; the legs use the flux storage's single handler) |

Changelog (0.2.22, for the registry record):

> **0.2.22 - energy stock levels.** An energy connector's `minmax` stock level
> now works on both ends, as the jar's disable gate: an extractor is disabled
> while its source holds less than the count, and an inserter is disabled once
> its destination holds the count, so minmax 500 on a sink stocks it to exactly
> 500 FE and leaves it there while the channel keeps paying its tick. `/xnet
> minmax` edits energy entries (it was fluid-only) and `/xnet info` reads the
> level back; `/xnet filter` says an energy connector has no filter instead of
> editing another kind's entry. Proven in a hosted run with
> SELFTEST=energyminmax inverting the stocked-sink assertion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the logic channel's other sensor modes - the energy sensor first
  (`xnet.enum.logic.sensormode.energy` = "Scans the amount of energy in
  connected block"), then the remaining item/fluid sensor variants.
- **Exact gap line:** from `## Slice boundary and gaps` item 1: "the logic
  channel's other sensor modes, colour bits and boolean filters".
- **Why it fits the tier:** `machines` - the same logic tick and saved sensor
  settings; no new block, menu or capability. The RS sensor pair is already
  proven in game (`## Logicchannel2`), and the `ENERGY` handler's `amount` is
  just proven in AK.
- **Gate first:** `LogicConnectorSettings`' sensor mode field and `RSSensor`'s
  energy mode in the upstream clone; pin surface: the `ENERGY` capability's
  `EnergyHandler::amount` plus the existing `signal` read.
- **In-game assertion that proves it:** on the logic fixture, a sensor in
  energy mode over a flux storage charged to a known amount thresholds it
  (`gt` a value below the amount -> the DIRECT output drives its exact
  configured level; above it -> 0), read back parsed from the reader cable,
  with `SELFTEST=logicsenergy` inverting the driven level and `EXIT:1`.

## Sensormodes - the logic channel's energy sensor (0.2.23)

*Gap line closed*, from `## Slice boundary and gaps` item 1:

> the logic channel's other sensor modes, colour bits and boolean filters

and the notes-tail `## Next slice` named the energy sensor first
(`xnet.enum.logic.sensormode.energy` = "Scans the amount of energy in
connected block"), then the remaining item/fluid variants. This slice closes
the **energy** mode (and the OFF mode); the item and fluid modes stay the
gap's remainder. Full logs: hosted run 50034142207 (success) at
`ports/_shared/evidence/github-actions-probes/xnet/run-50034142207/` and
`ports/_shared/evidence/xnet-e2e/e2e-0.2.23-hosted{,-selftest}.log`; the red
is run 50025732572.

Gate: licence MIT rank 0 (`licence-gate` exit 0); `dispatch-gate` exit 0
(ours on main -> Update route); merge state checked with `gh pr view 2679`:
registry `main` entry head **0.2.19**; PR #2679 (`Update xnet 0.2.22`, head
`submit/xnet-0.2.20`) **OPEN**, `mergedAt` null, so **0.2.23 unused**;
manifest already at pin `7ec3f5b`, no recut. Author repo `AdLf0208/xnet`
PUBLIC, branch `test/github-actions-xnet` resolved; `.circleci/config.yml`
(present, current template markers), `README.md`, `RECEIPT.md` and `notes.md`
present (`CONTENT.md` does not exist in this campaign's repos - recorded, not
invented). Delivered package at the gate: 0.2.22, 151,793 B, sha256
`c90aebc9…174e`.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Visual: screenshots read-open 2 frame(s), sha256 dd97620e0cb79339bc965295c87bd20ce7a296788d38e9441c9f40a29fed18d0 (xnet-screens), 3707d404a82229bde05d9211329d16d8de67304c8c6665f1d290d7fa38000cfa (xnet-connectorscreen), verdict recorded, PNGs deleted

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` +
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged).

### The gate (upstream measured, file and line)

Upstream read at `4873d52` (`1.21_neo`, version 1.21-7.0.10) and at the pack
jar's commit `559b1d9` (1.21-7.0.7), shallow clone
`ports/_shared/upstream/xnet`, deleted after the findings. `RSSensor.java` is
**identical at both commits** (the only logic-package file that differs
between them is `LogicChannelSettings.java`), so one citation covers both.

| Rule | Upstream | Here |
|---|---|---|
| sensor modes | `SensorMode.java`: OFF, ITEM, FLUID, ENERGY, RS; `RSSensor.java:147-186` switches on it | `SensorMode { Off, Rs, Energy }` in runtime; item/fluid stay the gap |
| energy read | `:171-175`: `isEnergyTE(te, getFacing())` then `operator.match(getEnergyLevel(te, getFacing()), amount)`; `EnergyChannelSettings.java:204-219` reads `Capabilities.EnergyStorage.BLOCK` at the connected position on the given side | the `ENERGY` capability at the block behind the connector, `amount(host)`, queried on the face facing the connector (`opposite(entry.side)` - the energy channel's measured convention), compared by `SensorOperator::matches` |
| mode setting | `RSSensor.java:38` field default OFF, `:78-80` getter, `:132` the stack slot is item/fluid only, `:138-145` the GUI choice, `:189` update | `LogicSettings.sensor_mode` as the fifth saved field (`rs` when a 0.2.22 save has four); `/xnet sensormode` edits it, `/xnet info` reads it back |
| off mode | `:181-184` returns false | `sensor_test` returns false for Off |
| threshold | the operator/amount are shared by every mode (`:177-180` is RS's `world.getSignal(pos, getFacing())`) | the RS read is unchanged; the same `SensorOperator`/amount compare the energy amount |

Pin surface: the `ENERGY` capability's `EnergyHandler::amount`
(`horizon-mod-vocab` `item/energy_capability.rs:12-21`), already used by the
energy channel (0.2.5, AK) - expressible, no new hook, capability or block.

**Deviations recorded (not defects):** the jar's fresh sensor defaults to OFF
with operator EQUAL and amount 0 (`RSSensor.java:38-40`); the port keeps its
proven `gt 0` and RS read so entries saved before a mode existed keep working
(a 0.2.22 four-field save loads as `rs`). Upstream's sensor passes
`getFacing()` to `getEnergyLevel` while its own energy channel passes
`side.getOpposite()`; the port uses one measured convention
(`opposite(entry.side)`) for both (the flux storage answers every face, so the
in-game leg cannot distinguish them; the unit rule and the energy channel's
proven read are what the port follows).

**Upstream defects found: none.**

### Red -> green

Tests first (hosted, baseline quoted from 0.2.22: **80 passed**): **25
compile errors** for the missing surface (19x E0433 `cannot find type
'SensorMode' in this scope`, 6x E0599 `no method named
sensor_mode/with_sensor_mode`), `error: could not compile xnet (lib test) due
to 25 previous errors`, `EXIT:101` - run 50025732572 (`unit.log`). The first
red dispatch (50021746115) failed at fmt instead, because the pushed test-only
file was not yet rustfmt'ed; the formatted one is the red quoted here. Green
after the implementation: **83 passed** (80 + 3), `EXIT:0`; fmt `EXIT:0`;
clippy `-D warnings` `EXIT:0` - hosted run 50034142207.

### In game (phase AL, quoted from e2e-0.2.23-hosted.log, EXIT:0)

Five-native hosted game at `7ec3f5b` (xnet 0.2.23 + fluxnetworks +
industrialforegoing + integrateddynamics + rftoolsbase, as the H/R lanes
require). The AL lane: flux storage(21,9) - connector(22,9) [sensor west] -
cable(23,9) - cable(24,9) - connector(25,9) [output east] - ID
cable[part_west=reader](26,9); controller(22,8) on the sensor connector.

```
  flux storage at 21,100,9: fluxnetworks:basic_flux_storage
  reader cable at 26,100,9: integrateddynamics:cable[part_down=none,part_east=none,part_north=none,part_south=none,part_up=none,part_west=reader]
  flux storage holds 1000 FE
  XNet controller at 22,100,8: channel 0 25,100,9 east output 7 direct
  XNet controller at 22,100,8: channel 0 22,100,9 west sensor energy gt 500
  XNet controller at 22,100,8: channel 0 logic, 2 connector(s), priority
  XNet: charged 22,100,8 with 50 FE (50 FE stored)
  energy sensor over the threshold: sink parsed level 7 (storage 1000 FE, gt 500, configured redstoneOut 7)
  XNet: charged 22,100,8 with 10 FE (10 FE stored)
  energy sensor under the threshold: sink parsed level 0 (storage 1000 FE, gt 1500)
  XNet: charged 22,100,8 with 10 FE (10 FE stored)
  energy sensor restored: sink parsed level 7 (storage 1000 FE, gt 500)
```

The flux storage holds a known 1000 FE (parsed from `/fluxnetworks info`), the
sensor is in the jar's ENERGY mode with `gt 500`, and the reader cable parses
the output connector's emitted level: exactly 7 (the configured
`redstoneOut`) while the storage is over the threshold, exactly 0 once the
threshold is raised above the stored amount, and 7 again on restore. The
differential is inside the passing run (same fixture, same FE, only the
threshold changes); `sensor rs` on the same connector is the pre-existing R
leg, unchanged.

Counterfactual in the same workflow: `SELFTEST=logicsenergy` ->
`FAIL: SELFTEST: the energy sensor drove the sink to parsed level 7 (flux
storage 1000 FE over threshold gt 500, configured redstoneOut 7), so the
check is alive (selftest: must fail)` + `EXIT:1`
(`e2e-0.2.23-hosted-selftest.log`).

### Ladder (0.2.23), hosted run 50034142207 (success)

| Step | Result |
|---|---|
| runtime RED (tests first) | 25 compile errors, `EXIT:101` - run 50025732572 |
| runtime GREEN | **83 passed**, `EXIT:0` - `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` - `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0`, `native-7ec3f5b-193f37000e67 built and selected for its instance` - `native-build.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` |
| selftest (logicsenergy) | `FAIL: SELFTEST: the energy sensor drove the sink to parsed level 7 ...`, `EXIT:1` - `e2e-selftest.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (101 ok); `check-slice.py xnet --strict` exit 0; `check-skills.py --notes ports/xnet --strict` exit 0; `check-skills.py --vision` exit 0; `check-skills.py --ci` exit 0; `verify-sdk-package.py xnet` 1/1 |

**Package.** `ports/xnet/xnet.hmod` **0.2.23**, **153,595 B**, sha256
`b5d5d07b9d323b280207b3e51c941120fd3ab01131669f10d756ee77cb1fd226`, 164
entries, no packed `Cargo.lock`; built twice locally byte-identical (`cmp`
clean), `check` exit 0 (`xnet 0.2.23 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)`), `fits --build
7ec3f5b46c2cd06bff377e8080bffef3e7edff19` -> `7ec3f5b  made for`, version
inside 0.2.23, packaged `src/runtime.rs` sha256 `96622fba…f606` identical to
the tree's. Deployed to the port root. Not published here (the orchestrator
appends the bump via the publisher); no registry entry touched.

### Coverage for the logic channel's sensor modes

| Family in the jar | State |
|---|---|
| energy sensor mode (ENERGY threshold on the stored FE) | `tested` (AL: 1000 FE over `gt 500` drove level 7, under `gt 1500` drove 0, restored 7; `SELFTEST=logicsenergy` inverted `EXIT:1`) |
| off sensor mode | `tested` (unit: never reads true; the command accepts `off`) |
| rs sensor mode | `tested` in `## Logicchannel2` (R/R2), readout now says `sensor rs …` |
| item sensor mode | `not ported` (later slice: needs the sensor's ghost-slot filter and an inventory fixture, `RSSensor.java:149-160`) |
| fluid sensor mode | `not ported` (later slice: the bucket-to-fluid filter and a tank fixture, `:162-170`) |
| the sixteen colour bits, non-DIRECT boolean filters | `not ported` (gap 1 remainder, unchanged) |

Changelog (0.2.23, for the registry record):

> **0.2.23 - the logic channel's energy sensor.** A logic sensor now has a
> mode: `rs` (the redstone signal, the existing behaviour), `energy` (the FE
> stored in the block behind the connector, read through the ENERGY
> capability) or `off`. In energy mode the sensor thresholds the stored FE
> with the same operator and amount as before, so `gt 500` over a storage
> holding 1000 FE drives the DIRECT output to its configured level while a
> threshold above the stored amount drives it to 0. `/xnet sensormode` edits
> the mode and `/xnet info` reads it back (`sensor energy gt 500`); old saved
> entries load as `rs`. Proven in a hosted run: a flux storage at a known
> 1000 FE drove the output to 7 (parsed from a reader cable), 0 above the
> threshold and 7 again on restore, with `SELFTEST=logicsenergy` inverting
> the driven-level assertion.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the logic sensor's item and fluid modes (`RSSensor.java:149-170`),
  the remainder of the same gap after the energy mode.
- **Exact gap line:** from `## Slice boundary and gaps` item 1: "the logic
  channel's other sensor modes, colour bits and boolean filters" (the item and
  fluid modes).
- **Why it fits the tier:** `machines` - the same logic tick and saved sensor
  settings; no new block, menu or capability. The `ITEMS` and `FLUIDS`
  capability reads are already proven by the item and fluid channels, and the
  readout/command shape exists (`/xnet sensormode`).
- **Gate first:** `RSSensor.countItem`/`countFluid` (`:204-250`) and the
  sensor's ghost-slot `filter` (`:44,154-160`), `FluidTools.convertBucketToFluid`;
  pin surface: `ITEMS`/`FLUIDS` capability reads plus the existing signal read.
- **In-game assertion that proves it:** on the logic fixture, an item sensor
  over a chest holding 10 stone with `gt 5` drives the output to 7 and with
  `gt 15` to 0, and a fluid sensor over a seeded rancher tank (4,000 mB) with
  `gt 3000` drives 7 and `gt 5000` 0, each parsed from the reader cable, with
  `SELFTEST=logicsitem` / `logicsfluid` inverting and `EXIT:1`.

## Sensormodes2 - the logic channel's item and fluid sensors (0.2.24)

*Gap line closed*, from `## Slice boundary and gaps` item 1:

> the logic channel's other sensor modes, colour bits and boolean filters

and the notes-tail `## Next slice` after 0.2.23 named exactly this family: the
logic sensor's item and fluid modes (`RSSensor.java:149-170`), the remainder of
the same gap. This slice closes the **item** and **fluid** modes and the
sensor's ghost-slot **filter**; the sixteen colour bits and the non-DIRECT
boolean filters stay the gap's remainder. Full logs: hosted runs 50056634321
and 50066371592 (both success) at
`ports/_shared/evidence/github-actions-probes/xnet/run-50056634321/` and
`run-50066371592/`, copied to `ports/_shared/evidence/xnet-e2e/e2e-0.2.24-*`; the
red is run 50043946225 and the first (failed) green attempt is 50047307271.

Gate: licence MIT rank 0 (`licence-gate` exit 0); `dispatch-gate` exit 0 (ours
on main -> Update route); merge state checked with `gh pr view 2679`: registry
`main` entry head **0.2.19**; PR #2679 (`Update xnet 0.2.23`, head
`submit/xnet-0.2.20`) **OPEN**, `mergedAt` null, so **0.2.24 unused**; manifest
already at pin `7ec3f5b`, no recut. Author repo `AdLf0208/xnet` PUBLIC, branch
`test/github-actions-xnet` resolved (at `4d28265` at the gate);
`.circleci/config.yml`, `README.md`, `RECEIPT.md` and `notes.md` present
(`CONTENT.md` does not exist in this campaign's repos - recorded, not
invented). Delivered package at the gate: 0.2.23, 153,595 B, sha256
`b5d5d07b…fd226`.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

Visual: screenshots read-open 2 frame(s), sha256 843b20c0c00d43810881eff02bc7c2ec28e92a46c1e3123a87d92fc9ce5cf609 (xnet-screens), e284ccba8a16b291284a3b7d4d3fe04379714c41874162061f080fcbf1de9078 (xnet-connectorscreen), verdict recorded, PNGs deleted

**Pin.** Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` +
horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (unchanged).

### The gate (upstream measured, file and line)

Upstream read at `4873d52` (`1.21_neo`, version 1.21-7.0.10) and at the pack
jar's commit `559b1d9` (1.21-7.0.7), shallow clone
`ports/_shared/upstream/xnet`, deleted after the findings. `RSSensor.java` is
**identical at both commits** (`git diff 559b1d9 4873d52` touches only
`LogicChannelSettings.java` and `LogicTools.java` in the logic package), so one
citation covers both.

| Rule | Upstream | Here |
|---|---|---|
| sensor modes | `SensorMode.java`: OFF, ITEM, FLUID, ENERGY, RS; `RSSensor.java:147-186` switches on it | `SensorMode { Off, Rs, Energy, Item, Fluid }` in runtime |
| item read | `:149-160`: storage scanner, else `ItemChannelSettings.getItemHandlerAt(te, getFacing())`; null handler -> false; `countItem(handler, filter, amount + 1)` then `operator.match(cnt, amount)` | the `ITEMS` capability at the block behind the connector on the connector's access side (`access_side`, the item channel's measured rule), every stack summed by `matching_items` |
| fluid read | `:162-170`: `FluidChannelSettings.getFluidHandlerAt(te, getFacing())`; null -> false; `countFluid(handler, filter, amount + 1)` then `operator.match` | the `FLUIDS` capability on the same face, tanks summed by `matching_fluid` |
| filter | `:44` one ghost `ItemStack`; `:118-135` the GUI enables it only for ITEM/FLUID; `:154-160` item matcher; `:228-255` a bucket converts to a fluid (`FluidTools.convertBucketToFluid`) | one optional id string per logic entry, the sixth saved field; `/xnet filter` sets it and `-` clears it; matched verbatim against the counted id |
| count | `countItem`/`countFluid` stop at `amount + 1` | the port sums fully: the early stop only shortens the sum and no operator's answer differs on it (documented in `matching_items`) |
| storage scanner | `RFToolsSupport.isStorageScanner(te)` special case | not ported: no storage-scanner surface among our ports and no cross-mod API at the pin |

Pin surface: the `ITEMS`/`FLUIDS` capabilities' `ResourceHandler` reads
(`size/resource/amount`), already used by the item channel (0.2.1) and the
fluid channel (0.2.6) - no new hook, capability or block, so the `machines`
tier shape holds.

**Deviations recorded (not defects):** the jar's fluid filter is a bucket item
converted to a fluid; the port has no item -> fluid conversion, so the filter
is the fluid id itself (the same reduction the fluid channel's filter already
made). The jar's storage-scanner branch is not ported (no referent). The port
reads the access side with `access_side` (the item channel's rule) where
upstream passes `settings.getFacing()` directly; on a normal connector that is
the same opposite face the energy sensor reads.

**Upstream defects found: none.** The early stop is an optimisation with the
same operator answers; the bucket filter is a design choice, not a broken
behaviour.

### Red -> green

Tests first (hosted, baseline quoted from 0.2.23: **83 passed**): run
**50043946225** failed the ladder with **15 compile errors** (E0599
`SensorMode::Item`/`Fluid` and `with_filter`, E0425 `matching_items`, two
`&LogicSettings is not an iterator`, two E0609 `no field settings`),
`error: could not compile xnet (lib test) due to 15 previous errors`,
`EXIT:101` (`run-50043946225/unit.log`); fmt `EXIT:0`.

Green after the implementation: **84 passed** (83 + 1 new test; two existing
tests extended), `EXIT:0`; fmt `EXIT:0`; clippy `-D warnings` `EXIT:0` - both
hosted runs.

The first green attempt, run **50047307271**, failed in the pre-existing AB
lane: the new AM lane sat at x=31..36, z=9, directly beside AB's blue network
at z=10, and the networks joined - AB's expected member list no longer
matched (`network ... 33,100,9 32,100,9 34,100,9 35,100,9` appeared). The fix
moved AM to x=8..13 (an empty arena window); the AM/AN assertions themselves
had already passed in that run. 50056634321 is the first green.

### In game (phases AM/AN, quoted from the hosted logs, EXIT:0)

AM, run 50056634321:

```
  chest at 8,100,9: minecraft:chest[facing=north,type=single,waterlogged=false]
  chest holds 10 stone
  XNet controller at 9,100,8: channel 0 9,100,9 west sensor item gt 5
  item sensor over the threshold: sink parsed level 7 (chest 10 stone, gt 5, configured redstoneOut 7)
  item sensor under the threshold: sink parsed level 0 (chest 10 stone, gt 15)
  XNet controller at 9,100,8: channel 0 9,100,9 west sensor item gt 0, filter minecraft:dirt
  dirt filter over the stone chest: sink parsed level 0 (gt 0)
  filter cleared: sink parsed level 7 (chest 10 stone, gt 0)
```

AN, run 50066371592:

```
  rancher at 38,100,9: industrialforegoing:animal_rancher[subfacing=north]
  rancher holds 4000 mB of industrialforegoing:milk
  XNet controller at 39,100,8: channel 0 39,100,9 west sensor fluid gt 3000
  fluid sensor over the threshold: sink parsed level 7 (rancher 4000 mB milk, gt 3000, configured redstoneOut 7)
  fluid sensor under the threshold: sink parsed level 0 (rancher 4000 mB milk, gt 5000)
  XNet controller at 39,100,8: channel 0 39,100,9 west sensor fluid gt 0, filter minecraft:water
  water filter over the milk tank: sink parsed level 0 (gt 0)
  filter cleared: sink parsed level 7 (rancher 4000 mB milk, gt 0)
```

Each lane's threshold change is the differential inside the passing run (same
fixture, same stored amount, only the comparison changes), and the filter
window is a second one (same count, only the filter changes: 0 filtered vs 7
cleared).

Counterfactuals in the same workflows: `SELFTEST=logicsitem` ->
`FAIL: SELFTEST: the item sensor drove the sink to parsed level 7 (chest 10
stone over threshold gt 5, configured redstoneOut 7), so the check is alive
(selftest: must fail)` + `EXIT:1` (run 50056634321), and `SELFTEST=logicsfluid`
-> `FAIL: SELFTEST: the fluid sensor drove the sink to parsed level 7 (rancher
4000 mB milk over threshold gt 3000, configured redstoneOut 7), so the check
is alive (selftest: must fail)` + `EXIT:1` (run 50066371592).

### Ladder (0.2.24), hosted runs

| Step | Result |
|---|---|
| runtime RED (tests first) | 15 compile errors, `EXIT:101` - run 50043946225 |
| runtime GREEN | **84 passed**, `EXIT:0` - runs 50056634321 / 50066371592 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build | in-workflow `.hmod` build `EXIT:0` - `package-build.log` |
| native-build | released launcher 0.2.110 `EXIT:0`, `native-7ec3f5b-… built and selected for its instance` - `native-build.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` |
| selftest (logicsitem) | FAIL naming the driven level, `EXIT:1` - run 50056634321 `e2e-selftest-1.log` |
| selftest (logicsfluid) | FAIL naming the driven level, `EXIT:1` - run 50066371592 `e2e-selftest-1.log` |
| gates | `check-e2e-logs.py xnet-e2e --strict` exit 0 (105 ok); `check-slice.py xnet --strict` exit 0; `check-skills.py --notes ports/xnet --strict` exit 0; `check-skills.py --vision/--ci` exit 0; `verify-sdk-package.py xnet` 1/1 |

**Package.** `ports/xnet/xnet.hmod` **0.2.24**, **155,037 B**, sha256
`dcac2472c2db32c71a22a1c7b1a4a01df08e4c036bb48b98ed08898d90d71287`, 164
entries, no packed `Cargo.lock`; built twice locally byte-identical (`cmp`
clean), `check` exit 0 (`xnet 0.2.24 (native-mod, format
native-1/7ec3f5b…/e59da90…, for 26.3)`), `fits --build
7ec3f5b46c2cd06bff377e8080bffef3e7edff19` -> `7ec3f5b  made for`, version
inside 0.2.24, packaged `src/runtime.rs` sha256 `dc8582bb…8ea5` identical to
the tree's. Deployed to the port root. Not published here (the orchestrator
appends the bump via the publisher); no registry entry touched.

### Coverage for the logic channel's sensor modes

| Family in the jar | State |
|---|---|
| energy sensor mode (ENERGY threshold on the stored FE) | `tested` in `## Sensormodes` (0.2.23) |
| off sensor mode | `tested` (unit: never reads true; the command accepts `off`) |
| rs sensor mode | `tested` in `## Logicchannel2` (R/R2) |
| item sensor mode (ITEM count against the threshold) | `tested` (AM: 10 stone over `gt 5` drove 7, under `gt 15` drove 0; `SELFTEST=logicsitem` inverted `EXIT:1`) |
| fluid sensor mode (FLUID count against the threshold) | `tested` (AN: 4,000 mB over `gt 3000` drove 7, under `gt 5000` drove 0; `SELFTEST=logicsfluid` inverted `EXIT:1`) |
| the sensor's ghost filter | `tested` (AM/AN: a filter for an absent id counted 0 at `gt 0` while clearing it drove 7 on the same fixture) |
| storage-scanner special case | `not ported` (no storage-scanner surface among our ports; no cross-mod API at the pin) |
| the sixteen colour bits, non-DIRECT boolean filters | `not ported` (gap 1 remainder, unchanged) |

Changelog (0.2.24, for the registry record):

> **0.2.24 - the logic channel's item and fluid sensors.** A logic sensor's
> mode now also includes `item` (counts the items in the container behind its
> connector) and `fluid` (the fluid in the tanks there), each read through the
> same capability the item and fluid channels use and compared with the
> sensor's operator and amount. The sensor's filter decides what is counted:
> `/xnet filter` sets one id (or `-` clears it) and `/xnet info` shows it. Old
> saved entries load unchanged. Proven in hosted runs: a chest of 10 stone
> over `gt 5` drove the DIRECT output to 7 (parsed from a reader cable), 0
> above the count, and a dirt filter counted 0 where clearing it drove 7
> again; a rancher tank of 4,000 mB did the same at `gt 3000`/`gt 5000`, with
> `SELFTEST=logicsitem` and `logicsfluid` inverting the driven-level
> assertions.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the logic channel's sixteen colour bits and its non-DIRECT
  boolean output filters (`LogicChannelSettings.java:103-110`, `RSOutput.java`),
  after this slice's item/fluid modes.
- **Exact gap line:** from `## Slice boundary and gaps` item 1: "the logic
  channel's other sensor modes, colour bits and boolean filters" - the sensor
  modes are now all carried, so only the colour bits and boolean filters
  remain (plus gap 6's redstone gates).
- **Why it fits the tier:** `machines` - the same logic tick and saved
  settings; no new block, menu or capability; the output bit is already
  written per side.
- **Gate first:** `LogicChannelSettings.java:103-110` (the sixteen colour
  bits) and `RSOutput.java`'s filter modes; pin surface: the existing
  `block_signal` write.
- **In-game assertion that proves it:** on the logic fixture, a non-DIRECT
  output filter (e.g. inverted) flips the reader cable's parsed level against
  the same sensor state, with `SELFTEST=logicfilter` inverting it.

## Logicfilter - the logic channel's colour bits and boolean filters (0.2.25)

*Gap line closed*, from `## Slice boundary and gaps` item 1:

> the logic channel's other sensor modes, colour bits and boolean filters

The sensor modes are all carried (0.2.23 energy, 0.2.24 item/fluid); this
slice closes the **sixteen colour bits** and the **non-DIRECT stateless
boolean filters**. The stateful filters (latch, counter, timer), the impulse
modifier and the redstone gates stay the recorded remainder. Evidence: hosted
run 50142794599 (mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50142794599/`) and the
reconstructed red run 50153340288 (`run-50153340288/`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported ->
dispatchable`); `dispatch-gate` exit 0 (`OURS on main (status=ported): publish
an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` +
mixins `e59da90`, manifest already at it (no recut). Delivered package at the
gate: **0.2.24**, 155,037 B, sha256 `dcac2472…d71287`. Registry state
re-checked with `gh`: `main` entry head **0.2.24** (PR **#2679** `Update xnet
0.2.24` **MERGED** 2026-12-17T18:32:42Z at the gate) and **no open xnet PR**,
so **0.2.25 is unused**. Author repo `AdLf0208/xnet` public; branch
`test/github-actions-xnet` resolved (44a9d15 at the gate); `.circleci/config.yml`,
`README.md`, `RECEIPT.md` and `notes.md` present (`CONTENT.md` does not exist in
this campaign's repos - recorded, not invented).

### The gate (upstream measured, file and line, both commits)

Upstream read from the clone at `4873d52` (`1.21_neo`, 1.21-7.0.10) and at the
pack jar's commit `559b1d9` (1.21-7.0.7). The two commits differ in this area
only by the chunk-load check (`isLoaded` -> `LevelTools.isLoaded`), which shifts
`LogicChannelSettings.java` by one line; `RSOutput.java` and
`LogicOperations.java` are identical at both.

| Rule | Upstream | Here |
|---|---|---|
| colour mask | `LogicChannelSettings.java:105` (`:106` at `4873d52`): `sensorColors \|= 1 << sensor.getOutputColor().ordinal()`; `:109-110` saves the side's mask and ORs it into the channel's; a chunk-unloaded side reuses its remembered mask (`:95`) | `LogicColour` with upstream's ordinal as the bit index (`bit() = 1 << ordinal`), ORed by `channel_logic_colors` for each sensor that reads true |
| bit reads | `:126-128`: `LogicTools.intToBinary(colors)` (`LogicTools.java:140-146`, LSB = ordinal), then `input1 = colorsArray[ch1.ordinal()]`, `input2 = colorsArray[ch2.ordinal()]` | `output_level(colors)`: `colors & input1.bit() != 0`, the same for input2 |
| output fields | `RSOutput.java:25-28`: filter DIRECT, input channels OFF, `redstoneOut` 0 | four saved fields after the sensor's six, the same defaults |
| boolean set | `LogicOperations.java:8-17` dispatches DIRECT/INVERTED/OR/AND/NOR/NAND/XOR/XNOR to `processImpulseMode` (`:75-102`), STATIC answers true, LATCH/COUNTER/TIMER are stateful; the impulse modifier wraps the same booleans (`RSOutput.java:37-41`) | `LogicFilter::apply` answers exactly the eight stateless filters and STATIC; LATCH/COUNTER/TIMER answer nothing, the impulse is not carried |
| colour order | `rftoolsbase .../api/xnet/channels/Color.java`: OFF, WHITE, RED, GREEN, BLUE, YELLOW, CYAN, PURPLE, ORANGE, GRAY, DARK_RED, DARK_GREEN, DARK_BLUE, DARK_YELLOW, DARK_CYAN, DARK_PURPLE | the same order, `#[repr(u8)]`, `Off = 0` |
| redstone gate | `checkRedstone(settings, connector, context)` gates sensors and outputs | not carried (gap 6's redstone gates) |

Pin surface: the existing per-side `block_signal` mirror (`BlockEntityRef`)
already writes a redstone level; the colour mask and the filter are pure runtime
state, so **no new hook, capability or block** - the `machines` tier shape
holds.

### Red -> green

Baseline 0.2.24: **84 passed**. The three tests (`LogicColour` bits and the
mask, every stateless filter's answer, the round trip and an old save) were
written against the missing surface; the predecessor spawn wrote them into the
same tree as the implementation without capturing a red run, so the red was
**reconstructed from the delivered 0.2.24 sources plus those three tests** and
replayed hosted (recorded as a reconstruction, not as the original run):

- RED: run **50153340288** (head 1d3450c) - **96 compile errors**
  (`E0433` `LogicColour`/`LogicFilter`, `E0599` `with_output_colour`/
  `with_logic_filter`/`output_colour`/`logic_filter`/`input1`/`input2`,
  `E0425` `channel_logic_colors`), `error: could not compile xnet (lib test)
  due to 96 previous errors`, `EXIT:101`; fmt `EXIT:0`. That branch state has
  no ladder gate on e2e, so the in-game leg also ran and failed at AO against
  the 0.2.24 commands (`EXIT:1`) - the e2e is itself fail-capable against the
  old package.
- GREEN: run **50142794599** - **87 passed**, `EXIT:0`; fmt and clippy
  `-D warnings` `EXIT:0`; package build x2 byte-identical.

### In game (phase AO, quoted from run 50142794599 `e2e-human.log`, EXIT:0)

```
  reader cable at 75,100,9: integrateddynamics:cable[...part_west=reader]
  XNet controller at 71,100,8: channel 0 71,100,9 west sensor rs gt 5, colour red
  XNet controller at 71,100,8: channel 0 74,100,9 east output 7 direct red
  filter direct: sink parsed level 7 (expected 7; red sensor set, input1 red, input2 blue)
  filter or: sink parsed level 7 (expected 7; ...)
  filter and: sink parsed level 0 (expected 0; ...)
  filter nand: sink parsed level 7 (expected 7; ...)
  filter xor: sink parsed level 7 (expected 7; ...)
  filter xnor: sink parsed level 0 (expected 0; ...)
  filter nor: sink parsed level 0 (expected 0; ...)
  filter and: sink parsed level 7 (expected 7; ...)      (input2 switched to red: both bits set)
  filter xor: sink parsed level 0 (expected 0; ...)
  filter direct: sink parsed level 0 (expected 0; ...)   (input1 switched to blue: unset colour)
  filter inverted: sink parsed level 0 (expected 0; ...)
```

A redstone block behind the sensor keeps the red bit set. The same sensor
state drives different answers only because the filter (or an input channel)
changed: DIRECT 7 vs INVERTED 0; AND 0 vs OR 7 with the second channel unset;
AND 7 and XOR 0 with both set; DIRECT 0 on a colour no sensor set. The
configured level is 7 throughout.

Counterfactual in the same run: `SELFTEST=logicfilter` runs the INVERTED
window as DIRECT, so the demanded 0 is observed as 7:

```
FAIL: SELFTEST: the direct output drove parsed level 7 where the inverted assertion demanded 0 (red sensor bit set, configured redstoneOut 7), so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 87dc207d299630e943ecd808aa86265276271dbff547d3efdd8cd0fc4641c8db (xnet-connectorscreen), a03c1230cb2ec9ee29a1592f5d37d1b4a440a83f21382ba647ae0069f99bce81 (xnet-screens), verdict recorded, PNGs deleted

The two frames are the AD/AE screen legs of the same run (the controller screen with slot 0 = `xnet:connector_blue` and the other seven empty, agreeing with the parsed `menu slots[0..1]`; the connector screen's six side slots with the west arm toggled green, agreeing with `after toggle: slot4=minecraft:lime_dye west=true`). No frame exists for AO: a colour bit is machine state that an identical-looking block cannot show, and the harness asserts no screenshot for it - every AO number above is a parsed chat/`ctl` value.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(Route at dispatch: `ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`;
`ROUTE_RATIONALE=GH queued: active 45 >= limit 20; ... Sengi at capacity (active
11/8); Groundbox at capacity (active 6/4); ...`. No other backend was tried for
this run; the predecessor's sengi dispatch was a different run.)

### Ladder (0.2.25), hosted

| Step | Result |
|---|---|
| runtime RED (reconstructed) | 96 compile errors, `EXIT:101` - run 50153340288 |
| runtime GREEN | **87 passed**, `EXIT:0` - run 50142794599 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 159,612 B - `package-manifest.txt` |
| check | `xnet 0.2.25 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` |
| selftest (logicfilter) | FAIL naming the driven level 7, `EXIT:1` - `e2e-selftest.log` |
| gates | `check-slice.py xnet --strict`, `check-e2e-logs.py xnet --strict`, `check-skills.py --notes/--vision/--ci`, `verify-sdk-package.py xnet` - all exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.25**, **159,612 B**, sha256
`1bae2d714d68aa83e78d50711a13460e436a32593dff86db526d884634667ce5`, 164
entries, no packed `Cargo.lock`; two builds byte-identical (`cmp`), check exit
0, fits `7ec3f5b made for`, version inside 0.2.25, packaged `src/runtime.rs`
sha256 `3ca6da4f…2e13d` identical to the tree's. Deployed to the port root by
`gh-slice.sh mirror` (hosted manifest sha verified). Not published here; no
registry entry or PR touched.

### Coverage for the colour bits and filters

| Family in the jar | State |
|---|---|
| sixteen colour bits: a true sensor sets its output colour's bit; an output reads its two named bits | `tested` (AO: red sensor; DIRECT on input1 red drove 7, an input on the unset blue colour drove 0; unit: all sixteen bits distinct, union `u16::MAX`, OFF = bit 0) |
| stateless filters INVERTED, OR, AND, NOR, NAND, XOR, XNOR | `tested` (AO: every one parsed from the reader cable; unit: both bit pairs for the two-input ones) |
| STATIC filter | carried (`apply` answers true, `LogicOperations.java:14`) but not asserted in game this slice - recorded gap (the unit test only round-trips its name) |
| LATCH, COUNTER, TIMER | `not ported` (stateful: they need saved runtime state; the port drives nothing instead of a made-up bit) |
| impulse modifier | `not ported` (`RSOutput.java:37-41`; same saved state) |
| redstone gate on sensors/outputs (`checkRedstone`) | `not ported` (gap 6) |
| remembered colour mask for chunk-unloaded sides (`:95`) | `not ported` (deviation: the port has no unloaded-chunk simulation; the mask is recomputed from loaded sensors) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- `intToBinary` indexes by `Color.ordinal()` and the mask is `1 << ordinal`,
  so the read and the write agree - the bit index is the enum order, which the
  port reproduces (including OFF as bit 0).
- A true sensor with colour OFF sets bit 0 and an output whose input channel
  is OFF reads it. Odd but consistent: the jar lets OFF be a colour and the
  port does the same instead of inventing a special case.
- `sensorColors` is local per connector, saved on that connector's settings
  and ORed into the channel mask after the sensor loop (`:103-110`); the port's
  fold over sensors gives the same mask.
- The stateful filters and the impulse are carried by the jar's GUI but need
  runtime state the pin cannot save inside a tick; they are a recorded gap,
  not a broken upstream behaviour.

Changelog (0.2.25, for the registry record):

> **0.2.25 - the logic channel's colour bits and boolean filters.** A logic
> sensor now sets the bit of its output colour (sixteen colours in the jar's
> order) and an output reads the two channel colours it names, combining them
> through its filter: direct, inverted, or, and, nor, nand, xor, xnor or
> static. `/xnet color` sets a sensor's colour, `/xnet input` sets an output's
> two input channels and `/xnet logicfilter` its filter; `/xnet info` shows
> them, and saves from 0.2.24 and older load unchanged. The stateful filters
> (latch, counter, timer), the impulse modifier and the redstone gates are
> still to come. Proven hosted: a red sensor drove a DIRECT output to 7 while
> the same output on an unset colour drove 0, every stateless filter's answer
> was parsed from a reader cable, and `SELFTEST=logicfilter` inverted the run
> to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the logic channel's stateful filters - LATCH, COUNTER and TIMER
  - and the impulse modifier (`LogicOperations.java:18-73,75-102`,
  `RSOutput.java:37-41`).
- **Exact gap line:** the coverage row above: `LATCH, COUNTER, TIMER` `not
  ported` and `impulse modifier` `not ported`, the remainder of "the logic
  channel's other sensor modes, colour bits and boolean filters".
- **Why it fits the tier:** `machines` - the same logic tick and saved
  settings; the per-output runtime state can live in the port's session map
  (as the round-robin offsets do), because a block-entity write inside the
  tick is reverted at this pin; no new block, menu or capability.
- **Gate first:** `toggleLatch`/`counting`/`timer` (file and line above) and
  how the jar persists `flipFlapState`/`lastInputTrue`/`countingCurrent`/
  `ticksCurrent` in `RSOutput`; decide the honest subset (the counters need
  per-output state keyed by connector/side, the impulse a remaining-ticks
  field).
- **In-game assertion that proves it:** on the AO fixture, toggling the
  redstone block behind the sensor off and on flips a LATCH output between 0
  and 7 on each rising edge, a COUNTER with holder 2 drives 7 only on every
  second edge, and a TIMER with holder 5 pulses 7 every five paid ticks, each
  parsed from the reader cable; `SELFTEST=logicstate` inverts the latch
  assertion and its `EXIT:1` stays in the log.

## Logicstate - the logic channel's stateful filters and impulse modifier (0.2.26)

*Gap line closed*, from `## Slice boundary and gaps` item 1:

> the logic channel's other sensor modes, colour bits and boolean filters

The sensor modes and the colour bits/boolean filters are carried (0.2.23-0.2.25); this slice closes the **stateful output filters** (LATCH, COUNTER, TIMER) and the **impulse modifier**, the last of that item. The redstone gates stay the recorded remainder (item 6). Evidence: hosted runs **50204002249** (default) and **50207105546** (`SELFTEST=logicstate`) at head f3c3604, mirrored at `ports/_shared/evidence/github-actions-probes/xnet/run-50204002249/` and `run-50207105546/`; the RED run **50164967444** at `run-50164967444/`.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`); `dispatch-gate` exit 0 (`OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it (no recut). Delivered package at the gate: **0.2.25**, 159,612 B, sha256 `1bae2d71…67ce5`. Registry state re-checked with `gh`: `main` entry head **0.2.25** (PR **#2771** `Update xnet 0.2.25` **MERGED** 2026-12-17T21:27:55Z) and **no open xnet PR**, so **0.2.26 is unused**. Author repo `AdLf0208/xnet` public; branch `test/github-actions-xnet` resolved (88f66c9 at the gate); `.circleci/config.yml`, `README.md`, `RECEIPT.md` and `notes.md` present (`CONTENT.md` does not exist in this campaign's repos - recorded, not invented).

### The gate (upstream measured, file and line, both commits)

Upstream read from the clone at `4873d52` (`1.21_neo`, 1.21-7.0.10) and at the pack jar's commit `559b1d9` (1.21-7.0.7). `git diff 559b1d9 4873d52` is empty for `LogicOperations.java`, `RSOutput.java` and `LogicFilter.java`; `LogicChannelSettings.java` differs only by the chunk-load check (`isLoaded` -> `LevelTools.isLoaded`), so every line below is the same at both commits.

| Rule | Upstream | Here |
|---|---|---|
| dispatch | `LogicOperations.applyFilter` (`:8-17`): DIRECT..XNOR -> `processImpulseMode`, LATCH -> `toggleLatch`, COUNTER -> `counting`, TIMER -> `timer`, STATIC -> true | `LogicSettings::apply_filter` splits the same way; `LogicFilter::apply` still answers only the stateless set |
| latch | `toggleLatch` (`:41-49`): on a change of the input to true toggle `flipFlapState`, always save `lastInputTrue`, answer the flip every tick | `LogicOutputState::{flip_flap, last_input_true}` with the same sequence |
| counter | `counting` (`:51-63`): a rising edge increments `countingCurrent`; at `>= countingHolder` answer true once and reset to 0 | the same, holder `counting_holder` |
| timer | `timer` (`:65-73`): at `ticksCurrent >= ticksHolder` answer true and reset, else increment - it ignores its input bits | the same, holder `ticks_holder` |
| impulse | `processImpulseMode` (`:75-102`) + `RSOutput.java:195-207`: a rising answer sets `impulseRemaining = impulseDuration` (minus one) and answers true while it counts down even after the input falls; a held input never rearms | `apply_impulse` + `LogicOutputState::decrease_impulse`, the same |
| settings | `RSOutput.java:30-34`: `impulse=false`, `impulseDuration=1`, `countingHolder=0`, `ticksHolder=5`; `:149-157` a holder change restarts its current at the holder (called when the settings load, `LogicConnectorSettings.java:232-233`) | four new saved fields with those defaults; the state machine restarts a current when its holder changes |
| runtime state | `RSOutput.java:36-41` fields, saved in the connector's NBT (`:244-258`) | `LogicOutputState` in the controller's session map - a block-entity write inside a tick is reverted at this pin (the round-robin offsets' precedent); recorded deviation: the state restarts on load where upstream restores it |

Pin surface: the existing per-side `block_signal` mirror and the session map - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.25: **87 passed**. The five tests (`LogicOutputState` latch edges and hold, counter holder and restart, timer schedule, impulse duration/retrigger/hold, the 14-field round trip and a 0.2.25 ten-field save) were written first against the missing surface and dispatched hosted:

- RED: run **50164967444** (head 031edc5) - `cargo test` **EXIT:101** with 29 errors (`E0433` `LogicOutputState` x9, `E0061` `output_level` arity x8, `E0599` the missing holder/impulse API x10), `error: could not compile xnet (lib test) due to 29 previous errors`. A first run **50163734153** stopped earlier at `fmt --check` on the hand-written test layout; the layout was fixed to rustfmt's own diff and re-run.
- GREEN: run **50204002249** - **92 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package build x2 byte-identical.

### Top-up (respawn): the red with mirrored logs, the frames' run, and the final green

The record above was written by the session that landed the state machine. This
respawn re-ran the same bytes and adds only what it verified:

- RED re-proved with mirrored logs: run **50210921023** (head b2cc657: the
  delivered 0.2.25 sources from the `xnet-0.2.25` release asset - sha256
  verified `1bae2d71…67ce5` - plus the five 0.2.26 tests) - **29 compile
  errors** (`E0433` `LogicOutputState` x9, `E0061` `output_level` arity x8,
  `E0599` the missing holder/impulse API), `error: could not compile xnet
  (lib test) due to 29 previous errors`, ladder `EXIT:101`, e2e skipped
  (ladder gate); logs at `run-50210921023/`.
- Frame attribution: the two hashes in the record's own Visual line
  (`0d50bf32…`, `de7c8b49…`) are run **50207105546**'s shots; run 50204002249's
  hash `c05df9e3…`/`86987aaa…`. Both pairs are the same two screens and both
  agree with the parsed assertions.
- The P crafting step flaked once (`no menu is open` right after the
  interact, run 50211729685); `tools/craft_check.py` now retries the interact
  until the menu answers. The final run **50214807949** re-proved the slice on
  that hardened harness: ladder success, **92 passed**, fmt/clippy/check/fits
  `EXIT:0`, package x2 byte-identical 164,354 B `70a09e8d…`, e2e **PASS +
  `EXIT:0`**, `SELFTEST=logicstate` -> `FAIL: SELFTEST: the latch dropped
  with its input, so the second rising edge fired again: the chest holds 1,
  expected 2 (selftest: must fail)` + `EXIT:1`.

Visual: screenshots read-open 2 frame(s), sha256 2b261294e0022f19e6e75169d88bbfc831cc85b4fc141f1c5c30d4ce12ce121c (xnet-connectorscreen), 595951b7ea20dcf28530ee44722633d3df1f0fb84ce04b049af58038a46f7bd9 (xnet-screens), verdict recorded, PNGs deleted

The two frames are run 50214807949's AD/AE screen legs: the controller screen with slot 0 = the blue connector and seven empty slots (agreeing with the parsed `menu slots[0..1]`), the connector screen with three grey and three green side slots after the west toggle (agreeing with the parsed `west=true`), read-open and then deleted.

### In game (phase AP, quoted from run 50204002249 `e2e-human.log`, EXIT:0)

The fixture is self-contained (no integrateddynamics): redstone block(85,9) - connector(86,9) [sensor west, red] - cables(87,9)(88,9) - connector(89,9) [output east, 7] - dropper(90,9) into chest(90,10), controller(86,8). A dropper fires once per rising edge of the power it sees, so the chest counts one-tick pulses; a lamp carries the impulse.

```
  chest holds 1
  chest holds 1
  chest holds 2
  chest holds 0
  chest holds 1
  chest holds 1
  chest holds 2
  120 ticks: holder 5 moved 20, holder 10 moved 11
  lamp lit=true
  lamp lit=true
  lamp lit=false
```

The latch's first rising edge counted one stone, the falling edge counted none (the hold), the second rising edge counted none (it had held, so it flipped to off instead of firing again) and the third counted one (flipped on). The counter of 2 moved nothing on edge 1, one on edge 2, one on edge 3 and two on edge 4 - the pulse on every second edge. The timer fired 20 times at holder 5 and 11 at holder 10 in the same 120-tick window, no input edges involved. The impulse leg read the lamp lit right after the input fell, kept it lit while the duration ran, and read it dark when it expired.

Counterfactual in the logicstate run 50207105546: `SELFTEST=logicstate` demands the chest a second fire after the falling edge:

```
FAIL: SELFTEST: the latch dropped with its input, so the second rising edge fired again: the chest holds 1, expected 2 (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 0d50bf3258bc5ddd77ab8bb5b880fd9b659a8806982a467dea49295cd94717d2 (xnet-connectorscreen), de7c8b496b78b1246b067ecc0df5c6f5899a863811e998ebe625e69e24f8d066 (xnet-screens), verdict recorded, PNGs deleted

The two frames are the AD/AE screen legs of the same run (the connector screen's six side slots with the toggled west arm green, agreeing with the parsed readout and the redrawn menu; the controller screen with slot 0 = the configured channel-kind item and the other seven empty, agreeing with the parsed `menu slots[0..1]`). No frame exists for AP: a chest count and a lamp bit are machine state an identical-looking block cannot show, and the harness asserts no screenshot for it - every AP number above is a parsed value.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Ladder (0.2.26), hosted

| Step | Result |
|---|---|
| runtime RED | 29 compile errors, `EXIT:101` - run 50164967444 |
| runtime GREEN | **92 passed**, `EXIT:0` - run 50204002249 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 164,354 B - `package-manifest.txt` |
| check | `xnet 0.2.26 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50204002249) |
| selftest (logicstate) | FAIL naming the held chest, `EXIT:1` - `e2e-selftest.log` (run 50207105546) |
| gates | `check-slice.py xnet --strict`, `check-e2e-logs.py xnet --strict`, `check-skills.py --notes/--vision/--ci`, `verify-sdk-package.py xnet` - all exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.26**, **164,354 B**, sha256 `70a09e8d881057ed1f57b0f8cd579a6a900abe42aae18506e2bc9683b500b8e9`, no packed `Cargo.lock`; two builds byte-identical (`cmp`), check exit 0, fits `7ec3f5b made for`, version inside 0.2.26, packaged `src/runtime.rs` identical to the tree's. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified). Not published here; no registry entry or PR touched.

### Coverage for the stateful filters and the impulse

| Family in the jar | State |
|---|---|
| LATCH (`LogicOperations.java:41-49`) | `tested` (AP: chest 1 after the first rising edge, 1 after the falling edge and after the second rising edge - the hold - and 2 after the third; unit: full edge/hold sequence) |
| COUNTER (`:51-63`) | `tested` (AP: 0/1/1/2 stone after edges 1-4 with holder 2; unit: holder 1 and the holder restart) |
| TIMER (`:65-73`) | `tested` (AP: 20 pulses at holder 5 vs 11 at holder 10 in 120 ticks; unit: the exact `TFFFFFTFFFFFT` schedule and holder 10 at ticks 0, 11, 22) |
| impulse modifier (`:75-102`, `RSOutput.java:195-207`) | `tested` (AP: lamp held lit after the input fell, expired, retriggered on a new edge and dropped at once when disabled; unit: duration, no rearm on a held input, plain without impulse) |
| counter/timer/impulse settings and their readout | `tested` (AP: `/xnet counter`, `/xnet timer`, `/xnet impulse`, `/xnet impulseduration`, each quoted in `/xnet info`; unit: 14-field round trip and a 0.2.25 save) |
| STATIC filter | carried (`apply` answers true) but not asserted in game this slice - recorded gap from 0.2.25 |
| redstone gate on sensors/outputs (`checkRedstone`) | `not ported` (gap 6) |
| remembered colour mask for chunk-unloaded sides (`:95`) | `not ported` (deviation: the port has no unloaded-chunk simulation; the mask is recomputed from loaded sensors) |
| runtime state saved across a relaunch | `not ported` (deviation: the pin reverts a block-entity write inside a tick, so `LogicOutputState` lives in the session map and restarts on load; upstream saves `flipFlapState`/`lastInputTrue`/`countingCurrent`/`ticksCurrent`/`impulseRemaining` in NBT) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- The timer's period is `holder + 1` ticks, not `holder`: the check is `>=` *before* the increment, and the jar's `ticksCurrent` starts at `ticksHolder` (`RSOutput.java:34,41`), so a fresh timer fires at once and then every `holder + 1`. Odd but intended - the port reproduces it exactly instead of "fixing" the period.
- A holder change fires once at once, because `setCountingHolder`/`setTicksHolder` set the current to the holder (`:149-157`) and the check is `>=`. The port reproduces it (the AP window settles and clears the catcher before counting).
- `lastInputTrue` is shared by the latch, the counter and the impulse wrapper: switching filters keeps it, as the jar's single field does. The port keeps one field.
- The impulse keeps counting down after its input falls and cannot be cut short by the filter turning false - that is the modifier's purpose, not a bug.

Changelog (0.2.26, for the registry record):

> **0.2.26 - the logic channel's stateful filters and impulse modifier.** A logic output now carries latch, counter and timer filters: the latch toggles on each rising edge of its input bit and holds its answer, the counter pulses every holder rising edges and the timer every holder ticks. The impulse modifier stretches a stateless filter's answer for its duration after the input falls. `/xnet counter`, `/xnet timer`, `/xnet impulse` and `/xnet impulseduration` set their fields, `/xnet info` shows them, and saves from 0.2.25 and older load unchanged. The redstone gates are still to come. Proven hosted: a latch held its 7 across the falling edge and flipped back on the second rising edge, a counter of 2 moved one stone on every second edge, a timer moved about twice the stone at holder 5 than at holder 10, an impulse held after its input fell until it ran out, and `SELFTEST=logicstate` inverted the latch check to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

## Redstonegate - the shared redstone gate (0.2.27)

*Gap line closed*, from `## Slice boundary and gaps` item 6:

> the redstone gates

Every connector entry, of every channel kind, now carries upstream's redstone
mode and is gated on the redstone power reaching its connector:
`DefaultChannelSettings.checkRedstone` (`rftoolsbase .../api/xnet/helper/DefaultChannelSettings.java:33-43`)
over `RSMode` (`.../api/xnet/channels/RSMode.java:9-13`). Evidence: hosted run
**50286828289** (default e2e PASS + `EXIT:0`, inverted `SELFTEST=redstonegate`
`EXIT:1`; ladder 96 tests, fmt/clippy/check/fits `EXIT:0`, package x2
byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50286828289/`; the RED
is run **50275189709** (`45` compile errors, ladder `EXIT:101`, e2e skipped) at
`run-50275189709/`.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`OURS on main (status=ported): publish an Update, never an Add`).
Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already
at it (no recut). Delivered package at the gate: **0.2.26**, 164,354 B,
sha256 `70a09e8d…8e9`. Registry re-checked with `gh`: `main` entry head
**0.2.26** and **no open xnet PR**, so **0.2.27 is unused**.

### The gate (upstream measured, file and line)

Read from the clone at `4873d52` (`1.21_neo`, 1.21-7.0.10) and the pack jar's
commit `559b1d9` (1.21-7.0.7); the `checkRedstone` call sites are the same at
both (only line numbers shift). The rule itself is in the `rftoolsbase`
dependency (clone `4088467`; the pack ships `rftoolsbase-1.21-6.0.11.jar`).

| Rule | Upstream | Here |
|---|---|---|
| modes | `RSMode`: IGNORED, OFF, ON, PULSE (`RSMode.java:10-13`); the fresh connector is IGNORED (`AbstractConnectorSettings.DEFAULT_SETTINGS`) | `RsMode` with the same four names |
| gate | `checkRedstone`: IGNORED true; OFF `powerLevel == 0`; ON `powerLevel != 0`; PULSE `prevPulse != pulseCounter` (then stores the counter) | `rs_gate(mode, power, pulse, prev) -> (open, next_prev)`, one call per entry per tick |
| power | `ConnectorBlock.checkRedstone:175-180`: `world.getBestNeighborSignal(pos)` into the connector's cached `powerLevel` on neighbour change (`setPowerInput`, `ConnectorTileEntity:156-162`) | `external_power`: the live best-neighbour read with the connector's own emitting faces skipped (see the deviation below) |
| pulse | `pulseCounter` rises on each 0 → >0 edge (`setPowerInput:156-162`), saved in the connector NBT (`:191,202`); `prevPulse` saved in the connector settings NBT (`AbstractConnectorSettings:246-258`) | `PulseCounter` (counter + last power) and per-entry `prevPulse` in the controller's session map, because a block-entity write inside a tick is reverted at this pin (the logic state precedent); both restart equal on load |
| where | item extractor `:219` and destination `:355`; energy extractor `:113` and inserter `:180`; fluid extractor `:128` and destination `:238`; logic sensor `:101` and output `:124` | the same six call sites in `run_channel`/`move_up_to`/`run_energy_channel`/`run_fluid_channel`, plus the logic pass for sensors and outputs |
| GUI | `AbstractEditorPanel.redstoneMode:321-339` offers Ignored/Off/On/Pulse per connector | `/xnet redstone <pos> <ch> <conn> <side> <ignored|off|on|pulse>`; the readout adds `, rs <mode>` when not ignored |

Pin surface: the existing `block_signal` mirror and the `signal` read - no new
hook, capability or block; the `machines` tier shape holds.

**Deviation (the live read), measured:** a live `getBestNeighborSignal` at the
connector also sees the connector's own output conducted back through the
block it powers (a dropper is a solid conductor, and the connector answers
direct signal too). The first e2e run with the plain live read
(50284026294) failed exactly there: in OFF mode one source edge fired the
dropper **three** times instead of one, because the gate closed on its own
output and reopened when it fell. Upstream does not see this because it reads
a cached `powerLevel` that the powered block's own state change (block flag 4)
never refreshes. The port therefore skips the faces the connector emits on
(`external_power`), which is the same external power the cache holds; recorded
as a deviation from the literal read, not a jar defect.

### Red -> green

Baseline 0.2.26: **92 passed**. The four tests (`rs_gate` for all four modes
and its consume, the rising-edge counter, the four settings kinds' round trip,
and an older save per kind loading IGNORED with its filters intact) were
written first, against the 0.2.26 sources, and dispatched hosted:

- RED: run **50275189709** (head add067b) - `cargo test` `EXIT:101` with **45
  compile errors** (`E0433` `RsMode`, `E0425` `rs_gate`, `E0599` the missing
  `rs_mode`/`with_rs_mode`), `error: could not compile xnet (lib test) due to
  45 previous errors`; e2e skipped by `needs: ladder`.
- GREEN: run **50286828289** - **96 passed**, `EXIT:0`; fmt and clippy
  `-D warnings` `EXIT:0`; package x2 byte-identical; `check`
  `xnet 0.2.27 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
  `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

### In game (phase AQ, quoted from run 50286828289 `e2e-human.log`, EXIT:0)

Same AP fixture: the sensor's red bit follows the redstone block at 85,9; the
output at 89,9 drives 7 through the dropper into the chest; the output
connector's own redstone input is a redstone block at 89,8 (diagonal to the
dropper, so it powers only the connector).

```
  chest holds 0     (ON gate, connector unpowered: the true sensor bit reached no output)
  chest holds 1     (the redstone block powered the connector: the held 7 was one edge)
  chest holds 2     (another sensor edge while the gate stayed open)
  chest holds 2     (the block removed: the closed gate dropped the next edge)
  chest holds 3     (OFF gate, unpowered: the edge passed)
  chest holds 3     (OFF gate, powered: blocked)
  chest holds 3     (PULSE consumed its pending count while the sensor was off)
  chest holds 4     (PULSE: one edge when the connector rose)
  chest holds 4     (no repeat while the power stayed on)
  chest holds 5     (PULSE reopened on the next rising edge)
  chest holds 6     (IGNORED, powered)
  chest holds 7     (IGNORED, unpowered)
```

Counterfactual in the same run's inverted leg (`SELFTEST=redstonegate` demands
the fire the closed gate must not produce):

```
FAIL: SELFTEST: the closed redstone gate still drove the output: the chest holds 0, expected 1 (selftest: must fail)
EXIT:1
```

### Coverage for the redstone gate

| Family in the jar | State |
|---|---|
| `RSMode.IGNORED` | `tested` (AQ: passed edges powered and unpowered) |
| `RSMode.ON` | `tested` (AQ: suppressed with no power, then one edge per sensor edge while powered; `SELFTEST=redstonegate` inverts the suppression) |
| `RSMode.OFF` | `tested` (AQ: passed unpowered, blocked powered) |
| `RSMode.PULSE` | `tested` (AQ: one fire per rising edge, none while held, the pending count consumed once) |
| the settings field, readout and command | `tested` (AQ: `expect_info` `rs on`, a refused mode word changes nothing; unit: four kinds round-trip and old saves load IGNORED) |
| the gate on item/energy/fluid entries | `tested` by the shared rule and unit tests; the in-game leg gates a logic output (the same `checkRedstone` call) |
| `context.matchColor` (per-connector colour mask) | `not ported` (the port's colour model is the logic channel's 16 bits) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- `PULSE` updates `prevPulse` on every check, so switching a connector's mode to pulse can fire once for a count accumulated while another mode ran. The port reproduces it (AQ consumes that pending pulse with the sensor off, so it drives nothing).
- The gate is ANDed with `context.matchColor` upstream; that half is a connector colour model this port does not carry, recorded as a gap, not a redstone rule.
- `OFF` means "works while unpowered", not "disable the connector": the jar's own naming, reproduced as read.

Changelog (0.2.27, for the registry record):

> **0.2.27 - the redstone gate.** Every connector entry, on every channel kind (item, energy, fluid, logic), now has the jar's redstone mode: `ignored`, `off` (works only while its connector is unpowered), `on` (only while powered) or `pulse` (once per rising edge). `/xnet redstone` sets it and `/xnet info` shows it; saves from 0.2.26 and older load unchanged with the gate ignored. The connector's own emitted signal is excluded from its gate input, so an output driving a block next to its connector does not gate on itself. Proven hosted: a closed ON gate kept a logic output dark despite a true sensor, powering the connector let each sensor edge through, OFF was the inverse, PULSE fired once per rising edge and IGNORED ignored the power, with `SELFTEST=redstonegate` inverted to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 2 frame(s), sha256 32f63568da3c6371bdbd41b78ffca4401bb868485ddad829fa77c02239cd4b08 (xnet-connectorscreen), 77b780b38d9bb9cca4bd169d050112c0f9d58f1cde43e5d5d70b6e9c2d48c467 (xnet-screens), verdict recorded, PNGs deleted

The two frames are run 50286828289's AD/AE screen legs: the connector screen with three grey and three green side slots after the west toggle (agreeing with the parsed `west=true` readout), and the controller screen with slot 0 = the configured channel-kind item and seven empty slots (agreeing with the parsed `menu slots[0..1]`). No frame exists for AQ: a chest count is machine state an identical-looking block cannot show, and the harness asserts no screenshot for it.

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend tried

### Ladder (0.2.27), hosted

| Step | Result |
|---|---|
| runtime RED | 45 compile errors, `EXIT:101` - run 50275189709 |
| runtime GREEN | **96 passed**, `EXIT:0` - run 50286828289 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 169,150 B - `package-manifest.txt` |
| check | `xnet 0.2.27 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50286828289) |
| selftest (redstonegate) | FAIL naming the closed gate's chest, `EXIT:1` - `e2e-selftest.log` (run 50286828289) |
| gates | `check-slice.py xnet --strict`, `check-e2e-logs.py xnet --strict`, `check-skills.py --notes/--vision/--ci`, `verify-sdk-package.py xnet` - all exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.27**, **169,150 B**, sha256 `0c13b617eceda8089a31a3bc5a69825521b95aaf6b32aeded4181d4cd11a4b52`, no packed `Cargo.lock`; two builds byte-identical (`cmp`), check exit 0, fits `7ec3f5b made for`, packaged `src/runtime.rs` identical to the tree's. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified). Not published here; no registry entry or PR touched.

## Next slice

- **Family:** the item channel's extract-mode slot cursor - `ExtractMode.FIRST`/`RND`/`ORDER`
  (`ItemConnectorSettings.getExtractMode`, the saved `extractIndices` map).
- **Exact gap line:** `## Slice boundary and gaps` item 6: "`ExtractMode.RANDOM`/`ORDER`" (the
  coverage row's `not ported` remainder).
- **Why it fits the tier:** `machines` - the same item tick and saved settings; the cursor is
  session state like the round-robin offset (a block-entity write inside the tick is reverted),
  no new block, menu or capability.
- **Gate first:** `getStartExtractIndex`/`rememberExtractIndex` in `ItemChannelSettings.java` and
  the `extractIndices` codec, and the GUI's three modes.
- **In-game assertion that proves it:** on the A fixture with one chest holding stone in two
  slots, `ORDER` alternates the start slot so both drain where `FIRST` drains only slot 1, and
  `RND` over many operations drains both, each parsed from the destination chest counts; a
  `SELFTEST=extractmode` inversion keeps its `EXIT:1` in the log.

## Extractmode - the item channel's extract-mode slot cursor (0.2.28)

*Gap line closed*, from `## Slice boundary and gaps` item 6:

> `ExtractMode.RANDOM`/`ORDER`

An item extractor now has the jar's three extract modes - `FIRST`, `RND` and
`ORDER` - and remembers the slot cursor the last operation left. Evidence:
hosted run **50439481644** (default e2e PASS + `EXIT:0`, inverted
`SELFTEST=extractmode` `EXIT:1`; ladder 100 tests, fmt/clippy/check/fits
`EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50439481644/`; the RED is
run **50299343398** (38 compile errors, ladder `EXIT:101`, e2e skipped) at
`run-50299343398/`.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`).
Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already
at it (no recut). Delivered package at the gate: **0.2.27**, 169,150 B,
sha256 `0c13b617…4b52`. Registry re-checked with `gh`: `main` entry head
**0.2.26** and one open PR **#2909** `Update xnet 0.2.27` (`submit/xnet-0.2.27`,
opened 2026-12-18T12:14:28Z), so **0.2.28 is unused**. Jar re-derived:
`ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, 520 entries,
`ExtractMode.class` and `ItemChannelSettings.class` present; upstream clone
`ports/_shared/upstream/xnet` at `559b1d9`.

### The gate (upstream measured, file and line)

| Rule | Upstream | Here |
|---|---|---|
| the three modes | `ExtractMode.java:12-15`: FIRST, RND, ORDER; a fresh connector is FIRST (`ItemConnectorSettings.java:49`) | `ExtractMode` with the same three names, default `First`, saved per entry |
| start slot | `ItemChannelSettings.getStartExtractIndex:233-269`: FIRST -> 0; RND -> five random tries over all slots for a non-empty one, then one draw from the list of non-empty slots (0 when empty); ORDER -> the saved index | `start_extract_index`: the same three branches, the saved index wrapped by the handler size |
| remember | `rememberExtractIndex:151-155`, called after every extractor operation as `(idx + 1) % slots` (`:226-228`) | the cursor is written after every operation (success, refusal, energy stop, none) as `(last + 1) % slots` |
| saved state | `extractIndices` is a channel field, saved as the `extidx` id/index list in the channel CODEC (`:59-108`) | the *mode* is saved per entry; the cursor lives in the controller's session map, because a block-entity write inside its own tick is reverted at this pin (the round-robin offset precedent, `## Slice boundary and gaps` slice 2) |
| the scan | `fetchItem:410-444` walks `i % slots` from the start for `slots` steps | `slot_walk(start, slots)`, the same wrapped order |
| the GUI | `ItemConnectorSettings.java:195` `translatableChoices(TAG_EXTRACT, extractMode, ExtractMode.values())` | `/xnet extractmode <pos> <ch> <conn> <side> <first\|rnd\|order>`; the screen is the recorded screen gap |
| the RNG | `java.util.Random` (`:239`) | `next_random` SplitMix64 seeded from the connector's position: a recorded deviation (a run is reproducible instead of truly random; the contract that every non-empty slot is reachable is unit-proven) |

Pin surface: the existing item tick, the per-entry settings and the session map - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.27: **96 passed**. The four tests
(`extract_modes_are_named_and_round_trip_through_a_save`,
`the_extract_start_follows_first_order_and_rnd`,
`the_extract_walk_visits_every_slot_once_from_its_start`,
`rnd_draws_reach_both_full_slots_within_a_window`) were written first against the
0.2.27 sources and dispatched hosted:

- RED: run **50299343398** (head 5fc132a) - fmt `EXIT:0`, `cargo test`
  `EXIT:101` with **38 compile errors** (`E0433` `ExtractMode`, `E0425`
  `start_extract_index`/`slot_walk`/`next_random`/`extract_seed`, `E0599` the
  missing `with_extract_mode`/`extract_mode`), `error: could not compile xnet
  (lib test) due to 38 previous errors`; e2e skipped by `needs: ladder`.
- GREEN: run **50436493850** - **100 passed**, `EXIT:0`; fmt and clippy
  `-D warnings` `EXIT:0`; package x2 byte-identical; check `EXIT:0`, fits
  `EXIT:0`. The first hosted attempt of the implementation (**50435316931**)
  failed clippy `explicit_auto_deref` at `runtime.rs:917:57`/`918:37`; fixed to
  `ExtractMode::named(mode)` and re-run.
- The final run **50439481644** re-ran the same bytes with the extract-mode
  inversion (`selftest_name=extractmode`).

### In game (phase AR, quoted from run 50439481644 `e2e-human.log`, EXIT:0)

```
  source slots before FIRST: 63 / 64
  FIRST after 100 ticks: 53 / 64 (the second slot must be untouched)
  ORDER window: slot 0 lost 5, slot 1 lost 5
  RND window: 21 item(s) reached the destination, source slots 59 / 48
```

FIRST drained ten operations from slot 0 and left slot 1 at 64. ORDER
alternated from the cursor the FIRST window left (slot 1), so both slots lost
5 in the next 100 ticks. RND over twenty operations picked both slots (slot 0
lost 5, slot 1 lost 16 - both non-empty starts - and 21 items reached the
destination). Every number is parsed from `ctl container` slot counts.

Counterfactual in the same run's inverted leg (`SELFTEST=extractmode` demands
that ORDER left the second slot untouched):

```
FAIL: SELFTEST: ORDER drained the second slot by 5 items, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 f8098ebb00364d09727ba00902ff3d926d9c3b334f736a08d834f94fa5b8dfd3 (xnet-connectorscreen), db2ef5133d520f22192ec482da564086ff9ec42c6d7b6753f8a0cdc1de955a06 (xnet-screens), verdict recorded, PNGs deleted

The two frames are the AD/AE screen legs of the same run: the connector screen
with three grey and three green side slots after the west toggle (agreeing with
the parsed `west=true` readout, which also shows `single, xm rnd`), and the
controller screen with slot 0 = the configured channel-kind item and seven
empty slots (agreeing with the parsed `menu slots[0..1]`). No frame exists for
AR: chest slot counts are machine state an identical-looking chest cannot show,
and the harness asserts no screenshot for it.

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

(Routing history on this tree, none of it a recorded verdict: Groundbox runs
50302219085 and 50303177172 failed at `fmt --check` on the pre-fix bytes,
50304049797 was cancelled after 5h55 queued, and Sengi run 50369756379 queued
7h45 with no runner (Sengi credits exhausted) and was cancelled. Both recorded
runs above are GitHub-hosted `ubuntu-24.04`.)

### Coverage for the extract-mode cursor

| Family in the jar | State |
|---|---|
| `ExtractMode.FIRST` | `tested` (AR: slot 1 stayed 64 through the FIRST window; unit: start 0 ignores the remembered cursor) |
| `ExtractMode.ORDER` | `tested` (AR: both slots drained in the ORDER window; unit: the remembered start and its wrap past a shrunken handler) |
| `ExtractMode.RND` | `tested` (AR: both slots picked over twenty operations; unit: a first-try hit, five misses then the non-empty list, an empty handler drawing exactly five times) |
| `extractIndices` saved across a relaunch | `not ported` (deviation: the cursor is session state and restarts at 0, because a block-entity write inside the tick is reverted at this pin; the mode itself is saved) |
| the `extidx` channel CODEC | `not ported` (same deviation - there is no saved cursor to encode) |
| the GUI's three choices | command `/xnet extractmode`; the screen is the recorded screen gap |
| `java.util.Random` | deviation: SplitMix64 seeded from the connector position (reproducible; every non-empty slot is reachable, unit-proven) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- `getStartExtractIndex` returns the raw saved index and `fetchItem` wraps it
  with `i % slots`; the port wraps it in `start_extract_index` - the same
  effective start.
- RND draws five times even when the handler is empty and only then answers 0;
  reproduced (the unit test pins exactly five draws).
- ORDER's index is saved after every operation in every mode (`:226-228`), so
  switching to ORDER continues from the last operation - the port writes the
  cursor on every path too.
- A stock-blocked operation (`count` reached) leaves a slightly different
  remembered index than upstream's early `return startIdx`
  (`tickItemHandler:275-279`): the port's scan advances past the last
  candidate. Both are modulo the handler and the next ORDER scan wraps every
  slot once, so the difference only reorders the scan, never what can move;
  recorded rather than "fixed".

Changelog (0.2.28, for the registry record):

> **0.2.28 - the item channel's extract-mode slot cursor.** An item extractor now has the jar's three extract modes: `first` always starts at its first slot, `order` starts where its last operation left the cursor so a source with several full slots drains round-robin, and `rnd` starts at a random non-empty slot. `/xnet extractmode` sets it and `/xnet info` shows `, xm <mode>` when it is not `first`; saves from 0.2.27 and older load unchanged with `first`. Proven hosted: FIRST drained only the first of two full source slots, ORDER drained both, RND drained both over twenty operations, and `SELFTEST=extractmode` inverted the ORDER check to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the item filter's matching toggles - `tagsMode`, `metaMode` and
  `componentMode` (`ItemConnectorSettings.getMatcher:223-248`).
- **Exact gap line:** `## Slice boundary and gaps` item 6's remainder: "the
  tag/meta/component filter toggles".
- **Why it fits the tier:** `machines` - the same item tick and saved
  per-entry filter; no new block, menu or capability.
- **Gate first:** `getMatcher`'s three flags and how each widens or narrows a
  ghost slot's match, and what the pin exposes for a stack's tags and
  components.
- **In-game assertion that proves it:** on the A fixture, a filter holding
  `minecraft:oak_planks` with `tagsMode` on drains oak and birch (both
  `#minecraft:planks`) into the destination while stone stays, and with it off
  only oak drains; counted from the destination chest; `SELFTEST=filtermode`
  inverts one of the two counts and keeps its `EXIT:1` in the log.

## Filtermode - the item filter's matching toggles (0.2.29)

*Gap line closed*, from `## Slice boundary and gaps` item 6:

> the tag/meta/component filter toggles

The item filter now carries the jar's three matching toggles - `tagsMode`,
`metaMode` and `componentMode` (the screen's "Tags", "Meta" and "NBT") - so a
filter can match a stack by shared item tags, by damage or by its whole
component patch, not only by item id. Evidence: hosted run **50455792863**
(default e2e PASS + `EXIT:0`, inverted `SELFTEST=filtermode` `EXIT:1`; ladder
103 tests, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored
at `ports/_shared/evidence/github-actions-probes/xnet/run-50455792863/`; the
RED is run **50448541330** (23 compile errors, ladder `EXIT:101`, e2e skipped)
at `run-50448541330/`.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`).
Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already
at it (no recut). Delivered package at the gate: **0.2.28**, 173,743 B,
sha256 `fb6ccd64…9b5d`. Registry re-checked with `gh`: `main` entry head
**0.2.26** and one open PR **#2909** `Update xnet 0.2.28` (`submit/xnet-0.2.27`,
opened 2026-12-18T12:14:28Z, updated 2026-12-19T04:59:42Z), so **0.2.29 is unused**.
Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B,
sha256 `0f393a4b…9d80`, 520 entries, `ItemFilterCache.class` (3,215 B),
`ItemConnectorSettings.class` and `ItemChannelSettings.class` present; upstream
clone `ports/_shared/upstream/xnet` at `559b1d9`.

### The gate (upstream measured, file and line)

| Rule | Upstream | Here |
|---|---|---|
| tags | `ItemFilterCache` constructor builds `tagMatches` from every filter item's tags; `match:34-51`: a tagged stack matches when its tags intersect it, a tagless stack falls back to `itemMatches` | `ItemSettings::matches` with `FilterStack::tags` and the caller's `filter_tags` union; `Tags::item_tags` is the pin's item-tag read |
| meta | `itemMatches:54-77`: with `metaMode`, a filter entry whose `getDamageValue` differs is skipped | `meta_mode`: an entry requires `stack.damage == 0` (a filter entry is an id, i.e. a fresh stack) |
| components | the same loop with `ItemStack.isSameItemSameComponents` under `componentMode` | `component_mode`: an entry requires `!stack.custom_components` (`ItemStack::same_components` against `ItemStack::of(item)`) |
| blacklist | `return match != blacklistMode` | `matched != self.blacklist`, after the tag branch |
| saved fields and GUI | the three booleans in the connector's codec (`:70-72,105-107`) and the three toggle buttons (`:201-203`) | three saved fields after the extract mode (`on`/`off`), `/xnet filtermode <pos> <ch> <conn> <side> <tags\|meta\|nbt> <on\|off>`, readout `, tags`/`, meta`/`, nbt` |

Pin surface: `Host::tags()` (`Tags::item_tags`, `Tags::name`), `ItemStack::of`,
`damage`, `same_components` and the existing per-entry settings - no new hook,
capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.28: **100 passed**. The three tests
(`the_filter_matching_toggles_round_trip_and_old_saves_still_load`,
`a_tags_filter_matches_a_shared_tag_and_falls_back_on_a_tagless_stack`,
`meta_and_component_matching_narrow_a_filter`) were written first against the
0.2.28 sources (the delivered package's `src/runtime.rs` + the new tests) and
dispatched hosted:

- RED: run **50448541330** (head a3a3d23) - fmt `EXIT:0`, `cargo test`
  `EXIT:101` with **23 compile errors** (`E0599` the missing
  `with_tags_mode`/`tags_mode`/`meta_mode`/`component_mode`, `E0061` the
  `matches` arity, `E0425`/`E0433` the missing helpers), `error: could not
  compile xnet (lib test) due to 23 previous errors`; e2e skipped by
  `needs: ladder`. A first red attempt **50448132994** stopped at
  `fmt --check` (two hunks in the new tests), fixed and re-dispatched - the
  same precedent as 0.2.26's fmt-first red.
- GREEN: run **50455792863** - **103 passed**, `EXIT:0`; fmt and clippy
  `-D warnings` `EXIT:0`; package x2 byte-identical; check
  `xnet 0.2.29 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`,
  `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.
- Two intermediate runs are preserved, both honest iterations of the green
  code, not of the rule: **50450229932** failed `fmt --check` (three hunks:
  the import wrap, the toggle tuple and one test assert), and
  **50451965390** was ladder-green with the e2e failing at
  `FAIL: expected /xnet info to say 'filter minecraft:diamond_pickaxe, meta'`
  because the harness had left the oak entry in the filter - fixed by
  clearing it before the pickaxe legs (`cd87a4f`).

### In game (phase AS, quoted from run 50455792863 `e2e-human.log`, EXIT:0)

```
  tags off: oak 4, birch 0, stone 0
  tags on: oak 0, birch 11, stone 0
  damaged pickaxe, meta off: destination 1
  damaged pickaxe, meta on: destination 0
  damaged pickaxe, nbt on: destination 0
  fresh pickaxe, nbt on: destination 1
```

With tags matching off, a filter naming oak planks drained the four oak and no
birch; with it on, birch (same `#minecraft:planks`) drained while stone stayed in
the source. A damaged pickaxe (`{components:{"minecraft:damage":5}}` written into
the chest with `data merge`) moved under a plain filter, was refused under
metadata matching (damage 5 vs the filter's fresh 0) and under NBT matching (its
component patch differs), while a fresh pickaxe passed the same NBT filter. Every
number is parsed from a chest (`ctl container`).

Counterfactual in the same run's inverted leg (`SELFTEST=filtermode` demands the
tags filter left birch untouched):

```
FAIL: SELFTEST: the tags filter drained 11 birch planks, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 46fceeb656ffd8ccf8ac70ca28ff04911e877cad8c3a7a5f2da0b658143ff670 (xnet-connectorscreen), 3a53658b4aa26ef26c87d4ef2d0c3ce62e2c71a7b105c8774aed94eadcc21002 (xnet-screens), verdict recorded, PNGs deleted

The two frames are the AD/AE screen legs of the same run: the connector screen
with three grey and three green side slots after the west toggle (agreeing with
the parsed `west=true` readout), and the controller screen with slot 0 = the
configured channel-kind item and seven empty slots (agreeing with the parsed
`menu slots[0..1]`). No frame exists for AS: chest counts are machine state an
identical-looking chest cannot show, and the harness asserts no screenshot for
it.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(Route at the push: `ROUTE_BACKEND=github`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`,
`ROUTE_RATIONALE=GH queued: GH unavailable: circuit-open: queue-stalled
backend=github run=50447946210 status=queued age=1828s (circuit cooldown 1156s
remaining); Cloudflare ineligible (platform boundary: cannot run cargo
ladder/Minecraft e2e); Sengi unavailable (sengi health: credits-exhausted …);
Groundbox at capacity (active 2/10; queued 2); CircleCI token invalid/suspended`.
The run itself was push-triggered on the branch and ran GitHub-hosted
`ubuntu-24.04`; no other backend was tried.)

### Ladder (0.2.29), hosted

| Step | Result |
|---|---|
| runtime RED | 23 compile errors, `EXIT:101` - run 50448541330 |
| runtime GREEN | **103 passed**, `EXIT:0` - run 50455792863 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 177,407 B - `package-manifest.txt` |
| check | `xnet 0.2.29 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50455792863) |
| selftest (filtermode) | FAIL naming the drained birch, `EXIT:1` - `e2e-selftest.log` (run 50455792863) |
| gates | `check-slice.py xnet --strict`, `check-e2e-logs.py xnet --strict`, `check-skills.py --notes/--vision/--ci`, `verify-sdk-package.py xnet` - all exit 0 |

**Package.** `ports/xnet/xnet.hmod` **0.2.29**, **177,407 B**, sha256
`e9f4497542ca1bf6c1aab4382972b7f5619e3eef7aefab4422aed0a75269dd06`, 164 entries,
no packed `Cargo.lock`; two builds byte-identical (`cmp`), check exit 0, fits
`7ec3f5b made for`, packaged `src/runtime.rs` sha256 `636044e9…856e` identical
to the tree's. Deployed to the port root by `gh-slice.sh mirror` (hosted
manifest sha verified). Not published here; no registry entry or PR touched.

### Coverage for the matching toggles

| Family in the jar | State |
|---|---|
| `tagsMode` | `tested` (AS: tags off drained oak only; on drained birch while stone stayed; unit: shared tag, unshared tag, tagless fallback, blacklist inversion) |
| `metaMode` | `tested` (AS: a damaged pickaxe moved with it off and stayed with it on; unit: worn vs pristine) |
| `componentMode` (NBT) | `tested` (AS: the damaged pickaxe stayed while a fresh one moved; unit: modified vs pristine) |
| `blacklist` interaction with the tag branch | `tested` (unit: the tag answer is inverted; A3's blacklist leg in game) |
| saved fields, readout and command, older save | `tested` (AS readouts `, tags`/`, meta`/`, nbt`; unit: round trip and a 0.2.28 save loads all off with its filter intact) |
| the indexed filter (`filterIndex`, `getIndexFilterMatcher`) | `tested` (0.2.30 AT: index 1 drained the controller's slot-1 item while the entry's list was empty, index 2 the other item, the entry filter ORed with the index, an empty slot matched nothing; `SELFTEST=filterindex` inverted `EXIT:1`, see `## Filterindex`) |
| the three toggle buttons | command `/xnet filtermode`; the screen is the recorded screen gap |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- In tags mode a tagged stack matches only by shared tags (an exact id with no
  shared tag is refused) and a tagless stack falls back to `itemMatches` -
  reproduced exactly, odd but as written.
- The blacklist XOR applies after tag matching, so a blacklist with tags on
  accepts a stack sharing no tag - reproduced.
- `metaMode` and `componentMode` compare against the filter's fresh stack, so
  they can only refuse damaged/modified stacks. That is a limit of the port's
  id-only filter entries (the screen's ghost slots can hold a damaged stack),
  recorded below, not a jar defect.

### Limits this slice adds

- The filter entries are item ids, so metadata/NBT matching compare against a
  fresh stack (damage 0, default components); a filter for a *damaged* stack is
  not expressible without the screen's ghost slots.
- Item tags are resolved per match (the SDK advises caching `item_tags`, which
  walks every item tag per call); fine at this port's scale, a cache is the
  next step if a network gets busy.

Changelog (0.2.29, for the registry record):

> **0.2.29 - the item filter's matching toggles.** A connector's item filter now has the jar's Tags, Meta and NBT matching: with Tags on, a stack matches when it shares an item tag with a filter entry (oak planks then also take birch); Meta also compares a stack's damage and NBT its whole component patch, so a damaged pickaxe is refused by a filter naming a fresh one. `/xnet filtermode` sets each toggle and `/xnet info` shows `, tags`/`, meta`/`, nbt`; saves from 0.2.28 and older load unchanged with all three off. Proven hosted: a tags filter drained birch while stone stayed, metadata and NBT each refused a damaged pickaxe a plain filter took, a fresh pickaxe passed, and `SELFTEST=filtermode` inverted the tags check to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the item channel's `filterIndex` indexed filter - `ItemConnectorSettings.getIndexFilterMatcher` (`:251-258`) over the controller's indexed filters (`IControllerContext.getIndexedFilter`), one of the filter's remaining GUI fields.
- **Exact gap line:** `## Slice boundary and gaps` item 6 and the coverage row above: `the indexed filter (filterIndex, getIndexFilterMatcher)` `not ported`.
- **Why it fits the tier:** `machines` - the same item tick and saved per-entry filter; the indexed filter is one saved index plus the controller's own filter table, no new block, menu or capability.
- **Gate first:** `getIndexFilterMatcher` and how `filterIndex` is saved (`ItemConnectorSettings` codec), and what `IControllerContext.getIndexedFilter` reads on the controller (where the indexed filter list lives and how the screen fills it).
- **In-game assertion that proves it:** on the A fixture, a filter entry set to index 1 drains the item the controller's index-1 filter names even though the entry's own ghost list is empty, while index 0 drains the other item, counted from the destination chest; `SELFTEST=filterindex` inverts one count and keeps its `EXIT:1` in the log.

## Filterindex - the item channel's indexed filter (0.2.30)

*Gap line closed*, from `## Slice boundary and gaps` item 6 and the Filtermode section's coverage row:

> the indexed filter (`filterIndex`, `getIndexFilterMatcher`) - `not ported` (a separate field; the screen is gap 3)

The item entry now carries the jar's `filterIndex`: it matches what one of the controller's four
indexed filter slots holds, ORed with its own filter list (alone when that list is empty). The
controller's slots - upstream's four filter module slots - are saved id lists set with
`/xnet indexfilter`. Evidence: hosted run **50483667960** (default e2e PASS + `EXIT:0`, inverted
`SELFTEST=filterindex` `EXIT:1`; ladder 108 tests, fmt/clippy/check/fits `EXIT:0`, package x2
byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50483667960/`. The RED is run
**50464559652** (14 compile errors, ladder `EXIT:101`, e2e skipped by `needs: ladder`) at
`run-50464559652/`; a first red attempt **50463046468** stopped at `fmt --check` (one hunk in the
new tests), fixed and re-dispatched - the same precedent as 0.2.26's and 0.2.29's fmt-first reds.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never
an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it
(no recut). Delivered package at the gate: **0.2.29**, 177,407 B, sha256 `e9f44975…dd06`.
Registry re-checked with `gh`: `main` entry head **0.2.26** and one open PR **#2909**
`Update xnet 0.2.29` (`submit/xnet-0.2.27`, opened 2026-12-18T12:14:28Z, updated
2026-12-19T07:44:36Z), so **0.2.30 is unused**. Jar re-derived:
`ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`, 520 entries,
`ItemConnectorSettings.class` (26,967 B), `ItemChannelSettings.class` (26,088 B),
`TileEntityController.class` (59,450 B) and `ItemFilterCache.class` (3,215 B) present. Upstream
clone `ports/_shared/upstream/xnet` at `559b1d9` (version `1.21-7.0.7`); the parent's
`FilterModuleItem`/`FilterModuleCache` read at `ports/_shared/upstream/rftoolsbase`.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the saved index | `ItemConnectorSettings.java:61` `filterIndex = -1`; codec `:69,78-84,104,113-119`; NBT `:350,378-380` (`TAG_FILTER_INDEX`, `safeIntOrValue(idx, -1)`) | `ItemSettings::filter_index` (i32, `-1` off), saved after the matching toggles as `-` or a number |
| the index matcher | `getIndexFilterMatcher:251-258`: `-1` -> null; else `s -> context.getIndexedFilter(filterIndex-1).test(s)` | `runtime::indexed_filter_for(settings, table)`: `None` when off; the slot's list (empty for an out-of-range index or an empty slot) otherwise |
| the controller's slots | `TileEntityController.java:101` `FILTER_SLOTS = 4`; `:158-171` `getIndexedFilter(idx)`: out of range -> `s -> false`; a `FilterModuleItem` slot -> its cache, else `s -> false` | `Controller`'s four saved id lists (`filter0..filter3` in the block entity); an empty slot or an out-of-range index matches nothing |
| the module's cache | `FilterModuleCache` (rftoolsbase): the module's own stacks, tags, blacklist and damage/component modes | reduced to an item-id whitelist per slot (the port's filter entries are ids throughout); recorded under limits |
| the combination | `getMatcher:223-248`: own list empty -> the index matcher or accept-all; else `indexMatcher.test(s) \|\| ownCache.match(s)` | `ItemSettings::matches_with_index`: the same OR; the blacklist stays inside the own-filter branch |
| the count's matcher | `ItemChannelSettings:274,356-357` count through the same matcher | `count_matching` takes the resolved index list too |
| the GUI field | `:216-219` the Off/1/2/3/4 choice; `:286` `getFilterIndex` | `/xnet filterindex` on the entry, `/xnet indexfilter` on the slots; readout `, idx N` and `indexed filter N: …` |

Pin surface: the existing per-entry settings, `Tags`/`ItemStack` reads and the block-entity
compound - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.29: **103 passed**. Five tests were written first against the 0.2.29 sources and
dispatched hosted:

- `the_filter_index_round_trips_and_old_saves_still_load`
- `an_indexed_filter_stands_alone_when_the_entry_filter_is_empty`
- `an_indexed_filter_widens_a_nonempty_entry_filter`
- `an_indexed_filter_out_of_range_matches_nothing`
- `the_indexed_filter_table_reads_the_slot_the_entry_names`

RED: run **50464559652** (head `907317d`) - `fmt EXIT:0`, `cargo test EXIT:101` with **14 compile
errors** (`E0599` the missing `with_filter_index`/`filter_index`/`matches_with_index`/
`with_indexed_filter`, `E0425` the missing `indexed_filter_for`/`INDEXED_FILTER_SLOTS`), `error:
could not compile xnet (lib test) due to 14 previous errors`; e2e skipped by `needs: ladder`.

GREEN: run **50483667960** - **108 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`;
package x2 byte-identical; check `xnet 0.2.30 (native-mod, format
native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for
26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

Intermediate runs are preserved, each an honest iteration: **50466133701** and
**50467057735** were ladder-red (fmt hunks; then one `E0277` `can't compare &str with str` in
the new save loader, fixed per rustc's own suggestion), **50467663194** had a fully green ladder
and failed the e2e at the parent-dependent controller recipe (the hosted single-repo workspace has
no `ports/rftoolsbase`, which the older branch workflow used to check out), **50473481790** failed
the same recipe after the parent gate (the router/wireless/proxy recipes also need the parent's
`machine_frame`) and **50475717177** failed on `#c:ender_pearls`/`#c:glass_blocks`, convention tags
no mod declared in a parent-less game, and **50479764563** a fully green run whose package still
carried the branch's stale `README.md` (`prepare` copies no root documents; `verify-sdk-package`
refused the packed README) - the final run **50483667960** re-cut it after the slice README was
pushed to the branch.

### In game (phase AT, quoted from run 50483667960 `e2e-human.log`, EXIT:0)

```
  index 1 (stone): destination stone 11, dirt 0
  index 2 (dirt): destination dirt 11, stone 11
  own dirt filter + index 1 (stone in source): destination stone 11
  own dirt filter + index 1 (dirt in source): destination dirt 10
  index 4 (empty slot): destination stone 0, dirt 0
```

The controller's slot 1 named stone and its slot 2 dirt (`indexed filter 1: minecraft:stone`,
`indexed filter 2: minecraft:dirt` in the readout); the entry's own list was empty, and with
`idx 1` it drained 11 stone and no dirt, with `idx 2` 11 dirt and no further stone. With the
entry's own filter naming dirt and `idx 1` still stone, each item drained on its own window
(11/10): the OR. With `idx 4` (an empty slot) nothing moved. Every number is parsed from the
destination chest (`ctl container`).

Counterfactual in the same run's inverted leg (`SELFTEST=filterindex` demands the indexed filter
drained no stone):

```
FAIL: SELFTEST: the indexed filter drained 10 stone, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 5f4bde494619cd28c51aa5815f96c2540523b6e42d76aaf305528c7320df8275 (xnet-connectorscreen), 770d88d01b9e415e49b6f877f418a100d35ae7e30c3357fd3597f62e339eca34 (xnet-screens), verdict recorded, PNGs deleted

The two frames are the AD/AE screen legs of the same run: the connector screen with three grey
and three green side slots after the west toggle (agreeing with the parsed `west=true` and
`slot4=minecraft:lime_dye`), and the controller screen with slot 0 = the configured channel-kind
item and seven empty slots (agreeing with `menu slots[0..1]: xnet:connector_blue none`). No frame
exists for AT: chest counts are machine state an identical-looking chest cannot show, and the
harness asserts no screenshot for it.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(Route at the dispatch: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`,
`ROUTE_RATIONALE=GH queued: … Sengi unavailable (sengi health: credits-exhausted …); Groundbox at
capacity (active 7/10; queued 2); CircleCI token invalid/suspended`. The run was a manual
`gh workflow run` with `-f selftest_name=filterindex` because `gh-slice.sh dispatch` does not
forward that input; the push twin was cancelled by the workflow's concurrency group, as the
pipeline doc expects.)

### Ladder (0.2.30), hosted

| Step | Result |
|---|---|
| runtime RED | 14 compile errors, `EXIT:101` - run 50464559652 |
| runtime GREEN | **108 passed**, `EXIT:0` - run 50483667960 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 181,211 B - `package-manifest.txt` |
| check | `xnet 0.2.30 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50483667960) |
| selftest (filterindex) | FAIL naming the drained stone, `EXIT:1` - `e2e-selftest.log` (run 50483667960) |

**Package.** `ports/xnet/xnet.hmod` **0.2.30**, **181,211 B**, sha256
`05696652369786acede5b05edfbea750e3fe7f013a227dfecf94097b7df747b4`, two builds byte-identical
(`cmp`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror`
(hosted manifest sha verified). Not published here; no registry entry or PR touched.

### Coverage for the indexed filter

| Family in the jar | State |
|---|---|
| `filterIndex` saved, readout and command, older saves | `tested` (AT readouts `, idx 1`/`, idx 2`; unit: round trip and a 0.2.29 save loads off with its filter intact) |
| `getIndexFilterMatcher` alone (empty entry list) | `tested` (AT: index 1 drained stone only, index 2 dirt only; unit: match and no-match) |
| OR with the entry's own `ItemFilterCache` | `tested` (AT: dirt filter + stone index drained each on its own window; unit: both directions) |
| `getIndexedFilter` out of range / empty slot | `tested` (AT: index 4 moved nothing; unit: empty slice, matches nothing) |
| the controller's four slots | `tested` (AT: `/xnet indexfilter` set slots 1-2, readout lines; unit: slot resolution) |
| `countItems` through the combined matcher | `tested` by construction (unit path shares `matches_with_index`); no in-game count leg with an index |
| the module's own tags/blacklist/damage/component modes | `not ported` (the port's indexed entries are id lists; the screen's ghost slots are gap 3) |
| the filter module items and the controller filter slots as a container | `not ported` (the slots are saved id lists; the module item is parent content not in this package) |

### Upstream defect fixed (this slice)

5. **The recipes name `#c:ender_pearls` and `#c:glass_blocks`, which no mod declared at this pin**
   (the same class as the four tags slice 2 declared). A parent-less game could not craft the
   advanced connectors, the antenna dish or the facades; the parent package happened to supply
   them in the two-package runs. Fixed by declaring both in this package with their complete
   vanilla members (`c:ender_pearls` = ender pearl; `c:glass_blocks` = glass, tinted glass and the
   16 stained glass). A user would notice nothing but recipes that never matched without
   rftoolsbase.

### Harness fixes (not upstream defects)

- **F1's delta race (0.2.30):** the destination baseline was read *after* the source refill, so an
  operation completing in between made the delta read 0 with the source already drained (run
  50470603211). The baseline is now read before the refill - the destination is fed only by this
  channel and the source is empty until then, so the delta is exact; the poll loop is unchanged.
- **The parent-dependent recipe legs:** the hosted single-repo workspace carries no
  `ports/rftoolsbase` (an older branch workflow checked sibling repos out; the current template
  does not). `tools/e2e.sh` now exports `PARENT_OK`, `tools/craft_check.py` skips exactly the
  recipes that need the parent's `machine_frame` and says so, and the PASS line claims only what
  ran.

### Limits this slice adds

- The controller's indexed filter slots are saved id lists, not the filter module items the jar
  puts there: the module's own tag/damage/component/blacklist modes are not carried. A slot is a
  whitelist of item ids.
- `/xnet indexfilter` adds one id per call and `-` clears the slot; the controller screen's filter
  slots (gap 3) are still the full editor upstream has.
- `filter_index` is stored unclamped, as upstream's `safeIntOrValue`; the readout shows whatever a
  save holds, and only the four slots can match.

Changelog (0.2.30, for the registry record):

> **0.2.30 - the item channel's indexed filter.** An item connector can now name one of the
> controller's four indexed filters (`filterIndex`); it matches when the stack passes that
> filter, ORed with the connector's own filter list (alone when that list is empty), and an
> empty or out-of-range slot matches nothing. `/xnet indexfilter` sets the controller's slots and
> `/xnet filterindex` sets an entry's index; `/xnet info` shows `, idx N` and the controller's
> `indexed filter N: …`. Also declares the `c:ender_pearls` and `c:glass_blocks` convention tags
> its recipes name. Proven hosted: index 1 drained only the item its controller slot named while
> the entry list was empty, index 2 the other, both directions of the OR, an empty slot matched
> nothing, and `SELFTEST=filterindex` inverted the stone count to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the connector colour mask (`context.matchColor`), the other half of `checkRedstone` - `TileEntityController.matchColor:261-264` tests an entry's four colour bits against the controller's saved `CONTROLLER_DATA.colors` (`(colors & colorMask) == colorMask`).
- **Exact gap line:** the global coverage table's `connector colour mask (context.matchColor, the other half of checkRedstone)` `not ported` row.
- **Why it fits the tier:** `machines` - two saved bitmasks (one on the controller, one per entry) and one gate in the existing tick; no new block, menu or capability.
- **Gate first:** how `colors` is saved and set (`ControllerData`, the controller GUI's colour toggles), how an entry's `TAG_COLOR0..3` are saved, and where `checkRedstone` calls `matchColor` for each channel kind.
- **In-game assertion that proves it:** on the A fixture, the controller's colour mask set to red and two extractor entries demanding red and blue: only the red entry moves its item, counted from the destination chest; switching the controller's mask to blue moves the other, and `SELFTEST=colourmask` inverts one count and keeps its `EXIT:1` in the log.

## Colormask - the connector colour mask (0.2.31)

*Gap line closed*, from the global coverage table:

> connector colour mask (`context.matchColor`, the other half of `checkRedstone`) - `not ported`
> (the port's colour model is the logic channel's 16 bits, not per-connector colour0..3)

The entry gate is now both halves of upstream's `checkRedstone`: the redstone half
(`RSMode`, 0.2.27) AND `context.matchColor(settings.getColorsMask())`. Evidence: hosted run
**50504454746** (default e2e PASS + `EXIT:0`, inverted `SELFTEST=colourmask` `EXIT:1`; ladder
112 tests, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50504454746/`. The RED is run
**50496530117** (27 compile errors, ladder `EXIT:101`, e2e skipped by `needs: ladder`); a first
red attempt **50495492819** stopped at `fmt --check` (four hunks in the new tests), fixed and
re-dispatched - the 0.2.26/0.2.29/0.2.30 precedent.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never
an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it
(no recut). Delivered package at the gate: **0.2.30**, 181,211 B, sha256 `05696652…47b4`.
Registry re-checked with `gh`: `main` entry head **0.2.26** and one open PR **#2909**
`Update xnet 0.2.30` (`submit/xnet-0.2.27`), so **0.2.31 is unused**. Jar re-derived:
`ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`, 520 entries,
`TileEntityController.class` (59,450 B), `ControllerData.class` (5,877 B) and
`ItemConnectorSettings.class` (26,967 B) present. Upstream clone `ports/_shared/upstream/xnet` at
`559b1d9` (version `1.21-7.0.7`) and the parent's API read at `ports/_shared/upstream/rftoolsbase`.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the colour model | `Color.java`: 16 colours, OFF = ordinal 0, the ordinal is the bit (`calculateColorsMask` ORs `1 << color.ordinal()` per non-OFF slot) | `LogicColour` (already the logic channel's 16 bits, same order) + `ColourMask` (four slots, `bits()` the OR of their bits) |
| the entry's slots | `AbstractConnectorSettings`: `color0..color3` in `BaseSettings`, saved as `TAG_COLOR+"0..3"`; its GUI is `colorsGui` (four "Enable on color" selectors) | four saved colour words at the end of every entry's field list (`ColourMask::save`/`peel`), `/xnet enablecolor`, readout `, enable on red blue` |
| the controller's mask | `TileEntityController.matchColor:261-264`: `(colors & colorMask) == colorMask`; `getColors:266-268` | `runtime::match_color` |
| where the mask comes from | `tickServer:295-307`: `newcolors \|= channel.getChannelSettings().getColors()` over enabled channels, saved via `withColors` | `Controllers::derive_colour_mask` after each controller's channel pass: `runtime::controller_colors` over the channels' kinds and the logic channels' last-tick masks |
| per-kind `getColors` | item `ItemChannelSettings:120-123` 0, energy `:76-79` 0, fluid `:340-343` 0, none `:79-82` 0; logic `LogicChannelSettings:78-96` the sensor bits (`colors \|= 1 << sensor.getOutputColor().ordinal()` when the gated sensor reads true), 0 when no sensor is chunk-loaded | `runtime::channel_colors` (only `Logic` answers) and the logic channel's existing `channel_logic_colors`, remembered in `Controllers::logic_colours` |
| the gate | `DefaultChannelSettings.checkRedstone:32-48` (rftoolsbase): the redstone condition is computed first, then ANDed with `matchColor` | `rs_open`: the colour answer AND the redstone half; the pulse branch still observes the counter when the colour refuses, as upstream's order does |
| the call sites | extractor and every inserter of item/energy/fluid, sensor and output of logic | the same seven `rs_open` call sites |

Pin surface: the existing per-entry settings, the block-entity compound and the session state in
`Controllers` - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.30: **108 passed**. Four tests were written first against the 0.2.30 sources and
dispatched hosted:

- `a_colour_mask_lights_the_bit_of_every_colour_it_names`
- `an_entry_passes_the_controller_gate_only_with_all_its_colours`
- `the_controller_mask_gathers_only_enabled_logic_channels`
- `the_colour_slots_round_trip_in_every_channel_kind_and_old_saves_still_load`

RED: run **50496530117** (head after the fmt fix) - `fmt EXIT:0`, `cargo test EXIT:101` with **27
compile errors** (E0425 the missing `channel_colors`/`controller_colors`/`match_color`, E0433 the
missing `ColourMask`, E0599 the missing `with_colour`/`colors` on the four settings types), `error:
could not compile xnet (lib test) due to 27 previous errors`; e2e skipped by `needs: ladder`.

GREEN: run **50504454746** - **112 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`;
package x2 byte-identical; check `xnet 0.2.31 (native-mod, format
native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for
26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

Intermediate runs are preserved, each an honest iteration: **50495492819** (fmt, four hunks in the
new tests), **50497999216** (fmt, three hunks in the new code), **50498579605** (two compile
errors: a missing lifetime on `ColourMask::peel` and the `ColourMask` import), **50500403137** (one
test expectation: two slots naming red listed it twice - `names()` now reads the bits, so a colour
is listed once), **50503661541** (clippy `explicit_auto_deref` on `LogicColour::named(*word)`).

### In game (phase AU, quoted from run 50504454746 `e2e-human.log`, EXIT:0)

```
  mask red: east destination stone 8, north destination stone 0
  mask blue: east destination stone 8, north destination stone 13
  mask none: east 8 -> 8, north 13 -> 13
```

The controller's derived mask was read from `/xnet info` at each step (`color mask red`, `color
mask blue`, `color mask none`): the logic sensor over a 10-stone chest set the red bit (gt 5), so
with the mask red the east inserter demanding red moved 8 stone and the north one demanding blue
moved 0; after `/xnet color … blue` only the blue-demanding inserter moved (13 more) while the red
destination kept its 8; emptying the sensor's chest cleared the mask and neither moved. Every
count is parsed from its destination chest (`ctl container`).

Counterfactual in the same run's inverted leg (`SELFTEST=colourmask` demands the red-masked
inserter moved no stone with the mask red):

```
  mask red: east destination stone 7, north destination stone 0
FAIL: SELFTEST: the red-masked inserter moved 7 stone with the controller mask red, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 6fab76efcaa5ddc2b1210ff1ceea031a18c95b24209613440fd2ef278932ce7a (xnet-screens), 78440f2521417c5fbbeab9a985ed7b6347a020496bf5c7a274994014b8415d2d (xnet-connectorscreen), verdict recorded, PNGs deleted

The two frames are the AD/AE screen legs of the same run: the controller screen with slot 0 = the
configured channel-kind item and seven empty slots (agreeing with the parsed `menu slots[0..1]:
xnet:connector_blue none`; behind it the chat shows a `color mask none` line of another
controller), and the connector screen with three grey and three green side slots after the west
toggle (agreeing with the parsed `west=true` before the toggle-back). No frame exists for AU:
chest counts are machine state an identical-looking chest cannot show, and the harness asserts no
screenshot for it.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(Route at the dispatch: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`,
`ROUTE_RATIONALE=GH queued: GH queued backlog 33 >= 20; Cloudflare ineligible (platform boundary:
cannot run cargo ladder/Minecraft e2e); Sengi unavailable (sengi health: credits-exhausted …);
Groundbox unavailable (groundbox health: quota-exhausted …); CircleCI token invalid/suspended`.
The run was a manual `gh workflow run` with `-f selftest_name=colourmask`; the push twin was
cancelled by the workflow's concurrency group, as the pipeline doc expects.)

### Ladder (0.2.31), hosted

| Step | Result |
|---|---|
| runtime RED | 27 compile errors, `EXIT:101` - run 50496530117 |
| runtime GREEN | **112 passed**, `EXIT:0` - run 50504454746 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 186,151 B - `package-manifest.txt` |
| check | `xnet 0.2.31 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50504454746) |
| selftest (colourmask) | FAIL naming the 7 stone the red-masked inserter moved, `EXIT:1` - `e2e-selftest.log` (run 50504454746) |

**Package.** `ports/xnet/xnet.hmod` **0.2.31**, **186,151 B**, sha256
`67a30b64c7a3a832a084bea9a599de83a0677664b952f44d9767f6fa481e28df`, two builds byte-identical
(`cmp`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror`
(hosted manifest sha verified). Not published here; no registry entry or PR touched.

### Coverage for the colour mask

| Family in the jar | State |
|---|---|
| `ColourMask` (four slots, bit per colour, OFF empty) | `tested` (unit: bits, names, empty, out-of-range slot; AU readouts) |
| `matchColor` (`(colors & colorMask) == colorMask`) | `tested` (unit: every combination incl. extra controller bits; AU red/blue/none) |
| the controller's derived mask (enabled channels' `getColors`) | `tested` (unit: only logic contributes, none is skipped, OR across channels; AU `color mask red/blue/none`) |
| the logic channel's `getColors` (gated sensors' output colours) | `tested` (AU: the sensor's red then blue bit; the existing AO/AM legs cover the bits themselves) |
| the four slots saved and loaded in every kind, older saves | `tested` (unit: round trip in all four types, 0.2.30 saves load all off; AU readouts `, enable on red`) |
| the gate on each channel kind's call site | `tested` for item (AU) and by construction for energy/fluid/logic (same `rs_open`); the AQ leg covers the redstone half of the same gate |
| the real controller `ControllerData.colors` saved in the controller's NBT | `not ported` (derived and kept in session state: a block-entity write inside the tick is reverted at this pin, like the round-robin offsets) |
| the controller GUI's colour toggle widgets | `not ported` (the screen is gap 3; `/xnet enablecolor` stands in) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- The mask is recomputed only inside the channel loop, so a controller that cannot pay any channel
  tick keeps its previous mask (upstream leaves `data.colors` unchanged too when no channel is
  enabled, and `checkAndConsumeRF` returning early skips the recompute the same way).
- The redstone condition is evaluated before the colour answer is ANDed (upstream computes it
  first), so a PULSE consumes its counter even when the colour gate refuses - reproduced.
- `Color.colorByValue` returns null for an unknown value and the saved slot then fails the
  settings load; the port reads an unknown colour word as "not a colour tail" and keeps the older
  save's fields - a malformed save is not a colour mask in either.

### Limits this slice adds

- The derived mask lives in session state, not in the controller's block entity: after a relaunch
  it is 0 until the first tick of each logic channel (one tick), where the jar's saved value
  persists. The controller's readout says `color mask none` until then.
- The four slots are edited by `/xnet enablecolor`; the screen's colour selectors (gap 3) are the
  full editor.
- The logic channel's `getColors` has no chunk-unloaded memory here (the port has no unloaded-chunk
  simulation): a sensor whose block is unloaded reads nothing and contributes nothing.

Changelog (0.2.31, for the registry record):

> **0.2.31 - the connector colour mask.** Every connector entry now has the jar's four "enable on
> color" slots, and an entry runs only while the controller's colour mask holds all the colours it
> names - the other half of the redstone gate (`matchColor`). The controller's mask is derived from
> its channels' sensor colours, as upstream recomputes it every tick (only logic sensors light
> bits), and `/xnet info` shows it as `color mask red blue`. `/xnet enablecolor` sets a slot and the
> entry readout appends `, enable on red`. Proven hosted: with the mask red only the
> red-demanding inserter moved (8 stone), with blue only the blue one (13 more), an empty mask
> moved nothing, and `SELFTEST=colourmask` inverted the red count to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the connector's enabled sides (`ConnectorData`, six bits, upstream `EMPTY = 0x3f` all on) gating which sides an entry may reach - the deviation row `The connector's enabled sides (ConnectorData, all six on) | not modelled`.
- **Exact gap line:** the `## Slice boundary and gaps` deviation table's `the connector's enabled sides` row (`not modelled`; upstream gates `isConnectable` and the visual arm).
- **Why it fits the tier:** `machines` - one saved bitmask on the connector's block entity and one gate where an entry resolves its container; no new block, menu or capability.
- **Gate first:** how `ConnectorData` is saved/loaded (`ConnectorTileEntity`), where `isConnectable` is consulted (`ConnectorBlock:254-300`), and whether the channel's container lookup goes through it (it does upstream via the connector's capability face).
- **In-game assertion that proves it:** on the A fixture, `/xnet side 1 100 0 west off` then 100 ticks: the destination count does not change and the source keeps its stone; `/xnet side 1 100 0 west on`: 100 ticks move at least 3 stone again, with `SELFTEST=connectorside` inverting the disabled-window count and keeping its `EXIT:1` in the log.

## Connectorsides - the connector's enabled sides (0.2.32)

*Gap line closed*, from the deviation table in `## Slice boundary and gaps`:

> The connector's enabled sides (`ConnectorData`, all six on) - not modelled

The connector now saves the jar's own six-bit enabled mask (`ConnectorData.enabled`,
`EMPTY = 0x3f` all on) on its block entity, `/xnet side <pos> <side> <on|off>` sets one bit
(the connector screen's direction toggle, `ConnectorTileEntity.CMD_ENABLE`), the visual arm
follows the mask, and a new channel entry is refused on a disabled side, as upstream's
controller screen only offers connectable sides. Evidence: hosted run **50550900868**
(default e2e PASS + `EXIT:0`, inverted `SELFTEST=connectorside` `EXIT:1`; ladder 116 tests,
fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50550900868/`. The RED is run
**50541521177** (26 compile errors, ladder `EXIT:101`, e2e skipped by `needs: ladder`).
Intermediate runs are preserved, each an honest iteration: **50540816455** and
**50543022307** stopped at `fmt --check` (hunks in the new test and the new imports),
**50543968720** at clippy (`needless_range_loop` in the new test), **50544398427** failed the
AS fixture (a pickaxe counted twice because the channel moved it between the two container
reads), **50546860486** the AT leg (a baseline read before an in-flight operation landed),
**50549005298** the AV leg (the readout helper read the oldest chat line, not the newest).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update,
never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest
already at it (no recut). Delivered package at the gate: **0.2.31**, 186,151 B, sha256
`67a30b64…28df`. Registry re-checked with `gh`: the `main` entry head is **0.2.31** (PR
**#3045** `Update xnet 0.2.31` merged 2026-12-19T19:42:40Z) and there is **no open
`submit/xnet-*` PR**, so **0.2.32 is unused**. Jar re-derived:
`ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`, 520
entries, `ConnectorData.class` (4,836 B), `ConnectorTileEntity.class` (19,536 B) and
`ConnectorBlock.class` (21,243 B) present. Upstream clone `ports/_shared/upstream/xnet` at
`559b1d9` (version `1.21-7.0.7`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the saved mask | `ConnectorData` is `(String name, byte enabled)` with `EMPTY = 0x3f` (one bit per `Direction` ordinal, all on), codec `enabled` byte; `ConnectorTileEntity.setEnabled:117-129` sets/clears one bit, `isEnabled:132-136` reads it | `runtime::CONNECTOR_SIDES = 0x3f`, `side_enabled`, `side_with`, `saved_sides`; saved on the connector's block entity under `enabled` (upstream's `Constants.TAG_ENABLED`), read as Byte/Short/Int/Long and clamped to the six bits |
| where it gates | `ConnectorBlock.isConnectable:237-252`: a non-air neighbour, then `connectorTE.isEnabled(facing)`, then the connectable checks | `side_enabled_at` in `/xnet connector`: a new entry on a disabled side is refused with a message naming `/xnet side … on` |
| the arm | `GenericCableBlock.calculateState:318-338` derives each arm from `getConnectorType`, which asks `isConnectable` (`ConnectorBlock:211-224`) | the arm block-state property follows the mask (written by `/xnet side` and the screen click), so the visible arm and the mask agree |
| what reads the mask besides the arm | the controller screen's connected-block list (`TileEntityController.getConnectedBlockPositions:462-478`), router detection (`LogicTools.forEachRouter:130`) | the connector screen's six slots and `/xnet info`'s sides line read the mask; the connected-block list is a screen gap |
| what it does **not** gate | a running channel resolves the neighbour's capability at the connected block itself (`ItemChannelSettings.getItemHandlerAt:541-544`, energy `:208-213`, fluids `:348`); no tick path re-reads `isEnabled` | the same: an existing entry keeps ticking after its side is disabled (proved in game, see AV) |

Pin surface: the existing block-entity compound and block-state property - no new hook,
capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.31: **112 passed**. Four tests were written first against the 0.2.31 sources:

- `a_fresh_connector_has_every_side_enabled`
- `one_connector_side_toggles_without_touching_the_others`
- `a_saved_side_mask_keeps_only_the_six_sides`
- `the_enabled_sides_read_back_in_face_order`

RED: run **50541521177** - `fmt EXIT:0`, `cargo test EXIT:101` with **26 compile errors**
(`E0425` the missing `saved_sides`/`side_names`/`side_with`/`side_enabled`, `E0433` the missing
`CONNECTOR_SIDES`), `error: could not compile xnet (lib test) due to 26 previous errors`;
e2e skipped by `needs: ladder`.

GREEN: run **50550900868** - **116 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`;
package x2 byte-identical; check `xnet 0.2.32 (native-mod, format
native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for
26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

### In game (phase AV, quoted from run 50550900868 `e2e-human.log`, EXIT:0)

```
== AV: the connector's enabled sides (ConnectorData, six bits) ==
  west off: info says false, the arm is false
  with west disabled the existing entry still moved 4
  creating an entry on the disabled side: refused=1
  west on again: info says true
  100 ticks after re-enabling moved 4
```

The readout of the connector at 1,100,0 after the relaunch in D still says
`sides down=true up=true north=true south=true west=false east=true` before the phase restores
it, so the mask is saved data (upstream's `ConnectorData` is saved on the block entity), not
session state. The first half is the measured upstream semantics: the mask is a *connection
permission* (which sides a connector may join and which sides the screen offers), not a gate on
a running entry - the brief's proposed assertion ("the destination count does not change while
the side is off") assumed the opposite; the gate read the jar's tick path and the in-game run
confirms the entry keeps moving (`ItemChannelSettings.getItemHandlerAt` resolves the capability
at the connected block directly). The second half is the refusal a user sees: no entry can be
created on a disabled side, and re-enabling accepts the same command and moves again.

Counterfactual in the same run's inverted leg (`SELFTEST=connectorside` demands the disabled
side accepted the entry):

```
FAIL: SELFTEST: the disabled connector side refused the entry, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 fb9bfb1c244dda649d1769efab96157e8a2ee9eb27e5af60b9aec9638798df03 (xnet-screens), b74270d85542fff933f40b16095ecfa49bceb9f5897ce2c519844521c306aa81 (xnet-connectorscreen), verdict recorded, PNGs deleted

The controller frame shows the "XNet Controller" title, slot 0 holding the configured channel
kind item and seven empty slots (agreeing with the parsed `menu slots[0..1]:
xnet:connector_blue none` of the AD leg). The connector frame shows "XNet Connector" with five
lime and one grey side slot - the grey one at the west face after the AE toggle - agreeing with
the parsed `after toggle: slot4=minecraft:gray_dye enabled=false arm=false`. No frame exists for
AV: chest counts are machine state an identical-looking chest cannot show, and the harness
asserts no screenshot for it.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(Route at the dispatch: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`,
`ROUTE_RATIONALE=GH queued: active 22 >= limit 20; Cloudflare ineligible (platform boundary:
cannot run cargo ladder/Minecraft e2e); Sengi unavailable (sengi health: credits-exhausted …);
Groundbox unavailable (groundbox health: quota-exhausted …); CircleCI token invalid/suspended`.
The run was a manual `gh workflow run` with `-f selftest_name=connectorside`; the push twin was
cancelled by the workflow's concurrency group, as the pipeline doc expects.)

### Coverage for the enabled sides

| Family in the jar | State |
|---|---|
| `ConnectorData.enabled` saved, read back and commanded (`/xnet side`) | `tested` (AV: off flips the readout and the arm, on restores; D reads `west=false` after the relaunch; unit: round trip, unknown face, old save default) |
| the mask gating `isConnectable` (a new entry) | `tested` (AV: refused while off, accepted while on; unit: the create gate is the mask bit) |
| the visual arm derived from the mask | `tested` (AV: arm=false follows the mask; AE clicks the screen toggle and the arm follows) |
| a running entry bypassing the mask | `tested` (AV: the existing extractor moved 4 while its side was off - the jar's own bypass) |
| the connector screen's six slots | `tested` (AE: lime/grey per mask, click toggles and redraws) |
| the controller screen's connected-block list and router detection | `not ported` (screen gap 3; the routers' own path is the published-colour model, `## Routers`) |
| the `ConnectorData` item component (a connector item carrying its mask) | `not ported` (the port's items carry no block-entity data; the mask is set in place) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- The mask gates `isConnectable` but not a running entry's capability lookup - measured in the
  jar's tick path and reproduced in game (AV's first half), not a bug to "fix".
- `setEnabled` re-derives the whole block state after a change (`calculateState`), which can
  flip other arms too; the port writes the one property, and every other arm is the
  connection to a cable/controller that the network walk already decides - the observable
  difference is a cable arm that upstream would draw towards a container and the port only
  draws towards cables (recorded since slice 1 as the custom cable loader model gap).

### Limits this slice adds

- The mask is edited by `/xnet side`; the screen's six toggles are the reduced connector
  screen (AE), which now reads and writes the same mask.
- The mask is one byte on the block entity; a connector item placed from a stack carrying
  upstream's `ITEM_CONNECTOR_DATA` component starts all on (the component is not carried).
- A disabled side does not stop an entry that already exists (upstream semantics, proved);
  the only way to stop it is removing the entry or the channel.

### Ladder (0.2.32), hosted

| Step | Result |
|---|---|
| runtime RED | 26 compile errors, `EXIT:101` - run 50541521177 |
| runtime GREEN | **116 passed**, `EXIT:0` - run 50550900868 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 188,523 B - `package-manifest.txt` |
| check | `xnet 0.2.32 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50550900868) |
| selftest (connectorside) | FAIL naming the refusal, `EXIT:1` - `e2e-selftest.log` (run 50550900868) |

**Package.** `ports/xnet/xnet.hmod` **0.2.32**, **188,523 B**, sha256
`c2d53d14db6ba03ff313874657805a1c84535f4e3e1b83ae264e45f5e84bbd61`, two builds byte-identical
(`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port
root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not
published here; no registry entry or PR touched.

Changelog (0.2.32, for the registry record):

> **0.2.32 - the connector's enabled sides.** Every connector now saves the jar's six-bit
> side mask (`ConnectorData`, all on by default), `/xnet side` turns one side on or off, and
> the visible arm follows it. A new channel entry cannot be created on a disabled side (the
> controller screen only offers connectable sides), while an entry that already exists keeps
> running, as upstream's tick resolves the neighbour's capability directly. The mask is
> saved on the connector's block entity and survives a relaunch. Proven hosted: the side
> toggled off in the readout and the arm, a new entry was refused, an existing one still
> moved 4, re-enabling accepted the entry and moved 4 more, and `SELFTEST=connectorside`
> inverted the refusal to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** a channel's own enabled toggle (`ChannelInfo.enabled`, the controller channel's on/off switch): upstream saves an `enabled` boolean per channel and `TileEntityController.tickServer` skips a disabled channel before paying its tick cost (`:298`), while the channel keeps its connector entries.
- **Exact gap line:** `## Energychannel`'s "enabled" row: `enabled unless type none (entries or not; screen toggle not ported)` and `## Slice boundary and gaps` item 3's controller edit panels.
- **Why it fits the tier:** `machines` - one saved boolean per channel on the controller's block entity, one gate before the channel's cost and tick, and one command (the screen's toggle is gap 3); no new block, menu or capability.
- **Gate first:** how `ChannelInfo` saves the boolean (`ChannelInfo.java:52,63,113`), where `tickServer` reads it before `checkAndConsumeRF` (`:290-300`), and whether a disabled channel still lists its connectors in the readout.
- **In-game assertion that proves it:** on the A fixture, `/xnet channel 1 100 1 0 enabled off` then 100 ticks: the destination count does not change and the source keeps its stone, the controller's paid-operation counter stays put; `enabled on`: 100 ticks move at least 3 stone again, and `SELFTEST=channelenabled` inverts one count keeping its `EXIT:1` in the log.

## Channelenabled - a channel's own enabled toggle (0.2.33)

*Gap line closed*, from the `## Energychannel` coverage row:

> enabled | `ChannelInfo.java:84-87,100-102,113-115`: enabled unless type `none` (entries or not; screen toggle not ported) | `runtime::enabled_channels` counts non-`none` kinds

The controller now saves the jar's own per-channel boolean (`ChannelInfo.enabled`) with the
channel, `/xnet channel <pos> <channel> enabled <on|off>` sets it (the controller screen's
channel toggle), and a disabled channel is skipped before its 1 FE tick cost and its tick:
it keeps its connector entries and stays listed in the readout. Evidence: hosted run
**50568814592** (default e2e PASS + `EXIT:0`, inverted `SELFTEST=channelenabled` `EXIT:1`;
ladder 118 tests, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50568814592/`. The RED is run
**50565256868** (3 `E0599` compile errors for the missing `enabled`/`with_enabled`, ladder
`EXIT:101`, e2e skipped by `needs: ladder`; the first attempt 50564876756 stopped at
`fmt --check` on the new test).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update,
never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest
already at it. Delivered package at the gate: **0.2.32**, 188,523 B, sha256
`c2d53d14…bd61`. Registry re-checked with `gh`: the `main` entry head is **0.2.32** and there
is **no open `submit/xnet-*` PR**, so **0.2.33 is unused**. Jar re-derived:
`ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`,
`ChannelInfo.class` (11,007 B) and `TileEntityController.class` (59,450 B) present.
Upstream clone `ports/_shared/upstream/xnet` at `559b1d9` (version `1.21-7.0.7`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the saved flag | `ChannelInfo` holds `enabled` (default `!isEmpty()`, `ChannelInfo.java:84-88`), its codec field is `enabled` (`:49-54`), the stream codec writes a boolean (`:63`), `setEnabled` (`:117-119`) | `runtime::Channel.enabled`, saved on the controller's block entity beside the channel's kind, mode and entries (`ch<i>.enabled`, a byte); a missing key (an old save) reads on, the behaviour it had |
| where it gates | `TileEntityController.tickServer:290-300`: `if (channel.isEnabled()) { if (checkAndConsumeRF(1)) channel.tick(); newcolors |= channel.getColors(); dirty = true; }` - a disabled channel pays nothing, ticks nothing and contributes no colour | `run_controllers` skips `!channel.enabled()` before `consume(buffer, CHANNEL_COST_FE_PER_TICK)` and before the kind's tick; `derive_colour_mask` skips it too |
| what it does **not** remove | the channel keeps its connector entries (`ChannelInfo` owns `connectors`); `findChannelInfo` lists every non-empty channel and only passes `enabled` to the screen (`TileEntityController:515-560`) | the entries stay on the channel; `/xnet info` lists them and adds `, disabled`; `/xnet info <connector>` still lists the channel that uses it |
| the toggle | the controller screen's channel toggle; `updateChannel` reads `TAG_ENABLED` and calls `setEnabled` (`TileEntityController:565-566`) | `/xnet channel <pos> <channel> enabled <on|off>` (operator), a second usage of the `channel` root; the reduced controller screen's click still cycles the kind only (gap 3) |

Pin surface: the existing block-entity compound and the existing command surface - no new
hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.32: **116 passed**. Two tests were written first against the 0.2.32 sources:

- `a_channel_starts_enabled_unless_it_is_unused`
- `a_disabled_channel_keeps_its_entries_and_stops_paying`

RED: run **50565256868** - `fmt EXIT:0`, `cargo test EXIT:101` with **3 compile errors**
(`E0599` no method `enabled` twice, no method `with_enabled` once),
`error: could not compile xnet (lib test) due to 3 previous errors`; e2e skipped by
`needs: ladder`. The first attempt (50564876756) stopped at `fmt --check` on the new test's
long assert line; fixed by hand to rustfmt's exact suggestion.

GREEN: run **50568814592** - **118 passed**, `EXIT:0`; fmt and clippy `-D warnings`
`EXIT:0`; package x2 byte-identical; check `xnet 0.2.33 (native-mod, format
native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for
26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

### In game (phase AW, quoted from run 50568814592 `e2e-human.log`, EXIT:0)

```
  XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority, disabled
  XNet controller at 1,100,1: energy 98961/100000 FE, 187 operation(s), tick 7351
  XNet controller at 1,100,1: network 1,100,0 2,100,0 3,100,0 4,100,0, colour blue, 0 channel(s) enabled, color mask none
  disabled over 100 ticks: destination +0, source 9 -> 9, operations 187 -> 187, buffer 98961 -> 98961 FE
  XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority
  XNet controller at 1,100,1: network 1,100,0 2,100,0 3,100,0 4,100,0, colour blue, 1 channel(s) enabled, color mask none
  enabled again over 100 ticks: destination +9 in total
```

`/xnet info` still lists the channel and its two connector sides while it is disabled, and
the "channel(s) enabled" count drops to 0; the paid-operation counter and the buffer are
static through the 100-tick disabled window, and the source keeps its stone. Re-enabling
moves stone again. Counterfactual in the same run's inverted leg (`SELFTEST=channelenabled`
demands the disabled channel moved):

```
FAIL: SELFTEST: the disabled channel moved 0 stone, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 fc68691930be0194697b3b077322f58e134cede90a79d5fedfcd344aa1578570 (xnet-screens), 5e3ff7fcdf40424f278a05b044e099d7e76ccc87c9b1f60779d07a83c72ea602 (xnet-connectorscreen), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage for the channel toggle

| Family in the jar | State |
|---|---|
| `ChannelInfo.enabled` saved, read back and commanded | `tested` (AW: off and on change the readout and the tick; D relaunches after the flag is back on; unit: default per kind, round trip through the block entity) |
| the tick gate (no cost, no operation, no colour) | `tested` (AW: destination, source, operations and buffer static while disabled; AU's mask window is unaffected while enabled) |
| the entries surviving a disable | `tested` (AW: the readout lists the channel with 2 connector(s) while disabled) |
| the controller screen's toggle widget | `not ported` (gap 3: the reduced controller screen cycles the kind; `/xnet channel … enabled` is the command stand-in) |
| the client sync (`ChannelClientInfo.enabled`, `GuiController` toggle) | `not ported` (the same screen gap; no client half in the port) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- A `none` channel is constructed disabled (`enabled = !isEmpty()`), which the port keeps: it is
  never stored (the reader skips `none`) and the toggle refuses it.
- `tickServer` still ORs `getColors()` only inside the enabled branch, so disabling a logic
  channel drops its colour bits at once; the port reproduces that in `derive_colour_mask`.

### Limits this slice adds

- The switch is edited by the command; the controller screen's toggle is still the reduced
  screen (gap 3).
- A disabled channel keeps its entries and its round-robin/extract cursors are reset when it is
  toggled (upstream's `update` resets the offset); nothing else is dropped.

### Ladder (0.2.33), hosted

| Step | Result |
|---|---|
| runtime RED | 3 `E0599` compile errors, `EXIT:101` - run 50565256868 |
| runtime GREEN | **118 passed**, `EXIT:0` - run 50568814592 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 190,024 B - `package-manifest.txt` |
| check | `xnet 0.2.33 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50568814592) |
| selftest (channelenabled) | FAIL naming the disabled channel, `EXIT:1` - `e2e-selftest.log` (run 50568814592) |

**Package.** `ports/xnet/xnet.hmod` **0.2.33**, 190,024 B, sha256 cc47b16bde5e36f0d07237ce56203d32d9cceb551a791c641851a5a5450470ee, two builds
byte-identical, check exit 0, fits `7ec3f5b made for`. Deployed to the port root by
`gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published
here; no registry entry or PR touched.

Changelog (0.2.33, for the registry record):

> **0.2.33 - a channel's own on/off switch.** The controller now saves upstream's per-channel
> `enabled` boolean (`ChannelInfo`), and `/xnet channel <pos> <channel> enabled <on|off>`
> toggles it (the controller screen's channel switch). A disabled channel keeps its connector
> entries and stays listed in `/xnet info`, but is skipped before its tick cost and its tick:
> while off, nothing moves and no FE is paid; turning it on resumes. Proven hosted: a disabled
> channel moved nothing over 100 ticks (destination, source, operation counter and buffer all
> static), the readout listed it as disabled with the enabled count at 0, re-enabling moved
> stone again, and `SELFTEST=channelenabled` inverted the count to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** a channel's own name (`ChannelInfo.channelName`, the codec's `name` field).
- **Exact gap line:** `## Slice boundary and gaps` item 3 (the controller edit panels), next to the closed `enabled` row.
- **Why it fits the tier:** `machines` - one saved string per channel on the controller's block entity and one command, this slice's shape; no new block, menu or capability.
- **Gate first:** `ChannelInfo.java:51,90-98,109-111` (the saved name) and where the screen and RFTools Control read it.
- **In-game assertion that proves it:** on the A fixture, `/xnet channel 1 100 1 0 name Intake` then `/xnet info 1 100 1` reads `channel 0 item, 2 connector(s), priority, named Intake`; `name -` clears it; it survives the D relaunch; `SELFTEST=channelname` inverts the readback keeping its `EXIT:1`.

## Channelname - a channel's own name (0.2.34)

*Gap line closed*, from `## Slice boundary and gaps` item 3:

> **The full widget screens** (controller edit panels, filter slots, copy/paste, connector name field).

The controller now saves the jar's own per-channel name (`ChannelInfo.channelName`, the codec's optional `name` field), `/xnet channel <pos> <channel> name <text>` sets it (the controller screen's text field), `-` clears it, and `/xnet info` shows it as a `, named <name>` suffix on the channel's summary line. Evidence: hosted run **50576936421** (default e2e PASS + `EXIT:0`, inverted `SELFTEST=channelname` `EXIT:1`; ladder 120 tests, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at `ports/_shared/evidence/github-actions-probes/xnet/run-50576936421/`. The RED is run **50573493430** (4 `E0599` compile errors for the missing `name`/`with_name`, ladder `EXIT:101`, e2e skipped by `needs: ladder`). An intermediate green run **50574415760** exposed a harness defect in the new phase (its readback grep matched a connector entry line, not the channel summary, so the clear check could not fail); the phase now greps the summary line, and 50576936421 is the corrected record.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`); `dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it (no recut). Delivered package at the gate: **0.2.33**, 190,024 B, sha256 `cc47b16b…70ee`. Registry re-checked with `gh`: the `main` entry head is **0.2.32** and there is **no open `submit/xnet-*` PR**, so **0.2.34 is unused** (0.2.33 is delivered but unpublished). Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`, 520 entries, `ChannelInfo.class` (11,007 B) and `TileEntityController.class` (59,450 B) present. Upstream clone `ports/_shared/upstream/xnet` at `559b1d9` (version `1.21-7.0.7`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the saved name | `ChannelInfo.channelName = ""` (`:38`), the codec's `Codec.STRING.optionalFieldOf("name", "")` (`:51`), the stream codec writes it (`:62`), `getChannelName` normalises null to "" (`:105-106`), `setChannelName` (`:109-110`) | `runtime::Channel.name`, saved on the controller's block entity beside the channel's kind, mode, enabled and entries (`ch<i>.name`, a string); a missing key (an old save) reads "", the codec's default |
| where it is shown | `findChannelInfo:527-560` builds `ChannelClientInfo(channel.getChannelName(), …)` for the screen; `GuiController.java:361` renders the text field | `/xnet info` appends `, named <name>` to the channel summary; `/xnet info <connector>` is unchanged |
| the editor | the controller screen's text field, written back by `updateChannel` (`TileEntityController.java:568-569`) | `/xnet channel <pos> <channel> name <text>` (operator, a second use of the `channel` root; `-` clears); the reduced controller screen still cycles the kind only (gap 3) |
| what a name drives besides the screen | `getRoutedConnectors:364-370` pulls router connectors only for a named channel, and `TileEntityRouter` publishes/pairs channels by name (`:154-199`) | not wired: the port's router model routes by published colour; the name is saved and shown only (recorded below) |

Pin surface: the existing block-entity compound and the existing command surface - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.33: **118 passed**. Two tests were written first against the 0.2.33 sources:

- `a_fresh_channel_has_no_name`
- `a_channel_name_keeps_its_other_settings`

RED: run **50573493430** - `fmt EXIT:0`, `cargo test EXIT:101` with **4 compile errors** (`E0599` no method `name` three times, no method `with_name` once), `error: could not compile xnet (lib test) due to 4 previous errors`; e2e skipped by `needs: ladder`.

GREEN: run **50576936421** - **120 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.34 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

### In game (phase AX, quoted from run 50576936421 `e2e-human.log`, EXIT:0)

```
== AX: a channel's own name (ChannelInfo.channelName) ==
  name read back: XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority, named Intake
  after name -: XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority
  channel 1: XNet controller at 1,100,1: channel 1 item, 0 connector(s), priority
```

The D relaunch reads the saved name back on the same controller:

```
  XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority, named Intake
```

so the name is block-entity data, not session state. A name keeps its spaces ("Main Intake" was set and read back before the final "Intake"), `-` clears it (the summary line loses the suffix), and a second channel stays unnamed - the differential that the name is per channel.

Counterfactual in the same run's inverted leg (`SELFTEST=channelname` demands the named readback):

```
FAIL: SELFTEST: the channel at 1,100,1 reads back 'XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority, named Intake' after /xnet channel name, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 3802f197631399cf4c3e56a726cf9e15a5fe7bdf44bdaf686290045b5bdb24c6 (xnet-screens), 49b1758eb30f16160d2a436af0e0462d68703535bbfb7ebe92f48ee35c3698b0 (xnet-connectorscreen), verdict recorded, PNGs deleted

The controller frame shows "XNet Controller" with slot 0 holding the connector item and seven empty slots (agreeing with AD's parsed `menu slots[0..1]: xnet:connector_blue none`), and the connector frame shows six side slots, five lime and one gray at the west face after the AE toggle (agreeing with the parsed `slot4=minecraft:gray_dye enabled=false arm=false`). No frame exists for AX: a saved name is machine state the reduced screen cannot show (gap 3), so its evidence is the parsed readback above; the verdict and hashes are in `ports/_shared/evidence/xnet/shots-50576936421/shots-verdict.txt`, the PNGs were deleted after it and the manifest stays.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

(Route at the dispatch: `ROUTE_BACKEND=github`, `ROUTE_KIND=full`, `ROUTE_RUNNER_LABEL=ubuntu-24.04`, `ROUTE_RATIONALE=GH queued: active 20 >= limit 20; Cloudflare ineligible (platform boundary …); Sengi unavailable (credits-exhausted …); Groundbox unavailable (quota-exhausted …); CircleCI token invalid/suspended`. The family leg was a manual `gh workflow run … -f selftest_name=channelname`; the push twin was cancelled by the workflow's concurrency group.)

### Coverage for the channel name

| Family in the jar | State |
|---|---|
| `ChannelInfo.channelName` saved, read back and commanded | `tested` (AX: set, read, clear, set again; D reads it after the relaunch; unit: default "", round trip keeping the switch, mode and entries) |
| a name with spaces | `tested` (AX: "Main Intake" read back whole - the text argument is greedy) |
| the name is per channel | `tested` (AX: channel 1 stays unnamed while channel 0 is named) |
| the controller screen's name text field | `not ported` (gap 3: the reduced controller screen cycles the kind; `/xnet channel … name` is the command stand-in) |
| the client sync (`ChannelClientInfo.channelName`) | `not ported` (the same screen gap; no client half in the port) |
| router pairing by channel name (`getRoutedConnectors`, `TileEntityRouter`) | `not ported` (the port's router model routes by published colour; the name-based routed-connector path is not implemented) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- `getChannelName` maps a null name to "" (`:105-106`), so a screen update that clears the field stores "" and not null; the port stores "" directly.
- The name gates no tick and no cost - the router path is the only behaviour it changes upstream, and that path is a recorded gap here, not a broken rule.

### Limits this slice adds

- The name is edited by the command; the controller screen's text field stays in gap 3.
- The name is one NBT string per channel with no length rule of its own (the codec's stream form caps at 32,767 UTF-16 units, `:62`); the port does not truncate.
- A kind change replaces the channel object (`Channel::new`), so the name is dropped with the old channel's settings, as the switch is.

### Ladder (0.2.34), hosted

| Step | Result |
|---|---|
| runtime RED | 4 `E0599` compile errors, `EXIT:101` - run 50573493430 |
| runtime GREEN | **120 passed**, `EXIT:0` - run 50576936421 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 190,948 B - `package-manifest.txt` |
| check | `xnet 0.2.34 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50576936421) |
| selftest (channelname) | FAIL naming the named readback, `EXIT:1` - `e2e-selftest.log` (run 50576936421) |
| selftest (generic 1) | FAIL, `EXIT:1` - `e2e-selftest-1.log` (run 50576936421) |

**Package.** `ports/xnet/xnet.hmod` **0.2.34**, **190,948 B**, sha256 `5286d4d2b6c29a740e3270c11f1b2806cf1fb7b77ccbfd1765516a3f56057cfb`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.34, for the registry record):

> **0.2.34 - a channel's own name.** The controller now saves upstream's per-channel name (`ChannelInfo.channelName`), and `/xnet channel <pos> <channel> name <text>` sets it (the controller screen's text field; `-` clears it). `/xnet info` shows it as a `, named <name>` suffix on the channel's summary, a name keeps its spaces, and a second channel stays unnamed. The name is saved on the controller's block entity and survives a relaunch. Proven hosted: the named readback, the cleared suffix, the per-channel differential and the post-relaunch read, with `SELFTEST=channelname` inverting the readback to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the controller's `error` block state - a controller that is on more than one network stops ticking and shows the error, upstream's `TileEntityController.tickServer` early return (`:272-278` in this commit: `if (error) return;` before the power and channel loop) and `ControllerBlock`'s `ERROR` property.
- **Exact gap line:** `## Slice boundary and gaps` known limits - "the controller has no `facing`/`error` state".
- **Why it fits the tier:** `machines` - one block-state property on the existing controller plus one gate before its channels, exactly the shape of the closed `enabled` row; no new block, menu or capability.
- **Gate first:** how upstream derives the flag (the network provider is unique per controller; a second connector network sets it) and where `tickServer` returns; the port's `controller_network` walk already knows a controller's network, so the rule is "a controller touching two connectors of different networks".
- **In-game assertion that proves it:** on a controller touching one connector network, `ctl block` reads `error=false` and the A channel moves stone; after wiring a second connector on a separate cable run, `ctl block` reads `error=true` and the destination count stays put over 100 ticks; removing it restores both; `SELFTEST=controllererror` inverts the frozen window keeping its `EXIT:1`.

## Controllererror - the controller's error block state (0.2.35)

*Gap line closed*, from `## Slice boundary and gaps` known limits:

> Known limits: the controller has no `facing`/`error` state ...

The controller block now declares the jar's `error` boolean state (with its `controller_error` model and animated texture carried from the jar) and the level tick sets it from upstream's own rule: while the blob the controller owns carries a second network provider, the controller shows the error and returns before power, channels and colour; with one provider it clears the state and ticks. Evidence: hosted run
**50586238079** (default e2e PASS + `EXIT:0`, generic `SELFTEST=1` `EXIT:1`; ladder 122 tests, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical) and the family leg run **50588650722** (`SELFTEST=controllererror` `EXIT:1`), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50586238079/` and `run-50588650722/`. The RED is run
**50582003136** (8 `E0425` compile errors for the missing `controller_error`, ladder `EXIT:101`, e2e skipped by `needs: ladder`). Three intermediate runs are fmt/clippy iterations, each fixed by applying the tool's exact output: 50583507126 (`fmt --check`, 5 hunks), 50584204977 (`clippy -D warnings`, `needless_borrows_for_generic_args` twice), 50585385907 (`fmt --check`, 2 hunks).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it. Delivered package at the gate: **0.2.34**, 190,948 B, sha256 `5286d4d2…57cfb`. Registry re-checked with `gh`: the `main` entry head is **0.2.34** (sha `5286d4d2…57cfb`, the delivered bytes) and there is **no open `submit/xnet-*` PR**, so **0.2.35 is unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`, 520 entries, `TileEntityController.class` (59,450 B) present. Upstream clone `ports/_shared/upstream/xnet` at `559b1d9` (version `1.21-7.0.7`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the flag and the blockstate | `TileEntityController.tickServer:272-286`: `if (worldBlob.getNetworksAt(getBlockPos()).size() > 1) { if (!state.getValue(ERROR)) level.setBlock(worldPosition, state.setValue(ERROR, true), Block.UPDATE_ALL); return; } else if (state.getValue(ERROR)) level.setBlock(worldPosition, state.setValue(ERROR, false), Block.UPDATE_ALL);` - `ERROR` is the block's own `BooleanProperty` (`:98`, added to the state definition at `:184`) | the controller block declares `error` (`data/xnet/horizon/block/controller.json`, `state_properties` + `default_state`); `run_controllers` writes it from the level tick and `continue`s before the buffer, the channels and the colour mask |
| what the position's set means | `ChunkBlob.getNetworksForPosition:104-107` returns the `networkMappings` of the position's blob; `fixNetworkAllocations` maps every network-provider position's blob to its network id; providers are the controllers (`TileEntityController:1101 createNetworkProvider`), the routers (`TileEntityRouter:373`) and the wireless routers (`TileEntityWirelessRouter:360`) | `runtime::controller_error`: another controller counts when it touches the blob and inherits the same colour; routers are not modelled as providers (the reduced router is not a blob provider - recorded limit) |
| the blob | `ChunkBlob.createCableSegment:241-300`: a segment joins only adjacent blobs of its colour; the controller's segment sits at its position with the colour of a touched connector (`findNeighbourConnector:1082-1112`, no `break`, so the last connector in direction order wins unless one has the old colour) | `controller_in_error`: the walks through every touched connector of the controller's colour (the port's `controller_colour` picks the first connector in position order), plus the controller's own position |
| the model | `assets/xnet/blockstates/controller.json` maps `error=true` to `xnet:block/controller_error` (the red face) | carried: both variants in the port's blockstate, `controller_error.json` adapted to the port's texture names, `machine_controller_error.png` (4,437 B) and its `.mcmeta` from the jar |

Measured deviation from the brief's proposed assertion: "a second connector on a separate cable run" does **not** set the error upstream. A same-colour second run merges into the controller's blob through its own segment (one provider), and a different colour is a different blob. The error is a second **provider** on the blob, and a second controller is the case a player causes; the AY phase proves that.

### Red -> green

Baseline 0.2.34: **120 passed**. Two tests were written first against the 0.2.34 sources:

- `a_second_controller_on_the_blob_is_the_error`
- `the_error_rule_reads_a_colour_only_where_a_controller_touches`

RED: run **50582003136** - `fmt EXIT:0`, `cargo test EXIT:101` with **8 `E0425` compile errors** (`cannot find function controller_error`), `error: could not compile xnet (lib test)`; e2e skipped by `needs: ladder`.

GREEN: run **50586238079** - **122 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.35 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

### In game (phase AY, quoted from run 50586238079 `e2e-human.log`, EXIT:0)

```
  one controller: xnet:controller[error=false]
  it moves: 7 stone in 60 ticks
  two controllers: xnet:controller[error=true] ; xnet:controller[error=true]
  errored over 100 ticks: destination +0, source 12 -> 12
  removed: xnet:controller[error=false]
  it moves again: 1 stone
```

On a dedicated lane (chest(0) - connector(1) - cable(2) - cable(3) - connector(4) - chest(5) at z=-5, controller at 1,101,-5), the single controller read `error=false` and moved stone; the second controller at 4,101,-5 shares the blob, both read `error=true`, and 100 ticks moved nothing from the destination and nothing out of the source; removing it read `error=false` and movement resumed.

Counterfactual in the family leg (`SELFTEST=controllererror` demands movement in the frozen window, run **50588650722**):

```
FAIL: SELFTEST: the errored controller moved 0 stone in 100 ticks (the inversion demands movement), so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 4 frame(s), sha256 1aec0ccd60769b60afc6e5f01b29aee632a79e05e0319f2a1f1202841d8b9e63 (xnet-screens), 1075e04e12a321dcf08cdc75cec8ff063f18bc16df9a86f8287f994e54f1ade5 (xnet-connectorscreen), 5f0c4dc4991d64c76534a47247e846c4b93db1575caf3998b96ac7196f21f372 (xnet-controller-error-false), bc6cd6b98d8cd3db685577c57121b59811ba270c97839452efa184cb9511a1bb (xnet-controller-error-true), verdict recorded, PNGs deleted

The two controller frames are the slice's visual differential: the same controller renders its normal face at `error=false` and the red `controller_error` face at `error=true`, with the second controller visible on the left also red. The two GUI frames agree with AD/AE's parsed slot contents. Verdicts and hashes are in `ports/_shared/evidence/xnet/shots-50586238079/shots-verdict.txt`; the PNGs were deleted after it and the manifest stays.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage for the error state

| Family in the jar | State |
|---|---|
| the ERROR block property on the controller | `tested` (AY: false -> true -> false in one run; the model differential in the read-open frames) |
| the tick gate (return before power, channels, colour) | `tested` (AY: destination, source and buffer static over 100 ticks while errored) |
| the multi-provider rule | `tested` (AY in game; unit: colour match, blob adjacency, the controller's own position, no-connector case, lazy colour read) |
| router and wireless-router providers | `not ported` (the reduced router routes by published colour and is not a blob provider, so a controller sharing a routing blob with a router is not detected) |
| the `facing` half of the blockstate | `not ported` (the recorded known limit; a separate slice) |
| the screen's error display (`GuiController`) | `not ported` (gap 3: the reduced controller screen has no error widget) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- `getNetworksAt` returns the providers on the position's blob, not "the networks the controller is next to": both controllers of a shared blob read the error, which is the conflict the state is for.
- The check runs inside `tickServer` after the block entity tick starts, so it gates the channels, not the block entity - the port keeps the block entity tick and gates the channel pass.

### Limits this slice adds

- The provider scan reads the session's known-controller set (every controller whose block entity ticked, capped at 256): a controller in an unloaded chunk is not seen, and a level with more than 256 controllers may miss one.
- Routers and wireless routers are providers upstream; the port's reduced router model is not, so only controllers are counted.
- The state is written from the level tick: a controller whose block entity does not tick keeps its last state.
- The blob walk stays inside `MAX_NETWORK_VISITS`, as every network walk of the port does.
- The property write is one block-state write per change (an unchanged value writes nothing).

### Harness fixtures adjusted (the new rule applies to them)

- **G (line 1159)**: its run is now red, not blue. The G controller at 44,100,7 is also adjacent to the H run's connector at 44,100,8, so two controllers shared one blob and both would have errored, freezing G's exact FE window. The colour is not what G proves.
- **H0 (line 1236)**: a red connector was placed under controllerB at 49,100,7 so B inherits red instead of blue. A and B both touch connector 50,100,8; with both blue the error would freeze the very channel the control drains, making it vacuous. B is still the block behind the connector A extracts from.

Both fixes were re-derived against the whole harness with a static walk of its block placements: zero remaining shared-blob controller pairs.

### Ladder (0.2.35), hosted

| Step | Result |
|---|---|
| runtime RED | 8 `E0425` compile errors, `EXIT:101` - run 50582003136 |
| runtime GREEN | **122 passed**, `EXIT:0` - run 50586238079 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 198,019 B - `package-manifest.txt` |
| check | `xnet 0.2.35 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50586238079) |
| selftest (generic 1) | FAIL, `EXIT:1` - `e2e-selftest-1.log` (run 50586238079) |
| selftest (controllererror) | FAIL demanding movement in the frozen window, `EXIT:1` - run 50588650722 `e2e-selftest.log` |

**Package.** `ports/xnet/xnet.hmod` **0.2.35**, **198,019 B**, sha256 `fd167f382f778380b74492e4047f1fa9a121dc26315e1ea1e6681f092c173239`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.35, for the registry record):

> **0.2.35 - the controller's error state.** The controller block now carries upstream's `error` boolean state (with the red `controller_error` model and its animated texture from the jar), and the controller tick sets it from XNet's own rule: while the blob the controller owns carries a second network provider, it shows the error and returns before power, channels and colour; with one provider it clears the state and runs. A second connector of another network is not the error (a different colour is a different blob, and same-colour runs merge); a second controller wired into the same run is. Proven hosted: one controller read `error=false` and moved 7 stone in 60 ticks; a second controller set `error=true` on both and 100 ticks moved nothing (destination +0, source unchanged); removing it cleared the state and movement resumed; `SELFTEST=controllererror` inverted the frozen window to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the controller's `facing` block state - the other half of the closed gap line: upstream's controller block faces a direction and the jar's blockstate rotates its model for all six (`assets/xnet/blockstates/controller.json`).
- **Exact gap line:** `## Slice boundary and gaps` known limits - "the controller has no `facing` state".
- **Why it fits the tier:** `machines` - one enum state property on the existing controller plus a placement hook that sets it; no new block, menu or capability.
- **Gate first:** how upstream sets FACING at placement (`BaseBlock`/`ControllerBlock` `getStateForPlacement` at `559b1d9`: the player's direction or the clicked face) and which variant each face maps to; whether the port's `state_for_placement` hook is enough.
- **In-game assertion that proves it:** place a controller against the north side and `ctl block` reads the measured `facing` value; place a second from the east and it reads the other; the two frames read-open show the rotated model; `SELFTEST=controllerfacing` inverts the readback keeping its `EXIT:1`.


## Controllerfacing - the controller's facing block state (0.2.36)

*Gap line closed*, from `## Slice boundary and gaps` known limits:

> Known limits: the controller has no `facing` state ...

The controller block now declares the jar's `facing` property (the six
directions, default north) with the jar's model rotations for all twelve
facing × error variants, and a placement part sets it from the placer's
direction: the front of the model turns toward the player who placed it, as
McJtyLib's `BaseBlock.getStateForPlacement` does for `RotationType.ROTATION`.
Evidence: hosted run **50597280486** (default e2e PASS + `EXIT:0`, generic
`SELFTEST=1` `EXIT:1`; ladder 124 tests, fmt/clippy/check/fits `EXIT:0`,
package x2 byte-identical) and the family leg run **50601595477**
(`SELFTEST=controllerfacing` `EXIT:1`), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50597280486/` and
`run-50601595477/`. The RED is run **50593881739** (3 `E0425` errors for the
missing `controller_facing`/`horizontal_look`, ladder `EXIT:101`, e2e skipped by
`needs: ladder`). An intermediate run **50595629403** passed the ladder but
failed AZ and proved the mapping in game while the harness aimed late
(`ctl place` aims and clicks in one command, but the click reads the player
entity's rotation, which the aim reaches only on the next tick): with the
entity still on AY's south look the controller read `facing=north`, and with
the first aim's north look it read `facing=south` - both exactly this rule.
The phase now pre-aims with `ctl look-at` and waits a tick, so the intended
directions are deterministic. Run **50594613173** was a clippy red (an unused
import and doc-list lints) fixed before the green run.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`).
Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it.
Delivered package at the gate: **0.2.35**, 198,019 B, sha256
`fd167f38…c173239`. Registry re-checked with `gh`: the `main` entry head is
**0.2.35** and there is **no open `submit/xnet-*` PR**, so **0.2.36 is
unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar`
611,577 B, sha256 `0f393a4b…9d80`, `TileEntityController.class` (59,450 B),
`assets/xnet/blockstates/controller.json` (1,156 B) and both controller models
present. Upstream clone `ports/_shared/upstream/xnet` at `559b1d9` (version
`1.21-7.0.7`); McJtyLib read at `1.21_neo` (`68c94f2`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 + McJtyLib @68c94f2 | Here |
|---|---|---|
| the property | `BlockStateProperties.FACING` on the controller: `TileEntityController.createBlock` adds only `ERROR` to the state definition, and the blockstate is generated over `FACING` × `ERROR` (`ControllerModule.java:66-76`), default north | `data/xnet/horizon/block/controller.json` declares `facing` as an enum of the six directions, default `north` |
| the placement rule | `BaseBlock.getStateForPlacement` (`mcjty/lib/blocks/BaseBlock.java:389-397`): for `RotationType.ROTATION` (the default, `:321-323`, not overridden by the controller) `FACING = OrientationTools.getFacingFromEntity(clickedPos, placer)` | `ControllerPlacement::state_for_placement` (`src/network.rs`) writes `facing` with `LevelHost::state_with_property` |
| what that function is | `OrientationTools.java:76-93`: null entity -> UP; within 2 blocks horizontally and eye > blockY+2 -> UP, blockY > eye -> DOWN; else `entity.getDirection().getOpposite()` | `runtime::controller_facing(yaw)` = `opposite(horizontal_look(yaw))`; the vertical override is not expressed (limit below) |
| what `getDirection` is | horizontal, from yaw only (`Direction.fromYRot`; the pin documents `Entity.getDirection` as "north, south, east or west", `native_entity_moves.rs:358`, and `pumpkin.rs:24` carves from yaw) | `runtime::horizontal_look`: the quarter turn of yaw (`0` south, `1` west, `2` north, `3` east) |
| the model | `assets/xnet/blockstates/controller.json`: `facing=north` unrotated, `south` y=180, `west` y=270, `east` y=90, `down` x=90, `up` x=-90, each for `error` false/true | carried into the port's blockstate: all twelve variants |

Pin surface: `state_for_placement` (a `BlockPart` method) and
`state_with_property` on `LevelHost` - no new block, capability or menu; the
`machines` tier shape holds.

### Red -> green

Baseline 0.2.35: **122 passed**. Two tests were written first against the
0.2.35 sources:

- `the_controller_faces_the_placer_from_yaw`
- `a_facing_is_the_side_the_player_stands_on`

RED: run **50593881739** - `fmt EXIT:0`, `cargo test EXIT:101` with **3
`E0425` errors** (`cannot find function controller_facing` twice,
`horizontal_look` once), `error: could not compile xnet (lib test) due to 3
previous errors`; e2e skipped by `needs: ladder`.

GREEN: run **50597280486** - **124 passed**, `EXIT:0`; fmt and clippy
`-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.36
(native-mod, format
native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0,
for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

### In game (phase AZ, quoted from run 50597280486 `e2e-human.log`, EXIT:0)

```
== AZ: the controller's facing state (the placer's direction) ==
  placed from the south: xnet:controller[error=false,facing=south]
  placed from the east: xnet:controller[error=false,facing=east]
  screenshot: /home/runner/work/xnet/xnet/e2e-shots/xnet-controller-facing-south.png
  screenshot: /home/runner/work/xnet/xnet/e2e-shots/xnet-controller-facing-east.png
```

A controller placed by a player standing south of the cell (looking north)
reads `facing=south`; one placed from the east reads `facing=east` - the front
turns toward the placer. Counterfactual in the family leg
(`SELFTEST=controllerfacing` demands the south readback, run 50601595477):

```
FAIL: SELFTEST: the controller placed from the south reads 'xnet:controller[error=false,facing=south]', so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 d164ff3d91fa62d8ed86e826c341da7375561f31e5a15728cd5cdad7c73510da (xnet-controller-facing-south), 81d67b5f9bc71a05517275665a608a6e1b5022b8be6f1677a9ae6e2183b35e67 (xnet-controller-facing-east), verdict recorded, PNGs deleted

The south frame shows the green monitor front on the south face toward the
camera (`facing=south`); the east frame shows the second controller's monitor
on its east face toward the camera while the first keeps its front south
(`facing=east`). Both agree with the parsed readbacks; the verdict and hashes
are in `ports/_shared/evidence/xnet/shots-50597280486/shots-verdict.txt` and
the manifest stays after the PNGs were deleted.

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage for the facing state

| Family in the jar | State |
|---|---|
| the controller's `facing` property and its twelve blockstate variants | `tested` (AZ: south and east read back; the two read-open frames show the front on the face the placement turned it to) |
| the placement rule's horizontal branch (`getFacingFromEntity` -> `getDirection`) | `tested` (AZ in game; unit: the yaw table with the 45-degree boundary, negative and wrapped yaws, and the side-the-player-stands-on property) |
| the near-vertical override (UP/DOWN from the placer's eye) | `blocked(no placer eye in PlacementContext)` |
| `rotate`/`mirror` of the property (`BaseBlock.rotate`) | `not ported` (structure placement rotation is not exercised in this slice) |

### Upstream defects fixed

**None found in this slice.** What was checked and why each is not a defect:

- `getFacingFromEntity` returns UP for a null placer (a dispenser): a choice,
  not a broken rule - the port's context carries no placer either way.
- The near-vertical override wins over the look direction only when the
  placer is close and high or low: a design of the original, not a bug.

### Limits this slice adds

- The near-vertical override is not expressed: `PlacementContext` carries
  yaw, pitch, the clicked face and the hit point, but not the placer's
  position or eye height, so the port keeps the horizontal rule only. The two
  disagree only when the player's eye is more than two blocks above the placed
  position (upstream UP) or below it (upstream DOWN).
- The state is set at placement; nothing re-orients an existing controller.

### Ladder (0.2.36), hosted

| Step | Result |
|---|---|
| runtime RED | 3 `E0425` errors, `EXIT:101` - run 50593881739 |
| runtime GREEN | **124 passed**, `EXIT:0` - run 50597280486 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 200,409 B - `package-manifest.txt` |
| check | `xnet 0.2.36 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50597280486) |
| selftest (generic 1) | FAIL, `EXIT:1` - `e2e-selftest-1.log` (run 50597280486) |
| selftest (controllerfacing) | FAIL naming the readback, `EXIT:1` - run 50601595477 `e2e-selftest.log` |

**Package.** `ports/xnet/xnet.hmod` **0.2.36**, **200,409 B**, sha256
`6e438384581d67e4e89a97b8085a923b1655925f112fbb5f4ba75c43dc17c28c`, two
builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits
`7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted
manifest sha verified, `package-deployed.txt`). Not published here; no registry
entry or PR touched.

Changelog (0.2.36, for the registry record):

> **0.2.36 - the controller's facing state.** The controller block now carries
> upstream's `facing` property (the six directions, default north) with the
> jar's model rotation for every face and error combination, and a placement
> part turns its front toward the player who placed it, as McJtyLib's
> `BaseBlock.getStateForPlacement` does. The near-vertical override of the
> original rule is not expressed (the pin's placement context carries no
> placer position). Proven hosted: a controller placed from the south read
> `facing=south` and one placed from the east read `facing=east`, the two
> read-open frames showing the front monitor on the face each placement turned
> it to, and `SELFTEST=controllerfacing` inverted the readback to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the controller screen's channel toggle (gap 3's edit panel): the reduced controller screen cycles a channel's kind on click, and a channel's on/off switch is set only by `/xnet channel … enabled` today; upstream's `GuiController` toggles it in the screen (`TileEntityController.updateChannel` reads `TAG_ENABLED`, `:565-566`).
- **Exact gap line:** `## Channelenabled`'s coverage row "the controller screen's toggle widget | `not ported` (gap 3 ...)".
- **Why it fits the tier:** `machines` - one more click target on the existing server-built menu, no new block, menu type or capability.
- **Gate first:** how the reduced screen's slots map to channel actions (`on_menu_clicked` in `src/network.rs`), whether a click can carry a toggle without a new slot, and what `MenuClickedEvent` exposes (slot, button, click type).
- **In-game assertion that proves it:** on the A fixture, open the controller screen, click the channel toggle target, and `/xnet info 1 100 1` reads the channel `, disabled` with the destination count frozen over 100 ticks; a second click re-enables it and stone moves again; `SELFTEST=screentoggle` inverts the first readback keeping its `EXIT:1`.

## Screentoggle - the controller screen's channel switch (0.2.37)

*Gap line closed*, from the `## Channelenabled` coverage row:

> the controller screen's toggle widget | `not ported` (gap 3: the reduced controller screen cycles the kind; `/xnet channel … enabled` is the command stand-in)

The controller screen's one slot per channel now carries both of upstream's channel-editor widgets: the left button still cycles the channel's kind (the type button) and the right button flips the channel's own `enabled` switch (`GuiController`'s `TAG_ENABLED` toggle, saved through the same path `/xnet channel … enabled` uses). `MenuClickedEvent` carries the click's `button` and `mode`, so the second action needed no new slot, menu type or capability. Evidence: hosted run **50613185210** (default e2e PASS + `EXIT:0`, inverted `SELFTEST=screentoggle` `EXIT:1`; ladder **126 tests**, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at `ports/_shared/evidence/github-actions-probes/xnet/run-50613185210/`. The RED is run **50605560344** (`E0425`/`E0433` for the missing `screen_click`/`ScreenClick`/`toggled_channel`, ladder `EXIT:101`, e2e skipped by `needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`); `dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it. Delivered package at the gate: **0.2.36**, 200,409 B, sha256 `6e438384…28c`. Registry re-checked with `gh`: `mods/xnet.toml` on `main` heads at **0.2.36** and there is **no open `submit/xnet-*` PR**, so **0.2.37 is unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`; `ChannelInfo.class` (11,007 B), `GuiController.class` (36,419 B) and `TileEntityController.class` (59,450 B) present. Upstream clone `ports/_shared/upstream/xnet` at `559b1d9` (version `1.21-7.0.7`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the toggle widget | the channel editor panel is built with `.toggle(TAG_ENABLED, …, info.isEnabled())` (`GuiController.java:359`) | a right click on the channel's screen slot (`screen_click(1)`) |
| where the click lands | the widget's update goes as `CMD_UPDATECHANNEL` to `TileEntityController.updateChannel`, which reads `TAG_ENABLED` and calls `setEnabled` (`TileEntityController.java:557-566`) | `on_menu_clicked` (the existing binding) applies `toggled_channel` through `edit_channel`, the same save path the command uses |
| what a click carries | the widget is a button, not a slot | `MenuClickedEvent { slot, button, mode }`: button 0 is the left click, 1 the right; any other button changes nothing (`screen_click`) |
| an unused channel | the editor panel exists only for a typed channel (`ChannelClientInfo != null`) | `toggled_channel` answers `None` for a `none` channel, so its slot click does nothing |

Pin surface: the existing block-entity compound, menu and command surface - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.36: **124 passed**. Two tests were written first against the 0.2.36 sources:

- `a_left_click_cycles_and_a_right_click_toggles_the_channel`
- `a_screen_toggle_flips_the_switch_and_keeps_the_channel`

RED: run **50605560344** - `fmt EXIT:0`, `cargo test EXIT:101` with `E0425`/`E0433` (`screen_click`, `ScreenClick`, `toggled_channel` missing), e2e skipped by `needs: ladder`.

An intermediate run **50607067552** stopped at `fmt --check` (the import line and one tuple re-wrapped to rustfmt's exact output), then **50608672910** reached phase BA and proved the toggle (destination frozen while disabled, re-enable moving stone) but failed on two harness defects, not the port: `ctl messages` is newest-first so `tail -1` read the oldest readback, and the second right click went through a client-predicted cursor stack - the harness now takes `head -1` and reopens the menu before the second click.

GREEN: run **50613185210** - **126 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.37 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

### In game (phase BA, quoted from run 50613185210 `e2e-human.log`, EXIT:0)

```
  XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority, disabled, named Intake
  disabled over 100 ticks: destination +0, source 4 -> 4
  controller buffer before the re-enable: 95024 -> 99024 FE
  XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority, named Intake
  XNet controller at 1,100,1: network 1,100,0 2,100,0 3,100,0 4,100,0, colour blue, 1 channel(s) enabled, color mask none
  channel after the second right click: XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority, named Intake
  re-enabled: destination +5 (expected at least 4)
```

The first right click on channel 0's slot turns it off: the readout says `, disabled`, the enabled count drops to 0, and 100 ticks move nothing (destination and source unchanged, the buffer static but for the charge made while it was off). Charging while it is off stores the whole charge (95024 -> 99024 FE); the second right click turns it back on and stone moves again. Counterfactual in the same run's inverted leg (`SELFTEST=screentoggle` demands the channel still read enabled after the click):

```
FAIL: SELFTEST: after the right click the channel readback is 'XNet controller at 1,100,1: channel 0 item, 2 connector(s), priority, disabled, named Intake', so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 1 frame(s), sha256 2a55226e5948e596bc4339079c9adb6086b500632befd6230370c73f1325e9fa (xnet-screentoggle: the open menu shows the connector item in slot 0 and the chat behind it reads `channel 0 item, 2 connector(s), priority, disabled, named Intake`, agreeing with the parsed slot list and readout), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage for the screen toggle

| Family in the jar | State |
|---|---|
| the controller screen's toggle widget (`TAG_ENABLED` in the channel editor) | `tested` (BA: a right click on slot 0 disables the channel - readout `, disabled`, enabled count 0 - and a second right click re-enables it and stone moves; unit: the button rule and the toggle keeping kind/name/entries) |
| the client sync (`ChannelClientInfo.enabled`, `GuiController` toggle) | `not ported` (no client half in the port; the server-built menu is the whole screen) |
| the channel editor's other widgets (type filter, name field, copy/paste) | `not ported` (gap 3: reduced menu; `/xnet channel …` commands stand in) |

### Upstream defects fixed

**None found in this slice.** The toggle is `ChannelInfo.setEnabled` on the codec's own field; nothing contradicted it.

### Limits this slice adds

- The switch is toggled by the right button; the left button keeps the kind cycle, so one slot carries both. A full widget GUI (separate buttons, tooltips) stays gap 3.
- An unused (`none`) channel's slot has no switch to toggle, as upstream has no editor for it.

### Ladder (0.2.37), hosted

| Step | Result |
|---|---|
| runtime RED | `E0425`/`E0433`, `EXIT:101` - run 50605560344 |
| runtime GREEN | **126 passed**, `EXIT:0` - run 50613185210 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 201,748 B - `package-manifest.txt` |
| check | `xnet 0.2.37 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50613185210) |
| selftest (screentoggle) | FAIL naming the disabled readback, `EXIT:1` - `e2e-selftest.log` (run 50613185210) |

**Package.** `ports/xnet/xnet.hmod` **0.2.37**, **201,748 B**, sha256
`f6a439f5c6e4ecd1180bbcc9b3c783595b3026c7144c0a508a4c58d29b81422e`, two
builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits
`7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted
manifest sha verified, `package-deployed.txt`). Not published here; no registry
entry or PR touched.

Changelog (0.2.37, for the registry record):

> **0.2.37 - the controller screen's channel switch.** The reduced controller screen's channel
> slots now carry upstream's enable toggle as well as its type button: a left click still cycles
> the channel's kind, and a right click flips the channel's own on/off switch (the same
> `ChannelInfo.enabled` the `/xnet channel … enabled` command edits). Proven hosted: a right
> click on channel 0's slot disabled it (readout `, disabled`, enabled count 0), 100 ticks moved
> nothing, a second right click re-enabled it and stone moved again, and
> `SELFTEST=screentoggle` inverted the disabled readback to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the controller screen's distribution-mode switch (`ChannelMode.PRIORITY`/`ROUNDROBIN`): the mode is set only by `/xnet mode <pos> <channel> <mode>` today, and the screen's one slot has only the left (kind) and right (enabled) buttons used; upstream's channel editor offers the mode in its settings panel (`ItemChannelSettings.createGui`).
- **Exact gap line:** `## Slice boundary and gaps` item 3 (the controller edit panels), next to the closed `enabled` row.
- **Why it fits the tier:** `machines` - one saved enum per channel on the controller's block entity and one more click mode (shift-click, `MenuClickedEvent.mode`) on the existing slot; no new block, menu or capability.
- **Gate first:** how `mode` is saved and read (`Channel::with_mode`, `channel_data`/`read_controller`) and whether a shift-click reaches `menu_clicked` as `mode=1` with `button=0` in the server-built menu (ctl `click-slot SLOT shift`).
- **In-game assertion that proves it:** on the A fixture with two inserters, shift-click channel 0's slot and `/xnet info 1 100 1` reads `channel 0 item, 2 connector(s), roundrobin`; both sink chests then gain stone in the same window; a second shift-click reads `priority` again and fills the first sink only; `SELFTEST=screenmode` inverts the first readback keeping its `EXIT:1`.

## Screenmode - the controller screen's distribution-mode switch (0.2.38)

*Gap line closed*, from the `## Screentoggle` coverage row and `## Slice boundary and gaps` item 3:

> the channel editor's other widgets (type filter, name field, copy/paste) | `not ported` (gap 3: reduced menu; `/xnet channel …` commands stand in)

The controller screen's one slot per channel now carries a third upstream channel-editor widget: a shift click (`MenuClickedEvent.mode` 1, vanilla's `ClickType.QUICK_MOVE`, with button 0) flips the channel's distribution mode (`ChannelMode.PRIORITY`/`ROUNDROBIN`), the same saved field `/xnet mode` edits, so the mode is no longer command-only. Evidence: hosted run **50620904803** (default e2e PASS + `EXIT:0`, inverted `SELFTEST=screenmode` `EXIT:1`; ladder **128 tests**, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at `ports/_shared/evidence/github-actions-probes/xnet/run-50620904803/`. The RED is run **50619351821** (12 errors: `E0061` x8 for the two-argument call, `E0425` x3 for the missing `toggled_mode`, `E0599` for the missing `ScreenClick::ToggleMode`, ladder `EXIT:101`, e2e skipped by `needs: ladder`); an earlier run **50618892873** stopped at `fmt --check` and its exact diff was applied before the re-run.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`); `dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it. Delivered package at the gate: **0.2.37**, 201,748 B, sha256 `f6a439f5…422e`. Registry re-checked with `gh`: `mods/xnet.toml` on `main` heads at **0.2.37** and there is **no open `submit/xnet-*` PR**, so **0.2.38 is unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`; `ChannelMode.class` (3,367 B), `ChannelInfo.class` (11,007 B), `GuiController.class` (36,419 B) and `ItemChannelSettings.class` (26,088 B) present.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the mode widget | the item channel editor's settings panel draws the distribution mode (`ItemChannelSettings.createGui`) | a shift click on the channel's screen slot (`screen_click(0, 1)`) |
| where the click lands | `TileEntityController.updateChannel` saves the changed channel setting | `on_menu_clicked` applies `toggled_mode` through `edit_channel`, the same save path the command uses |
| what a click carries | the widget is a button, not a slot | `MenuClickedEvent { slot, button, mode }`: mode 1 is `ClickType.QUICK_MOVE`; `(mode 1, button 0)` is the mode switch, `(0,0)` the kind cycle, `(0,1)` the enabled toggle, every other pair changes nothing (`screen_click`) |
| an unused channel | the editor panel exists only for a typed channel (`ChannelClientInfo != null`) | `toggled_mode` answers `None` for a `none` channel, so its slot click does nothing |

Pin surface: the existing block-entity compound, menu and command surface - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.37: **126 passed**. Two tests were written first against the 0.2.37 sources:

- `a_shift_click_toggles_the_channel_mode`
- `a_screen_mode_toggle_flips_the_mode_and_keeps_the_channel`

(the existing `a_left_click_cycles_and_a_right_click_toggles_the_channel` moved to the two-argument call).

RED: run **50619351821** - `fmt EXIT:0`, `cargo test EXIT:101` with `E0061` x8 / `E0425` x3 (`toggled_mode`) / `E0599` (`ToggleMode`), e2e skipped by `needs: ladder`. Run 50618892873 preceded it and stopped at `fmt --check` (two wrapped assertion lines); the log's diff was applied verbatim (no local toolchain) and the branch re-run.

GREEN: run **50620904803** - **128 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.38 (native-mod, format native-1/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

### In game (phase BB, quoted from run 50620904803 `e2e-human.log`, EXIT:0)

```
  channel after the shift click: XNet controller at 1,100,1: channel 0 item, 3 connector(s), roundrobin, named Intake
  round robin window: east +10, south +9
  channel after the second shift click: XNet controller at 1,100,1: channel 0 item, 3 connector(s), priority, named Intake
  priority window: east +0, south +19
```

The A fixture (controller 1,100,1; channel 0 item, west extract / east insert) plus a second inserter (connector 3,100,1 serving chest 3,100,2 through its south side). The first shift click flips priority -> roundrobin: both inserters take a share in one 200-tick window (east 10, south 9). The second flips it back: the plan's first destination at equal priority (south, by block position) takes all 19 and east takes none. Counterfactual in the same run's inverted leg (`SELFTEST=screenmode` demands the roundrobin readback and fails because it is there):

```
FAIL: SELFTEST: after the shift click the channel readback is 'XNet controller at 1,100,1: channel 0 item, 3 connector(s), roundrobin, named Intake', so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 8 frame(s), sha256 cedee7b450ee5618f0bce0b46243d43cf8f48cb658dfa1be23e523a071b4a3e2, 8ccd4c8f9297e9889f12d2edd2dc90960e73ea64264d5df60d76ea1f23d50749, 9976cb379603fe2a089d0b3fe858b322a52effec48da83c6c11545aca28167b9, 7c09ed42c199eb6a81bf70cc0a07adf5c56e4084ceb434a72cf3e92e14e67418, 4a24f4c76c814a38f9658bd915821abc94c6b2b836001a9ffd5b1c16bd2e74e1, b4c7f3109adcb734f2a11d9a2628c00e83fa3819ff71bea4daa62a293cf83acc, 564ab1cb68674d8eb3566f871e1dbfa15f1457cfd44187a763751e14cc7669e2, a78824334ce01bb710261ec38bc2852d4ef2f97add51101ccba2431df7afef56 (xnet-screenmode: the open controller menu shows the connector item in slot 0 of channel 0's row while the chat behind it reads `channel 0 item, 3 connector(s), roundrobin, named Intake`, agreeing with the parsed readback and the three entry lines; the other frames are the run's earlier phases: connector screen six dyes, error false/true controller face, facing south/east, screens, screentoggle disabled line), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage for the screen mode

| Family in the jar | State |
|---|---|
| the controller screen's mode widget (`ChannelMode` in the channel editor) | `tested` (BB: shift click reads roundrobin and feeds both sinks; a second shift click reads priority and fills one; unit: the click rule and the toggle keeping kind/name/entries/enabled) |
| the client sync (`ChannelClientInfo` mode, `GuiController`) | `not ported` (no client half in the port; the server-built menu is the whole screen) |
| the channel editor's other widgets (type filter, name field, copy/paste, filter slots) | `not ported` (gap 3: reduced menu; `/xnet channel …` commands stand in) |

### Upstream defects fixed

**None found in this slice.** The mode is `ChannelInfo.channelMode` on the codec's own field; nothing contradicted it.

### Limits this slice adds

- The mode switch is a shift click on the same slot; a full widget GUI (separate buttons, tooltips) stays gap 3.
- An unused (`none`) channel's slot has no mode switch, as upstream has no editor for it.
- The priority window's winner is the plan's first destination by block position, not by entry order; the e2e asserts one sink only rather than which one.

### Ladder (0.2.38), hosted

| Step | Result |
|---|---|
| runtime RED | `E0061` x8 / `E0425` x3 / `E0599`, `EXIT:101` - run 50619351821 |
| runtime GREEN | **128 passed**, `EXIT:0` - run 50620904803 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 202,382 B - `package-manifest.txt` |
| check | `xnet 0.2.38 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50620904803) |
| selftest (screenmode) | FAIL naming the roundrobin readback, `EXIT:1` - `e2e-selftest.log` (run 50620904803) |

**Package.** `ports/xnet/xnet.hmod` **0.2.38**, **202,382 B**, sha256 `a63c472714835505b9ad15b3aebbe17310dd97f2e5d89250a1f41fb247cede7b`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.38, for the registry record):

> **0.2.38 - the controller screen's distribution-mode switch.** The reduced controller screen's
> channel slot now carries upstream's distribution-mode button as a shift click: it flips the
> channel between `priority` and `roundrobin` (the same `ChannelMode` `/xnet mode` edits, with the
> round-robin offset reset). Proven hosted: with a second inserter on the A fixture, a shift click
> read `roundrobin` and both sinks gained stone in one window (east 10, south 9); a second shift
> click read `priority` and one sink took all 19 while the other took none; `SELFTEST=screenmode`
> inverted the roundrobin readback to `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the controller screen's filter ghost slots (the item channel editor's filter grid, upstream's `ItemChannelSettings.createGui`), the next widget on the reduced menu after `enabled` and the mode switch.
- **Exact gap line:** `## Slice boundary and gaps` item 3 (the full widget screens: "filter slots") and the Screenmode coverage row's `not ported` "the channel editor's other widgets (… filter slots)".
- **Why it fits the tier:** `machines` - the menu grows a few slots backed by the channel's saved filter list, with clicks writing the same `ItemSettings` filter list `/xnet filter` edits; no new block, capability or block entity field.
- **Gate first:** how `ItemSettings` saves and reads its filter list (`save`/`load`, `filters()`), how `menu_set_items`/`slot_backing` map a native slot index, and whether a click on a native slot with a carried stack reaches `menu_clicked` as `(mode 0, button 0)` with the carried item readable through the host.
- **In-game assertion that proves it:** on the A fixture, give dirt, open the controller screen, click channel 0's filter slot with dirt carried, and `/xnet info 1 100 1` reads `filter minecraft:dirt`; then 100 ticks move no stone to the east chest while the source keeps it; right-click the same slot clears it and stone moves again; `SELFTEST=screenfilter` inverts the blocked window keeping its `EXIT:1`.

## Screenfilter - the controller screen's filter ghost slots (0.2.39)

*Gap line closed*, from the `## Screenmode` coverage row and `## Slice boundary and gaps` item 3:

> the channel editor's other widgets (type filter, name field, copy/paste, filter slots) | `not ported` (gap 3: reduced menu; `/xnet channel …` commands stand in)

The controller screen's menu now carries the item connector editor's filter ghost slots: a second row with one filter slot per channel, showing the first filter entry of the channel's item connector sides. A left click with an item on the cursor or in the main hand writes that item on every item side of the channel; a left click without one, or a right click, empties them - the same saved `ItemSettings` filter list `/xnet filter` edits. Evidence: hosted run **50644933760** (default e2e PASS + `EXIT:0`, inverted `SELFTEST=screenfilter` `EXIT:1` in run **50653525487**; ladder **132 tests**, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at `ports/_shared/evidence/github-actions-probes/xnet/run-50644933760/`. The RED is run **50628933759** (16 errors: `E0425` for the missing `screen_filter_slot`/`filter_click`, `E0433` for `FilterClick`, `E0599` for `filter_slot_item`/`with_filtered`, ladder `EXIT:101`, e2e skipped by `needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`); `dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it. Delivered package at the gate: **0.2.38**, 202,382 B, sha256 `a63c4727…7b`. Registry re-checked with `gh`: `mods/xnet.toml` on `main` heads at **0.2.38** and there is **no open `submit/xnet-*` PR**, so **0.2.39 is unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`; `ItemConnectorSettings.class` (26,967 B), `ItemChannelSettings.class` (26,088 B), `GuiController.class` (36,419 B) and `ChannelInfo.class` (11,007 B) present. Upstream clone `ports/_shared/upstream/xnet` at `559b1d9` (version `1.21-7.0.7`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the filter grid | `FILTER_SIZE = 18` ghost slots on the item connector side (`ItemConnectorSettings.java:46`), drawn by `createGui` (`:207-212`) | the menu's second row: one filter slot per channel (menu slot 9+channel), the first entry of the channel's item sides shown |
| what a click carries | the ghost slot takes the carried stack; `update` stores it in `filters` (`:330`) and `save` writes the non-empty ones (`:352-353`) | `MenuClickedEvent { slot, button, mode }` plus `MenuRef::carried`, or the held item when the cursor is empty: a left click adds it, a left click without one or a right click clears (`filter_click`) |
| where the click lands | `ItemConnectorSettings` is the connector side's settings object | `on_menu_clicked` applies `with_filtered` through `edit_channel`, the same save path `/xnet filter` uses |
| matching | `getMatcher:223-248`: an empty list matches everything, else the list decides and `blacklist` inverts it | unchanged `ItemSettings::matches` over each side's list |
| an unused channel | no connector editor, so no filter grid | `with_filtered` keeps a channel with no item sides unchanged; the slot stays empty |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or block; the `machines` tier shape holds. A click on a native menu slot moves nothing (`native_menus.rs`: the click is queued for the mods and the menu and cursor are resent), so the ghost slot never stores a real stack.

### Red -> green

Baseline 0.2.38: **128 passed**. Three tests were written first against the 0.2.38 sources:

- `filter_ghost_slots_follow_the_channel_row`
- `a_filter_click_adds_the_carried_item_and_clears_without_one`
- `a_channel_filter_slot_writes_every_entry_and_shows_the_first_item`

RED: run **50628933759** - `fmt EXIT:0`, `cargo test EXIT:101` with 16 errors (`E0425` x9, `E0433` x3, `E0599` x2 and the rest in the same families), e2e skipped by `needs: ladder`.

GREEN: run **50644933760** - **132 passed**, `EXIT:0` (one test, `the_held_item_is_the_selected_hotbar_stack`, was added in green after the carried route was measured dead); fmt and clippy `-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.39 (native-mod, format native-1/7ec3f5b…/e59da90…, for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

The attempts between RED and GREEN, kept as the record (each fixed from its own log, never by a local toolchain): 50629865627 stopped at `fmt --check` (the import list); 50631383669 was the first in-game attempt and measured that a carried stack cannot reach the menu (closing the inventory returns it, `carried after the pickup: none`), so the gesture became the held item; 50636526854 stopped at `fmt --check` (one `assert_eq!`); 50638699295 failed to compile (`player_selected_slot`/`player_inventory_slots` live on the `PlayerRef` handle, not the host); 50640221050 reached the in-game leg and failed only the harness's single-sink count (priority mode filled the south inserter, as BB had measured).

### In game (phase BC, quoted from run 50644933760 `e2e-human.log`, EXIT:0)

```
  filter slot after the click: minecraft:dirt
  filtered window: destination +0, source +0
  filter slot after the right click: none
  cleared: destinations +5 (expected at least 4)
```

and the readback the click produced (three item sides):

```
  XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter minecraft:dirt, single
  XNet controller at 1,100,1: channel 0 4,100,0 east insert, 1 item every 10 ticks, priority 0, filter minecraft:dirt, single
  XNet controller at 1,100,1: channel 0 3,100,1 south insert, 1 item every 10 ticks, priority 0, filter minecraft:dirt, single
```

Counterfactual (run 50653525487, `SELFTEST=screenfilter`, `e2e-selftest.log`):

```
FAIL: SELFTEST: the filtered channel moved 0 stone over the window, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 a25cf62c2ee75d57dbb7ec4a139428eb4b81ea5cdf1add19e75b1e9dd1a0eb7a, fdf4e4612fee159e66da28b3349fe4e6da89af6dc4ff94aa35a64d5387238b3c (xnet-screenfilter in runs 50644933760 and 50653525487: the open two-row "XNet Controller" menu shows the connector item in channel 0's slot and dirt in its filter ghost slot below, the chat behind reads `filter minecraft:dirt`, agreeing with the parsed slot list and readback; the other frames are the run's earlier phases), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Coverage for the screen filter

| Family in the jar | State |
|---|---|
| the item connector's filter ghost grid (`FILTER_SIZE` 18, `createGui:207-212`) | `tested` (BC: a held item fills channel 0's filter (parsed slot + readback on three sides), the filtered channel moves nothing and keeps the source, a right click clears it and the channel moves again; unit: the click rule, the slot mapping and the per-channel write/read) |
| the client sync (`GuiController`, the ghost slot's stack) | `not ported` (no client half in the port; the server-built menu is the whole screen) |
| the channel editor's other widgets (type filter, name field, copy/paste) | `not ported` (gap 3: reduced menu; `/xnet channel …` commands stand in) |

### Upstream defects fixed

**None found in this slice.** The filter is `ItemConnectorSettings.filters`, written by the ghost slots' `update` and read by `getMatcher`; nothing contradicted it.

### Limits this slice adds

- One filter slot per channel, not upstream's 18 per connector side: the slot shows the first entry and writes every item side of the channel; per-side differences stay command-only (`/xnet filter`).
- The click's source is the carried stack or, when the cursor is empty, the item in the main hand: a carried stack cannot be brought into this menu because closing the inventory returns it to the inventory (measured).
- The slot shows one item even when the filter list holds several (the first one).

### Ladder (0.2.39), hosted

| Step | Result |
|---|---|
| runtime RED | 16 compile errors, `EXIT:101` - run 50628933759 |
| runtime GREEN | **132 passed**, `EXIT:0` - run 50644933760 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 204,900 B - `package-manifest.txt` |
| check | `xnet 0.2.39 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50644933760) |
| selftest (screenfilter) | FAIL naming the blocked window, `EXIT:1` - `e2e-selftest.log` (run 50653525487) |

**Package.** `ports/xnet/xnet.hmod` **0.2.39**, **204,900 B**, sha256 `4f80c0eb0d2c0b0506a0ff842ac12e97630782ac0b11c71728b877425a9386c9`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.39, for the registry record):

> **0.2.39 - the controller screen's filter ghost slots.** The reduced controller screen's second
> row now carries one filter ghost slot per channel, the item channel editor's filter grid
> reduced to one slot: a click with an item on the cursor or in the main hand writes it on every
> item side of the channel, a click without one (or a right click) empties them - the same saved
> filter list `/xnet filter` edits. Proven hosted: with dirt held, channel 0's slot read
> `minecraft:dirt` and the readback showed it on all three connector sides, the filtered channel
> moved no stone and kept its source over 100 ticks, a right click cleared it and the channel
> moved again (destinations +5).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Screenpaste - the controller screen's channel copy/paste (0.2.40)

*Gap line closed*, from the Screenfilter coverage row and `## Slice boundary and gaps` item 3:

> the channel editor's other widgets (type filter, name field, copy/paste) | `not ported` (gap 3: reduced menu; `/xnet channel …` commands stand in)

The controller screen's channel slot now carries the channel editor's copy and paste on the shift-right click (mode 1, button 1, a gesture no earlier slice used): a used channel is copied into a session clipboard, and an unused channel takes a paste of it - the whole saved channel (kind, name, mode and every connector side) written over it, starting disabled as upstream's `pasteChannel` sets it. Evidence: hosted run **50681800814** (default e2e PASS + `EXIT:0`, generic inverted `SELFTEST` `EXIT:1` in the same run; the family counterfactual `SELFTEST=screenpaste` `EXIT:1` in run **50687862642**; ladder **134 tests**, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at `ports/_shared/evidence/github-actions-probes/xnet/run-50681800814/` and `run-50687862642/`. The RED is run **50659859619** (9 errors: `E0599` for the missing `ScreenClick::Clipboard`, `E0425` for `clipboard_action`/`pasted_channel`, `E0433` for `ClipboardAction`, ladder `EXIT:101`, e2e skipped by `needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`); `dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it. Delivered package at the gate: **0.2.39**, 204,900 B, sha256 `4f80c0eb…c9`. Registry re-checked with `gh`: `mods/xnet.toml` on `main` heads at **0.2.39** and there is **no open `submit/xnet-*` PR**, so **0.2.40 is unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`; `GuiController.class` (36,419 B), `ChannelInfo.class` (11,007 B) and `TileEntityController.class` (59,450 B) present. Upstream clone `ports/_shared/upstream/xnet` at **`559b1d9`** (version `1.21-7.0.7`, branch `1.21_neo`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the copy button | the channel editor draws it on a **used** channel (`GuiController.refreshChannelEditor:371-374`), `copyChannel:442-447` sends `CMD_COPYCHANNEL` with the channel index | a shift-right click on a used channel saves it (`ClipboardAction::Copy`); the gesture carries it in the reduced menu |
| the paste button | drawn on an **unused** channel (`:389-391`), `pasteChannel:502-527` parses the clip and sends `CMD_PASTECHANNEL` | a shift-right click on an unused channel pastes when something is saved |
| what a paste writes | `TileEntityController.pasteChannel:886-900`: a fresh `ChannelInfo` of the clip's type, its name and settings read from the clip, then **`chan.setEnabled(false)`**, then `data.setChannel(channel, chan)` | `pasted_channel`: the saved `Channel` clone with `enabled = false` - kind, name, mode, entries of every kind - saved through the same `edit_channel` path `/xnet channel` uses |
| where the click lands | a server command from the client GUI (`CMD_COPYCHANNEL`/`CMD_PASTECHANNEL`, `:1023-1027`) | `on_menu_clicked` on the channel slot: `screen_click(1, 1)` = `ScreenClick::Clipboard` |
| the clip's storage | the system clipboard (JSON), so it survives everything | session state on `Controllers` (`channel_clipboard`), like the round-robin offsets: not saved across a relaunch |
| an unused channel with nothing saved | no paste button is drawn | `clipboard_action(None, false)` = `None`: the click changes nothing |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.39: **132 passed**. Two tests were written first against the 0.2.39 sources, and the shift-click test was tightened (`screen_click(1, 1)` is now `Clipboard`, not `None`):

- `a_used_channel_copies_and_an_unused_one_pastes`
- `a_paste_writes_the_saved_channel_and_starts_it_disabled`

RED: run **50659859619** - `fmt EXIT:0`, `cargo test EXIT:101` with 9 errors (`E0599` x1, `E0425` x4, `E0433` x4), e2e skipped by `needs: ladder`.

GREEN: run **50681800814** - **134 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.40 (native-mod, format native-1/7ec3f5b46c…/e59da90…, for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

The attempts between RED and GREEN, kept as the record (each fixed from its own log, never by a local toolchain): 50664192902 stopped at `fmt --check` (the import list); 50666959764 measured a harness bug (channel 0's entry lines duplicated: two `ctl messages` reads saw different 12-line windows) and 50670377758 died silently under `set -e` in the same pipeline; 50674032747 measured that `ctl messages` is **newest first**, so the snapshot kept nothing (fixed: stop at the newest info block's network line, 30-line window, every read guarded); 50677254094 measured the AW phase's baseline race (source 10 -> 9 with destination +0 and operations/buffer unchanged: one operation slipped between the source and destination counts while the channel was still enabled), fixed by taking AW's baseline after the disable.

### In game (phase BD, quoted from run 50681800814 `e2e-human.log`, EXIT:0)

```
  channel 1 slot after the paste: xnet:connector_blue
  info snapshot: 9 line(s) for the controller
  channel 1 summary: XNet controller at 1,100,1: channel 1 item, 3 connector(s), priority, disabled, named Intake
  channel 0 entry lines: 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single
  channel 1 entry lines: 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single
  (both sets: west extract / south insert / east insert, sorted equal)
```

Counterfactual (run 50687862642, `SELFTEST=screenpaste`, `e2e-selftest.log`):

```
FAIL: SELFTEST: channel 1 pasted channel 0's connector lines exactly ('1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single
4,100,0 east insert, 1 item every 10 ticks, priority 0, filter all, single'), so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 251debd29ee08e45afd2f6d174a34435504277872dac1abf84610070cd03c244, f1e8398fd018cbe8cccc7f4cdbc5c38f458930482fc3785eb125ea2423242e2c (xnet-screenpaste in runs 50681800814 and 50687862642: the open two-row "XNet Controller" menu shows channel 1 carrying the same connector icon as channel 0 after the paste, its filter row empty, and the chat behind reads `channel 1 item ... priority, disabled, named Intake`, agreeing with the parsed slot list and readback), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; red dispatched with GHSLICE_ADMISSION_BYPASS=1 at queue-backlog-bypassed, the green runs admitted normally); single backend: no other backend tried

### Coverage for copy/paste

| Family in the jar | State |
|---|---|
| the channel editor's copy and paste buttons (`GuiController:371-391`) | `tested` (BD: copy a used channel, paste onto an unused one, the menu slot and `/xnet info` read back the same kind, mode, name and three connector lines, disabled; unit: the gesture rule and the paste semantics) |
| the connector-level copy/paste and the paste's connector re-matching (`calculateMatchingScore`, `pasteConnector`, the "Not everything could be pasted!" warning) | `not ported` (gap 3: the reduced menu has no connector editor; the paste writes the whole channel instead of matching each clip connector to a world block) |
| the system clipboard as the clip's storage | `not ported` (session state instead: no clipboard surface in the pin; the clip is lost on relaunch, as the round-robin offsets are) |

### Upstream defects fixed

**None found in this slice.** The copy writes and the paste reads the same JSON shape (`TAG_TYPE`, `JSON_NAME`, `TAG_CHANNEL`, `JSON_CONNECTORS`), and `setEnabled(false)` is deliberate, not a defect.

### Limits this slice adds

- The paste writes the whole saved channel; upstream re-matches each clip connector against the local network by score and can drop ones it cannot place (it warns "Not everything could be pasted!"). Here every entry of the clip lands on the pasted channel.
- The clip is session state, not the system clipboard: it does not survive a relaunch.
- One gesture for both actions (shift-right): upstream has two buttons, and the copy overwrites the clip.

### Ladder (0.2.40), hosted

| Step | Result |
|---|---|
| runtime RED | 9 compile errors, `EXIT:101` - run 50659859619 |
| runtime GREEN | **134 passed**, `EXIT:0` - run 50681800814 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 206,494 B - `package-manifest.txt` |
| check | `xnet 0.2.40 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50681800814) |
| selftest (generic) | inverted leg FAIL, `EXIT:1` - `e2e-selftest.log` (run 50681800814) |
| selftest (screenpaste) | FAIL naming the pasted lines, `EXIT:1` - `e2e-selftest.log` (run 50687862642) |

**Package.** `ports/xnet/xnet.hmod` **0.2.40**, **206,494 B**, sha256 `f3f114ba099a9a17960ebb9583437a8b5fad5488919b12c74cdc6afcf9a3e7a0`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.40, for the registry record):

> **0.2.40 - the controller screen's channel copy/paste.** A shift-right click on a channel slot now
> copies that channel, and a shift-right click on an unused channel pastes the copy over it: kind,
> name, mode and every connector side, starting disabled the way upstream's paste does. Proven
> hosted: channel 1 read back as an item channel with channel 0's three connector lines, its menu
> slot showing the same connector icon, and the `SELFTEST=screenpaste` leg inverted the readback
> with `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the controller screen's channel remove button (upstream `GuiController.refreshChannelEditor`'s `remove` button, the "x" beside the channel editor): set one channel back to `none`, dropping its entries.
- **Exact gap line:** `## Slice boundary and gaps` item 3 (the full widget screens: "controller edit panels") and this section's coverage row `not ported` "the connector-level copy/paste ... (the reduced menu has no connector editor)".
- **Why it fits the tier:** `machines` - one more click gesture on the existing slot and the existing save path; no new block, menu or capability.
- **Gate first:** what upstream's `removeChannel` does to the channel's connectors (`TileEntityController`'s remove handler) and which unused gesture carries it (shift-left is `ScreenClick::ToggleMode` today only for button 0 mode 1 - the remove would need e.g. the middle click, mode 0 button 2, which `screen_click` answers `None` for now).
- **In-game assertion that proves it:** on the A fixture with channel 0 item and three sides, middle-click channel 0's slot, and `/xnet info 1 100 1` no longer lists channel 0's connector lines (the channel reads `none`, 0 enabled channels), the destination stops receiving stone over 100 ticks, and `SELFTEST=screenremove` inverts the readback keeping its `EXIT:1`.

## Screenremove - the controller screen's channel remove button (0.2.41)

*Gap line closed*, from `## Slice boundary and gaps` item 3:

> **The full widget screens** (controller edit panels, filter slots, copy/paste, connector name field).

The controller screen's channel slot now carries the channel editor's remove on the **middle click** (button 2, mode 3 - a slot middle press is the creative pick-block, so that is the pair the game sends, not `PICKUP`): the channel is written back as `none`, its connector sides go with it, and the readback stops listing it. Evidence: hosted run **50731747511** (default e2e PASS + `EXIT:0`, generic inverted `SELFTEST` `EXIT:1` in the same run; the family counterfactual `SELFTEST=screenremove` `EXIT:1` in run **50740683682**; ladder **135 tests**, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at `ports/_shared/evidence/github-actions-probes/xnet/run-50731747511/` and `run-50740683682/`. The RED is run **50713183089** (3 errors: `E0599` for the missing `ScreenClick::Remove`, `E0425` twice for `removed_channel`, ladder `EXIT:101`, e2e skipped by `needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`); `dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it. Delivered package at the gate: **0.2.40**, 206,494 B, sha256 `f3f114ba…3e7a0`. Registry re-checked with `gh`: `mods/xnet.toml` on `main` heads at **0.2.39**, and one open PR **#3461** (`Update xnet 0.2.40`, branch `submit/xnet-0.2.40`), so **0.2.41 is unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`, 520 entries; `GuiController.class` (36,419 B), `ChannelInfo.class` (11,007 B) and `TileEntityController.class` (59,450 B) present. Upstream clone `ports/_shared/upstream/xnet` at **`559b1d9`** (version `1.21-7.0.7`, branch `1.21_neo`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the remove button | the channel editor draws the "x" only for a used channel (`GuiController.refreshChannelEditor:364-368`); its event `removeChannel:288-300` shows a confirm message and then sends `CMD_REMOVECHANNEL` with the channel index | a middle click on a used channel removes it; the reduced menu has no confirm dialog (see limits) |
| what it writes | `TileEntityController.removeChannel:581-587`: `setChannel(channel, ChannelInfo.EMPTY)`, then `cachedConnectors[channel] = null` | `removed_channel`: `Channel::new(None)` - kind, entries, name and mode dropped - saved through the same `edit_channel` path `/xnet channel … none` uses; the connector list is rebuilt every pass, so there is no cache to clear |
| which gesture | a GUI button, not a slot click | the middle click, the one gesture no earlier slice used; it arrives as `CLONE` (mode 3): `container_screen::press` answers `Input::Clone` with infinite materials and `None` without them (the pick-block) |
| an unused channel | no remove button is drawn | `removed_channel` on a `none` channel is `None`: the click changes nothing |
| the entries it drops | the whole `ChannelInfo` is replaced | the saved channel keys are **merged** into the block entity, so `controller_data` now writes the entries key on every channel (`""` when it has none): before, a removed channel kept its old entries string in the NBT and cycling it back to `item` resurrected its connector sides (proved in game, phase BE) |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.40: **134 passed**. The click-mapping test was tightened (`screen_click(2, 3)` is now `Remove`, and `screen_click(2, 0)` stays `None`: a middle click is `CLONE`) and one test was added:

- `a_screen_remove_returns_a_used_channel_to_none`

RED: run **50713183089** - `fmt EXIT:0`, `cargo test EXIT:101` with 3 errors (`E0599` x1, `E0425` x2), e2e skipped by `needs: ladder`.

GREEN: run **50731747511** - **135 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.41 (native-mod, format native-1/7ec3f5b46c…/e59da90…, for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

The attempts between RED and GREEN, kept as the record (each fixed from its own log, never by a local toolchain): 50714773527 was cancelled before it ran when the gate measurement corrected the gesture from the brief's assumed `(mode 0, button 2)` to the pin's `CLONE` (`(mode 3, button 2)`); 50716301940 stopped at `fmt --check` (two lines rustfmt re-wrapped: a call whose argument list is over its 60-column width, `data.insert(...)` and one `assert!`); 50717484097 was ladder-green and e2e-red because the readback snapshot's `awk` stopped *before* the network line, so the enabled-count assertion read an empty line (the readback itself already said `0 channel(s) enabled`); 50725774409 was ladder-green and e2e-red on an unrelated antenna placement in phase P (`cannot place xnet:antenna`), which passed on the next run - a timing flake, and the harness now prints the ctl reply on such a failure.

### In game (phase BE, quoted from run 50731747511 `e2e-human.log`, EXIT:0)

```
== BE: the controller screen's channel remove button (screenremove) ==
  controller after the middle click: XNet controller at 1,100,1: network 1,100,0 2,100,0 3,100,0 3,100,1 4,100,0, colour blue, 0 channel(s) enabled, color mask none
  channel 0 lines after the remove: none
  removed over 100 ticks: destination +0, source 4 -> 4
  XNet controller at 1,100,1: channel 0 item, 0 connector(s), priority
```

The last line is the channel re-typed to `item` with a left click after the remove: it starts with no connector sides, so the removed channel's entries were dropped from the save, not merely hidden by the `none` kind.

Counterfactual (run 50740683682, `SELFTEST=screenremove`, `e2e-selftest.log`):

```
FAIL: SELFTEST: channel 0 lists no connector lines after the middle click, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 ef6c1138733e9d4d6c1fd45aa64871b254825ef4331a79a9ff456b1ef60e2e11, 0ad16f495a2ff0929347dd0054fc4118cea2e696fc6f825674ff9a28cef2d435 (xnet-screenremove in runs 50731747511 and 50740683682: the open two-row "XNet Controller" menu shows channel 0's slot empty after the middle click while channel 1 keeps its connector icon and the filter row is empty, and the chat behind lists only channel 1's lines, agreeing with the parsed readback), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; dispatches used GHSLICE_ADMISSION_BYPASS=1 at queue-backlog-bypassed, the green runs were push-triggered on the prepared branch); single backend: no other backend tried

### Coverage for the remove button

| Family in the jar | State |
|---|---|
| the channel editor's remove button (`GuiController:364-368`) and its handler (`removeChannel:288-300`) | `tested` (BE: a middle click on a used channel makes it read `none` with 0 enabled channels, the destination takes +0 over 100 ticks, and the channel re-typed to item reads 0 connector(s); unit: the gesture rule and the removal semantics) |
| the confirm dialog before the removal (`MESSAGE_CONFIRM_REMOVE_CHANNEL`) | `not ported` (the reduced menu has no dialog; the removal is immediate - see limits) |
| `cachedConnectors[channel] = null` | `not ported` as none needed (the port rebuilds the connector list every pass) |

### Upstream defects fixed

**None found in this slice.** The entries-key leftover was a defect of the port's merged save, not of upstream (which replaces the whole `ChannelInfo`): fixed here because "dropping its entries" is only true with it, and proved in game by the re-typed readback.

### Limits this slice adds

- The middle click is the creative pick-block, and the pin's `container_screen::press` sends no click for a middle press without infinite materials, so the remove gesture is **creative-only** (upstream's button works in any game mode).
- No confirmation: upstream asks `MESSAGE_CONFIRM_REMOVE_CHANNEL` before sending the removal; the reduced menu removes at once.
- The screen path keeps the per-entry extract-mode cursors on a kind change, where `/xnet channel … none` clears them (pre-existing since `## Extractmode`; not changed here).
- The round-robin offset is reset with the removal; a copy of the channel in the clipboard stays (upstream's clipboard is independent of the channel too).

### Ladder (0.2.41), hosted

| Step | Result |
|---|---|
| runtime RED | 3 compile errors, `EXIT:101` - run 50713183089 |
| runtime GREEN | **135 passed**, `EXIT:0` - run 50731747511 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 207,307 B - `package-manifest.txt` |
| check | `xnet 0.2.41 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50731747511) |
| selftest (generic) | inverted leg FAIL "(selftest, must fail)", `EXIT:1` - `e2e-selftest.log` (run 50731747511) |
| selftest (screenremove) | FAIL naming the empty channel-0 readback, `EXIT:1` - `e2e-selftest.log` (run 50740683682) |

**Package.** `ports/xnet/xnet.hmod` **0.2.41**, **207,307 B**, sha256 `b0b95154a7e77345758e3f689885fb8466f8b65f71a032d1da3aaf3902205a2c`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.41, for the registry record):

> **0.2.41 - the controller screen's channel remove.** A middle click on a channel slot now sets that channel back to `none`, dropping its connector sides, name and mode; the readback stops listing it, nothing moves any more, and a channel cycled back to `item` starts empty instead of resurrecting its old sides. Proven hosted: after the click the controller read `0 channel(s) enabled` with no channel-0 lines, the destinations took +0 over 100 ticks, and the re-typed channel read `0 connector(s)`; the `SELFTEST=screenremove` leg inverted the readback with `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the controller screen's four indexed filter ghost slots (upstream's `FILTER_SLOTS` module slots, the FLT cards): a click with a carried item adds it to that slot's indexed filter, a right click clears it, and an item entry whose `filterindex` names that slot then matches only what the slot holds.
- **Exact gap line:** `## Slice boundary and gaps` item 3 (the full widget screens) and the `Indexed filter` coverage row: the four slots are settable by `/xnet indexfilter` but the screen has no slot for them.
- **Why it fits the tier:** `machines` - four more ghost slots on the existing menu and the existing save path; the indexed filter's matching already runs.
- **Gate first:** how upstream draws the four module slots (`GuiController`'s `FILTER_SLOTS` widgets) and what it does on a click with or without an item; the menu must grow to a third row (`open_menu` type 3, 27 slots) since 18 channels+filter slots + 4 more exceed the two-row menu.
- **In-game assertion that proves it:** on the A fixture with channel 0 item and stone in the source, set the first entry's `filterindex` to 1 and put stone in indexed slot 0 through the screen click, then `/xnet info` reads the entry's index and the destination fills; put dirt in slot 0 instead and the destination takes +0 over 100 ticks while the source keeps its stone, and `SELFTEST=screenindex` inverts the filled-slot readback keeping its `EXIT:1`.

## Screenindex - the controller screen's indexed filter ghost slots (0.2.42)

*Gap line closed*, from `## Slice boundary and gaps` item 3 and the `Indexed filter` coverage row:

> the four slots are settable by `/xnet indexfilter` but the screen has no slot for them

The controller screen now carries the four indexed filter slots on its **third row** (menu slots 18..21): a click with an item on the cursor or in the main hand adds it to that slot's indexed filter, a right click (or a click without an item) clears the slot, and an entry naming a slot matches only what it holds. The menu grew to three rows (27 slots, `open_menu` rows 3) because eight channels, eight filter slots and four indexed ones exceed two rows of nine. Evidence: hosted run **50759228483** (default e2e PASS + `EXIT:0`, generic inverted `SELFTEST` `EXIT:1` in the same run; the family counterfactual `SELFTEST=screenindex` `EXIT:1` in run **50773216772**; ladder **137 tests**, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at `ports/_shared/evidence/github-actions-probes/xnet/run-50759228483/` and `run-50773216772/`. The RED is run **50754485733** (16 errors: `E0425` for `MENU_ROWS`, `INDEX_SLOT_START`, `screen_index_slot` and `indexed_filter_after`, ladder `EXIT:101`, e2e skipped by `needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`); `dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it. Delivered package at the gate: **0.2.41**, 207,307 B, sha256 `b0b95154…5a2c`. Registry re-checked with `gh`: `mods/xnet.toml` on `main` heads at **0.2.39**, one open PR **#3461** (`Update xnet 0.2.40`, branch `submit/xnet-0.2.40`), and 0.2.41 is delivered locally with no PR, so **0.2.42 is unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`; `GuiController.class` (36,419 B), `ChannelInfo.class` (11,007 B) and `TileEntityController.class` (59,450 B) present. Upstream clone `ports/_shared/upstream/xnet` at **`559b1d9`** (version `1.21-7.0.7`, branch `1.21_neo`), deleted after the findings below were written.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the four module slots | `TileEntityController.CONTAINER_FACTORY` boxes `FILTER_SLOTS = 4` slots at 17,5 (`specific(s -> s.getItem() instanceof FilterModuleItem)`, `SLOT_FILTER = 0`) | the reduced menu's third row: four ghost slots at 18..21 |
| what a click does | a click with a `FilterModuleItem` inserts it (`itemValid`), a click without one takes it out; the slot holds the module item, not the filter itself | a click with the carried/held item adds its id to the slot's saved list; a right click clears it (the same rule as `/xnet indexfilter`) |
| what reads them | `getIndexedFilter(idx)` answers the module's filter cache (`filterCaches`, `clearFilterCache` on slot update; a false predicate for an empty or non-module slot); `ItemConnectorSettings.getIndexFilterMatcher` resolves the entry's `filterIndex` against it | `Controller::indexed_filter(slot)` read by the entry matcher through `indexed_filter_for` (running since 0.2.30); the screen writes the same `filter<slot>` block-entity keys the command does |
| the menu's size | the controller container is a full block UI | three rows of nine (`open_menu` 3): 8 channels + 8 filter slots + 4 indexed slots exceed two rows |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.41: **135 passed**. Two tests were written first against the 0.2.41 sources:

- `the_indexed_filter_row_is_the_menus_third_row`
- `an_indexed_filter_slot_takes_the_clicked_item_and_clears`

RED: run **50754485733** - `fmt EXIT:0`, `cargo test EXIT:101` with 16 `E0425` errors naming exactly the four missing symbols, e2e skipped by `needs: ladder`.

GREEN: run **50759228483** - **137 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package x2 byte-identical; check `xnet 0.2.42 (native-mod, format native-1/7ec3f5b46c…/e59da90…, for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

The attempt between RED and GREEN, kept as the record: 50755737838 stopped at `fmt --check` (the import list's item order and reflow), fixed from its own log, never by a local toolchain.

### In game (phase BF, quoted from run 50759228483 `e2e-human.log`, EXIT:0)

```
  indexed slot after the stone click: minecraft:stone
  XNet controller at 1,100,1: indexed filter 1: minecraft:stone
  XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, idx 1, single
  stone in slot 0: destination +10, source 16 -> 6
  indexed slot after the right click: none
  indexed slot after the dirt click: minecraft:dirt
  XNet controller at 1,100,1: indexed filter 1: minecraft:dirt
  dirt in slot 0: destination +0, source 6 -> 6
```

Counterfactual (run 50773216772, `SELFTEST=screenindex`, `e2e-selftest.log`):

```
FAIL: SELFTEST: the indexed slot reads minecraft:stone after the click, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 1 frame(s), sha256 1e08f31e598d823dd75327ccd9a6f85ec1f7adb0891e916e2dd9b25e3936cb15 (xnet-screenindex in runs 50759228483 and 50773216772 are byte-identical: the open three-row "XNet Controller" menu shows channel 0's connector icon in the first row, the filter row empty, and stone in the third row's first slot, the chat behind reading `indexed filter 1: minecraft:stone` and `idx 1`, agreeing with the parsed slot list and readback), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 printed by the dispatch attempt, which the admission gate then refused at circuit-open: queue-stalled run 50737459239; the runs themselves were push-triggered on the prepared branch, and the family counterfactual was a manual `gh workflow run … -f selftest_name=screenindex`); single backend: no other backend tried

### Coverage for the indexed filter screen slots

| Family in the jar | State |
|---|---|
| the controller's four filter-module slots (`FILTER_SLOTS`, `CONTAINER_FACTORY:116`) and `getIndexedFilter` (`:157-170`) | `tested` (BF: a click fills indexed slot 0 with the held stone, the readout names it, a right click clears it, a dirt click blocks the stone; unit: the slot mapping and the click rule) |
| `ItemConnectorSettings.getIndexFilterMatcher` reading them | `tested` (BF: index 1 + stone fills the destination, index 1 + dirt moves nothing and keeps the source; the matcher itself since 0.2.30) |
| `FilterModuleItem`'s own cached filter and its item validity | `not ported` (the slots are saved id lists; the module item is parent content not in this package - see the 0.2.30 limits) |
| the module's own GUI (edit the filter inside the module) | `not ported` (no client half; `/xnet indexfilter` and the ghost slots edit the same lists) |

### Upstream defects fixed

**None found in this slice.** `getIndexedFilter` and the module-slot container agree with each other; nothing contradicted them.

### Limits this slice adds

- A slot shows only its first entry, and one click adds one id: a multi-entry indexed filter is still edited by `/xnet indexfilter`.
- The click source is the carried stack or, when the cursor is empty, the main-hand item (a carried stack cannot reach this menu - measured in the 0.2.39 slice).
- Upstream stores module *items* in the slots; the port stores id lists, so a module's own tag/damage/component/blacklist modes stay unported.

### Ladder (0.2.42), hosted

| Step | Result |
|---|---|
| runtime RED | 16 `E0425` errors, `EXIT:101` - run 50754485733 |
| runtime GREEN | **137 passed**, `EXIT:0` - run 50759228483 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 208,699 B - `package-manifest.txt` |
| check | `xnet 0.2.42 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50759228483) |
| selftest (generic) | inverted leg FAIL "(selftest, must fail)", `EXIT:1` - `e2e-selftest.log` (run 50759228483) |
| selftest (screenindex) | FAIL naming the stone readback, `EXIT:1` - `e2e-selftest.log` (run 50773216772) |

**Package.** `ports/xnet/xnet.hmod` **0.2.42**, **208,699 B**, sha256 `11cd2e5750c84cfe0668dbbc1b4e6f76a2795865653ae86e6f9a9e2c3cefca66`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.42, for the registry record):

> **0.2.42 - the controller screen's indexed filter slots.** The controller screen now has a
> third row with the four indexed filter ghost slots: a click with an item writes it into that
> slot, a right click clears it, and a channel entry that names the slot matches only what it
> holds. Proven hosted: with entry index 1 and stone in slot 0 the destination took 10 stone
> from the source; with dirt in slot 0 it took nothing and the source kept its stone; the
> `SELFTEST=screenindex` leg inverted the slot readback with `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the item entry's indexed-filter selection from the controller screen: a shift click on a channel's filter ghost slot cycles that entry's `filterIndex` off -> 1 -> 2 -> 3 -> 4 (upstream's `filterIndex` field of the item connector editor), so the four indexed slots are usable without `/xnet filterindex`.
- **Exact gap line:** `## Slice boundary and gaps` item 3 (the full widget screens) and this section's coverage row `FilterModuleItem's own cached filter ... not ported` - the entry side that picks a slot is still command-only.
- **Why it fits the tier:** `machines` - one more gesture on an existing slot writing an existing saved field; no new block, menu or capability.
- **Gate first:** how upstream's item connector editor draws the `filterIndex` widget (`ItemConnectorSettings.createGui`) and what it writes on change.
- **In-game assertion that proves it:** on the A fixture with channel 0 item and stone in the source and stone in indexed slot 0 (the 0.2.42 click), shift-click channel 0's filter slot until `/xnet info` reads `idx 1`, then the destination fills; shift-click once more to `idx 2`, put dirt in indexed slot 1, and only dirt moves while the stone stays, and `SELFTEST=screenentryindex` inverts the readback keeping its `EXIT:1`.

## Screenentryindex - the entry's index cycle from the controller screen (0.2.43)

*Gap line closed*, from `## Slice boundary and gaps` item 3 (the full widget screens: "controller
edit panels, the connector editor's per-entry settings"): the entry side that names one of the
controller's four indexed filters was command-only (`/xnet filterindex`), the screen having no
widget for upstream's `filterIndex` choice.

The controller screen's filter ghost slot now also carries the item entry's `filterIndex` choice on
the **shift click** (the one gesture its add/clear rule left free): every item connector side of the
clicked channel advances its own Off/1/2/3/4 cycle - 4 wraps back to Off, and a saved value outside
the list starts over at the list's first choice, Off - the same saved field `/xnet filterindex`
writes, so the four indexed filter slots are usable without the command. Evidence: hosted run
**50818564142** (default e2e PASS + `EXIT:0`, generic inverted `SELFTEST` `EXIT:1` in the same run;
the family counterfactual `SELFTEST=screenentryindex` `EXIT:1` in run **50830364870**; ladder **139
tests**, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50818564142/` and `run-50830364870/`. The RED
is run **50798866321** (14 errors: 5 `E0425` for the missing `index_click`, 7 for
`next_filter_index`, 2 `E0599` for `with_cycled_filter_index`, ladder `EXIT:101`, e2e skipped by
`needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an
Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it.
Delivered package at the gate: **0.2.42**, 208,699 B, sha256 `11cd2e57…ca66`. Registry re-checked
with `gh`: `mods/xnet.toml` on `main` heads at **0.2.39**, one open PR **#3461** (`Update xnet
0.2.41`, branch `submit/xnet-0.2.40`), and the orchestrator recorded 0.2.42 as queued for
publication on it, so **0.2.43 is unused**. Jar re-derived: `ports/_shared/licence-cache/
xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`; `ItemConnectorSettings.class` (26,967 B),
`GuiController.class` (36,419 B) and `TileEntityController.class` (59,450 B) present. Upstream clone
`ports/_shared/upstream/xnet` at **`559b1d9`** (version `1.21-7.0.7`, branch `1.21_neo`) for the
widget, and `ports/_shared/upstream/mcjtylib` at 1.21_neo **`68c94f2`** for `ChoiceLabel`; both
deleted after the findings below were written.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the choice widget | `ItemConnectorSettings.createGui:204-205` draws `.choices(TAG_FILTER_IDX, tooltip, getFilterIndexString(), Off, "1", "2", "3", "4")`; `getFilterIndexString:215-220` answers Off for -1 and the number otherwise | a shift click on the channel's filter ghost slot (menu slot 9+channel), the reduced menu's stand-in for the per-side editor |
| what a click does | McJtyLib 1.21_neo `ChoiceLabel.mouseClick:99-121`: `indexOf(current)` + 1 modulo the list (wrap), forward on a left click and **backward** on a right click or while sneaking (`:105`) | forward one step, Off -> 1 -> 2 -> 3 -> 4 -> Off (`next_filter_index`); the backward step stays command-only (the slot's right click clears the filter) |
| what it writes | the choice event calls `update(tag, newChoice)` (`AbstractEditorPanel.choices:275-292`), and `ItemConnectorSettings.update:319-320` stores `filterIndex = safeIntOrValue(idx, -1)` | `with_cycled_filter_index` saves through `edit_channel`, the same path `/xnet filterindex` uses |
| per side | every connector side owns its settings object and its widget | the one slot stands for every item side, so the click is forwarded to each: each advances its own cycle and per-side differences stay |
| an unused channel / other kind | no item connector editor, no widget | no item entries, nothing changes (the cycle is a no-op) |
| the module slots | `FILTER_SLOTS` is a separate container from the entry editor | unchanged: a shift click on an indexed filter slot is neither an add nor a clear and changes nothing |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or block;
the `machines` tier shape holds.

### Red -> green

Baseline 0.2.42: **137 passed**. Two tests were written first against the 0.2.42 sources:

- `a_shift_click_on_the_filter_slot_cycles_the_index_off_1_2_3_4`
- `an_index_click_advances_every_channel_entry_on_its_own_cycle`

RED: run **50798866321** - `fmt EXIT:0`, `cargo test EXIT:101` with 14 errors naming exactly the
three missing symbols (5 `E0425` `index_click`, 7 `E0425` `next_filter_index`, 2 `E0599`
`with_cycled_filter_index`), e2e skipped by `needs: ladder`.

GREEN: run **50818564142** - **139 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`; package
x2 byte-identical; check `xnet 0.2.43 (native-mod, format native-1/7ec3f5b46c…/e59da90…, for 26.3)`,
`CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`. Run **50830364870** repeats the same ladder and
default leg on the same bytes and adds the family counterfactual.

The attempts between RED and GREEN, kept as the record (each fixed from its own log, never by a local
toolchain): 50791391300 stopped at `fmt --check` (the assert layout rustfmt re-wraps); 50808650984
compiled the port but failed the test build with `E0609` x4 - `Channel::entry` returns the
`ItemSettings`, not the entry, so the test reads `filter_index()` on it directly.

### In game (phase BG, quoted from run 50818564142 `e2e-human.log`, EXIT:0)

```
  channel 0 entry lines after one shift click:
    XNet controller at 1,100,1: channel 0 3,100,1 south insert, 1 item every 10 ticks, priority 0, filter all, idx 1, single
    XNet controller at 1,100,1: channel 0 4,100,0 east insert, 1 item every 10 ticks, priority 0, filter all, idx 1, single
    XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, idx 1, single
  idx 1 (indexed slot 0 stone): destination stone +10, source 10 -> 0
  channel 0 entry lines after the second shift click:
    XNet controller at 1,100,1: channel 0 3,100,1 south insert, 1 item every 10 ticks, priority 0, filter all, idx 2, single
    XNet controller at 1,100,1: channel 0 4,100,0 east insert, 1 item every 10 ticks, priority 0, filter all, idx 2, single
    XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, idx 2, single
  idx 2 (indexed slot 1 dirt): destination dirt +11, stone +0; source dirt 11 -> 0, stone 16 -> 16
```

The first green run on the earlier harness had drained the source's stone in the idx-1 window, so the
"stone stays" check could not fail; the harness now re-seeds 16 stone before the idx-2 window and the
final run above proves it (source stone 16 -> 16 while dirt moved).

Counterfactual (run 50830364870, `SELFTEST=screenentryindex`, `e2e-selftest.log`):

```
FAIL: SELFTEST: every channel-0 entry reads idx 2 after the second shift click, so the check is alive (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 2 frame(s), sha256 3a324566041100c857d9ff62d348ae828b0dc2fc072dda4d22f10be720e912bb, c38a67cc4b1cc2ab58cf722c64cea54b69dba5cb8b68a9af12538d182a77cd94 (xnet-screenentryindex in runs 50818564142 and 50830364870: the open three-row "XNet Controller" menu shows channel 0's connector icon in the first row, an empty filter row, and stone in the third row's first slot with dirt in the second, the chat behind listing the channel-0 entry lines with idx 2, agreeing with the parsed readback), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04 printed by the dispatch attempt, which the admission gate then refused at queue backlog (51 queued >= 20); the runs were push-triggered on the prepared branch and the family counterfactual a manual `gh workflow run … -f selftest_name=screenentryindex`); single backend: no other backend tried

### Coverage for the entry index cycle

| Family in the jar | State |
|---|---|
| the entry's `filterIndex` widget (`ItemConnectorSettings.createGui:204-205`, `AbstractEditorPanel.choices:275-292`) | `tested` (BG: one shift click makes all three channel-0 entries read `idx 1`, a second `idx 2`; unit: the click rule and the Off/1/2/3/4 wrap) |
| what the choice writes (`update:319-320`, `safeIntOrValue`) | `tested` (BG: the readback changes and the indexed slot it names decides what moves - stone at idx 1, dirt at idx 2 with the source's stone kept) |
| the `ChoiceLabel` backward step (right click or sneak, `ChoiceLabel.java:105`) | `not ported` (the slot's right click clears the filter; no gesture is left for the backward step - see limits) |
| per-side independence | `tested` at the unit level (a side at 2 goes to 3 while one at Off goes to 1); the screen has one slot per channel, so setting one side alone stays `/xnet filterindex` |

### Upstream defects fixed

**None found in this slice.** The choice list, its wrap and `safeIntOrValue` agree with each other; nothing contradicted them.

### Limits this slice adds

- Only the forward step is on the screen: upstream's `ChoiceLabel` steps back on a right click or while sneaking (`ChoiceLabel.java:105`), but the reduced slot's right click already clears the filter, so the backward step stays command-only (the command sets any value anyway).
- The one slot forwards to every item side of the channel; a per-side index is still `/xnet filterindex <side>`.
- The menu shows no index: the slot shows the filter item, and the current choice is read with `/xnet info` (`, idx N`), as the server-built menu has no text widget.

### Ladder (0.2.43), hosted

| Step | Result |
|---|---|
| runtime RED | 14 errors, `EXIT:101` - run 50798866321 |
| runtime GREEN | **139 passed**, `EXIT:0` - run 50818564142 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 210,192 B - `package-manifest.txt` |
| check | `xnet 0.2.43 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50818564142) |
| selftest (generic) | inverted leg FAIL "(selftest, must fail)", `EXIT:1` - `e2e-selftest.log` (run 50818564142) |
| selftest (screenentryindex) | FAIL naming the idx-2 readback, `EXIT:1` - `e2e-selftest.log` (run 50830364870) |

**Package.** `ports/xnet/xnet.hmod` **0.2.43**, **210,192 B**, sha256 `47458d7ee7ed0fcde22bdbd6c1b1308e291e207d01817f3ac4e29fa45db741a1`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.43, for the registry record):

> **0.2.43 - the entry's index cycle from the controller screen.** A shift click on a channel's
> filter ghost slot advances every item connector side's index choice through Off, 1, 2, 3, 4 and
> back to Off - the same saved field `/xnet filterindex` writes - so an entry can name one of the
> controller's four indexed filters without the command. Proven hosted: after one click all three
> channel-0 entries read `idx 1` and the stone the first indexed slot holds moved; a second click
> read `idx 2` and only dirt moved while the source's stone stayed.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the filter ghost slot's entry removal: a shift-right click drops the shown item from every item side's filter list (upstream's ghost slot hands its stack back on a click without a carried item), so a multi-entry filter can be edited down from the screen instead of only cleared wholesale (`/xnet unfilter` is the per-item command today).
- **Exact gap line:** `## Slice boundary and gaps` item 3 and the Screenfilter limits row "The slot shows one item even when the filter list holds several (the first one)".
- **Why it fits the tier:** `machines` - one more gesture on the existing slot writing the existing saved filter list; no new block, menu or capability.
- **Gate first:** how upstream's ghost slot returns its stack on a click with an empty cursor (`ItemConnectorSettings.update`'s `TAG_FLT` handling) and what `ItemFilterCache` does when an entry leaves the list.
- **In-game assertion that proves it:** on the A fixture with channel 0 item and the west extractor filtering stone and dirt, a shift-right click on channel 0's filter ghost slot drops stone (the shown first entry) so only dirt moves; a second drops dirt so both move again; `SELFTEST=screenfilterdrop` inverts the readback keeping its `EXIT:1`.
## Filterdrop - the filter ghost slot's entry removal (0.2.44)

*Gap line closed*, from the Screenfilter limits row and `## Slice boundary and gaps` item 3:

> The slot shows one item even when the filter list holds several (the first one).

The controller screen's filter ghost slot now also carries the item connector editor's ghost-slot
removal on the **shift-right click** (the one gesture the add/clear rule and the index cycle leave
free): the entry the slot shows (its first one) leaves every item connector side's filter list, so
a multi-entry filter can be edited down from the screen instead of only cleared wholesale or
edited per item with `/xnet unfilter`. Upstream's ghost slot writes EMPTY into its filter slot when
it is clicked with an empty cursor (`AbstractEditorPanel.ghostSlot:345-368`: `if (holding.isEmpty())
update(tag, holding)`), and `ItemConnectorSettings.update:332` sets `matcher = null`, so
`getMatcher:223-248` builds a fresh `ItemFilterCache` from the remaining stacks and the removed
entry stops matching at once. Evidence: hosted run **50956297575** (default e2e PASS + `EXIT:0`,
generic inverted `SELFTEST` `EXIT:1` in the same run; the family counterfactual
`SELFTEST=screenfilterdrop` `EXIT:1` in run **50960231708**; ladder **141 tests**, fmt/clippy/
check/fits `EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50956297575/` and `run-50960231708/`. The
RED is run **50943693937** (fmt `EXIT:0`, `cargo test EXIT:101` with **exactly the two new tests
failing** - 139 passed, 2 failed - e2e skipped by `needs: ladder`); the attempt before it,
**50940159585**, stopped at `fmt --check` (the `drop_click` import reflow), fixed from its own log.

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an
Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it.
Delivered package at the gate: **0.2.43**, 210,192 B, sha256 `47458d7e…41a1`. Registry re-checked
with `gh`: `mods/xnet.toml` on `main` heads at **0.2.39**, one open PR **#3461** (`Update xnet
0.2.43`, branch `submit/xnet-0.2.40`) carrying 0.2.40-0.2.43, so **0.2.44 is unused**. Jar
re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256 `0f393a4b…9d80`,
520 entries; `ItemConnectorSettings.class` (26,967 B), `ItemFilterCache.class` (3,215 B),
`AbstractEditorPanel.class` (21,993 B) and `GuiController.class` (36,419 B) present. Upstream
clones at `559b1d9` (xnet) and `68c94f2` (mcjtylib), deleted after the findings below were
written.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the ghost slot's click | `AbstractEditorPanel.ghostSlot:345-368`: `select` reads the carried stack; empty writes EMPTY into the tag, non-empty writes a copy of count 1 | a shift-right click on the channel's filter slot (menu slot 9+channel), the reduced menu's stand-in for the per-side grid |
| what a drop writes | `ItemConnectorSettings.update:330-331`: `filters.set(i, data.get(TAG_FLT+i))` - the clicked slot's stack replaced | `with_first_filter_dropped`: the shown entry leaves every item side's list (the same `without_filter` `/xnet unfilter` uses) |
| what happens to the matcher | `:332`: `matcher = null`; `getMatcher:223-248` rebuilds an `ItemFilterCache` from the non-empty stacks, or the all-match predicate when none remain | the port has no cached matcher (it matches from the list each tick), so the rebuilt list is the change |
| an empty list | `getMatcher` answers `itemStack -> true` | unchanged: an empty filter accepts everything |
| which gesture | a plain click on the slot with an empty cursor | the shift-right click: the left click adds, the right click clears, the shift-left cycles the index |
| an empty channel slot | nothing shown, clicking writes EMPTY again | `with_first_filter_dropped` returns the channel as it is |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or block;
the `machines` tier shape holds.

### Red -> green

Baseline 0.2.43: **139 passed**. Two tests were written first against the 0.2.43 sources:

- `a_shift_right_click_on_the_filter_slot_drops_the_shown_entry`
- `dropping_the_shown_entry_leaves_the_rest_on_every_side`

RED: run **50943693937** - `fmt EXIT:0`, `cargo test EXIT:101`, **exactly the two new tests failing**
on their stub assertions (`139 passed; 2 failed`), e2e skipped by `needs: ladder`.

GREEN: run **50956297575** - **141 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`;
package x2 byte-identical; check `xnet 0.2.44 (native-mod, format native-1/7ec3f5b46c…/e59da90…, for
26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

The attempt between RED and GREEN, kept as the record: run **50947177424** was ladder-green and
e2e-red in phase P (`cannot place xnet:netcable_blue`), a placement flake of the same class as run
50725774409's `cannot place xnet:antenna` - the re-run of the same bytes passed.

### In game (phase BH, quoted from run 50956297575 `e2e-human.log`, EXIT:0)

```
  filter slot before the drop: minecraft:stone
  filter slot after the shift-right click: minecraft:dirt
  XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter minecraft:dirt, single
  after the first drop, stone only: destination +0, source 16 -> 16
  after the first drop, dirt only: destination +10, source 15 -> 5
  filter slot after the second shift-right click: none
  after the second drop, stone only: destination +11, source 15 -> 5
```

Counterfactual (run 50960231708, `SELFTEST=screenfilterdrop`, `e2e-selftest.log`):

```
FAIL: SELFTEST: the filter slot shows minecraft:dirt after the drop, so the check is alive (selftest: must fail) (selftest: must fail)
EXIT:1
```

Visual: screenshots read-open 1 frame(s), sha256 4643fc9a5dc53e37f45c1d1b4ce9d58abaeea563b15c83b5ee2d89178ed2ed85 (xnet-screenfilterdrop in run 50956297575: the open three-row "XNet Controller" menu shows channel 0's and channel 1's connector icons in the first row, dirt in the second row's first filter slot after the shift-right click dropped stone, an empty indexed row, and the chat behind listing the west filter lines, agreeing with the parsed slot readback minecraft:dirt and the `filter minecraft:dirt` info line), verdict recorded, PNGs deleted

CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full runner_label=sengi-basic-4-ubuntu-2404); first tried github -> failed: run 50947177424 e2e placement flake (cannot place xnet:netcable_blue); fallback sengi

### Coverage for the filter slot's entry removal

| Family in the jar | State |
|---|---|
| the ghost slot's empty-cursor click (`AbstractEditorPanel.ghostSlot:345-368`) | `tested` (BH: the shown entry leaves the slot and the readback, the remaining entry still moves, the dropped one stops and moves again after the second drop; unit: the gesture rule and the per-side drop) |
| `ItemConnectorSettings.update`'s matcher invalidation (`:332`) | `tested` (BH: the dropped stone does not move while the kept dirt does; the port matches from the list, no cache to invalidate) |
| the other 17 ghost slots of a side | `not ported` (the reduced menu has one slot per channel - see the Screenfilter limits) |

### Upstream defects fixed

**None found in this slice.** The ghost slot writes EMPTY and `update` invalidates the matcher; nothing contradicted them.

### Limits this slice adds / changes

- The Screenfilter limit "The slot shows one item even when the filter list holds several (the first
  one)" stays a display limit, but the list is no longer only editable wholesale: the shift-right
  click drops the shown entry one click at a time. Per-side differences and entries beyond the first
  still stay command-only (`/xnet filter`, `/xnet unfilter`).

### Ladder (0.2.44), hosted

| Step | Result |
|---|---|
| runtime RED | exactly the two new tests failed, `EXIT:101` - run 50943693937 |
| runtime GREEN | **141 passed**, `EXIT:0` - run 50956297575 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 211,175 B - `package-manifest.txt` |
| check | `xnet 0.2.44 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50956297575) |
| selftest (generic) | inverted leg FAIL "(selftest, must fail)", `EXIT:1` - `e2e-selftest.log` (run 50956297575) |
| selftest (screenfilterdrop) | FAIL naming the slot readback, `EXIT:1` - `e2e-selftest.log` (run 50960231708) |

**Package.** `ports/xnet/xnet.hmod` **0.2.44**, **211,175 B**, sha256 `9e67cada91ca56c62f2600de523e368e87d61c27c78fea2aab72948f627dc549`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.44, for the registry record):

> **0.2.44 - the filter slot's entry removal.** A shift-right click on a channel's filter ghost slot
> now drops the entry the slot shows from every item connector side's filter list, so a multi-entry
> filter can be edited down from the screen instead of only cleared wholesale or edited per item
> with `/xnet unfilter`; the remaining entries keep matching at once. Proven hosted: with the west
> extractor filtering stone and dirt, the first click stopped stone while dirt still moved, and a
> second click let stone move again; the `SELFTEST=screenfilterdrop` leg inverted the slot readback
> with `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the filter's blacklist toggle from the controller screen: a middle click on a channel's filter ghost slot flips every item side's `blacklist` mode, the saved boolean `/xnet blacklist` writes, so a whitelist filter becomes an exclusion without the command.
- **Exact gap line:** `## Slice boundary and gaps` item 3 and the Screenfilter coverage row "the channel editor's other widgets (type filter, name field, copy/paste)" - the editor's blacklist toggle has no screen widget.
- **Why it fits the tier:** `machines` - one more gesture on the existing slot writing an existing saved field; no new block, menu or capability.
- **Gate first:** how upstream's `ItemConnectorSettings.createGui` draws the blacklist toggle (`TAG_BLACKLIST`) and what `getMatcher`/`ItemFilterCache` does when `blacklistMode` flips (the matcher is invalidated by `update`).
- **In-game assertion that proves it:** on the A fixture with channel 0 item and the west extractor filtering stone, stone moves into the destination; after a middle click on channel 0's filter slot the readback reads `blacklist` and the stone stays while dirt moves; `SELFTEST=screenblacklist` inverts the readback keeping its `EXIT:1`.

## Screenblacklist - the filter's blacklist toggle from the controller screen (0.2.45)

*Gap line closed*, from `## Slice boundary and gaps` item 3 and the Screenfilter coverage row:

> the channel editor's other widgets (type filter, name field, copy/paste) | `not ported` (gap 3: reduced menu; `/xnet channel …` commands stand in)

The controller screen's filter ghost slot now also carries the item connector editor's
`TAG_BLACKLIST` toggle on the **middle click** (the one gesture the add/clear rule, the index
cycle and the entry drop leave free): every item connector side of the clicked channel flips its
saved `blacklist` mode, so a whitelist filter becomes an exclusion - and back - without
`/xnet blacklist`. Upstream draws the toggle beside its filter grid
(`ItemConnectorSettings.createGui:199-203`) and `update:325,332` stores the boolean and sets
`matcher = null`, so `getMatcher:223-248` rebuilds an `ItemFilterCache` whose `match` answers
`match != blacklistMode`. Evidence: hosted run **50972870975** (default e2e PASS + `EXIT:0`,
generic inverted `SELFTEST` `EXIT:1` in the same run; the family counterfactual
`SELFTEST=screenblacklist` `EXIT:1` in run **50976930586**; ladder **143 tests**, fmt/clippy/
check/fits `EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50972870975/` and
`run-50976930586/`. The RED is run **50971279797** (`fmt EXIT:0`, `cargo test EXIT:101`, exactly
the two new tests failing - 141 passed, 2 failed - e2e skipped by `needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an
Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it.
Delivered package at the gate: **0.2.44**, 211,175 B, sha256
`9e67cada91ca56c62f2600de523e368e87d61c27c78fea2aab72948f627dc549`. Registry re-checked with
`gh`: `mods/xnet.toml` on `main` heads at **0.2.43**, no open `submit/xnet-*` PR (merged #3461), and
0.2.44 is delivered locally and queued for publication as a snapshot, so **0.2.45 is unused**.
Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256
`0f393a4b…9d80`, 520 entries; `ItemConnectorSettings.class` (26,967 B), `ItemFilterCache.class`
(3,215 B), `AbstractEditorPanel.class` (21,993 B) and `GuiController.class` (36,419 B) present.
Upstream clone `ports/_shared/upstream/xnet` at **`559b1d9`** (version `1.21-7.0.7`, branch
`1.21_neo`), deleted after the findings below were written.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the toggle widget | `ItemConnectorSettings.createGui:199-203`: `.toggleText(TAG_BLACKLIST, tooltip, label, blacklist)` in the item editor's second row | the reduced menu's one filter slot per channel carries it on the middle click (mode 3 `CLONE`, button 2 - a slot middle press is the creative pick-block) |
| what a click does | McJtyLib's `ToggleButton` flips the boolean and sends the tag in `update` | `with_toggled_blacklist`: flips every item side's saved boolean |
| what it writes | `ItemConnectorSettings.update:325`: `blacklist = Boolean.TRUE.equals(data.get(TAG_BLACKLIST))` | saved through `edit_channel`, the same path `/xnet blacklist` uses |
| the matcher | `:332` sets `matcher = null`; `getMatcher:223-248` builds `ItemFilterCache(metaMode, tagsMode, blacklist, componentMode, filterList)`, whose `match` answers `match != blacklistMode` | the port matches from the list each tick (`ItemSettings::matches`: `matched != self.blacklist`); there is no cache to invalidate |
| an empty filter list | `getMatcher` answers `itemStack -> true` before the cache is built, so the toggle changes nothing | `matches` returns true on an empty list, same |
| per side | every connector side owns its settings object and its toggle widget | the one slot forwards to every item side; each keeps its own list |
| an energy channel | no item connector editor, no toggle | no item entries, nothing changes |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or block;
the `machines` tier shape holds.

### Red -> green

Baseline 0.2.44: **141 passed**. Two tests were written first against the 0.2.44 sources, with the
new functions stubbed to the old behaviour (`blacklist_click` answers false, `with_toggled_blacklist`
returns the channel unchanged), so the red is behavioural, not a missing symbol:

- `a_middle_click_on_the_filter_slot_flips_the_blacklist`
- `toggling_the_blacklist_inverts_every_item_sides_filter`

RED: run **50971279797** - `fmt EXIT:0`, `cargo test EXIT:101`, **exactly the two new tests
failing** (`141 passed; 2 failed`), e2e skipped by `needs: ladder`.

GREEN: run **50972870975** - **143 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`;
package x2 byte-identical; check `xnet 0.2.45 (native-mod, format native-1/7ec3f5b46c…/e59da90…, for
26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

The attempts between RED and GREEN, kept as the record (each fixed from its own log, never by a
local toolchain): **50970535894** stopped at `fmt --check` (the `.with_filter(...)` line rustfmt
joins); **50972235736** stopped at `fmt --check` (two `assert!` macros rustfmt expands to their
multi-line form above the 60-column fn-call heuristic).

### In game (phase BI, quoted from run 50972870975 `e2e-human.log`, EXIT:0)

```
== BI: the filter's blacklist toggle from the controller screen (screenblacklist) ==
  whitelist stone: destination +8
  filter slot before the middle click: minecraft:stone
  west entry after the middle click: XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter not minecraft:stone, single
  blacklist stone: destination stone +0, dirt +11; source stone 16 -> 16
```

The first window proves the filter active as a whitelist (the stone it names moves); after the
middle click the same entry reads `not minecraft:stone` and the second window proves the
inversion: the stone stays (destination +0, source 16 -> 16) while the dirt, which the blacklist
does not name, moves. The other two channel-0 sides have empty lists, so their flipped toggle
still accepts everything (`getMatcher`'s empty-list rule) and the window's dirt arrives there.

Counterfactual (run 50976930586, `SELFTEST=screenblacklist`, `e2e-selftest.log`):

```
FAIL: SELFTEST: the west entry reads a blacklist for stone after the middle click, so the check is alive (selftest: must fail)
EXIT:1
```

The first counterfactual attempt, run **50975852183**, died in the unrelated phase F5 with
`jq: error (at <stdin>:1): Cannot iterate over null (null)` (`EXIT:5`): a `ctl container` read
returned no slots for a loaded chest, the same class of in-game flake as the earlier
`cannot place xnet:netcable_blue` runs; the re-run of the same bytes passed.

Visual: screenshots read-open 2 frame(s), sha256 f2258017edb7dd8b39d5fa7c1ad1ba755acf87cee5fb5a3ddb458f1c9249e30c, b5160a2cb53a2198539815608d91c6917c6a20d56d90bd0385a472bd66527fba (xnet-screenblacklist in runs 50972870975 and 50976930586: the open three-row "XNet Controller" menu shows channel 0's and channel 1's connector icons in the first row, stone in the second row's first filter slot with its tooltip after the middle click, and an empty indexed row, the chat behind listing the controller lines, agreeing with the parsed west-entry readback `filter not minecraft:stone`), verdict recorded, PNGs deleted

CI: backend=sengi (ROUTE_DECISION backend=sengi kind=full override=--backend (route said github) runner_label=sengi-basic-4-ubuntu-2404; GitHub was circuit-open on its queued backlog and Groundbox/Circle were unavailable, so Sengi was the only healthy slice provider and each dispatch used GHSLICE_ADMISSION_BYPASS=1 at capacity-bypassed or ready); single backend: no other backend tried

### Coverage for the blacklist toggle

| Family in the jar | State |
|---|---|
| the item editor's `TAG_BLACKLIST` toggle (`createGui:199-203`) and its `update` (`:325,332`) | `tested` (BI: the middle click flips the west entry's readback to `not minecraft:stone`, the named stone stops moving and the unnamed dirt moves; unit: the gesture rule, the per-side flip, the save round-trip and the matcher inversion) |
| the `ItemFilterCache` rebuilt from the remaining stacks | `tested` (BI: the stone stays and the dirt moves after the flip; the port has no cache, it matches from the list) |
| the toggle's other three siblings from the same row (`TAG_TAGS`, `TAG_META`, `TAG_NBT`) | `tested` since 0.2.29 by `/xnet tags\|meta\|nbt` (the `Filtermode` section); no screen gesture is left on this slot for them |

### Upstream defects fixed

**None found in this slice.** `getMatcher`, `ItemFilterCache.match` and `update`'s invalidation agree with each other; the empty-list early return is deliberate.

### Limits this slice adds

- The middle click is the creative pick-block, and the pin's `container_screen::press` sends no click for a middle press without infinite materials, so the toggle gesture is **creative-only** (upstream's button works in any game mode).
- The one slot forwards to every item side of the channel; a per-side toggle stays `/xnet blacklist <side>`.
- The menu shows no toggle state: the slot shows the filter item, and the mode is read with `/xnet info` (`, filter not …`).

### Ladder (0.2.45), hosted

| Step | Result |
|---|---|
| runtime RED | exactly the two new tests failed, `EXIT:101` - run 50971279797 |
| runtime GREEN | **143 passed**, `EXIT:0` - run 50972870975 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 212,348 B - `package-manifest.txt` |
| check | `xnet 0.2.45 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50972870975) |
| selftest (generic) | inverted leg FAIL "(selftest, must fail)", `EXIT:1` - `e2e-selftest.log` (run 50972870975) |
| selftest (screenblacklist) | FAIL naming the west-entry blacklist readback, `EXIT:1` - `e2e-selftest.log` (run 50976930586) |

**Package.** `ports/xnet/xnet.hmod` **0.2.45**, **212,348 B**, sha256 `d26b07cac06289b50e5d0836a6e014a9850e35c1600b3f07281fddac98617c2e`, two builds byte-identical (`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.45, for the registry record):

> **0.2.45 - the filter's blacklist toggle from the controller screen.** A middle click on a channel's
> filter ghost slot now flips every item side's `blacklist` mode - the same saved boolean
> `/xnet blacklist` writes - so a whitelist filter becomes an exclusion and back without the
> command; the matcher is rebuilt from the list, as upstream's `update` invalidates its cached one.
> Proven hosted: with the west extractor filtering stone, the whitelist moved 8 stone; after the
> click the entry read `filter not minecraft:stone`, the stone stayed (source 16 -> 16) and 11 dirt
> moved; the `SELFTEST=screenblacklist` leg inverted the readback with `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- **Family:** the connector screen's per-side filter ghost slot: the connector's menu gets one filter slot per side (a second row), a click with an item writes it on that side's item entry, a right click clears it - upstream's `GuiConnector` per-side editor, which the reduced connector screen stands in for today with the six arm toggles only.
- **Exact gap line:** `## Slice boundary and gaps` item 3 ("the connector editor's per-entry settings") and the Screenpaste coverage row "the connector-level copy/paste ... (the reduced menu has no connector editor)".
- **Why it fits the tier:** `machines` - more ghost slots on the existing connector menu and the existing `ItemSettings` save path; no new block, capability or hook.
- **Gate first:** how upstream's connector screen (`GuiConfig`/`ConnectorSettings.createGui`) lays out the per-side entry widgets and what a ghost-slot click writes for the entry on that side (`update`'s `TAG_FLT` handling), and whether the connector menu can grow a second row at this pin (`open_menu` rows).
- **In-game assertion that proves it:** on the A fixture (controller 1,100,1; channel 0 item; west extractor at 1,100,0), open the connector's own screen, click the west side's filter slot with dirt held, and `/xnet info 1 100 1` reads the west entry `filter minecraft:dirt`: the source's stone stays and its dirt moves over 100 ticks; a right click clears it and the stone moves again; `SELFTEST=connectorfilter` inverts the readback keeping its `EXIT:1`.
## Connectorfilter - the connector screen's per-side filter ghost slot (0.2.46)

*Gap line closed*, from `## Slice boundary and gaps` item 3 ("the connector editor's per-entry
settings") and the Screenpaste coverage row "the connector-level copy/paste ... (the reduced
menu has no connector editor)":

> the connector editor's per-entry settings

The connector screen now opens a **two-row** menu: the first row keeps the six side toggles
(lime/gray dye per saved enabled bit), and the second row carries **one filter ghost slot per
side**. A click with an item on the cursor or in the main hand writes that item on the item
channel entry naming that connector side; a right click (or a click without an item) empties
that side's list. Upstream's per-side item editor is opened from the controller's channel
editor (`GuiController.refreshConnectorEditor:566` ->
`connectorInfo.getConnectorSettings().createGui(editor)`), draws an 18-slot ghost filter grid
for ONE connector side (`ItemConnectorSettings.createGui:205-212`, `FILTER_SIZE = 18` at
`:46`), and `update:330-331` writes each clicked slot back (`filters.set(i, data.get(TAG_FLT+i))`)
with `matcher = null` (`:332`), so `getMatcher:223-248` rebuilds its `ItemFilterCache` from what
remains. Evidence: hosted run **50988374351** (default e2e PASS + `EXIT:0`, generic inverted
`SELFTEST` `EXIT:1` in the same run; `SELFTEST=connectorfilter` `EXIT:1` in run **50997574535**;
ladder **145 tests**, fmt/clippy/check/fits `EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-50988374351/`. The RED is run
**50984118529** (`fmt EXIT:0`, `cargo test EXIT:101`, exactly the two new tests failing - 143
passed, 2 failed - e2e skipped by `needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an
Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it.
Delivered package at the gate: **0.2.45**, 212,348 B, sha256 `d26b07ca…7c2e`. Registry re-checked
with `gh pr list`: no open `submit/xnet-*` PR; `mods/xnet.toml` on `main` heads at **0.2.44**
(merged #3567), and 0.2.45 is delivered locally and queued for publication, so **0.2.46 is
unused**. Jar re-derived: `ports/_shared/licence-cache/xnet-1.21-7.0.7.jar` 611,577 B, sha256
`0f393a4b…9d80`, 520 entries; `ItemConnectorSettings.class` (26,967 B),
`AbstractEditorPanel.class` (21,993 B) and `ItemFilterCache.class` (3,215 B) present. Upstream
clone `ports/_shared/upstream/xnet` at **`559b1d9`** (version `1.21-7.0.7`, branch `1.21_neo`),
deleted after the findings below were written.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the per-side editor | `GuiController.refreshConnectorEditor:566` opens `connectorInfo.getConnectorSettings().createGui(editor)` for one channel entry's connector side; `GuiConnector` itself has only the name field and the six direction toggles | the connector screen's second row, one slot per side, writing the item entry(ies) naming that connector side |
| the ghost grid | `ItemConnectorSettings.createGui:205-212`: `FILTER_SIZE` = 18 (`:46`) ghost slots `TAG_FLT+i` per side | one slot per side (the reduced menu carries one row of six) |
| what a click writes | `AbstractEditorPanel.ghostSlot:345-368`: `select` reads the carried stack; empty writes EMPTY, non-empty writes a copy of count 1 | `filter_click`: left with an item adds it, left without one or right clears; the source is the carried stack or the held item |
| what a drop writes | `ItemConnectorSettings.update:330-331`: `filters.set(i, (ItemStack) data.get(TAG_FLT+i))` | `with_side_filtered`: that side's entry takes the item (or loses its list) through the same save path `/xnet filter` uses |
| what happens to the matcher | `:332`: `matcher = null`; `getMatcher:223-248` rebuilds an `ItemFilterCache` from the non-empty stacks | the port matches from the list each tick (no cached matcher), so the rebuilt list is the change |
| an empty list | `getMatcher` answers `itemStack -> true` | unchanged: an empty filter accepts everything |
| per side | every connector side owns its settings object on the controller's channel connector map (`TileEntityController.cachedConnectors`) | one slot writes every item entry naming that side across the controllers the tick has seen; per-channel differences stay `/xnet filter` |
| the menu rows | the pin's `open_menu` takes 1 to 6 rows (`menus.rs:8`, `open_native_menu` clamps, `containers.rs:554-565`) | the connector menu grows from 1 to 2 rows (`CONNECTOR_MENU_ROWS`) |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or
block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.45: **143 passed**. Two tests were written first against the 0.2.45 sources, with the
new functions stubbed to the old behaviour (`screen_connector_filter_slot` answers `None`,
`with_side_filtered` returns the channel unchanged), so the red is behavioural, not a missing
symbol:

- `the_connector_filter_row_is_the_menus_second_row`
- `a_connector_side_filter_slot_writes_only_that_side`

RED: run **50984118529** - `fmt EXIT:0`, `cargo test EXIT:101`, **exactly the two new tests
failing** (`143 passed; 2 failed`), e2e skipped by `needs: ladder`.

GREEN: run **50988374351** - **145 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`;
package x2 byte-identical; check `xnet 0.2.46 (native-mod, format native-1/7ec3f5b46c…/e59da90…, for
26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

The attempts between RED and GREEN, kept as the record (each fixed from its own log, never by a
local toolchain): **50985788121** stopped at `fmt --check` (three chain/assert reflows);
**50987712357** stopped at `cargo test`'s compile (E0499: `host` borrowed mutably twice in
`menu_set_items(... connector_screen_items(host ...))`), fixed by binding the items first.

### In game (phase BJ, quoted from run 50988374351 `e2e-human.log`, EXIT:0)

```
  west filter slot before the click: none
  west filter slot after the click: minecraft:dirt
  west entry after the click: XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter minecraft:dirt, single
  filtered window: source stone 16 -> 16, destination dirt +11
  west filter slot after the right click: none
  cleared: destination stone +5 (expected at least 4)
```

Counterfactual (run **50997574535**, `SELFTEST=connectorfilter`, `e2e-selftest.log`):

```
FAIL: SELFTEST: the west entry reads the dirt filter after the click, so the check is alive (selftest: must fail)
```

Visual: screenshots read-open 2 frame(s), sha256 05b6e9ff53f7b9c6bc0d60646d7a217518c1a83b8cf6364831d0aaa69225c37f (xnet-connectorfilter in runs 50988374351 and 50997574535, both frames identical: the open two-row "XNet Connector" menu shows six lime side dyes in the first row, dirt in the second row's west filter slot after the click, and the player's held dirt in the inventory, the chat behind listing the west entry lines, agreeing with the parsed slot readback minecraft:dirt and the `filter minecraft:dirt` info line), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Coverage for the connector screen's per-side filter slot

| Family in the jar | State |
|---|---|
| the per-side ghost filter grid (`ItemConnectorSettings.createGui:205-212`) | `tested` (BJ: the west entry reads `filter minecraft:dirt`, its stone stays while its dirt moves, and the cleared slot lets the stone move again; unit: the slot mapping and the per-side write) |
| `update`'s `TAG_FLT` write and matcher invalidation (`:330-332`) | `tested` (BJ: the written filter decides what the extractor takes; the port matches from the list) |
| the other 17 ghost slots of a side and the remaining widgets of the editor (type filter, name field, copy/paste) | `not ported` (the reduced menu carries one slot per side - see the limits) |

### Upstream defects fixed

**None found in this slice.** The ghost slot writes the clicked stack and `update` invalidates the matcher; the empty-cursor rule is deliberate.

### Limits this slice adds

- One slot per side stands for the side's 18-slot grid: a click adds one item to that side's
  list and a right click clears the whole list; entries beyond the first stay per item with
  `/xnet filter`/`/xnet unfilter`.
- The slot writes every item channel entry naming that connector side (across the controllers
  the tick has seen); upstream's editor is per channel entry, so a per-channel difference stays
  `/xnet filter <controller> <channel> ...`.
- The connector menu shows no filter state beyond the first entry's item.

### Ladder (0.2.46), hosted

| Step | Result |
|---|---|
| runtime RED | exactly the two new tests failed, `EXIT:101` - run 50984118529 |
| runtime GREEN | **145 passed**, `EXIT:0` - run 50988374351 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 214,110 B - `package-manifest.txt` |
| check | `xnet 0.2.46 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 50988374351) |
| selftest (generic) | inverted leg FAIL "(selftest, must fail)", `EXIT:1` - `e2e-selftest.log` (run 50988374351) |
| selftest (connectorfilter) | FAIL naming the west-entry readback, `EXIT:1` - `e2e-selftest.log` (run 50997574535) |

**Package.** `ports/xnet/xnet.hmod` **0.2.46**, **214,110 B**, sha256
`01c6f1a861a3c850c45f7616f696c584964f28f99cc5424baa4dd9c838ed18c8`, two builds byte-identical
(`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port
root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published
here; no registry entry or PR touched.

Changelog (0.2.46, for the registry record):

> **0.2.46 - the connector screen's per-side filter ghost slot.** The connector screen now opens a
> two-row menu: below the six side toggles, one filter ghost slot per side. A click with an item
> writes it on that side's item channel entry and a right click clears it, so a connector's
> filter is edited where the connector is, without `/xnet filter`. Proven hosted: with dirt held
> on the west slot, the west entry read `filter minecraft:dirt`, the source's stone stayed while
> its dirt moved, and after a right click the stone moved again; the `SELFTEST=connectorfilter`
> leg inverted the readback with `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Connectormode - the connector screen's per-side mode switch (0.2.47)

*Gap line closed*, from `## Slice boundary and gaps` item 3 ("the connector editor's per-entry
settings") and the Connectorfilter coverage row "the remaining widgets of the editor (type
filter, name field, copy/paste)":

> the connector editor's per-entry settings

The connector screen's six side slots now carry the per-side transfer **mode**: a shift-left
click flips that side's item channel entry between extract and insert (upstream's `TAG_MODE`
choice in the same per-side editor), a plain click keeps the existing arm toggle, and
shift-right/middle do nothing. Upstream draws the mode as `InsExtMode` choices in the connector
editor (`ItemConnectorSettings.createGui:181`) and stores the clicked value in `update:314`;
the reduced menu carries it on the side slot because the pin's server-built menu has no
dropdown widget. Evidence: hosted run **51039247584** (default e2e PASS + `EXIT:0`, generic
inverted `SELFTEST` `EXIT:1` in the same run; ladder **147 tests**, fmt/clippy/check/fits
`EXIT:0`, package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-51039247584/`. The RED is run
**51006782716** (`fmt EXIT:0`, `cargo test EXIT:101`, exactly the two new tests failing - 145
passed, 2 failed - e2e skipped by `needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an
Add`). Pin `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + mixins `e59da90`, manifest already at it.
`mods/xnet.toml` on `main` heads at **0.2.46**; no open `submit/xnet-*` PR on
`horizon-rust/horizon-mods` and no open PR on `AdLf0208/xnet`, so 0.2.47 is delivered locally
and unpublished. The 0.2.46 registry record and changelog were left untouched.

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the mode widget | `ItemConnectorSettings.createGui:181` draws `TAG_MODE` as `InsExtMode` choices | the shift-left click on the connector screen's side slot |
| what a click stores | `update:314` stores the clicked choice on the side's settings | `with_side_mode_flipped`: that side's entry takes `TransferMode::flipped()` through the same save path `/xnet connector` uses |
| what the mode means | `InsExtMode.INSERT/EXTRACT` decides the direction of that side's operation | `TransferMode::Insert/Extract` on the entry's `ItemSettings`, read each tick |
| the click routing | the editor's own button per side | `side_mode_click(button, mode)`: shift+left only; a plain left click still toggles the arm |
| per side | every connector side owns its settings object | only the entries naming that connector+side flip; the other sides keep theirs |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or
block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.46: **145 passed**. Two tests were written first against the 0.2.46 sources, with
the new functions stubbed to the old behaviour (`side_mode_click` answers false,
`with_side_mode_flipped` returns the channel unchanged), so the red is behavioural:

- `a_shift_click_on_a_connector_side_switches_its_mode`
- `switching_a_side_mode_leaves_the_other_sides`

RED: run **51006782716** - `fmt EXIT:0`, `cargo test EXIT:101`, **exactly the two new tests
failing** (`145 passed; 2 failed`), e2e skipped by `needs: ladder`.

GREEN: run **51039247584** - **147 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`;
package x2 byte-identical; check `xnet 0.2.47 (native-mod, format native-1/7ec3f5b46c…/e59da90…,
for 26.3)`, `CHECK_EXIT=0`; `7ec3f5b  made for`, `FITS_EXIT=0`.

The attempts between RED and GREEN, kept as the record (each fixed from its own log, never by a
local toolchain): **51008590599** stopped at `fmt --check` (`EXIT:1`); **51010108327** stopped at
`cargo test`'s compile (E0382: `settings` moved then borrowed at `runtime.rs:3380`);
**51010948290**, **51015674677** and **51019345699** ran the ladder green but the e2e failed at
`FAIL: the extractor moved 0 stone before the flip`; **51023986390** and **51034057638** failed
later at `FAIL: the flipped west side inserted 0 stone`. Those e2e failures were harness
corrections in `tools/e2e.sh` (the screen gestures and window measurements), not package
changes: every one of them deployed the same 0.2.47 package, and `tools/` is not packed into
the `.hmod`.

### In game (phase BK, quoted from run 51039247584 `e2e-human.log`, EXIT:0)

```
  before the flip: source stone 16 -> 5, destination +10
  west entry after the shift click: XNet controller at 1,100,1: channel 0 1,100,0 west insert, 1 item every 10 ticks, priority 0, filter all, single
  after the flip, source stone 2 -> 2, destination 14 -> 14
  east entry after its shift click: XNet controller at 1,100,1: channel 0 4,100,0 east extract, 1 item every 10 ticks, priority 0, filter all, single
  with east extracting, the west chest receives: 6 -> 16 (east source 11 -> 0)
  west entry after the second click: XNet controller at 1,100,1: channel 0 1,100,0 west extract, 1 item every 10 ticks, priority 0, filter all, single
  restored: destination stone +10
```

The west extractor fed the destination before the flip; the shift click turned it into an
inserter, so both the source and the destination stopped moving; the east side then flipped to
extract and fed the west chest; a second click restored the extractor and the destination moved
again.

Counterfactual: the run's in-workflow inversion leg is the generic `SELFTEST=1`
(`e2e-selftest.log`): `FAIL: SELFTEST: the channel moved 16 stone in 160 ticks, so the check is
alive (selftest, must fail)`, `EXIT:1`. The family counterfactual `SELFTEST=connectormode` was
not separately dispatched for 0.2.47; the BK assertion's own fail-capability is shown by the
pre-fix attempts above (`FAIL: the flipped west side inserted 0 stone`) that the final harness
turns green.

Visual: screenshots read-open 17 frame(s), sha256 ec0c68cd1852632378b55f2c9d6c62bfeef6e174a686b06713f5c8b972da8421 (xnet-connectormode in run 51039247584: the open two-row XNet Connector menu, six lime side dyes in the first row and the empty filter row, the chat behind listing the controller/connector lines, agreeing with the parsed `west insert` readback; the full 17-frame sha256 list is in ports/_shared/evidence/xnet/shots-51039247584/shots-manifest.txt), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Coverage for the connector screen's per-side mode switch

| Family in the jar | State |
|---|---|
| the per-side `TAG_MODE` choice (`ItemConnectorSettings.createGui:181`) | `tested` (BK: the west entry reads insert after the shift click and the stone stops; the east side flipped to extract feeds the west chest; the second click restores; unit: the click mapping and the per-side flip) |
| `update`'s mode store (`:314`) | `tested` (BK: the flipped mode drives the next windows; unit: the saved compound reloads the flipped mode) |
| the editor's remaining widgets (type filter, name field, copy/paste) | `not ported` (the reduced menu carries the mode on the side slot - see the limits) |

### Upstream defects fixed

**None found in this slice.** The click stores one choice on one side's settings and the channel reads it each tick; nothing contradicts.

### Limits this slice adds

- The mode is carried on the first-row side slot's shift-left click, not a dropdown: the pin's
  server-built menu has no choice widget, so the gesture is the switch.
- The click flips every item entry naming that connector+side (the same reach as the per-side
  filter slot); a per-channel difference stays `/xnet connector <controller> <channel> ...`.

### Ladder (0.2.47), hosted

| Step | Result |
|---|---|
| runtime RED | exactly the two new tests failed, `EXIT:101` - run 51006782716 |
| runtime GREEN | **147 passed**, `EXIT:0` - run 51039247584 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 215,115 B - `package-manifest.txt` |
| check | `xnet 0.2.47 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `7ec3f5b  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 51039247584) |
| selftest (generic) | inverted leg FAIL "(selftest, must fail)", `EXIT:1` - `e2e-selftest.log` (run 51039247584) |

**Package.** `ports/xnet/xnet.hmod` **0.2.47**, **215,115 B**, sha256
`931d11445a03c57d964a9540dc5668297335692864468daff941a8e2f305c899`, two builds byte-identical
(`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `7ec3f5b made for`. Deployed to the port
root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not
published here; no registry entry or PR touched.

Changelog (0.2.47, for the registry record):

> **0.2.47 - the connector screen's per-side mode switch.** A shift-left click on a side slot in
> the connector screen flips that side's item channel entry between extract and insert (the
> `TAG_MODE` choice upstream draws in the same per-side editor), while a plain click keeps
> toggling the side's arm. Proven hosted: the west extractor became an inserter and the stone
> stopped moving, the east side flipped to extract and fed the west chest, and a second click
> restored the extractor; 147 tests, fmt/clippy/package x2/check/fits `EXIT:0`, e2e PASS
> `EXIT:0`, the inverted SELFTEST leg `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Connectorpriority - the connector screen's per-side priority widget (0.2.48)

*Gap line closed*, from `## Slice boundary and gaps` item 3 ("the connector editor's per-entry
settings") and the Connectormode coverage row "the editor's remaining widgets (type filter, name
field, copy/paste)" - the priority widget the reduced menu can carry:

> the connector editor's per-entry settings

The connector screen's side slots now carry the per-side **priority**: a shift-right click cycles
that side's item channel entry 0->1->...->9->0 (upstream's `TAG_PRIORITY` integer field in the same
per-side editor, `ItemConnectorSettings.createGui:191`, stored by `update:326`), and the channel
re-sorts its inserters by priority on every operation (`ItemChannelSettings.updateCache:480`), so
the destination order changes at once. A plain click keeps the arm toggle and the shift-left click
keeps the mode switch. Evidence: hosted run **51365099337** (default e2e PASS + `EXIT:0`, generic
inverted `SELFTEST` `EXIT:1` in the same run; ladder **149 tests**, fmt/clippy/check/fits `EXIT:0`,
package x2 byte-identical), mirrored at
`ports/_shared/evidence/github-actions-probes/xnet/run-51365099337/`. The family counterfactual is
run **51378497389** (`SELFTEST=connectorpriority`,
`FAIL: SELFTEST: the east entry reads priority 1 after the shift-right click, so the check is
alive (selftest: must fail)`, `EXIT:1`). The RED is run **51344232242** (`fmt EXIT:0`,
`cargo test EXIT:101`, exactly the two new tests failing - 147 passed, 2 failed - e2e skipped by
`needs: ladder`).

Gate: licence MIT rank 0 (`licence-gate` exit 0: `xnet: MIT  status=ported -> dispatchable`);
`dispatch-gate` exit 0 (`xnet: registry -> OURS on main (status=ported): publish an Update, never an
Add`). `mods/xnet.toml` on `main` heads at **0.2.47** (published 2026-12-23, sha `931d1144…`); no
open `submit/xnet-*` PR, so **0.2.48** is this slice's version.

### The pin re-cut (c666da0, 2026-12-23)

`ports/tools/repin-port.sh xnet --apply` moved `[native] horizon`/`mixins` from
`7ec3f5b`/`e59da90` to **`c666da0ce8ba97d5542e9d321d40f9df10455e29`/`4b21053b491513f3991272cca1898e39889de06c`**
and staged `.horizon/sdk/` from `ports/_shared/sdk/c666da0/`; `tools/e2e.sh`'s default `CTL` was
re-pointed to `ports/_shared/bin/horizon-c666da0/horizon-ctl`, and `README.md`'s pin line updated.
The re-cut's compile check (RED run **51342223397**, `cargo test EXIT:101`) found the pin's
breaking surface on this port and each was fixed against the pin source:

| Break at c666da0 | Where | Fix |
|---|---|---|
| `PlacementContext` has no `yaw` field any more; the angle moved into `source: PlacementSource` (`snapshots.rs:31`) | `network.rs`, `ControllerPlacement::state_for_placement` | match the source: a player's `yaw` goes through `controller_facing`, any other source (a dispenser has no view angle) faces north as upstream's null-player branch |
| `PlacementSource` is `#[non_exhaustive]` | the same match | one wildcard arm instead of a `Directional` arm (run **51343435534** caught the E0004) |
| `ModEnergyBuffer` gained `facing: Option<String>` (`containers.rs:278`) | `lib.rs`, the controller and advanced-connector energy buffers | the controller declares `Some("facing")` (its blockstate carries a full direction `facing` property); the advanced connector declares `None` (its block has no facing property, only its six arms) |

The pin also made an **unknown item in a carried recipe a fatal load error** (it used to be
tolerated): four xnet recipes name the parent's `rftoolsbase:machine_frame`, and the hosted
single-repo workspace carries no sibling ports, so the game crashed at load. `tools/e2e.sh` now
writes a **load-only rftoolsbase shim** declaring that one item when the real parent package is
absent (`PARENT_OK` stays 0, so the controller recipe leg stays skipped - the shim proves nothing
about the parent), and the P-phase place loops capture `ctl place`'s reply and clear their target
cell. Both are harness-only (`tools/` is not packed into the `.hmod`).

### The gate (upstream measured, file and line)

| Rule | Upstream @559b1d9 | Here |
|---|---|---|
| the priority widget | `ItemConnectorSettings.createGui:191` draws `TAG_PRIORITY` as an integer field of the per-side editor | the shift-right click on the connector screen's side slot |
| what a click stores | `update:326` stores the field on that side's settings | `with_side_priority_cycled`: that side's entry advances the 0..9 widget cycle |
| what the priority means | `updateCache:480` sorts the channel's inserters by priority, highest first | `destination_order` sorts priority descending, then by key |
| the click routing | the editor's own integer widget per side | `side_priority_click(button, mode)`: shift+right only; a plain click still toggles the arm and shift-left the mode |
| per side | every connector side owns its settings object | only the entries naming that connector+side cycle; the other sides keep theirs |

Pin surface: the existing menu, click and block-entity compound - no new hook, capability or
block; the `machines` tier shape holds.

### Red -> green

Baseline 0.2.47: **147 passed**. Two tests were written first against the 0.2.47 sources, with the
new functions stubbed to the old behaviour (`side_priority_click` answers false, `next_priority`
returns its input, `with_side_priority_cycled` returns the channel unchanged), so the red is
behavioural:

- `a_shift_right_click_on_a_connector_side_cycles_its_priority`
- `cycling_a_side_priority_leaves_the_other_sides`

RED: run **51344232242** - `fmt EXIT:0`, `cargo test EXIT:101`, **exactly the two new tests
failing** (`147 passed; 2 failed`), e2e skipped by `needs: ladder`.

GREEN: run **51365099337** - **149 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0` (0
warnings); package x2 byte-identical; check `xnet 0.2.48 (native-mod, format
native-1/c666da0ce8…/4b21053b…, for 26.3)`, `CHECK_EXIT=0`; `c666da0  made for`, `FITS_EXIT=0`.

The attempts between RED and GREEN, kept as the record: **51312630401** (old pin, stopped at
`fmt --check` before the tests ran), **51342223397** and **51343435534** (the re-cut's compile
breaks above), **51346274271** and **51351374574** (e2e crashed at load on the parent recipe item,
then the shim's item registration), **51353703339** (the BL priority phase passed with the exact
windows, then the P phase's advanced-connector place failed; the loop was instrumented and the
next run placed it).

### In game (phase BL, quoted from run 51365099337 `e2e-human.log`, EXIT:0)

```
  east entry after the shift-right click: XNet controller at 1,100,1: channel 0 4,100,0 east insert, 1 item every 10 ticks, priority 1, filter all, single
  priority 1 window: east 10, south 0 (source 0)
  east entry after the wrap: XNet controller at 1,100,1: channel 0 4,100,0 east insert, 1 item every 10 ticks, priority 0, filter all, single
  wrapped window: east 0, south 10 (source 0)
```

With east's priority at 1 it outranked south and took all ten stone; nine more clicks wrapped it
back to 0 and, at equal priority, the south side (which sorts first by key) took all ten. The
counterfactual is the family run above, which inverts the east readback and fails with `EXIT:1`.

Visual: screenshots read-open 18 frame(s), sha256 4c8c7d6bd797fa8540fed8ac28e51bbc3dedbf06b6915e974ba02c3ae2c3b4f7 (xnet-connectorpriority in run 51365099337: the open two-row XNet Connector menu, six lime side dyes in the first row and the empty filter row, the chat behind listing the connector entries at priority 0/1, agreeing with the parsed readback; every other frame agrees with its phase's parsed assertions and the per-frame verdicts plus the full sha256 list are in ports/_shared/evidence/xnet/shots-51365099337/visual-verdict.txt and shots-manifest.txt), verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Coverage for the connector screen's per-side priority widget

| Family in the jar | State |
|---|---|
| the per-side `TAG_PRIORITY` field (`ItemConnectorSettings.createGui:191`) | `tested` (BL: the east entry reads priority 1 after the shift-right click; unit: the click mapping) |
| `update`'s priority store (`:326`) | `tested` (BL: the saved priority drives the next windows; unit: the cycled value survives save/load) |
| `updateCache`'s priority sort (`:480`) | `tested` (BL: east at 1 takes all ten, south at 0 none; after the wrap south takes all ten) |
| the editor's remaining widgets (type filter, name field, copy/paste) | `not ported` (the reduced menu carries the priority on the side slot - see the limits) |

### Upstream defects fixed

**None found in this slice.** The click stores one integer on one side's settings and the channel sorts by it each operation; nothing contradicts.

### Limits this slice adds

- The priority is carried on the first-row side slot's shift-right click, not an integer widget:
  the pin's server-built menu has no text or number field, so the gesture is the widget.
- The cycle is 0..9 (ten values, as the reduced widget defines it); a saved value outside that
  range restarts at 0. The command `/xnet priority` still stores any integer.
- The click cycles every item entry naming that connector+side (the same reach as the per-side
  filter and mode); a per-channel difference stays `/xnet ... <channel> ...`.

### Ladder (0.2.48), hosted

| Step | Result |
|---|---|
| runtime RED | exactly the two new tests failed, `EXIT:101` - run 51344232242 |
| runtime GREEN | **149 passed**, `EXIT:0` - run 51365099337 `unit.log` |
| fmt / clippy | `EXIT:0` both (0 warnings) - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 216,959 B - `package-manifest.txt` |
| check | `xnet 0.2.48 (native-mod, ...)`, `CHECK_EXIT=0` - `package-check.log` |
| fits | `c666da0  made for`, `FITS_EXIT=0` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 51365099337) |
| selftest (generic) | inverted leg FAIL "(selftest, must fail)", `EXIT:1` - `e2e-selftest.log` (run 51365099337) |
| selftest (connectorpriority) | FAIL naming the east priority readback, `EXIT:1` - run 51378497389 |

**Package.** `ports/xnet/xnet.hmod` **0.2.48**, **216,959 B**, sha256
`60cbacf98e8bd8dc1c119d913fdea2cf0b475a6a16c9f81df9457edd216cdd68`, two builds byte-identical
(`BUILD1_SHA256 == BUILD2_SHA256`), check exit 0, fits `c666da0 made for`. Deployed to the port
root by `gh-slice.sh mirror` (hosted manifest sha verified, `package-deployed.txt`). Not published
here; no registry entry or PR touched.

Changelog (0.2.48, for the registry record):

> **0.2.48 - the connector screen's per-side priority widget, re-cut at Horizon c666da0.** A
> shift-right click on a side slot in the connector screen cycles that side's item channel entry
> priority 0..9 (the `TAG_PRIORITY` integer field upstream draws in the same per-side editor), and
> the channel re-sorts its inserters by priority on every operation. Proven hosted: with east at
> priority 1 it took all ten stone while south took none, and after the wrap back to 0 south took
> all ten; the `SELFTEST=connectorpriority` leg inverted the readback with `EXIT:1`. Re-cut to
> Horizon `c666da0` + mixins `4b21053b`: `PlacementContext.source` instead of `yaw`,
> `ModEnergyBuffer.facing`, and a load-only parent-item shim in the e2e (four carried recipes name
> `rftoolsbase:machine_frame`); 149 tests, fmt/clippy/package x2/check/fits `EXIT:0`, e2e PASS
> `EXIT:0`, the generic inverted SELFTEST `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Wirelessowner - the wireless router's owner pairing (0.2.49)

*Gap line closed*, from `## Slice boundary and gaps` item 4 ("Wireless routers' full subsystem") and
the 0.2.13 wireless coverage row "owner public/private pairing | not ported":

> owner public/private pairing

Pin unchanged: the port was already re-cut to Horizon `c666da0` + mixins `4b21053b` by 0.2.48, and
this slice builds the same pin (no re-cut, no double bump). Parent facts: the registry on `main`
headed at **0.2.48** (published 2026-12-23, sha `60cbacf9…`, PR #3776) before the bump, with no open
`submit/xnet-*` PR, so **0.2.49** is this slice's version. `licence-gate` exit 0 (MIT rank 0),
`dispatch-gate` exit 0 (ours on main -> Update).

### The gate (upstream measured, file and line)

Read from the public repo `McJtyMods/XNet` at `559b1d9` (already cloned for earlier slices, deleted
after the findings; no code copied):

| Rule | Upstream | Here |
|---|---|---|
| the channel key | `WirelessChannelKey(name, channelType, owner)` (`multiblock/WirelessChannelKey.java`) | the owner key of a publication: `wireless_owner_key(public, owner)` |
| what a publisher files under | `publishChannels`: owner = `publicAccess ? null : getOwnerUUID()` (`TileEntityWirelessRouter.java:244`) | a private publication is keyed by the router's saved owner; a public one or an unowned one by none |
| who sees a channel | pull side `forEachChannel(owner)`: `owner == null` keys plus `key.owner() == owner` (`XNetWirelessChannels.java`) | `wireless_visible(key_owner, router_owner)` |
| the public toggle | `WirelessRouterData(publicAccess)`, default private (`data/WirelessRouterData.java:EMPTY`) | saved `access` key, default private, `/xnet access <pos> <public|private>` |
| the owner | the placer's UUID (`getOwnerUUID`), applied by `Block.setPlacedBy` | `set_placed_by` part saves the placer's UUID as 32 hex; `/xnet owner <pos> <owner|->` overrides |

Pin surface: `BlockPart::set_placed_by` (`SetPlacedByEvent` level/pos/state/placer/stack) and
`EntityRef::known_uuid`, both stamped at `c666da0`; the menu, command and block-entity compound are
the existing ones. No new capability or block.

### Red -> green

Three unit tests were written first against stubs of the old behaviour (`wireless_owner_key`
answering `None`, `wireless_visible` answering `true`, `parse_access` answering `None`):

- `a_private_publication_is_keyed_by_its_owner_and_a_public_one_by_none`
- `a_wireless_publication_is_visible_to_its_owner_or_when_public`
- `the_access_word_is_public_or_private`

RED: hosted run **51400761112** - `fmt EXIT:0`, `cargo test EXIT:101`, exactly the three new tests
failing (`149 passed; 3 failed`), e2e skipped by `needs: ladder`.

GREEN: hosted run **51413014728** - **152 passed**, `EXIT:0`; fmt and clippy `-D warnings` `EXIT:0`;
package x2 byte-identical; check `CHECK_EXIT=0`; fits `FITS_EXIT=0`.

The attempts between RED and GREEN, kept as the record: **51405065154** (`fmt EXIT:1`, two rustfmt
diffs), **51406516781** (`cargo test EXIT:101`: `entity_known_uuid` is not a ServerHost method -
the typed call is `EntityRef::known_uuid` - and `Tag::String` takes a `JavaString` from `&str`,
not `String`), **51407787576** (clippy `needless-late-init` on the command's read-back),
**51408677781** (ladder green, e2e red: the owner window moved 0 because the wired router on the
routing network had been unpublished, and `routed_entries` is gated on it publishing the remote
colour before the wireless path is tried - the scenario now keeps it publishing blue).

### In game (phase AA owner windows + phase P placement, quoted from run 51413014728 `e2e-human.log`, EXIT:0)

```
  XNet wireless router at 28,101,10: published blue, antenna range 100, owner alice, private
  XNet wireless router at 29,101,11: published blue, antenna range 100, owner alice, private
  owner window (alice publication, alice router): blue sink +10 stone
  XNet wireless router at 29,101,11: published blue, antenna range 100, owner bob, private
  guest window (alice publication, bob router): blue sink +0 stone
  public window (public publication, bob router): blue sink +10 stone
  re-owned window (alice publication, alice router): blue sink +10 stone
  placed wireless router owner: fa62ace54fd53cf69c3f3128b90c2111
```

Each window is a frozen 120 FE charge drained to 0, the source chest refilled to 64 and the blue
sink counted before/after: the owner's private publication moves exactly 10, a guest-owned router
reaches nothing, a public publication reaches the guest, and re-owning the router moves 10 again.
Phase P places the wireless router with the player and reads the placer's UUID back from the block
entity (the same text `/xnet owner` accepts), then restores the saved owner. Phase D relaunches the
world and asserts the owners still read (`owner alice, private` on both routers).

Counterfactual: `SELFTEST=wirelessowner` in run **51426997598** -
`FAIL: SELFTEST: the guest-owned router moved 0 stone while the owner's private publication was in reach, so the check is alive (selftest: must fail)`,
`EXIT:1`; the generic inverted `SELFTEST=1` leg in the green run ends `EXIT:1` too.

Visual: screenshots read-open 19 frame(s), sha256 10cf87f517663afc1c247ca17c0da2b3d8c2ebb8b2da8f0e2b1a50a9f43245c9 (xnet-wirelessowner in run 51413014728: the post-teleport wireless/controller view with the routing controller readback in chat, agreeing with the parsed owner-pairing window; every other frame agrees with its phase's parsed assertions and the per-frame verdicts plus the full sha256 list are in ports/_shared/evidence/xnet/shots-51413014728/visual-verdict.txt and shots-manifest.txt), verdict recorded, PNGs deleted; the inversion run's 19 frames (run 51426997598) were read-open against that run's parsed assertions too, verdict recorded (sha256 list in ports/_shared/evidence/xnet/shots-51426997598/visual-verdict.txt) and the PNGs deleted.

CI: backend=github (ROUTE_DECISION backend=github kind=full run=51413014728 runner_label=ubuntu-24.04); single backend: no other backend tried

### Coverage for the wireless owner pairing

| Family in the jar | State |
|---|---|
| `WirelessChannelKey(name, type, owner)` | tested (AA owner window +10; unit: the owner key) |
| `WirelessRouterData.publicAccess` (default private) | tested (AA public window +10 for the guest; unit: the access word) |
| pull-side visibility (`forEachChannel(owner)`) | tested (AA guest window +0 and re-owned +10; unit) |
| the placer as owner (`getOwnerUUID` via `Block.setPlacedBy`) | tested (P: `placed wireless router owner: fa62ace…`; D: survives the relaunch) |
| global registry store/tick, per-channel FE costs | not ported (the saved state is still read directly; unchanged) |

### Limits this slice adds

- The global registry is still not modelled: the owner+colour key is compared from the two
  routers' saved state, one pairing direction (the remote publication must be visible to the
  routing-side router's owner; upstream pulls with the wired router's owner, which this reduced
  model does not have).
- `/xnet owner` and `/xnet access` stand in for the wireless router GUI that upstream uses to
  toggle `publicAccess`; the owner is the 32-hex UUID at placement and any word an operator sets.
- A router with no owner saved is indistinguishable from a public one, as upstream's null placer
  UUID makes it.

### Ladder (0.2.49), hosted

| Step | Result |
|---|---|
| runtime RED | exactly the three new tests failed, `EXIT:101` - run 51400761112 |
| runtime GREEN | **152 passed**, `EXIT:0` - run 51413014728 `unit.log` |
| fmt / clippy | `EXIT:0` both - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 219,943 B - `package-manifest.txt` |
| check | `CHECK_EXIT=0` - `package-check.log` |
| fits | `FITS_EXIT=0` at `SDK_PIN=c666da0ce8…` - `package-fits.log` |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 51413014728) |
| selftest (generic) | inverted leg FAIL, `EXIT:1` - `e2e-selftest.log` (run 51413014728) |
| selftest (wirelessowner) | `FAIL: SELFTEST: the guest-owned router moved 0 stone…`, `EXIT:1` - run 51426997598 |
| shot gate | `SHOT_GATE=PASS … frames=19` - run 51413014728 |

**Package.** `ports/xnet/xnet.hmod` **0.2.49**, **219,943 B**, sha256
`cadac47596f806c89fad573b7ead3503fc5fd3019ddf796320324a5257e9ca66`, two builds byte-identical,
check exit 0, fits at `c666da0`. Deployed to the port root by `gh-slice.sh mirror` (hosted manifest
sha verified, `package-deployed.txt`). Not published here; no registry entry or PR touched.

Changelog (0.2.49, for the registry record):

> **0.2.49 - the wireless router's owner pairing.** A wireless publication is now filed under its
> owner (the player who placed the router, or what `/xnet owner` sets), and a router only reaches
> the public publications plus its own owner's - upstream's `WirelessChannelKey(name, type, owner)`
> and pull-side `forEachChannel`. `/xnet access <pos> <public|private>` is the GUI toggle's
> stand-in, and `/xnet info` reads the owner and access back. Proven hosted: with both routers
> owned by alice the private publication moved exactly 10 stone, a bob-owned router reached
> nothing, a public publication reached bob's 10, and re-owning the router moved 10 again; the
> `SELFTEST=wirelessowner` leg inverted the guest readback with `EXIT:1`. 152 tests,
> fmt/clippy/package x2/check/fits `EXIT:0`, e2e PASS `EXIT:0`, the generic inverted SELFTEST
> `EXIT:1`.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Wirelesscost - the wireless router's FE buffer and per-tier publish cost (0.2.51)

*Gap line closed*, from `## Slice boundary and gaps` item 4 ("Wireless routers' full subsystem") and the
0.2.13 wireless coverage row "global registry, tick publishing, per-channel FE costs | not ported (saved-colour
pass reads directly; no tick/FE)":

> the wireless router's own FE buffer and the per-tier publish cost (`Config.wirelessRouterRfPerChannel`)

Pin: the port was re-cut to the campaign pin **Horizon `ee172b7b26ebc080a62d0914363e5e3c4de68c84` + mixins
`4b21053b491513f3991272cca1898e39889de06c` + launcher 0.2.123, game 26.4.1** (`ports/tools/repin-port.sh xnet
--bump patch --apply`, version 0.2.50 -> **0.2.51**; the registry on `main` headed **0.2.49**, PR #3826 merged
2026-12-23, with no open `submit/xnet-*` PR before the bump). `licence-gate` exit 0 (MIT rank 0), `dispatch-gate`
exit 0 (ours on main -> Update).

### The upstream rule (file and line)

Read from the public repo `McJtyMods/XNet` at `559b1d9` and the pin's `Config.java` defaults (no code copied):

| Rule | Upstream | Here |
|---|---|---|
| buffer | `TileEntityWirelessRouter` holds a 100,000 FE buffer (`Config.wirelessRouterMaxRF`, `:81-84`), inserts at most 5,000 FE a tick (`wirelessRouterRfPerTick`, `:85-87`) | `lib.rs` `registrar.block_energy(&wireless, ModEnergyBuffer{100000, 5000, receive-only})`; `energy_at`/`write_energy` keep the amount in the BE's saved `energy` int (the pin's buffer store) |
| per-channel publish cost | `publishChannels(TileEntityRouter, NetworkId)`: for each published channel, if `Config.wirelessRouterRfPerChannel[tier] <= energyStored`, consumes it and transmits (`TileEntityWirelessRouter.java:260-292`) | `pay_wireless_publish(host, run, pos, channels)` in `src/network.rs` |
| the tiers | `Config.java:88-96`: tier 1 **20 FE**, tier 2 **50 FE**, infinite dish **200 FE**; `getAntennaTier`/`getAntennaRange` (`:123-148`) = 100 blocks (one antenna), 500 (two), `Integer.MAX_VALUE` (dish) | `runtime.rs` `WIRELESS_PUBLISH_COST_TIER1_FE/TIER2_FE/INF_FE` = 20/50/200, `wireless_publish_cost(range)` (checks `i32::MAX` before the range matches) |
| publish cycle | `tickServer` `counter = 10` (`:108-115`), so the router republishes every 10 ticks and pays each published channel once per cycle | `runtime.rs` `publish_cycle(game_time) = game_time / 10`; `Controllers::paid_publish_cycle`/`remember_publish_cycle` records the last paid cycle per (level, router) so a cycle pays once |
| where the cost bites | the wireless bridge only works while the publishing router can pay | `routed_entries`: `pay_wireless_publish` returns false with an empty buffer, so the wireless bridge adds no remote inserter and the channel moves nothing |

`Config.java:81-96` defaults (read from the jar-derived source): `wirelessRouterMaxRF` 100000,
`wirelessRouterRfPerTick` 5000, `wireless1RfPerChannel` 20, `wireless2RfPerChannel` 50,
`wirelessInfRfPerChannel` 200.

### What changed

- **`src/runtime.rs`**: `WIRELESS_PUBLISH_COST_TIER1_FE` (20), `WIRELESS_PUBLISH_COST_TIER2_FE` (50),
  `WIRELESS_PUBLISH_COST_INF_FE` (200), `wireless_publish_cost(range) -> Option<u32>`,
  `publish_cycle(game_time) -> u64`; **three** unit tests (`a_wireless_router_pays_its_antenna_tiers_publish_cost`,
  `the_publish_cycle_is_ten_ticks`, plus the recipe-shape test carried from 0.2.50) -> **154 tests** total.
- **`src/network.rs`**: `pay_wireless_publish` pays `cost * channels` from the wireless router's own buffer
  (once per 10-tick cycle); `routed_entries` calls it when the pull resolves and only adds the remote
  inserters when the publication is funded.
- **`src/lib.rs`**: the wireless router declares the pin's energy buffer (`ModEnergyBuffer` 100,000 FE,
  receive 5,000/tick, all faces, no extract); **ee172b7 API migration**: `ModEnergyBuffer` lost its `facing`
  field and `Registrar::block_energy_facing(&block, property)` took over the facing declaration, so the
  controller calls `registrar.block_energy_facing(&controller, "facing")` and the connector/advanced/wireless
  buffers are world-fixed without a field.
- **`tools/e2e.sh`**: the AA2 phase (wirelesscost): a fresh wireless router reads `energy 0/100000 FE`; a
  frozen controller window moves **+0**; after `/xnet charge 29 101 11 120` reads `energy 120/100000 FE`,
  and +500 (620), the same window moves **+10**; `SELFTEST=wirelesscost` inverts the drained readback.
  Two harness fixes found by the runs: (a) the AA phase leaves the wired router at `28,101,11` publishing
  `red` for the D relaunch, and `routed_entries` checks the wired router's colour before the wireless
  path, so AA2 restores it to `blue` and ends back on `red`; (b) the AD-phase controller at `45,101,12`
  stood where the P phase teleports the player (`45.5,101,12.5`) to place the yellow cable, so the P
  colour loop clears it first. Defaults re-pointed to the new pin (`CTL` `horizon-ee172b7`, `RES` 26.4.1).
- **`assets/xnet/models/block/{connector_core,connector_arm,cable_core,cable_arm}.json`**: the face `texture`
  values used raw resource paths (`xnet:block/connector_side` / `xnet:block/netcable`); the pin's
  `ResolvedCuboidModel::material` looks a face up in the model's own `textures` slot map (a `#name`
  reference), so every cable, connector, antenna and wireless-router block rendered the magenta/black
  missing-texture checker in game. The four models now reference `#texture`.
- **`horizon-mod.toml`, `Cargo.toml`**: re-pinned to `ee172b7` / `4b21053b` / `26.4.1`, version **0.2.51**
  (the repin bump from 0.2.50; 0.2.51 is unused on `main`).

### Red -> green

| Run | What | Result |
|---|---|---|
| **51439810601** | RED (unit tests at 0.2.50, before the implementation existed) | `fmt EXIT:0`; `cargo test EXIT:101` (16 `E0425` compile errors: `WIRELESS_PUBLISH_COST_TIER1_FE`, `wireless_publish_cost`, `publish_cycle` not found); e2e skipped by `needs: ladder` |
| 51442816645 | intermediate | ladder red on `fmt --check` (3 rustfmt diffs) |
| **51654029812** | re-cut to ee172b7, ladder green, e2e red | 154 passed; e2e `FAIL: the charged wireless router moved 0 stone, expected exactly 10` (the wired router published red at AA2) |
| **51667017824** | ladder green, e2e red | 154 passed; e2e `FAIL: cannot place xnet:netcable_yellow` (AD controller at 45,101,12 occluded the P placement) |
| **51671206378** | green on 0.2.51 (pre-model-fix) | ladder+e2e success; frames showed the missing-texture checker on the antenna stack -> model fix |
| **51707056897** | **GREEN** (head `49f5530`) | ladder success, e2e success `EXIT:0`; 154 tests; generic inverted `SELFTEST=1` leg `EXIT:1` (`FAIL: SELFTEST: the channel moved 16 stone in 160 ticks, so the check is alive (selftest: must fail)`); package 222,155 B x2 identical; `SHOT_GATE=PASS frames=19` |
| **51711829707** | **family counterfactual** `SELFTEST=wirelesscost` (workflow_dispatch, same head `49f5530`) | default leg PASS `EXIT:0`; selftest leg `FAIL: SELFTEST: the wireless router with an empty FE buffer still moved 0 stone, so the check is alive (selftest: must fail)` `EXIT:1`; same package 222,155 B; `SHOT_GATE=PASS frames=19` |

### In game (quoted from run 51707056897 `e2e-human.log`, EXIT:0)

```
== AA2: the wireless router's own FE buffer funds its publication (wirelesscost) ==
  XNet wireless router at 29,101,11: published blue, antenna range 100, owner alice, private, energy 0/100000 FE
  XNet: charged 27,101,11 with 120 FE (120 FE stored)
  wireless cost window (router buffer empty): blue sink +0 stone
  XNet wireless router at 29,101,11: published blue, antenna range 100, owner alice, private, energy 120/100000 FE
  XNet: charged 29,101,11 with 500 FE (620 FE stored)
  XNet: charged 27,101,11 with 120 FE (120 FE stored)
  wireless cost window (router charged): blue sink +10 stone
```

The window is a frozen routing controller (120 FE charge drained to 0 by `drain_frozen` while its channel
attempts its operations); with the wireless router's buffer at 0 the bridge is not funded and the blue sink
gains 0; with the router charged the bridge is funded for all cycles and the sink gains exactly 10.

Visual: screenshots read-open 19 frame(s), sha256 2de654c021dab9eef8a9dfa284f2d6a58717c6a89070903b711bc7325ade0954 (xnet-wirelessowner, primary run 51707056897: the textured wireless router/antenna stack and blue cables with the routing controller chat readback; the full 19-frame sha256 list incl. 7de98b9717ea6814d41a8cc0f074c295137395e3289548f40fef53405c221b89 xnet-screens is in ports/_shared/evidence/xnet/shots-51707056897/visual-verdict.txt and shots-manifest.txt; every frame agrees with its phase's parsed assertions), verdict recorded, PNGs deleted; the counterfactual run 51711829707's 19 frames were read-open against that run's parsed assertions too (xnet-wirelessowner sha256 74d556d018128f3b5c1f00090770132a1b7212302c2fab6f126e2c0cf6e7ab8e; verdict + full list in ports/_shared/evidence/xnet/shots-51711829707/visual-verdict.txt), verdict recorded, PNGs deleted.

CI: backend=github (ROUTE_DECISION backend=github kind=full run=51707056897 runner_label=ubuntu-24.04); single backend: no other backend tried

### Coverage for the wireless router's FE buffer and publish cost

| Family in the jar | State |
|---|---|
| `Config.wirelessRouterRfPerChannel` 20/50/200 FE by antenna tier | tested (unit: `a_wireless_router_pays_its_antenna_tiers_publish_cost`; in-game AA2: tier-1 router with 2 published routers on the routing network paid 20 x 2 = 40 FE per 10-tick cycle out of its own buffer) |
| `Config.wirelessRouterMaxRF` 100,000 FE / `wirelessRouterRfPerTick` 5,000 | tested (in-game: `/xnet charge 29 101 11 120` -> `energy 120/100000 FE`, +500 -> 620) |
| the 10-tick publish cycle (`counter = 10`, pay once per cycle) | tested (unit: `the_publish_cycle_is_ten_ticks`; in-game: the charged window pays on each of its cycles) |
| antenna tier ranges 100 / 500 / infinite | tested at the unit level (existing `antenna_range` tests); tier 2 and the dish cost are unit-only (50/200) |
| the global `XNetWirelessChannels` saved-data registry | not ported (saved per-router state read directly; unchanged) |

### Limits this slice adds

- The cost is charged in the reduced bridge model: `channels` counts the published routers on the routing
  network (upstream pays per published channel of each router the controller network publishes).
- The publish cost is paid only when the bridge is actually pulled (a routing channel with a matching remote
  colour); a router publishing without a pull pays nothing here.
- Only the tier-1 cost (20 FE) is exercised in game; the tier-2/dish costs (50/200) are unit-proven.
- The model fix corrects the four carried replacement models' face texture references (they had been raw
  paths); the custom OBJ models of the jar remain replaced by the cube+arm models from earlier slices.

### Ladder (0.2.51), hosted

| Step | Result |
|---|---|
| runtime RED | run 51439810601 `cargo test EXIT:101` (16 `E0425`), e2e skipped |
| runtime GREEN | **154 passed**, `EXIT:0` - run 51707056897 `unit.log` |
| fmt / clippy | `EXIT:0` both, 0 warnings - `fmt.log`, `clippy.log` |
| package build x2 | byte-identical (`BUILD_CMP=identical`), 222,155 B - `package-manifest.txt` |
| check | `CHECK_EXIT=0` (`xnet 0.2.51 (native-mod, format native-1/ee172b7.../4b21053b..., for 26.4.1)`) |
| fits | `FITS_EXIT=0` (`ee172b7  made for`) |
| in game (PASS) | **PASS + `EXIT:0`** - `e2e-human.log` (run 51707056897) |
| selftest (generic) | inverted leg FAIL, `EXIT:1` |
| selftest (wirelesscost) | `FAIL: SELFTEST: the wireless router with an empty FE buffer still moved 0 stone, so the check is alive (selftest: must fail)`, `EXIT:1` - run 51711829707 |
| shot gate | `SHOT_GATE=PASS frames=19` - runs 51707056897 and 51711829707 |

**Package.** `ports/xnet/xnet.hmod` **0.2.51**, **222,155 B**, sha256
`76fb62c73d3dbf469097fe50e8fc0f3eb3e4f59b9fd240f95456523143de93ee`, two builds byte-identical,
check exit 0, fits at `ee172b7`. Deployed to the port root by `gh-slice.sh mirror`.

Changelog (0.2.51, for the registry record):

> **0.2.51 - the wireless router's FE buffer and per-tier publish cost.** The wireless router now declares
> its own 100,000 FE buffer (receive 5,000/tick) and pays the jar's per-published-channel cost - 20 FE at
> tier 1, 50 at tier 2, 200 with the dish - out of that buffer once per 10-tick publish cycle; an unfunded
> bridge publishes nothing, a charged one funds the window. `SELFTEST=wirelesscost` inverts the drained
> readback. Also re-cut to the campaign pin ee172b7 (game 26.4.1), with the pin's `block_energy_facing`
> migration and the four carried replacement models' face texture references fixed (`#texture`) so cables,
> connectors, antennas and wireless routers render their carried textures instead of the missing-texture
> checker. 154 tests, package 222,155 B sha256 `76fb62c7...`; hosted ladder/e2e green run 51707056897,
> `SELFTEST=wirelesscost` counterfactual 51711829707.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices
