# XNet for Horizon

A Horizon port of [XNet](https://github.com/McJtyMods/XNet) 1.21-7.0.7 by McJty (MIT): a
controller, connectors and cables that move items, FE, fluids and redstone bits between
blocks on eight channels.

One file installs both halves: **`xnet.hmod`** is the SDK package — the blocks, items, models,
textures, lang, recipes, loot and tags under `assets/` and `data/`, and the Rust that runs them in
`src/`, compiled by the launcher against the pinned game build.

## What this port does

- **`xnet:controller`** — the network's controller. Eight channels of kind `none`, `item`,
  `energy`, `fluid` or `logic`, each with a distribution mode (`priority` or `roundrobin`) and
  connector/side entries carrying their own settings. It holds the jar's FE buffer and pays its
  channel and operation costs.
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

The package pins SDK nightly `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` and horizon-mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`horizon-mod.toml`). Slices run through the hosted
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
