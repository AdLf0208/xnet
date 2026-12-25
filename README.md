# XNet for Horizon

A Horizon port of [XNet](https://github.com/McJtyMods/XNet) 1.21-7.0.7 by McJty (MIT): a
controller, connectors and cables that move items, FE, fluids and redstone bits between
blocks on eight channels.

One file installs both halves: **`xnet.hmod`** is the SDK package — the blocks, items, models,
textures, lang, recipes, loot and tags under `assets/` and `data/`, and the Rust that runs them in
`src/`, compiled by the launcher against the pinned game build.

## What this port does

- **`xnet:controller`** — the network's controller. Eight channels of kind `none`, `item`,
  `energy`, `fluid` or `logic`, each with a distribution mode (`priority` or `roundrobin`), its
  own on/off switch (`/xnet channel <pos> <channel> enabled <on|off>`, or a right click on its
  slot in the controller screen; a disabled channel is skipped before its tick cost), its own
  name (`/xnet channel <pos> <channel> name <text>`, shown by `/xnet info`, `-`
  clears it) and connector/side entries carrying their own settings. It holds the jar's FE
  buffer and pays its channel and operation costs. Its `error` block state shows (and stops the
  controller) when a second controller shares its network, as upstream's ERROR property does,
  and its `facing` state follows the direction the player placed it from (the jar's blockstate
  rotates the model for all six faces). Its screen's second row carries one filter ghost slot
  per channel: a click with a carried stack writes that item on every item side of the
  channel, a click without one (or a right click) empties them, a shift click advances
  every item entry's index choice (Off, 1, 2, 3, 4, wrapping) so an entry can name one of the
  four indexed filters without `/xnet filterindex`, a shift-right click drops the shown
  filter entry from every item side so a multi-entry filter is edited down without
  `/xnet unfilter`, and a middle click flips every item side's blacklist (upstream's
  `TAG_BLACKLIST` toggle) so a whitelist becomes an exclusion without `/xnet blacklist`; its third row carries the
  four indexed filter ghost slots (a click writes the held item into one, a right click clears
  it, and an entry naming one with `/xnet filterindex` matches only what it holds); a
  shift-right click on a
  channel's own slot copies a used channel or pastes the saved one onto an unused channel, and a
  middle click removes it (back to `none`, dropping its entries).
- **The network** — `xnet:netcable` and `xnet:connector` in every cable colour, advanced
  connectors, routers, wireless routers, antennas, facades and the two redstone proxies. The
  controller owns the network of the connector it touches, as upstream's
  `findNeighbourConnector` requires.
- **The channels** — items (single/stack/count, stock counts, filters with the jar's tag,
  metadata and NBT matching toggles, an entry's index into the controller's four indexed filters,
  priority or round robin, and the extract-mode slot cursor `first`/`rnd`/`order`), FE at per-side
  rates and stock levels, fluids with a filter and stock levels, and logic sensors and outputs
  (sixteen colour bits, boolean and stateful filters, the impulse modifier).
- **The shared redstone gate** — every connector entry can be gated on the redstone power
  reaching its connector: `ignored`, `off` (open only while unpowered), `on` (open only while
  powered) or `pulse` (open once per rising edge) — and on the controller's colour mask: an
  entry names up to four colours and runs only while the controller's mask, derived from its
  channels' sensor colours, holds all of them.
- **The connector sides** — each connector's six sides carry the jar's enabled mask
  (`ConnectorData`, all on by default), saved on the block entity and set with
  `/xnet side <pos> <side> <on|off>` (the connector screen's direction toggles); a disabled
  side cannot host a new channel entry. The connector screen's first row carries the six
  sides: a click toggles the side's arm, and a shift click flips that side's item entry
  between insert and extract (upstream's per-side `TAG_MODE` choice,
  `ItemConnectorSettings`). Its second row carries one filter ghost slot per side: a click
  with an item writes it on that side's item entry, a right click clears it (upstream's
  per-side ghost filter grid).
- **The commands** — `/xnet info` reads a controller's network, channels and connector sides (or
  a connector's channels), and the `/xnet ...` editors set every channel and entry setting
  (operator level 2), standing in for the screens.

## What it does not do yet

The full widget screens (a reduced controller and connector screen exist), the wireless
pairing registry, facade mimic rendering, the terminal, and the recipe unlock
advancements. The controller recipe needs the parent
`rftoolsbase` package's `machine_frame`. The full list, with the reason for each, is in
[`notes.md`](notes.md#slice-boundary-and-gaps).

## Building and testing

The package pins SDK nightly `ee172b7b26ebc080a62d0914363e5e3c4de68c84` and horizon-mixins
`4b21053b491513f3991272cca1898e39889de06c` (`horizon-mod.toml`, game 26.4.1). Slices run through the hosted
pipeline (`ports/tools/gh-slice.sh prepare|dispatch|watch|mirror xnet`, branch
`test/github-actions-xnet`): the GitHub workflow runs the ladder (fmt, clippy, the runtime
tests and the package build twice), `cargo horizon-mod check`/`fits`, and the in-game scenario,
then deploys the delivered `.hmod`.

The in-game scenario is [`tools/e2e.sh`](tools/e2e.sh); its recipe phase is
[`tools/craft_check.py`](tools/craft_check.py).

## Licence

MIT, as upstream. The upstream copyright and licence travel in [`LICENSE`](LICENSE) and
[`LICENSE-NOTICE.md`](LICENSE-NOTICE.md), and inside the `.hmod`. Local-only until the maintainer
approves publishing.
