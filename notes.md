# XNet → Horizon — slice 1: the item channel

> **Current package: 0.2.15** — the controller screen at pin `7ec3f5b`:
> right-clicking a controller opens its screen (parsed slots list the
> eight channel kinds exactly), and one click on channel 0's slot
> cycles it to energy with the menu redrawn and `/xnet info` changed
> by exactly that (see [`## Screens`](#screens--the-controller-screen-lists-and-cycles-0215)
> at the end; screenshot read-opened in-run and agreeing). The
> connector screen is `blocked(no connector editor surface)` this
> slice. In that run the fluid (Q) and logic (R) pair legs are green
> and the energy (H) leg is `blocked(parent-pin)` — fluxnetworks still
> pins `11cd443`. 0.2.14 (facades and proxies) is below it, 0.2.13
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
| The connector's enabled sides (`ConnectorData`, all six on) | not modelled | upstream gates the *visual* arm and `isConnectable`; a channel entry's side comes from the controller screen either way |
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
   (`## Logicchannel2`) — all four channel kinds now move their payload.
2. **The advanced connector's remaining surfaces** (its energy/fluid rate
   caps and the advanced access-side rule). The block, item, FE buffer and
   5-tick floor landed in 0.2.8 (`## Advancedconnector`); the per-colour
   advanced pairs landed in 0.2.11 (`## Advancedcolours` below).
3. **The connector screen and the full controller screen** (widgets,
   filter slots, copy/paste). The reduced controller screen landed in
   0.2.15 (`## Screens` below); the connector screen is
   `blocked(no connector editor surface)` there.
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
7. **The recipe unlock advancements** (`data/xnet/advancement/recipes/misc/*`, 38 files) — the
   recipes craft, the recipe book does not unlock them.
8. **The controller recipe's `rftoolsbase:machine_frame`** resolves only with our `rftoolsbase`
   port loaded; alone, that recipe cannot match (upstream has the same mandatory dependency).

Known limits: the controller has no `facing`/`error` state and the cable/connector draw no arm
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
| fluid channel: mB transport extractor→inserter at the entry rates (cost 1 FE/tick + 2 FE per due operation every speed×10 ticks, drain stop, reseed resume; persisted across relaunch) | `tested` (Q, Q2, D; named pair: two industrialforegoing animal ranchers, see `## Fluidchannel2`) |
| logic channel (transport on a channel) | `blocked(no SIGNAL-answering block pair in measured trees)` (gap 1 remainder; gate measured upstream threshold semantics instead of level transport — see `## Logicchannel gate`) |
| advanced connector | `not ported` (gap 2) |
| controller and connector screens | `not ported` (gap 3) |
| the other four cable colours, routers, wireless routers | `not ported` (gap 4) |
| antennas, facades, redstone proxy | `not ported` (gap 5) |
| `ExtractMode.RND`/`ORDER`, the tag/meta/component filter toggles, redstone gates | `not ported` (gap 6, the rest of it) |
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
| enabled | `ChannelInfo.java:84-87,100-102,113-115`: enabled unless type `none` (entries or not; screen toggle not ported) | `runtime::enabled_channels` counts non-`none` kinds |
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

## Next slice

- **Family:** the connector screen (gap list item 3 remainder):
  right-clicking a connector opens a screen listing that connector's
  entries across channels, with one click action changing an entry
  setting. The controller screen landed in 0.2.15 on the server-menu
  route; the connector screen was
  `blocked(no connector editor surface)` there only for scope.
- **Why it fits the tier:** `client` with a `machines` core — same
  menu route just proven (open, parsed slots, click write, redraw,
  screenshot in the same leg); the new part is resolving one
  connector's slice of the controller's saved entries.
- **Gate first:** measure `GuiConnector` semantics upstream (which
  settings it edits per connector: mode, speed, priority, filter
  slots, stack mode) and state the minimal honest subset (entry list
  readback plus one click action, e.g. mode toggle insert/extract)
  before writing code.
- **In-game assertion that proves it:** right-clicking a configured
  connector opens its screen with slots parsed exactly (its entries'
  modes as set by command), one click toggles an entry insert to
  extract (or the gate-proven equivalent), the menu redraws, and
  `/xnet info` shows that entry changed by exactly that amount, with
  the command path as differential and a screenshot read-opened in
  the same leg agreeing. Counterfactual: `SELFTEST=connector-screen`
  fails naming the observed slot/setting value, `EXIT:1`, with AD,
  AB, AC, R, Q, craft and place legs green in the same run (H rejoins
  when fluxnetworks recuts to `7ec3f5b`).
