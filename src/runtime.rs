// XNet slice 1 — the item channel's pure logic (the standalone crate lib,
// injected into the game as `crate::game::xnet`). No game access lives here.
//
// Upstream a controller owns eight channels; a channel of type `item` holds
// connector/side pairs whose settings say whether they insert into or extract
// from the inventory on that side, how fast, at what priority and through which
// filter. A channel's tick walks its extractors and hands each operation's stack
// to the channel's inserters, highest priority first.

use std::collections::BTreeSet;

/// One of a block's six sides, in vanilla's `Direction.values()` order.
pub type Face = usize;

/// A block position, as the glue reads it from the level.
pub type Pos = [i32; 3];

pub const FACE_COUNT: usize = 6;

pub const DOWN: Face = 0;
pub const UP: Face = 1;
pub const NORTH: Face = 2;
pub const SOUTH: Face = 3;
pub const WEST: Face = 4;
pub const EAST: Face = 5;

/// `Direction.values()`'s names, which the commands and the readout use.
pub const FACE_NAMES: [&str; FACE_COUNT] = ["down", "up", "north", "south", "west", "east"];

/// Upstream `ChannelInfo.MAX_CHANNELS`: a controller edits eight channels.
pub const MAX_CHANNELS: usize = 8;

/// Upstream `TileEntityController.FILTER_SLOTS`: the controller's indexed
/// filters, four slots an item entry's `filterIndex` can name (1..4).
pub const INDEXED_FILTER_SLOTS: usize = 4;

/// The screen offers the tick interval in fives (`Constants.SPEEDS` 10..200,
/// `ADVANCED_SPEEDS` 5..200) and stores it divided by five, so only multiples
/// of five exist.
pub const INTERVAL_STEP: u32 = 5;

/// The fastest operation an advanced connector can be set to.
pub const MIN_INTERVAL: u32 = 5;

/// The slowest operation the screen offers.
pub const MAX_INTERVAL: u32 = 200;

/// `Config.maxRfAdvancedConnector`: FE the advanced connector stores
/// (`Config.java:101-103`). The normal connector stores 50,000
/// (`:98-100`), a tenth as much; this port declares a buffer only on the
/// advanced connector (the normal connector's buffer stays a gap).
pub const ADVANCED_CONNECTOR_CAPACITY_FE: u32 = 500_000;

/// The head of the speed list a connector kind offers: the normal
/// connector's `Constants.SPEEDS` starts at 10, the advanced connector's
/// `ADVANCED_SPEEDS` at 5 (`Constants.java:6-14`).
#[must_use]
pub const fn speed_floor(advanced: bool) -> u32 {
    if advanced { MIN_INTERVAL } else { 10 }
}

/// Clamp a requested tick interval to the speed list of a connector kind:
/// rounded down to a multiple of five, never below the list head (see
/// [`speed_floor`]), never above [`MAX_INTERVAL`].
#[must_use]
pub fn clamp_speed(ticks: u32, advanced: bool) -> u32 {
    let floor = speed_floor(advanced);
    let rounded = ticks - ticks % INTERVAL_STEP;
    rounded.clamp(floor, MAX_INTERVAL)
}

/// `Config.maxRfRateNormal`: the FE per tick ceiling of an energy entry on
/// a normal connector (`setup/Config.java:104-106`, read through
/// `getMaxRfRate(isAdvanced)` `:55-57`).
pub const MAX_ENERGY_RATE_FE: u32 = 10_000;

/// `Config.maxRfRateAdvanced`: the same ceiling on an advanced connector
/// (`Config.java:107-109`).
pub const ADVANCED_MAX_ENERGY_RATE_FE: u32 = 100_000;

/// `Config.maxFluidRateNormal`: the mB per operation ceiling of a fluid
/// entry on a normal connector (`Config.java:110-112`).
pub const MAX_FLUID_RATE_MB: u32 = 1_000;

/// `Config.maxFluidRateAdvanced`: the same ceiling on an advanced connector
/// (`Config.java:113-115`).
pub const ADVANCED_MAX_FLUID_RATE_MB: u32 = 5_000;

/// The rate ceiling of a channel kind on a connector kind: upstream's
/// `getMaxRfRate(isAdvanced)` / `getMaxFluidRate(isAdvanced)`
/// (`Config.java:55-61`), read by the energy channel's `getRateOrMax`
/// (`EnergyChannelSettings.java:288-296`) and the fluid screen
/// (`FluidConnectorSettings.java:156,171`). `None` for a kind that carries
/// no rate.
#[must_use]
pub const fn max_rate(kind: ChannelType, advanced: bool) -> Option<u32> {
    match kind {
        ChannelType::Energy => Some(if advanced {
            ADVANCED_MAX_ENERGY_RATE_FE
        } else {
            MAX_ENERGY_RATE_FE
        }),
        ChannelType::Fluid => Some(if advanced {
            ADVANCED_MAX_FLUID_RATE_MB
        } else {
            MAX_FLUID_RATE_MB
        }),
        _ => None,
    }
}

/// Clamp a requested rate to the ceiling of its channel kind on a connector
/// kind; a kind with no ceiling keeps the request. The port's `/xnet rate`
/// is the stand-in for the screen's rate field, so it enforces the range the
/// screen advertises.
#[must_use]
pub fn clamp_rate(kind: ChannelType, advanced: bool, requested: u32) -> u32 {
    match max_rate(kind, advanced) {
        Some(ceiling) => requested.min(ceiling),
        None => requested,
    }
}

/// `ItemConnectorSettings.speed = 2` with the screen's `speed * 5`: a fresh
/// connector moves one item every ten ticks.
pub const DEFAULT_INTERVAL: u32 = 10;

/// `StackMode.SINGLE`, the default: one item per operation.
pub const SINGLE_AMOUNT: u32 = 1;

/// The most one operation carries: `tickItemHandler`'s `maxamount` of 64, which
/// caps `StackMode.STACK`'s `getMaxStackSize()` and `COUNT`'s amount.
pub const OPERATION_CAPACITY: u32 = 64;

/// `ItemConnectorSettings.priority = 0`.
pub const DEFAULT_PRIORITY: i32 = 0;

/// The face's unit vector, as `Direction.normal()` gives it.
pub const fn face_normal(face: Face) -> [i32; 3] {
    match face {
        DOWN => [0, -1, 0],
        UP => [0, 1, 0],
        NORTH => [0, 0, -1],
        SOUTH => [0, 0, 1],
        WEST => [-1, 0, 0],
        EAST => [1, 0, 0],
        _ => [0, 0, 0],
    }
}

/// The position one step from `pos` through `face`.
pub const fn step(pos: Pos, face: Face) -> Pos {
    let [dx, dy, dz] = face_normal(face);
    [pos[0] + dx, pos[1] + dy, pos[2] + dz]
}

/// The side across a block from `face`.
pub const fn opposite(face: Face) -> Face {
    match face {
        DOWN => UP,
        UP => DOWN,
        NORTH => SOUTH,
        SOUTH => NORTH,
        WEST => EAST,
        EAST => WEST,
        _ => face,
    }
}

/// `Direction.fromYRot`: the horizontal direction a yaw looks toward, as a
/// quarter turn (`0` south, `1` west, `2` north, `3` east - yaw grows
/// clockwise seen from above, so turning right goes south -> west -> north ->
/// east). This is `Entity.getDirection()`: the entity's facing reads yaw
/// only, never pitch.
#[must_use]
pub fn horizontal_look(yaw: f32) -> Face {
    let quarter = (f64::from(yaw) / 90.0 + 0.5).floor() as i64;
    match quarter.rem_euclid(4) {
        0 => SOUTH,
        1 => WEST,
        2 => NORTH,
        _ => EAST,
    }
}

/// The controller's `facing` when a player places it: `BaseBlock
/// .getStateForPlacement` (McJtyLib, `RotationType.ROTATION`) sets
/// `FACING = OrientationTools.getFacingFromEntity(pos, placer)`, whose general
/// branch is the opposite of the placer's horizontal `Entity.getDirection()`,
/// so the block's front turns toward the player.
///
/// Its near-vertical override, UP when the placer's eye is more than two above
/// the position and DOWN when the position is above the eye, needs the
/// placer's position and eye height, which the pin's placement context does
/// not carry; only the horizontal rule is expressed here.
#[must_use]
pub fn controller_facing(yaw: f32) -> Face {
    opposite(horizontal_look(yaw))
}

/// The face of the inventory a connector reaches through, given the connector's
/// kind and the entry's side (the connector's face toward the inventory): a
/// normal connector reaches the inventory's face toward it (`side.getOpposite()`)
/// while an advanced connector reaches the connector's own side - upstream's
/// `getAccessSide`, where `getFacing()` is the saved facing override or, with
/// none, that side (`ItemChannelSettings.java:548-554`).
#[must_use]
pub const fn access_side(advanced: bool, side: Face) -> Face {
    if advanced { side } else { opposite(side) }
}

/// The face a command names (`down`..`east`), if it names one.
pub fn face_named(name: &str) -> Option<Face> {
    FACE_NAMES.iter().position(|known| *known == name)
}

/// What a channel carries. Upstream's `IChannelType` registry, reduced to
/// the kinds this slice knows: `none` (an unused channel), `item`, `energy`,
/// `fluid` and `logic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ChannelType {
    /// `noneChannelType`: the channel is unused.
    #[default]
    None,
    /// `xnet.item`: items move through it.
    Item,
    /// `xnet.energy`: FE moves through it.
    Energy,
    /// `xnet.fluid`: fluid moves through it.
    Fluid,
    /// `xnet.logic`: booleans move through it (sensors to outputs).
    Logic,
}

impl ChannelType {
    /// The kind a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "none" => Some(Self::None),
            "item" => Some(Self::Item),
            "energy" => Some(Self::Energy),
            "fluid" => Some(Self::Fluid),
            "logic" => Some(Self::Logic),
            _ => None,
        }
    }

    /// The kind's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Item => "item",
            Self::Energy => "energy",
            Self::Fluid => "fluid",
            Self::Logic => "logic",
        }
    }
}

/// A cable network's colour: upstream's `CableColor`
/// (`CableColor.java:7-12`). The block itself is colourless upstream — the
/// item carries the colour in — but this port registers per-colour blocks
/// (the blue pair kept its original ids), so the glue reads a position's
/// colour off its block identity. `Blue` is the default: every network
/// built before colours existed is blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CableColor {
    /// The original network colour; existing blocks keep its ids.
    #[default]
    Blue,
    /// The second network colour carried this slice.
    Red,
    /// Third colour (enum only this slice; no blocks yet).
    Yellow,
    /// Fourth colour (enum only this slice; no blocks yet).
    Green,
    /// The routing colour (enum only this slice; routers stay a gap).
    Routing,
}

impl CableColor {
    /// The colour a command or readout names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "blue" => Some(Self::Blue),
            "red" => Some(Self::Red),
            "yellow" => Some(Self::Yellow),
            "green" => Some(Self::Green),
            "routing" => Some(Self::Routing),
            _ => None,
        }
    }

    /// The colour's readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Red => "red",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Routing => "routing",
        }
    }
}

/// Whether two wire positions belong to one network: upstream's blob rule
/// — a segment joins only blobs whose colour equals its own
/// (`ChunkBlob.java:246-300`). Colours never join across, routing
/// included; touching networks of different colours stay separate.
pub const fn same_network_colour(one: CableColor, other: CableColor) -> bool {
    one as u8 == other as u8
}

/// The colour a router publishes, as a command names it: a colour name
/// publishes that colour, `none` (and anything else) publishes nothing
/// (upstream's published-name map, reduced to the colour itself; the
/// router screen is a gap, `/xnet publish` stands in).
pub fn parse_published(name: &str) -> Option<CableColor> {
    if name == "none" {
        None
    } else {
        CableColor::named(name)
    }
}

/// Whether a routing network bridges to a remote network of `remote`
/// colour under a router publishing `published`: only routing networks
/// route, and only to the colour actually published
/// (`TileEntityRouter.addRoutedConnectors` upstream).
pub const fn routes_through(
    own_is_routing: bool,
    published: Option<CableColor>,
    remote: CableColor,
) -> bool {
    own_is_routing && matches!(published, Some(colour) if colour as u8 == remote as u8)
}

/// The tier-1 antenna's range: a base and one antenna
/// (`Config.antennaTier1Range`'s default, `setup/Config.java:138-140`).
pub const ANTENNA_TIER1_RANGE: i32 = 100;

/// The tier-2 antenna's range: a base and two antennas
/// (`Config.antennaTier2Range`'s default, `setup/Config.java:141-143`).
pub const ANTENNA_TIER2_RANGE: i32 = 500;

/// `Config.wireless1RfPerChannel`: what a tier-1 wireless router pays per
/// published channel each publish cycle.
pub const WIRELESS_PUBLISH_COST_TIER1_FE: u32 = 20;

/// `Config.wireless2RfPerChannel`: the tier-2 publish cost.
pub const WIRELESS_PUBLISH_COST_TIER2_FE: u32 = 50;

/// `Config.wirelessInfRfPerChannel`: the dish tier's publish cost.
pub const WIRELESS_PUBLISH_COST_INF_FE: u32 = 200;

/// The antenna range above a wireless router, from its stack
/// (`TileEntityWirelessRouter.getAntennaTier`/`getAntennaRange`
/// upstream): no base is invalid (-1); a dish second is infinite;
/// two antennas are tier 2; one antenna is tier 1.
pub const fn antenna_range(
    has_base: bool,
    second_is_dish: bool,
    second_is_antenna: bool,
    third_is_antenna: bool,
) -> i32 {
    if !has_base {
        return -1;
    }
    if second_is_dish {
        return i32::MAX;
    }
    if second_is_antenna && third_is_antenna {
        return ANTENNA_TIER2_RANGE;
    }
    if second_is_antenna {
        return ANTENNA_TIER1_RANGE;
    }
    -1
}

/// The FE a wireless router pays for one published channel each 10-tick
/// publish cycle, from its antenna tier (`Config.wirelessRouterRfPerChannel`,
/// indexed by `TileEntityWirelessRouter.getAntennaTier`): 20 at tier 1, 50 at
/// tier 2, 200 with the infinite dish. No valid antenna publishes nothing, so
/// it has no cost.
pub const fn wireless_publish_cost(range: i32) -> Option<u32> {
    if range == i32::MAX {
        Some(WIRELESS_PUBLISH_COST_INF_FE)
    } else if range == ANTENNA_TIER2_RANGE {
        Some(WIRELESS_PUBLISH_COST_TIER2_FE)
    } else if range == ANTENNA_TIER1_RANGE {
        Some(WIRELESS_PUBLISH_COST_TIER1_FE)
    } else {
        None
    }
}

/// The publish cycle a game time falls in: the wireless router republishes
/// its channels every 10 ticks (`TileEntityWirelessRouter.tickServer`'s
/// `counter`), and one cycle pays each published channel once.
pub const fn publish_cycle(game_time: u64) -> u64 {
    game_time / 10
}

/// Whether two wireless routers reach each other (`inRange` upstream):
/// both must support the distance; two infinite ranges always reach.
pub fn wireless_in_range(range_a: i32, range_b: i32, dist_sq: i32) -> bool {
    if range_a == i32::MAX && range_b == i32::MAX {
        return true;
    }
    if range_a <= 0 || range_b <= 0 {
        return false;
    }
    let reach = range_a.min(range_b);
    i64::from(dist_sq) <= i64::from(reach) * i64::from(reach)
}

/// The owner key a wireless publication is filed under (upstream's
/// `WirelessChannelKey(name, type, owner)`): a public router publishes under
/// no owner, a private one under its own owner. A router with no owner saved
/// is indistinguishable from a public one — upstream's placer UUID is null
/// for a block no player placed, so its key carries no owner either.
pub fn wireless_owner_key(public: bool, owner: &str) -> Option<&str> {
    if public || owner.is_empty() {
        None
    } else {
        Some(owner)
    }
}

/// Whether a wireless publication filed under `key_owner` is visible to a
/// router owned by `router_owner` (upstream's pull side,
/// `XNetWirelessChannels.forEachChannel`: the public channels and the
/// router's own owner's, never another owner's).
pub fn wireless_visible(key_owner: Option<&str>, router_owner: &str) -> bool {
    match key_owner {
        None => true,
        Some(owner) => !router_owner.is_empty() && owner == router_owner,
    }
}

/// The access word a wireless router's public toggle takes: `public` or
/// `private`, `Some(is public)` (upstream `WirelessRouterData.publicAccess`).
pub fn parse_access(word: &str) -> Option<bool> {
    match word {
        "public" => Some(true),
        "private" => Some(false),
        _ => None,
    }
}

/// The next channel kind a controller-screen slot click applies:
/// none → item → energy → fluid → logic → none (upstream's channel
/// type toggle buttons, reduced to a cycle).
pub const fn cycle_channel_kind(kind: ChannelType) -> ChannelType {
    match kind {
        ChannelType::None => ChannelType::Item,
        ChannelType::Item => ChannelType::Energy,
        ChannelType::Energy => ChannelType::Fluid,
        ChannelType::Fluid => ChannelType::Logic,
        ChannelType::Logic => ChannelType::None,
    }
}

/// What one click on a controller-screen channel slot does: upstream's
/// channel editor draws a type button, a `TAG_ENABLED` toggle and the
/// distribution-mode button of its settings panel; the reduced menu
/// carries all three on the channel's one slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenClick {
    /// The left button: cycle the channel's kind (the type button).
    CycleKind,
    /// The right button: flip the channel's own switch (`TAG_ENABLED`).
    ToggleEnabled,
    /// The shift click (`ClickType::QUICK_MOVE`): flip the channel's
    /// distribution mode between priority and round robin.
    ToggleMode,
    /// The shift-right click: copy a used channel, or paste the saved one
    /// onto an unused channel (upstream's channel editor copy and paste
    /// buttons, `GuiController.refreshChannelEditor`).
    Clipboard,
    /// The middle click: set the channel back to `none`, dropping its
    /// entries (upstream's channel editor `remove` button, the "x" beside a
    /// used channel; `TileEntityController.removeChannel` writes
    /// `ChannelInfo.EMPTY` back over it). A middle click on a slot is the
    /// creative pick-block, so the click arrives as `CLONE` (mode 3, button
    /// 2), not `PICKUP`; without infinite materials it sends nothing.
    Remove,
}

/// The action a controller-screen slot click carries, by the click's button
/// and mode (`MenuClickedEvent`: button 0 is the left click, 1 the right, and
/// mode 1 is the shift click, vanilla's `ClickType::QUICK_MOVE`); anything
/// else changes nothing.
pub const fn screen_click(button: i32, mode: i32) -> Option<ScreenClick> {
    match (mode, button) {
        (0, 0) => Some(ScreenClick::CycleKind),
        (0, 1) => Some(ScreenClick::ToggleEnabled),
        (3, 2) => Some(ScreenClick::Remove),
        (1, 0) => Some(ScreenClick::ToggleMode),
        (1, 1) => Some(ScreenClick::Clipboard),
        _ => None,
    }
}

/// The channel a screen switch click saves: the same channel with its
/// `enabled` flag flipped and everything else kept (upstream's
/// `ChannelInfo.setEnabled`), or `None` for an unused channel, which the
/// editor draws no toggle for.
pub fn toggled_channel(channel: &Channel) -> Option<Channel> {
    if channel.kind() == ChannelType::None {
        None
    } else {
        Some(channel.clone().with_enabled(!channel.enabled()))
    }
}

/// The channel a screen mode click saves: the same channel with its
/// distribution mode flipped between priority and round robin and everything
/// else kept (upstream's `ChannelInfo.setMode`), or `None` for an unused
/// channel, which the editor draws no mode button for.
pub fn toggled_mode(channel: &Channel) -> Option<Channel> {
    if channel.kind() == ChannelType::None {
        return None;
    }
    let mode = match channel.mode() {
        ChannelMode::Priority => ChannelMode::RoundRobin,
        ChannelMode::RoundRobin => ChannelMode::Priority,
    };
    Some(channel.clone().with_mode(mode))
}

/// The channel a screen remove click saves: upstream's remove button sets the
/// channel back to an empty `ChannelInfo` (`TileEntityController.removeChannel`),
/// dropping every connector side, the name and the mode, and leaving it
/// unused; `None` for a channel that is already unused, which draws no remove
/// button.
pub fn removed_channel(channel: &Channel) -> Option<Channel> {
    if channel.kind() == ChannelType::None {
        None
    } else {
        Some(Channel::new(ChannelType::None))
    }
}

/// The item a channel's screen slot shows for its kind, or nothing for
/// an unused channel (an empty slot).
pub const fn channel_slot_item(kind: ChannelType) -> Option<&'static str> {
    match kind {
        ChannelType::None => None,
        ChannelType::Item => Some("xnet:connector_blue"),
        ChannelType::Energy => Some("minecraft:redstone"),
        ChannelType::Fluid => Some("minecraft:water_bucket"),
        ChannelType::Logic => Some("minecraft:comparator"),
    }
}

/// The channel a screen slot belongs to: slots 0..8 are channels 0..7,
/// everything else (player inventory below the menu, outside) is not
/// a channel slot.
pub const fn screen_channel(slot: i32) -> Option<usize> {
    if slot < 0 || slot >= MAX_CHANNELS as i32 {
        None
    } else {
        Some(slot as usize)
    }
}

/// The first filter ghost slot's menu index: the controller menu's second
/// row, one slot per channel (upstream's item connector editor draws an
/// 18-slot ghost filter grid per connector side, `ItemConnectorSettings
/// .FILTER_SIZE`; the reduced menu carries one slot per channel).
pub const FILTER_SLOT_START: usize = 9;

/// The first indexed filter ghost slot's menu index: the controller menu's
/// third row, below the eight channel slots and the eight filter slots (two
/// rows of nine). Upstream's `FILTER_SLOTS` filter-module slots
/// (`TileEntityController.CONTAINER_FACTORY` boxes four `FilterModuleItem`s)
/// reduced to one ghost slot per indexed filter.
pub const INDEX_SLOT_START: usize = 18;

/// The controller menu's row count: the channel row, the filter row and the
/// indexed filter row need three rows of nine slots (27; `open_menu` takes
/// 1 to 6).
pub const MENU_ROWS: u8 = 3;

/// The channel a controller-screen filter slot belongs to: menu slots 9..16
/// are channel 0..7's filter ghost slots, everything else is not one.
pub const fn screen_filter_slot(slot: i32) -> Option<usize> {
    if slot < FILTER_SLOT_START as i32 || slot >= (FILTER_SLOT_START + MAX_CHANNELS) as i32 {
        None
    } else {
        Some((slot - FILTER_SLOT_START as i32) as usize)
    }
}

/// The indexed filter a controller-screen slot stands for: menu slots 18..21
/// are indexed filters 0..3, everything else is not one.
pub const fn screen_index_slot(slot: i32) -> Option<usize> {
    if slot < INDEX_SLOT_START as i32 || slot >= (INDEX_SLOT_START + INDEXED_FILTER_SLOTS) as i32 {
        None
    } else {
        Some((slot - INDEX_SLOT_START as i32) as usize)
    }
}

/// What a click on a controller-screen filter ghost slot does (upstream's
/// `ItemConnectorSettings.createGui` filter slots: a click with a carried
/// stack fills the slot, a click with an empty hand empties it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterClick {
    /// Put the carried stack's item in the filter.
    Add,
    /// Empty the filter.
    Clear,
}

/// The action a filter-slot click carries, by its button, mode and whether
/// the cursor holds a stack (`MenuClickedEvent`; the carried item itself is
/// read from the open menu): a left click with a stack adds it, a left click
/// without one or a right click empties the filter, anything else changes
/// nothing.
pub const fn filter_click(button: i32, mode: i32, carried: bool) -> Option<FilterClick> {
    match (mode, button, carried) {
        (0, 0, true) => Some(FilterClick::Add),
        (0, 0, false) | (0, 1, _) => Some(FilterClick::Clear),
        _ => None,
    }
}

/// Whether a filter-slot click is the item entry's index cycle: upstream's
/// `filterIndex` Off/1/2/3/4 choice (`ItemConnectorSettings.createGui`),
/// carried on the shift click of the channel's filter ghost slot - the one
/// gesture the add/clear rule leaves free. A carried stack changes nothing:
/// the choice ignores the cursor.
pub const fn index_click(button: i32, mode: i32) -> bool {
    matches!((mode, button), (1, 0))
}

/// Whether a filter-slot click is the shown entry's removal: the shift-right
/// click (mode 1, button 1), the one gesture the add/clear rule and the index
/// cycle leave free. Upstream's ghost slot empties when it is clicked without
/// a carried stack, so that filter entry leaves `filters` and the settings drop
/// their cached matcher (`ItemConnectorSettings.update`: `matcher = null`); the
/// next `getMatcher` builds a fresh `ItemFilterCache` from the remaining
/// stacks, so the removed entry stops matching at once.
pub const fn drop_click(button: i32, mode: i32) -> bool {
    matches!((mode, button), (1, 1))
}

/// Whether a filter-slot click is the blacklist toggle: the middle click
/// (mode 3, button 2 - a slot middle press is the creative pick-block, so it
/// arrives as `CLONE`, the pair the channel slot's remove also reads), the
/// one gesture the add/clear rule, the index cycle and the entry drop leave
/// free. Upstream's item connector editor draws the `TAG_BLACKLIST` toggle
/// beside its filter grid (`ItemConnectorSettings.createGui`), and its
/// `update` stores the boolean and drops the cached matcher
/// (`matcher = null`), so a flip inverts every entry's match at once.
pub const fn blacklist_click(button: i32, mode: i32) -> bool {
    matches!((mode, button), (3, 2))
}

/// The entries one indexed filter slot holds after a screen click: the same
/// rule as `/xnet indexfilter` - the clicked item is added once, and a clear
/// empties the slot.
pub fn indexed_filter_after(
    entries: Vec<String>,
    action: FilterClick,
    item: Option<&str>,
) -> Vec<String> {
    if action == FilterClick::Clear {
        return Vec::new();
    }
    let Some(item) = item else {
        return entries;
    };
    if entries.iter().any(|known| known == item) {
        return entries;
    }
    let mut entries = entries;
    entries.push(item.to_string());
    entries
}

/// One choice forward of upstream's `filterIndex` label: its choice list is
/// Off, 1, 2, 3, 4 and a click advances `indexOf(current)` by one modulo the
/// list, so 4 wraps back to Off (`ChoiceLabel.mouseClick`). A saved value
/// outside the list (the command stores any int) finds no choice, so the next
/// step is the list's first entry, Off.
pub const fn next_filter_index(index: i32) -> i32 {
    match index {
        -1 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        _ => -1,
    }
}

/// What a shift-right click on a controller-screen channel slot does:
/// upstream's channel editor draws the copy button on a used channel and the
/// paste button on an unused one (`GuiController.refreshChannelEditor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardAction {
    /// Save the clicked channel for a later paste.
    Copy,
    /// Write the saved channel over the clicked one.
    Paste,
}

/// The clipboard action a shift-right click carries, by the clicked channel's
/// kind and whether a channel is saved: a used channel is copied, an unused
/// one takes a paste when something is saved, and nothing otherwise.
pub const fn clipboard_action(kind: ChannelType, saved: bool) -> Option<ClipboardAction> {
    match (kind, saved) {
        (ChannelType::None, false) => None,
        (ChannelType::None, true) => Some(ClipboardAction::Paste),
        _ => Some(ClipboardAction::Copy),
    }
}

/// The channel a paste writes over the clicked one: the saved channel with
/// upstream's paste semantics - the clip's kind, name, mode and entries, and
/// the pasted channel starts switched off (`TileEntityController.pasteChannel`
/// builds a fresh `ChannelInfo` of the clip's type, reads the clip's settings
/// and calls `setEnabled(false)`).
pub fn pasted_channel(saved: &Channel) -> Channel {
    saved.clone().with_enabled(false)
}

/// The item held in the selected hotbar slot, from the player's non-empty
/// inventory slots (`player_inventory_slots`: 0..8 are the hotbar) and the
/// selected slot (`player_selected_slot`): the source a filter ghost slot
/// reads when the cursor is empty, because closing a screen returns the
/// cursor stack to the inventory (so a carried stack cannot reach a menu
/// the player opens afterwards).
pub fn held_item(slots: &[(u32, String)], selected: usize) -> Option<&str> {
    let selected = u32::try_from(selected).ok()?;
    slots
        .iter()
        .find(|(slot, _)| *slot == selected)
        .map(|(_, id)| id.as_str())
}

/// The enabled state a connector-screen side toggle applies
/// (`GuiConnector` direction toggles upstream).
pub const fn toggle_side(enabled: bool) -> bool {
    !enabled
}

/// The item a connector screen side slot shows for its state.
pub const fn side_slot_item(enabled: bool) -> &'static str {
    if enabled {
        "minecraft:lime_dye"
    } else {
        "minecraft:gray_dye"
    }
}

/// The face a connector screen slot belongs to: slots 0..6 are the
/// six faces in [`FACE_NAMES`] order, everything else is not a side slot.
pub const fn screen_side(slot: i32) -> Option<usize> {
    if slot < 0 || slot >= FACE_COUNT as i32 {
        None
    } else {
        Some(slot as usize)
    }
}

/// Whether a connector-screen side-slot click is the transfer-mode switch:
/// the shift-left click (mode 1, button 0), the one gesture the arm toggle
/// leaves free. Upstream draws the `TAG_MODE` choice (INS/EXT) in the
/// per-side connector editor (`ItemConnectorSettings.createGui:181`) and
/// `update:314` stores the clicked value, so one click flips that side's
/// mode.
pub const fn side_mode_click(button: i32, mode: i32) -> bool {
    matches!((mode, button), (1, 0))
}

/// The priority one step of the connector screen's priority widget writes:
/// upstream's `TAG_PRIORITY` is an integer field of the per-side editor
/// (`ItemConnectorSettings.createGui:191`), stored by `update:326`. The
/// reduced menu's widget cycles its ten entry values 0..9 and wraps; a saved
/// value outside that range (the command stores any int) restarts at 0.
pub const fn next_priority(priority: i32) -> i32 {
    if priority >= 0 && priority < 9 {
        priority + 1
    } else {
        0
    }
}

/// Whether a connector-screen side-slot click is the priority cycle: the
/// shift-right click (mode 1, button 1), the one gesture the arm toggle and
/// the mode switch leave free. Upstream draws `TAG_PRIORITY` as an integer
/// field in the same per-side editor (`ItemConnectorSettings.createGui:191`)
/// and `update:326` stores it, so one click moves that side's priority one
/// step.
pub const fn side_priority_click(button: i32, mode: i32) -> bool {
    matches!((mode, button), (1, 1))
}

/// The first connector-screen filter ghost slot's menu index: the connector
/// menu's second row, one slot per side below the six side toggles.
pub const CONNECTOR_FILTER_SLOT_START: usize = 9;

/// The connector menu's row count: the six side toggles and the six per-side
/// filter ghost slots need two rows of nine (`open_menu` takes 1 to 6).
pub const CONNECTOR_MENU_ROWS: u8 = 2;

/// The connector side a connector-screen filter slot belongs to: menu slots
/// 9..14 are the six sides' filter ghost slots in [`FACE_NAMES`] order,
/// everything else is not one.
pub const fn screen_connector_filter_slot(slot: i32) -> Option<usize> {
    if slot < CONNECTOR_FILTER_SLOT_START as i32
        || slot >= (CONNECTOR_FILTER_SLOT_START + FACE_COUNT) as i32
    {
        None
    } else {
        Some((slot - CONNECTOR_FILTER_SLOT_START as i32) as usize)
    }
}

/// The six connector sides all enabled: upstream's `ConnectorData.EMPTY`
/// (`0x3f`, one bit per `Direction` ordinal, all on).
pub const CONNECTOR_SIDES: u8 = 0x3f;

/// Whether one side of a connector is enabled: its bit in the saved mask
/// (upstream `ConnectorTileEntity.isEnabled`). A face outside the six is
/// never enabled.
pub const fn side_enabled(mask: u8, face: usize) -> bool {
    face < FACE_COUNT && (mask & (1 << face)) != 0
}

/// The mask with one side set or cleared (upstream
/// `ConnectorData.withEnabled`): an unknown face changes nothing.
pub const fn side_with(mask: u8, face: usize, on: bool) -> u8 {
    if face >= FACE_COUNT {
        return mask;
    }
    if on {
        mask | (1 << face)
    } else {
        mask & !(1 << face)
    }
}

/// The mask a saved value means: a missing key (an older save) is all six
/// on, upstream's `EMPTY`, and only the six side bits are kept (the jar's
/// `isEnabled` reads no other bit).
pub const fn saved_sides(saved: Option<i64>) -> u8 {
    match saved {
        Some(value) => (value & CONNECTOR_SIDES as i64) as u8,
        None => CONNECTOR_SIDES,
    }
}

/// The enabled sides' names in [`FACE_NAMES`] order, for the readout.
pub fn side_names(mask: u8) -> Vec<&'static str> {
    (0..FACE_COUNT)
        .filter(|&face| side_enabled(mask, face))
        .map(|face| FACE_NAMES[face])
        .collect()
}

/// A redstone proxy's set level, clamped to the vanilla signal range:
/// whatever a logic output (or `/xnet proxy`) asks for, a neighbour
/// can only ever read 0..=15.
pub const fn clamp_proxy_level(level: i32) -> u8 {
    if level <= 0 {
        0
    } else if level >= 15 {
        15
    } else {
        level as u8
    }
}

/// How much one operation carries: upstream's `StackMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StackMode {
    /// `SINGLE`: one item.
    #[default]
    Single,
    /// `STACK`: the whole slot, up to [`OPERATION_CAPACITY`].
    Stack,
    /// `COUNT`: the connector's `extractAmount`.
    Count,
}

impl StackMode {
    /// The mode a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "single" => Some(Self::Single),
            "stack" => Some(Self::Stack),
            "count" => Some(Self::Count),
            _ => None,
        }
    }

    /// The mode's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Stack => "stack",
            Self::Count => "count",
        }
    }
}

/// How a channel picks among its inserters: upstream's `ChannelMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ChannelMode {
    /// `PRIORITY`: the highest priority first, every operation.
    #[default]
    Priority,
    /// `ROUNDROBIN`: each operation starts one destination further on.
    RoundRobin,
}

impl ChannelMode {
    /// The mode a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "priority" => Some(Self::Priority),
            "roundrobin" => Some(Self::RoundRobin),
            _ => None,
        }
    }

    /// The mode's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Priority => "priority",
            Self::RoundRobin => "roundrobin",
        }
    }
}

/// Where an item extractor starts scanning its source inventory: upstream's
/// `ExtractMode` (`ItemConnectorSettings.getExtractMode`, the connector
/// screen's three choices).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ExtractMode {
    /// `FIRST`: every operation starts at slot 0.
    #[default]
    First,
    /// `RND`: a random non-empty slot.
    Rnd,
    /// `ORDER`: the slot after the one the last operation used, remembered in
    /// the channel's `extractIndices`.
    Order,
}

impl ExtractMode {
    /// The mode a command or a saved setting names, if it names one. The
    /// words are the jar's own lowercased enum names.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "first" => Some(Self::First),
            "rnd" => Some(Self::Rnd),
            "order" => Some(Self::Order),
            _ => None,
        }
    }

    /// The mode's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Rnd => "rnd",
            Self::Order => "order",
        }
    }
}

/// What a connector does with the inventory on its side: upstream's
/// `InsExtMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransferMode {
    /// Inserts what the channel carries into its side's inventory.
    Insert,
    /// Pulls from its side's inventory into the channel.
    Extract,
}

impl TransferMode {
    /// The mode a command or a saved setting names, if it names one. Upstream
    /// spells the two `ins` and `ext`.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "ins" => Some(Self::Insert),
            "ext" => Some(Self::Extract),
            _ => None,
        }
    }

    /// The mode's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Insert => "ins",
            Self::Extract => "ext",
        }
    }

    /// The other mode, what one click of the screen's mode choice selects
    /// (`InsExtMode.values()` cycles INS -> EXT -> INS).
    pub const fn flipped(self) -> Self {
        match self {
            Self::Insert => Self::Extract,
            Self::Extract => Self::Insert,
        }
    }
}

/// What a connector's redstone gate waits for: upstream `RSMode`
/// (`rftoolsbase .../api/xnet/channels/RSMode.java`), read by
/// `DefaultChannelSettings.checkRedstone`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RsMode {
    /// `IGNORED`: the gate is always open (the fresh connector's mode,
    /// `AbstractConnectorSettings.DEFAULT_SETTINGS`).
    #[default]
    Ignored,
    /// `OFF`: open only while the connector receives no redstone power.
    Off,
    /// `ON`: open only while the connector receives redstone power.
    On,
    /// `PULSE`: open for one tick after a rising edge of the connector's power.
    Pulse,
}

impl RsMode {
    /// The mode a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "ignored" => Some(Self::Ignored),
            "off" => Some(Self::Off),
            "on" => Some(Self::On),
            "pulse" => Some(Self::Pulse),
            _ => None,
        }
    }

    /// The mode's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ignored => "ignored",
            Self::Off => "off",
            Self::On => "on",
            Self::Pulse => "pulse",
        }
    }
}

/// Whether a connector's redstone gate is open, and the pulse memory to keep:
/// upstream `DefaultChannelSettings.checkRedstone` (`:33-43`) without the
/// colour-mask half (`context.matchColor(settings.getColorsMask())`, a
/// per-connector colour model this port does not carry).
///
/// `power` is the connector's own redstone input (`getBestNeighborSignal`,
/// `ConnectorBlock.checkRedstone:175-180`), `pulse` the connector's pulse
/// counter (one per 0 → >0 edge, `ConnectorTileEntity.setPowerInput:156-162`)
/// and `prev` the count this entry saw last time. `PULSE` answers true once per
/// new pulse and remembers the count it consumed; the other modes keep `prev`
/// untouched, as upstream's `setPrevPulse` runs only in the pulse branch.
pub fn rs_gate(mode: RsMode, power: i32, pulse: u32, prev: u32) -> (bool, u32) {
    match mode {
        RsMode::Ignored => (true, prev),
        RsMode::Off => (power == 0, prev),
        RsMode::On => (power != 0, prev),
        RsMode::Pulse => (prev != pulse, pulse),
    }
}

/// A connector's redstone pulse memory: upstream's `pulseCounter` and the
/// last power it was set from (`ConnectorTileEntity.setPowerInput:156-162`
/// counts the 0 → >0 edge). The port observes the power when a gate asks
/// instead of on every neighbour change, so an edge that rises and falls
/// between two asks is one missed pulse (a recorded limit).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PulseCounter {
    counter: u32,
    last_power: i32,
}

impl PulseCounter {
    /// Count `power` if it is a rising edge, and answer the counter.
    pub fn observe(&mut self, power: i32) -> u32 {
        if self.last_power == 0 && power > 0 {
            self.counter += 1;
        }
        self.last_power = power;
        self.counter
    }

    /// The pulses counted so far.
    pub const fn counter(&self) -> u32 {
        self.counter
    }
}

/// A stack as the item filter's matching toggles read it (upstream
/// `ItemFilterCache.match`'s argument): its item id, its damage, whether its
/// component patch departs from the item's default, and its item tags, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilterStack {
    item: String,
    damage: u32,
    custom_components: bool,
    tags: Vec<String>,
}

impl FilterStack {
    /// A stack of `item` carrying the item's defaults and no tags.
    pub fn of(item: &str) -> Self {
        FilterStack {
            item: item.to_string(),
            ..FilterStack::default()
        }
    }

    /// The same stack with a damage value (`ItemStack.getDamageValue`).
    pub fn with_damage(self, damage: u32) -> Self {
        FilterStack { damage, ..self }
    }

    /// The same stack with a component patch that differs from the item's
    /// default (`!ItemStack.isSameItemSameComponents` against a fresh stack).
    pub fn with_custom_components(self, custom: bool) -> Self {
        FilterStack {
            custom_components: custom,
            ..self
        }
    }

    /// The same stack in these item tags (`ItemStack.getTags`).
    pub fn with_tags(self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        FilterStack {
            tags: tags.into_iter().map(Into::into).collect(),
            ..self
        }
    }

    /// The stack's damage value.
    pub const fn damage(&self) -> u32 {
        self.damage
    }

    /// Whether the stack's components differ from the item's default.
    pub const fn custom_components(&self) -> bool {
        self.custom_components
    }

    /// The stack's item tags, by name.
    pub fn tags(&self) -> Vec<&str> {
        self.tags.iter().map(String::as_str).collect()
    }
}

/// One connector side's item settings: upstream `ItemConnectorSettings`, of
/// which this slice keeps the mode, the interval, the priority, the filter and
/// its matching toggles, the index of the controller's indexed filter it also
/// matches (the rest - the screen's widget state - is a gap recorded in
/// `notes.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSettings {
    mode: TransferMode,
    interval: u32,
    priority: i32,
    blacklist: bool,
    filters: Vec<String>,
    tags_mode: bool,
    meta_mode: bool,
    component_mode: bool,
    /// Upstream's `filterIndex`: which of the controller's four indexed
    /// filters this side also matches; `-1` is off.
    filter_index: i32,
    stack_mode: StackMode,
    extract_amount: u32,
    count: Option<u32>,
    rs_mode: RsMode,
    extract_mode: ExtractMode,
    colors: ColourMask,
}

impl ItemSettings {
    /// Fresh settings for one connector side, with upstream's defaults.
    pub fn new(mode: TransferMode) -> Self {
        ItemSettings {
            mode,
            interval: DEFAULT_INTERVAL,
            priority: DEFAULT_PRIORITY,
            blacklist: false,
            filters: Vec::new(),
            tags_mode: false,
            meta_mode: false,
            component_mode: false,
            filter_index: -1,
            stack_mode: StackMode::Single,
            extract_amount: SINGLE_AMOUNT,
            count: None,
            rs_mode: RsMode::Ignored,
            extract_mode: ExtractMode::First,
            colors: ColourMask::new(),
        }
    }

    /// The same settings at another tick interval, clamped to what the screen
    /// offers and rounded down to a multiple of five, as `update` stores it.
    pub fn with_interval(self, ticks: u32) -> Self {
        let clamped = ticks.clamp(MIN_INTERVAL, MAX_INTERVAL);
        ItemSettings {
            interval: (clamped / INTERVAL_STEP) * INTERVAL_STEP,
            ..self
        }
    }

    /// The same settings with another stack mode.
    pub fn with_stack_mode(self, stack_mode: StackMode) -> Self {
        ItemSettings { stack_mode, ..self }
    }

    /// The same settings with another `StackMode.COUNT` amount, as a whole number of
    /// items from 1 to [`OPERATION_CAPACITY`] (upstream's `maxamount` caps it anyway).
    pub fn with_extract_amount(self, amount: u32) -> Self {
        ItemSettings {
            extract_amount: amount.clamp(SINGLE_AMOUNT, OPERATION_CAPACITY),
            ..self
        }
    }

    /// The same settings with a stock-keeping count (an extractor keeps that many,
    /// an inserter stocks that many), or with none.
    pub fn with_count(self, count: Option<u32>) -> Self {
        ItemSettings { count, ..self }
    }

    /// The same settings under another redstone gate mode (upstream's
    /// connector GUI choice, `AbstractEditorPanel.redstoneMode:321-339`).
    pub fn with_rs_mode(self, rs_mode: RsMode) -> Self {
        ItemSettings { rs_mode, ..self }
    }

    /// What the connector's redstone gate waits for, or ignores.
    pub const fn rs_mode(&self) -> RsMode {
        self.rs_mode
    }

    /// The same settings under another extract-mode cursor.
    pub fn with_extract_mode(self, extract_mode: ExtractMode) -> Self {
        ItemSettings {
            extract_mode,
            ..self
        }
    }

    /// The same settings naming `colour` in one of the four "enable on color"
    /// slots (upstream `AbstractConnectorSettings`, the connector GUI's colour
    /// selectors; the entry passes the controller gate only when the
    /// controller's mask holds every bit).
    pub fn with_colour(self, slot: usize, colour: LogicColour) -> Self {
        ItemSettings {
            colors: self.colors.with_colour(slot, colour),
            ..self
        }
    }

    /// The four "enable on color" slots.
    pub const fn colors(&self) -> ColourMask {
        self.colors
    }

    /// Where this extractor starts scanning: the jar's `ExtractMode`.
    pub const fn extract_mode(&self) -> ExtractMode {
        self.extract_mode
    }

    /// The same settings at another priority.
    pub fn with_priority(self, priority: i32) -> Self {
        ItemSettings { priority, ..self }
    }

    /// The same settings in another transfer mode (the connector screen's
    /// INS/EXT choice, upstream's `TAG_MODE`).
    pub fn with_mode(self, mode: TransferMode) -> Self {
        ItemSettings { mode, ..self }
    }

    /// The same settings with `item` in the filter, added once.
    pub fn with_filter(self, item: &str) -> Self {
        if self.filters.iter().any(|known| known == item) {
            return self;
        }
        let mut filters = self.filters;
        filters.push(item.to_string());
        ItemSettings { filters, ..self }
    }

    /// The same settings without `item` in the filter.
    pub fn without_filter(self, item: &str) -> Self {
        let filters = self
            .filters
            .into_iter()
            .filter(|known| known != item)
            .collect();
        ItemSettings { filters, ..self }
    }

    /// The same settings with an empty filter, which accepts everything.
    pub fn without_filters(self) -> Self {
        ItemSettings {
            filters: Vec::new(),
            ..self
        }
    }

    /// The same settings with the filter list inverted (a blacklist).
    pub fn with_blacklist(self, blacklist: bool) -> Self {
        ItemSettings { blacklist, ..self }
    }

    /// The same settings with tag matching on or off (`tagsMode`): a stack
    /// then matches when it shares an item tag with a filter entry.
    pub fn with_tags_mode(self, on: bool) -> Self {
        ItemSettings {
            tags_mode: on,
            ..self
        }
    }

    /// The same settings with metadata matching on or off (`metaMode`): a
    /// filter entry then also requires the stack's damage to equal its own.
    pub fn with_meta_mode(self, on: bool) -> Self {
        ItemSettings {
            meta_mode: on,
            ..self
        }
    }

    /// The same settings with component matching on or off (`componentMode`,
    /// the screen's "NBT"): a filter entry then also requires the stack's
    /// components to equal its own.
    pub fn with_component_mode(self, on: bool) -> Self {
        ItemSettings {
            component_mode: on,
            ..self
        }
    }

    /// Whether tag matching is on.
    pub const fn tags_mode(&self) -> bool {
        self.tags_mode
    }

    /// Whether metadata (damage) matching is on.
    pub const fn meta_mode(&self) -> bool {
        self.meta_mode
    }

    /// Whether component matching is on.
    pub const fn component_mode(&self) -> bool {
        self.component_mode
    }

    /// The same settings naming one of the controller's four indexed filters
    /// (`filterIndex`, the screen's Off/1/2/3/4 choice), or none (`-1`, off).
    /// Upstream stores whatever int the field holds and range-checks it when
    /// matching, so nothing is clamped here.
    pub fn with_filter_index(self, index: i32) -> Self {
        ItemSettings {
            filter_index: index,
            ..self
        }
    }

    /// Which indexed filter this side also matches, or `-1` when it matches none.
    pub const fn filter_index(&self) -> i32 {
        self.filter_index
    }

    pub const fn mode(&self) -> TransferMode {
        self.mode
    }

    /// The ticks between two operations of this connector.
    pub const fn interval(&self) -> u32 {
        self.interval
    }

    pub const fn priority(&self) -> i32 {
        self.priority
    }

    pub const fn stack_mode(&self) -> StackMode {
        self.stack_mode
    }

    /// The `StackMode.COUNT` amount, 1 to [`OPERATION_CAPACITY`].
    pub const fn extract_amount(&self) -> u32 {
        self.extract_amount
    }

    /// The stock-keeping count, when one is set.
    pub const fn count(&self) -> Option<u32> {
        self.count
    }

    /// How many items one operation takes from a slot holding `in_slot` of this
    /// item, when the source holds `matching_total` of it in all. `SINGLE` takes
    /// one, `STACK` the whole slot, `COUNT` the configured amount — each capped by
    /// the slot, by [`OPERATION_CAPACITY`] (upstream's `maxamount`) and, with a
    /// stock-keeping count, by what may leave above it.
    pub fn take_amount(&self, in_slot: u32, matching_total: u32) -> u32 {
        let wanted = match self.stack_mode {
            StackMode::Single => SINGLE_AMOUNT,
            StackMode::Stack => OPERATION_CAPACITY,
            StackMode::Count => self.extract_amount,
        }
        .min(OPERATION_CAPACITY);
        let take = wanted.min(in_slot);
        match self.count {
            Some(count) => take.min(matching_total.saturating_sub(count)),
            None => take,
        }
    }

    /// How many of `amount` a destination may still receive, when it already holds
    /// `matching_total` of this item: an inserter's count stocks it to that many.
    pub fn accept_amount(&self, amount: u32, matching_total: u32) -> u32 {
        match self.count {
            Some(count) => amount.min(count.saturating_sub(matching_total)),
            None => amount,
        }
    }

    pub const fn blacklist(&self) -> bool {
        self.blacklist
    }

    /// The filter's item ids, in the order they were added.
    pub fn filters(&self) -> Vec<&str> {
        self.filters.iter().map(String::as_str).collect()
    }

    /// The filter's first item id: what the screen's one ghost slot shows.
    pub fn first_filter(&self) -> Option<&str> {
        self.filters.first().map(String::as_str)
    }

    /// Whether `stack` passes this connector's filter (upstream
    /// `ItemFilterCache.match`): an empty filter accepts everything; with tag
    /// matching on and a tagged stack, any item tag shared with a filter entry
    /// (`filter_tags`, the union over the entries) matches; otherwise the item
    /// id decides, narrowed by the metadata and component toggles; a blacklist
    /// inverts the answer.
    ///
    /// The filter entries are item ids, so each stands for a fresh stack:
    /// damage 0 and no component patch. Metadata matching therefore wants an
    /// undamaged stack and component matching an unmodified one.
    pub fn matches(&self, stack: &FilterStack, filter_tags: &[String]) -> bool {
        if self.filters.is_empty() {
            return true;
        }
        let matched = if self.tags_mode && !stack.tags.is_empty() {
            stack.tags.iter().any(|tag| filter_tags.contains(tag))
        } else {
            self.filters.iter().any(|filter| {
                filter == &stack.item
                    && (!self.meta_mode || stack.damage == 0)
                    && (!self.component_mode || !stack.custom_components)
            })
        };
        matched != self.blacklist
    }

    /// Whether `stack` passes this side's whole matcher (upstream
    /// `ItemConnectorSettings.getMatcher`): the indexed filter named by
    /// [`Self::filter_index`] (`indexed`, already resolved to the controller's
    /// slot; `None` when no index is named), ORed with the entry's own filter
    /// when that list is not empty. With both absent everything matches; with
    /// an empty filter list the index alone decides, so an index whose slot is
    /// empty matches nothing.
    pub fn matches_with_index(
        &self,
        stack: &FilterStack,
        filter_tags: &[String],
        indexed: Option<&[String]>,
    ) -> bool {
        let index_match = indexed.map(|entries| entries.iter().any(|id| id == &stack.item));
        match index_match {
            Some(matched) if self.filters.is_empty() => matched,
            Some(matched) => matched || self.matches(stack, filter_tags),
            None => self.matches(stack, filter_tags),
        }
    }

    /// This side's settings as one comma-separated field list (see
    /// [`Channel::save`]): mode, interval, priority, `w`/`b`, stack mode, the
    /// `COUNT` amount, the stock count (`-` for none), the redstone gate mode,
    /// the extract mode, the matching toggles, then the filters.
    fn save(&self) -> String {
        let mut fields = vec![
            self.mode.name().to_string(),
            self.interval.to_string(),
            self.priority.to_string(),
            if self.blacklist { "b" } else { "w" }.to_string(),
            self.stack_mode.name().to_string(),
            self.extract_amount.to_string(),
            self.count
                .map_or_else(|| "-".to_string(), |count| count.to_string()),
            self.rs_mode.name().to_string(),
            self.extract_mode.name().to_string(),
            toggle_word(self.tags_mode).to_string(),
            toggle_word(self.meta_mode).to_string(),
            toggle_word(self.component_mode).to_string(),
            match self.filter_index {
                -1 => "-".to_string(),
                index => index.to_string(),
            },
        ];
        fields.extend(self.filters.iter().cloned());
        fields.push(self.colors.save());
        fields.join(",")
    }

    /// The settings a saved field list wrote, or `None` when it is damaged.
    ///
    /// A 0.2.1 save wrote the four settings fields and then the filters, with no
    /// stack mode; a saved stack list is recognised by its fifth field naming one,
    /// so an older world keeps its connector settings instead of losing them.
    /// After the stack count comes the redstone gate mode, recognised the same
    /// way: an older save (0.2.26 and before) has its first filter there instead,
    /// and no item id is a bare mode word, so it reads as `IGNORED`.
    fn load(fields: &[&str]) -> Option<Self> {
        let (colors, fields) = ColourMask::peel(fields);
        let [mode, interval, priority, list, rest @ ..] = fields else {
            return None;
        };
        let (stack_mode, extract_amount, count, rs_mode, rest) = match rest {
            [stack, amount, count_field, rs, filters @ ..]
                if StackMode::named(stack).is_some() && RsMode::named(rs).is_some() =>
            {
                (
                    StackMode::named(stack)?,
                    amount
                        .parse::<u32>()
                        .ok()?
                        .clamp(SINGLE_AMOUNT, OPERATION_CAPACITY),
                    match *count_field {
                        "-" => None,
                        number => Some(number.parse::<u32>().ok()?),
                    },
                    RsMode::named(rs)?,
                    filters,
                )
            }
            [stack, amount, count_field, filters @ ..] => match StackMode::named(stack) {
                Some(stack_mode) => (
                    stack_mode,
                    amount
                        .parse::<u32>()
                        .ok()?
                        .clamp(SINGLE_AMOUNT, OPERATION_CAPACITY),
                    match *count_field {
                        "-" => None,
                        number => Some(number.parse::<u32>().ok()?),
                    },
                    RsMode::Ignored,
                    filters,
                ),
                None => (
                    StackMode::Single,
                    SINGLE_AMOUNT,
                    None,
                    RsMode::Ignored,
                    rest,
                ),
            },
            _ => (
                StackMode::Single,
                SINGLE_AMOUNT,
                None,
                RsMode::Ignored,
                rest,
            ),
        };
        // The extract-mode cursor follows the redstone gate. A 0.2.27 save has
        // no such field, so its first filter sits there instead; an item id is
        // namespaced and never a mode word, so that save reads as FIRST.
        let (extract_mode, filters) = match rest.split_first() {
            Some((mode, filters)) if ExtractMode::named(mode).is_some() => {
                (ExtractMode::named(mode)?, filters)
            }
            _ => (ExtractMode::First, rest),
        };
        // The matching toggles follow the extract mode. A 0.2.28 save has none,
        // so its first filter sits there instead; an item id is namespaced and
        // never a toggle word, so that save reads as all off.
        let (tags_mode, meta_mode, component_mode, filters) = match filters {
            [tags, meta, nbt, filters @ ..]
                if toggle_state(tags).is_some()
                    && toggle_state(meta).is_some()
                    && toggle_state(nbt).is_some() =>
            {
                (
                    toggle_state(tags)?,
                    toggle_state(meta)?,
                    toggle_state(nbt)?,
                    filters,
                )
            }
            _ => (false, false, false, filters),
        };
        // The indexed filter follows the matching toggles. A 0.2.29 save has
        // none, so its first filter sits there instead; an item id is
        // namespaced and never a number, so that save reads as off.
        let (filter_index, filters) = match filters.split_first() {
            Some((index, rest)) if *index == "-" || index.parse::<i32>().is_ok() => {
                (index.parse::<i32>().unwrap_or(-1), rest)
            }
            _ => (-1, filters),
        };
        Some(ItemSettings {
            mode: TransferMode::named(mode)?,
            interval: interval
                .parse::<u32>()
                .ok()?
                .clamp(MIN_INTERVAL, MAX_INTERVAL),
            priority: priority.parse::<i32>().ok()?,
            blacklist: match *list {
                "b" => true,
                "w" => false,
                _ => return None,
            },
            filters: filters.iter().map(|filter| (*filter).to_string()).collect(),
            tags_mode,
            meta_mode,
            component_mode,
            filter_index,
            stack_mode,
            extract_amount,
            count,
            rs_mode,
            extract_mode,
            colors,
        })
    }
}

/// A matching toggle as the saved field list writes it.
fn toggle_word(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// An `on`/`off` word as a boolean, or `None` when it is neither: a saved
/// matching toggle read back, or a command argument.
pub fn toggle_state(word: &str) -> Option<bool> {
    match word {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

/// The next value of the port's RND sequence: SplitMix64, a deterministic
/// stand-in for upstream's `java.util.Random` (`ItemChannelSettings:184`).
/// Recorded deviation: a run is reproducible instead of truly random, while
/// the observable contract (every non-empty slot gets picked) holds.
pub fn next_random(state: u64) -> u64 {
    let z = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The seed of one extractor's RND sequence: its connector's position mixed
/// into a 64-bit value, so two extractors draw different sequences and the
/// same extractor reproduces its own.
pub fn extract_seed(connector: Pos) -> u64 {
    let mut seed = 0x9E37_79B9_7F4A_7C15;
    for at in connector {
        seed = (seed ^ (at as u32 as u64)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    }
    seed
}

/// Where an extractor starts scanning its source inventory: upstream's
/// `getStartExtractIndex` (`ItemChannelSettings.java:233-269`).
///
/// `FIRST` always starts at slot 0; `ORDER` at the cursor remembered from
/// the previous operation; `RND` at a random non-empty slot - five random
/// tries over all slots, then one draw from the list of non-empty slots. The
/// list holds the slots of `slots` that hold something: upstream tests
/// `getStackInSlot(idx).isEmpty()`, so the filter plays no part here.
pub fn start_extract_index(
    mode: ExtractMode,
    remembered: usize,
    non_empty: &[usize],
    slots: usize,
    draw: &mut impl FnMut() -> u64,
) -> usize {
    if slots == 0 {
        return 0;
    }
    match mode {
        ExtractMode::First => 0,
        ExtractMode::Order => remembered % slots,
        ExtractMode::Rnd => {
            for _ in 0..5 {
                let index = (draw() % slots as u64) as usize;
                if non_empty.contains(&index) {
                    return index;
                }
            }
            if non_empty.is_empty() {
                0
            } else {
                non_empty[(draw() % non_empty.len() as u64) as usize]
            }
        }
    }
}

/// The slots one extractor scan visits, starting at `start` and wrapping
/// once: upstream's `fetchItem` loop reads `i % slots` for `i` in
/// `index..slots+startIdx` (`ItemChannelSettings.java:410-444`).
pub fn slot_walk(start: usize, slots: usize) -> impl Iterator<Item = usize> {
    (0..slots).map(move |step| (start + step) % slots)
}

/// `Config.maxRfRateNormal`: FE per tick a connector with no GUI rate
/// inputs or outputs (`setup/Config.java:104-106`; `getRateOrMax` in
/// `EnergyChannelSettings.java:288-296`).
pub const DEFAULT_ENERGY_RATE_FE: u32 = 10_000;

/// One connector side's energy settings: upstream `EnergyConnectorSettings`,
/// of which this slice keeps the mode, the priority, the rate (FE per tick)
/// and the `minmax` stock level. Upstream's energy connector has no filter at
/// all: its GUI offers mode, priority, rate and minmax only
/// (`EnergyConnectorSettings.java:114-127`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnergySettings {
    mode: TransferMode,
    priority: i32,
    rate: u32,
    minmax: Option<u32>,
    rs_mode: RsMode,
    colors: ColourMask,
}

impl EnergySettings {
    /// Fresh settings for one connector side, with upstream's defaults:
    /// priority 0 and no GUI rate, so the connector rate is
    /// [`DEFAULT_ENERGY_RATE_FE`].
    pub fn new(mode: TransferMode) -> Self {
        Self::new_for(mode, false)
    }

    /// Fresh settings whose default rate follows the connector kind:
    /// `EnergyChannelSettings.getRateOrMax` (`:288-296`) reads the advanced
    /// cap on an advanced connector and the normal one elsewhere.
    pub fn new_for(mode: TransferMode, advanced: bool) -> Self {
        EnergySettings {
            mode,
            priority: DEFAULT_PRIORITY,
            rate: max_rate(ChannelType::Energy, advanced).unwrap_or(DEFAULT_ENERGY_RATE_FE),
            minmax: None,
            rs_mode: RsMode::Ignored,
            colors: ColourMask::new(),
        }
    }

    /// The same settings at another priority.
    pub fn with_priority(self, priority: i32) -> Self {
        EnergySettings { priority, ..self }
    }

    /// The same settings at another rate in FE per tick; zero moves nothing.
    pub fn with_rate(self, rate: u32) -> Self {
        EnergySettings { rate, ..self }
    }

    /// The same settings at another `minmax` stock level: the FE the side
    /// keeps (extract) or stocks (insert).
    pub fn with_minmax(self, minmax: u32) -> Self {
        EnergySettings {
            minmax: Some(minmax),
            ..self
        }
    }

    /// The same settings with no `minmax`.
    pub fn without_minmax(self) -> Self {
        EnergySettings {
            minmax: None,
            ..self
        }
    }

    /// The same settings under another redstone gate mode.
    pub fn with_rs_mode(self, rs_mode: RsMode) -> Self {
        EnergySettings { rs_mode, ..self }
    }

    /// The same settings naming `colour` in one of the four "enable on color"
    /// slots (`AbstractConnectorSettings`).
    pub fn with_colour(self, slot: usize, colour: LogicColour) -> Self {
        EnergySettings {
            colors: self.colors.with_colour(slot, colour),
            ..self
        }
    }

    /// The four "enable on color" slots.
    pub const fn colors(&self) -> ColourMask {
        self.colors
    }

    /// What the connector's redstone gate waits for, or ignores.
    pub const fn rs_mode(&self) -> RsMode {
        self.rs_mode
    }

    pub const fn mode(&self) -> TransferMode {
        self.mode
    }

    pub const fn priority(&self) -> i32 {
        self.priority
    }

    /// The FE per tick this side inputs or outputs.
    pub const fn rate(&self) -> u32 {
        self.rate
    }

    /// The stock level this side keeps or stocks, or `None`.
    pub const fn minmax(&self) -> Option<u32> {
        self.minmax
    }

    /// This side's settings as one comma-separated field list (see
    /// [`Channel::save`]): mode, priority, rate, minmax (`-` for none), then
    /// the redstone gate mode.
    fn save(&self) -> String {
        format!(
            "{},{},{},{},{},{}",
            self.mode.name(),
            self.priority,
            self.rate,
            self.minmax
                .map_or_else(|| "-".to_string(), |n| n.to_string()),
            self.rs_mode.name(),
            self.colors.save()
        )
    }

    /// The settings a saved field list wrote, or `None` when it is damaged.
    /// A three-field list is a 0.2.21 save (the stock level defaults) and a
    /// four-field one a 0.2.22–0.2.26 save (the redstone gate defaults to
    /// `IGNORED`).
    fn load(fields: &[&str]) -> Option<Self> {
        let (colors, fields) = ColourMask::peel(fields);
        let (mode, priority, rate, minmax, rs_mode) = match fields {
            [mode, priority, rate] => (*mode, *priority, *rate, "-", "ignored"),
            [mode, priority, rate, minmax] => (*mode, *priority, *rate, *minmax, "ignored"),
            [mode, priority, rate, minmax, rs] => (*mode, *priority, *rate, *minmax, *rs),
            _ => return None,
        };
        Some(EnergySettings {
            mode: TransferMode::named(mode)?,
            priority: priority.parse().ok()?,
            rate: rate.parse().ok()?,
            minmax: if minmax == "-" {
                None
            } else {
                Some(minmax.parse().ok()?)
            },
            rs_mode: RsMode::named(rs_mode)?,
            colors,
        })
    }
}

/// One connector side on an energy channel: upstream's `SidedConsumer` and
/// its `EnergyConnectorSettings` — the side is the face that looks at the
/// energy block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnergyEntry {
    pub connector: Pos,
    pub side: Face,
    pub settings: EnergySettings,
}

impl EnergyEntry {
    /// The connector/side this entry serves, which is how a channel keys it.
    const fn key(&self) -> (Pos, Face) {
        (self.connector, self.side)
    }

    fn save(&self) -> String {
        format!(
            "{},{},{},{},{}",
            self.connector[0],
            self.connector[1],
            self.connector[2],
            FACE_NAMES[self.side],
            self.settings.save()
        )
    }

    fn load(fields: &[&str]) -> Option<Self> {
        let [x, y, z, side, settings @ ..] = fields else {
            return None;
        };
        Some(EnergyEntry {
            connector: [x.parse().ok()?, y.parse().ok()?, z.parse().ok()?],
            side: face_named(side)?,
            settings: EnergySettings::load(settings)?,
        })
    }
}

/// `Config.maxFluidRateNormal`: mB an operation a connector with no GUI
/// rate moves (`setup/Config.java:110-112`; `FluidConnectorSettings.java:
/// 129-131`).
pub const DEFAULT_FLUID_RATE_MB: u32 = 1_000;

/// `FluidConnectorSettings.speed = 2` (`FluidConnectorSettings.java:69`):
/// with the channel tick's divisor below, one operation every 20 ticks.
pub const DEFAULT_FLUID_SPEED: u32 = 2;

/// The fluid tick's divisor: `FluidChannelSettings.tick` acts when its
/// delay counter is a multiple of 10, and an extractor runs when the
/// quotient is a multiple of its speed (`:105-121`), so one operation is
/// due every `speed * 10` ticks.
pub const FLUID_TICK_DIVISOR: u64 = 10;

/// The ticks one fluid operation of a connector at `speed` spans. A stored
/// zero (which the screen cannot produce) reads as one, never as a
/// division by zero.
#[must_use]
pub fn fluid_interval(speed: u32) -> u64 {
    let speed = if speed == 0 { 1 } else { speed };
    u64::from(speed) * FLUID_TICK_DIVISOR
}

/// The step of the fluid speed list: its intervals are multiples of ten ticks,
/// the channel tick's own divisor, and the screen stores ticks / 10
/// (`FluidConnectorSettings.java:178,231`).
pub const FLUID_INTERVAL_STEP: u32 = 10;

/// The fastest fluid interval a connector kind offers: the screen's list is
/// `Constants.SPEEDS` x 10 ticks (20..400) on a normal connector and
/// `ADVANCED_SPEEDS` x 10 (10..400) on an advanced one
/// (`FluidConnectorSettings.java:169-170`).
#[must_use]
pub const fn fluid_speed_floor(advanced: bool) -> u32 {
    if advanced { 10 } else { 20 }
}

/// The slowest fluid interval: both lists end at 400 ticks (speed 40).
pub const MAX_FLUID_INTERVAL: u32 = 400;

/// The speed divisor a requested tick interval stores, as the screen's speed
/// list does: snapped to the ten-tick list, clamped to the connector kind's
/// list, divided by ten, and never zero (`FluidConnectorSettings.java:219-221`
/// turns a stored zero into two).
#[must_use]
pub fn fluid_speed_for(ticks: u32, advanced: bool) -> u32 {
    let rounded = ticks - ticks % FLUID_INTERVAL_STEP;
    (rounded.clamp(fluid_speed_floor(advanced), MAX_FLUID_INTERVAL) / FLUID_INTERVAL_STEP).max(1)
}

/// One connector side's fluid settings: upstream `FluidConnectorSettings`,
/// of which this slice keeps the mode, the priority, the rate (mB per
/// operation), the speed, the fluid filter (one fluid id, upstream's ghost
/// slot reduced as the item channel's is) and the `minmax` stock level
/// (`FluidConnectorSettings.java:64-70,209-217`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidSettings {
    mode: TransferMode,
    priority: i32,
    rate: u32,
    speed: u32,
    filter: Option<String>,
    minmax: Option<u32>,
    rs_mode: RsMode,
    colors: ColourMask,
}

impl FluidSettings {
    /// Fresh settings for one connector side, with upstream's defaults:
    /// priority 0, no GUI rate (so [`DEFAULT_FLUID_RATE_MB`]), speed
    /// [`DEFAULT_FLUID_SPEED`], no filter and no `minmax`.
    pub fn new(mode: TransferMode) -> Self {
        FluidSettings {
            mode,
            priority: DEFAULT_PRIORITY,
            rate: DEFAULT_FLUID_RATE_MB,
            speed: DEFAULT_FLUID_SPEED,
            filter: None,
            minmax: None,
            rs_mode: RsMode::Ignored,
            colors: ColourMask::new(),
        }
    }

    /// The same settings at another priority.
    pub fn with_priority(self, priority: i32) -> Self {
        FluidSettings { priority, ..self }
    }

    /// The same settings at another rate in mB per operation; zero moves
    /// nothing.
    pub fn with_rate(self, rate: u32) -> Self {
        FluidSettings { rate, ..self }
    }

    /// The same settings at another speed (see [`fluid_interval`]).
    pub fn with_speed(self, speed: u32) -> Self {
        FluidSettings { speed, ..self }
    }

    /// The same settings accepting only `fluid` (upstream's ghost filter,
    /// `FluidConnectorSettings.java:209-217`).
    pub fn with_filter(self, fluid: &str) -> Self {
        FluidSettings {
            filter: Some(fluid.to_string()),
            ..self
        }
    }

    /// The same settings accepting any fluid.
    pub fn without_filter(self) -> Self {
        FluidSettings {
            filter: None,
            ..self
        }
    }

    /// The same settings at another `minmax` stock level: what the side
    /// keeps (extract) or stocks (insert).
    pub fn with_minmax(self, minmax: u32) -> Self {
        FluidSettings {
            minmax: Some(minmax),
            ..self
        }
    }

    /// The same settings with no `minmax`.
    pub fn without_minmax(self) -> Self {
        FluidSettings {
            minmax: None,
            ..self
        }
    }

    /// The same settings under another redstone gate mode.
    pub fn with_rs_mode(self, rs_mode: RsMode) -> Self {
        FluidSettings { rs_mode, ..self }
    }

    /// The same settings naming `colour` in one of the four "enable on color"
    /// slots (`AbstractConnectorSettings`).
    pub fn with_colour(self, slot: usize, colour: LogicColour) -> Self {
        FluidSettings {
            colors: self.colors.with_colour(slot, colour),
            ..self
        }
    }

    /// The four "enable on color" slots.
    pub const fn colors(&self) -> ColourMask {
        self.colors
    }

    /// What the connector's redstone gate waits for, or ignores.
    pub const fn rs_mode(&self) -> RsMode {
        self.rs_mode
    }

    pub const fn mode(&self) -> TransferMode {
        self.mode
    }

    pub const fn priority(&self) -> i32 {
        self.priority
    }

    /// The mB one operation of this side inputs or outputs.
    pub const fn rate(&self) -> u32 {
        self.rate
    }

    pub const fn speed(&self) -> u32 {
        self.speed
    }

    /// The one fluid this side filters for, or `None` for any.
    pub fn filter(&self) -> Option<&str> {
        self.filter.as_deref()
    }

    /// The stock level this side keeps or stocks, or `None`.
    pub const fn minmax(&self) -> Option<u32> {
        self.minmax
    }

    /// This side's settings as one comma-separated field list (see
    /// [`Channel::save`]): mode, priority, rate, speed, filter, minmax, then
    /// the redstone gate mode, with `-` for an unset filter or stock level.
    fn save(&self) -> String {
        format!(
            "{},{},{},{},{},{},{},{}",
            self.mode.name(),
            self.priority,
            self.rate,
            self.speed,
            self.filter.as_deref().unwrap_or("-"),
            self.minmax
                .map_or_else(|| "-".to_string(), |n| n.to_string()),
            self.rs_mode.name(),
            self.colors.save()
        )
    }

    /// The settings a saved field list wrote, or `None` when it is damaged.
    /// A four-field list is a 0.2.19 save (filter and stock level default) and
    /// a six-field one a 0.2.20–0.2.26 save (the redstone gate defaults to
    /// `IGNORED`).
    fn load(fields: &[&str]) -> Option<Self> {
        let (colors, fields) = ColourMask::peel(fields);
        let (mode, priority, rate, speed, filter, minmax, rs_mode) = match fields {
            [mode, priority, rate, speed] => (*mode, *priority, *rate, *speed, "-", "-", "ignored"),
            [mode, priority, rate, speed, filter, minmax] => {
                (*mode, *priority, *rate, *speed, *filter, *minmax, "ignored")
            }
            [mode, priority, rate, speed, filter, minmax, rs] => {
                (*mode, *priority, *rate, *speed, *filter, *minmax, *rs)
            }
            _ => return None,
        };
        Some(FluidSettings {
            mode: TransferMode::named(mode)?,
            priority: priority.parse().ok()?,
            rate: rate.parse().ok()?,
            speed: speed.parse().ok()?,
            filter: (filter != "-").then(|| filter.to_string()),
            minmax: if minmax == "-" {
                None
            } else {
                Some(minmax.parse().ok()?)
            },
            rs_mode: RsMode::named(rs_mode)?,
            colors,
        })
    }
}

/// One connector side on a fluid channel: upstream's `SidedConsumer` and
/// its `FluidConnectorSettings` — the side is the face that looks at the
/// fluid block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidEntry {
    pub connector: Pos,
    pub side: Face,
    pub settings: FluidSettings,
}

impl FluidEntry {
    /// The connector/side this entry serves, which is how a channel keys it.
    const fn key(&self) -> (Pos, Face) {
        (self.connector, self.side)
    }

    fn save(&self) -> String {
        format!(
            "{},{},{},{},{}",
            self.connector[0],
            self.connector[1],
            self.connector[2],
            FACE_NAMES[self.side],
            self.settings.save()
        )
    }

    fn load(fields: &[&str]) -> Option<Self> {
        let [x, y, z, side, settings @ ..] = fields else {
            return None;
        };
        Some(FluidEntry {
            connector: [x.parse().ok()?, y.parse().ok()?, z.parse().ok()?],
            side: face_named(side)?,
            settings: FluidSettings::load(settings)?,
        })
    }
}

/// How an RS sensor compares the signal behind its connector with its
/// amount: upstream's `Operator` (`Operator.java:44-46`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SensorOperator {
    /// `=`: the signal equals the amount.
    Equal,
    /// `!=`: the signal differs from the amount.
    NotEqual,
    /// `<`: the signal is under the amount.
    Less,
    /// `>`: the signal is over the amount.
    #[default]
    Greater,
    /// `<=`: the signal is at most the amount.
    LessOrEqual,
    /// `>=`: the signal is at least the amount.
    GreaterOrEqual,
}

impl SensorOperator {
    /// The operator a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "eq" => Some(Self::Equal),
            "ne" => Some(Self::NotEqual),
            "lt" => Some(Self::Less),
            "gt" => Some(Self::Greater),
            "le" => Some(Self::LessOrEqual),
            "ge" => Some(Self::GreaterOrEqual),
            _ => None,
        }
    }

    /// The operator's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Equal => "eq",
            Self::NotEqual => "ne",
            Self::Less => "lt",
            Self::Greater => "gt",
            Self::LessOrEqual => "le",
            Self::GreaterOrEqual => "ge",
        }
    }

    /// Whether `signal` matches `amount` under this operator
    /// (`Operator.match`, `Operator.java:44-46`).
    pub const fn matches(self, signal: i32, amount: i32) -> bool {
        match self {
            Self::Equal => signal == amount,
            Self::NotEqual => signal != amount,
            Self::Less => signal < amount,
            Self::Greater => signal > amount,
            Self::LessOrEqual => signal <= amount,
            Self::GreaterOrEqual => signal >= amount,
        }
    }
}

/// What one logic connector side does: upstream's `RSSensor` reads, its
/// `RSOutput` emits. One settings object carries both roles' fields (the
/// unused half keeps its default), as the saved entry has one field list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogicRole {
    /// An RS sensor: thresholds the signal behind the connector.
    Sensor,
    /// An RS output: emits its configured level, or 0, by the channel bit.
    Output,
}

impl LogicRole {
    /// The role a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "sensor" => Some(Self::Sensor),
            "output" => Some(Self::Output),
            _ => None,
        }
    }

    /// The role's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sensor => "sensor",
            Self::Output => "output",
        }
    }
}

/// What a logic sensor scans: upstream's `SensorMode` (`SensorMode.java`,
/// `RSSensor.java:147-186`). The port carries the redstone signal, the FE
/// stored in the connected block, the items in the connected inventory, the
/// fluid in the connected tanks, and off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SensorMode {
    /// `OFF`: the sensor reads false.
    Off,
    /// `RS`: the redstone signal behind the connector.
    #[default]
    Rs,
    /// `ENERGY`: the FE stored in the block behind the connector.
    Energy,
    /// `ITEM`: the items counted in the container behind the connector.
    Item,
    /// `FLUID`: the fluid counted in the tanks behind the connector.
    Fluid,
}

impl SensorMode {
    /// The mode a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "off" => Some(Self::Off),
            "rs" => Some(Self::Rs),
            "energy" => Some(Self::Energy),
            "item" => Some(Self::Item),
            "fluid" => Some(Self::Fluid),
            _ => None,
        }
    }

    /// The mode's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Rs => "rs",
            Self::Energy => "energy",
            Self::Item => "item",
            Self::Fluid => "fluid",
        }
    }
}

/// One of the sixteen colours a logic channel carries a bit for: upstream's
/// `Color` (`rftoolsbase .../api/xnet/channels/Color.java`). The ordinal is
/// the bit index (`LogicChannelSettings.java:104-111`:
/// `colors |= 1 << sensor.getOutputColor().ordinal()`), so the order below is
/// upstream's and must not be rearranged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum LogicColour {
    /// `OFF`: the fresh sensor's colour (`RSSensor.java:43`).
    #[default]
    Off = 0,
    /// `WHITE`.
    White = 1,
    /// `RED`.
    Red = 2,
    /// `GREEN`.
    Green = 3,
    /// `BLUE`.
    Blue = 4,
    /// `YELLOW`.
    Yellow = 5,
    /// `CYAN`.
    Cyan = 6,
    /// `PURPLE`.
    Purple = 7,
    /// `ORANGE`.
    Orange = 8,
    /// `GRAY`.
    Gray = 9,
    /// `DARK_RED`.
    DarkRed = 10,
    /// `DARK_GREEN`.
    DarkGreen = 11,
    /// `DARK_BLUE`.
    DarkBlue = 12,
    /// `DARK_YELLOW`.
    DarkYellow = 13,
    /// `DARK_CYAN`.
    DarkCyan = 14,
    /// `DARK_PURPLE`.
    DarkPurple = 15,
}

impl LogicColour {
    /// Every colour, in ordinal order (the bit order of the masks).
    pub const ALL: [LogicColour; 16] = [
        Self::Off,
        Self::White,
        Self::Red,
        Self::Green,
        Self::Blue,
        Self::Yellow,
        Self::Cyan,
        Self::Purple,
        Self::Orange,
        Self::Gray,
        Self::DarkRed,
        Self::DarkGreen,
        Self::DarkBlue,
        Self::DarkYellow,
        Self::DarkCyan,
        Self::DarkPurple,
    ];

    /// The colour a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "off" => Some(Self::Off),
            "white" => Some(Self::White),
            "red" => Some(Self::Red),
            "green" => Some(Self::Green),
            "blue" => Some(Self::Blue),
            "yellow" => Some(Self::Yellow),
            "cyan" => Some(Self::Cyan),
            "purple" => Some(Self::Purple),
            "orange" => Some(Self::Orange),
            "gray" => Some(Self::Gray),
            "dark_red" => Some(Self::DarkRed),
            "dark_green" => Some(Self::DarkGreen),
            "dark_blue" => Some(Self::DarkBlue),
            "dark_yellow" => Some(Self::DarkYellow),
            "dark_cyan" => Some(Self::DarkCyan),
            "dark_purple" => Some(Self::DarkPurple),
            _ => None,
        }
    }

    /// The colour's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::White => "white",
            Self::Red => "red",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Yellow => "yellow",
            Self::Cyan => "cyan",
            Self::Purple => "purple",
            Self::Orange => "orange",
            Self::Gray => "gray",
            Self::DarkRed => "dark_red",
            Self::DarkGreen => "dark_green",
            Self::DarkBlue => "dark_blue",
            Self::DarkYellow => "dark_yellow",
            Self::DarkCyan => "dark_cyan",
            Self::DarkPurple => "dark_purple",
        }
    }

    /// This colour's bit in the channel mask: one bit per colour, its ordinal
    /// (`LogicChannelSettings.java:106`).
    pub const fn bit(self) -> u16 {
        1u16 << (self as u16)
    }
}

/// The four "enable on color" slots of one connector side: upstream
/// `AbstractConnectorSettings`'s `color0..color3` (`BaseSettings`), each one of
/// the sixteen [`LogicColour`]s (`Color.java`) or [`LogicColour::Off`]. An entry
/// passes the controller's colour gate when the controller's mask holds every
/// bit this mask names (`calculateColorsMask`, `TileEntityController.matchColor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ColourMask {
    colors: [LogicColour; 4],
}

impl ColourMask {
    /// Four OFF slots, upstream's `DEFAULT_SETTINGS`.
    pub const fn new() -> Self {
        ColourMask {
            colors: [LogicColour::Off; 4],
        }
    }

    /// The colour in `slot`, or `None` outside the four.
    pub fn colour(&self, slot: usize) -> Option<LogicColour> {
        self.colors.get(slot).copied()
    }

    /// The same mask with `slot` set to `colour`; outside the four it is
    /// unchanged (the GUI has exactly four selectors).
    pub fn with_colour(self, slot: usize, colour: LogicColour) -> Self {
        let mut colors = self.colors;
        if let Some(at) = colors.get_mut(slot) {
            *at = colour;
        }
        ColourMask { colors }
    }

    /// The mask the controller compares: one bit per colour that is not OFF,
    /// at its ordinal (`calculateColorsMask`).
    pub fn bits(self) -> u16 {
        self.colors
            .iter()
            .filter(|colour| **colour != LogicColour::Off)
            .fold(0, |mask, colour| mask | colour.bit())
    }

    /// Whether no colour is demanded (such a mask always passes).
    pub fn is_empty(self) -> bool {
        self.colors.iter().all(|colour| *colour == LogicColour::Off)
    }

    /// The names of the colours set, in ordinal order, one per colour (a
    /// colour named in two slots is one bit), as the readout prints them.
    pub fn names(self) -> Vec<&'static str> {
        colour_names(self.bits())
    }

    /// The four slots as four comma fields, the tail of every connector's
    /// saved field list (upstream saves color0..color3 in its NBT).
    fn save(self) -> String {
        self.colors
            .iter()
            .map(|colour| colour.name())
            .collect::<Vec<_>>()
            .join(",")
    }

    /// Split the four trailing colour words off a saved field list, or leave
    /// it whole when the tail is not four colours (an older save: an item id
    /// is namespaced and never a colour word).
    fn peel<'a>(fields: &'a [&'a str]) -> (Self, &'a [&'a str]) {
        if fields.len() < 4 {
            return (ColourMask::new(), fields);
        }
        let (head, tail) = fields.split_at(fields.len() - 4);
        let mut colors = [LogicColour::Off; 4];
        for (slot, word) in tail.iter().enumerate() {
            match LogicColour::named(word) {
                Some(colour) => colors[slot] = colour,
                None => return (ColourMask::new(), fields),
            }
        }
        (ColourMask { colors }, head)
    }
}

/// The colours a mask lights, in ordinal order, for the readouts: a
/// controller's derived mask or an entry's demanded colours.
pub fn colour_names(mask: u16) -> Vec<&'static str> {
    LogicColour::ALL
        .iter()
        .enumerate()
        .filter(|(bit, _)| mask & (1 << bit) != 0)
        .map(|(_, colour)| colour.name())
        .collect()
}

/// Upstream `TileEntityController.matchColor` (`:261-264`): the controller's
/// colour mask holds every bit the entry demands
/// (`(colors & colorMask) == colorMask`). An entry with no colours always passes.
pub const fn match_color(controller_colors: u16, entry_mask: u16) -> bool {
    controller_colors & entry_mask == entry_mask
}

/// One channel's contribution to the controller's colour mask: upstream
/// `IChannelSettings.getColors`, which every kind but the logic channel answers
/// 0 (`ItemChannelSettings.java:120`, `EnergyChannelSettings.java:76`,
/// `FluidChannelSettings.java:340`, `NoneChannelSettings.java:79`); the logic
/// channel answers the sensor-derived mask of its last tick
/// (`LogicChannelSettings.java:78-80`).
pub const fn channel_colors(kind: ChannelType, logic_colors: u16) -> u16 {
    match kind {
        ChannelType::Logic => logic_colors,
        _ => 0,
    }
}

/// The controller's colour mask for the next tick: upstream
/// `TileEntityController.tickServer:295-307` ORs every enabled channel's
/// `getColors()` (a `none` channel is not enabled, `ChannelInfo.isEnabled`).
pub fn controller_colors(channels: impl Iterator<Item = (ChannelType, u16)>) -> u16 {
    channels.fold(0, |mask, (kind, logic_colors)| {
        mask | channel_colors(kind, logic_colors)
    })
}

/// The filter an output applies to its two input channel bits: upstream's
/// `LogicFilter` (`.../logic/enums/LogicFilter.java`) as
/// `LogicOperations.applyFilter` reads it (`LogicOperations.java:8-17,75-102`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LogicFilter {
    /// `DIRECT`: channel 1 passes through.
    #[default]
    Direct,
    /// `INVERTED`: channel 1, negated.
    Inverted,
    /// `OR`: either input.
    Or,
    /// `AND`: both inputs.
    And,
    /// `NOR`: neither input.
    Nor,
    /// `NAND`: not both inputs.
    Nand,
    /// `XOR`: exactly one input.
    Xor,
    /// `XNOR`: both or neither.
    Xnor,
    /// `LATCH`: toggles on a rising edge of input 1 and holds the bit.
    Latch,
    /// `COUNTER`: a pulse every `countingHolder` rising edges.
    Counter,
    /// `TIMER`: a pulse every `ticksHolder` ticks.
    Timer,
    /// `STATIC`: always true.
    Static,
}

impl LogicFilter {
    /// The filter a command or a saved setting names, if it names one.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "direct" => Some(Self::Direct),
            "inverted" => Some(Self::Inverted),
            "or" => Some(Self::Or),
            "and" => Some(Self::And),
            "nor" => Some(Self::Nor),
            "nand" => Some(Self::Nand),
            "xor" => Some(Self::Xor),
            "xnor" => Some(Self::Xnor),
            "latch" => Some(Self::Latch),
            "counter" => Some(Self::Counter),
            "timer" => Some(Self::Timer),
            "static" => Some(Self::Static),
            _ => None,
        }
    }

    /// The filter's command/readout name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Inverted => "inverted",
            Self::Or => "or",
            Self::And => "and",
            Self::Nor => "nor",
            Self::Nand => "nand",
            Self::Xor => "xor",
            Self::Xnor => "xnor",
            Self::Latch => "latch",
            Self::Counter => "counter",
            Self::Timer => "timer",
            Self::Static => "static",
        }
    }

    /// Whether the filter reads the second input channel (upstream shows
    /// channel 2 only for these, `LogicFilter.java:35-88`).
    pub const fn two_input(self) -> bool {
        matches!(
            self,
            Self::Or | Self::And | Self::Nor | Self::Nand | Self::Xor | Self::Xnor
        )
    }

    /// The filter's answer for the two input bits, or `None` for a filter that
    /// keeps state: the stateful ones run through `LogicSettings::apply_filter`,
    /// which carries their [`LogicOutputState`].
    pub const fn apply(self, input1: bool, input2: bool) -> Option<bool> {
        match self {
            Self::Direct => Some(input1),
            Self::Inverted => Some(!input1),
            Self::Or => Some(input1 | input2),
            Self::And => Some(input1 & input2),
            Self::Nor => Some(!(input1 | input2)),
            Self::Nand => Some(!(input1 & input2)),
            Self::Xor => Some(input1 != input2),
            Self::Xnor => Some(input1 == input2),
            Self::Static => Some(true),
            Self::Latch | Self::Counter | Self::Timer => None,
        }
    }
}

/// The runtime state of one logic output: upstream's `RSOutput` runtime fields
/// (`RSOutput.java:36-41`) - the latch's flip state, the last input it saw, the
/// impulse's remainder, the counter's current and the timer's current, each with
/// the holder it ran with (a holder change restarts its current,
/// `:149-157`). Upstream keeps them on the connector's settings object and
/// saves them in its NBT (`:244-258`); at this pin a block-entity write inside
/// a tick is reverted, so the port keeps them in the controller's session map
/// instead, and they start fresh on load as the jar's constructor does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogicOutputState {
    /// `flipFlapState`: the latch's held answer (`RSOutput.java:37`).
    flip_flap: bool,
    /// `lastInputTrue`: the input the state machine saw last (`:38`).
    last_input_true: bool,
    /// `impulseRemaining`: ticks of impulse left (`:39`).
    impulse_remaining: i32,
    /// `countingCurrent`: rising edges since the last counter pulse (`:40`).
    counting_current: i32,
    /// `ticksCurrent`: ticks since the last timer pulse (`:41`).
    ticks_current: i32,
    /// The counter's holder when `counting_current` was last started.
    counting_holder: i32,
    /// The timer's holder when `ticks_current` was last started.
    ticks_holder: i32,
}

impl Default for LogicOutputState {
    /// The jar's field initializers: latch off, no impulse left, counting at 0
    /// with holder 0, and the timer at 5 with holder 5 (`RSOutput.java:33-41`).
    fn default() -> Self {
        LogicOutputState {
            flip_flap: false,
            last_input_true: false,
            impulse_remaining: 0,
            counting_current: 0,
            ticks_current: 5,
            counting_holder: 0,
            ticks_holder: 5,
        }
    }
}

impl LogicOutputState {
    /// One tick of the impulse's remainder: answers true while a remainder was
    /// left (`RSOutput.java:195-201`).
    fn decrease_impulse(&mut self) -> bool {
        if self.impulse_remaining > 0 {
            self.impulse_remaining -= 1;
            true
        } else {
            false
        }
    }
}

/// One connector side's logic settings: upstream's `LogicConnectorSettings`
/// reduced to the sensor (`RSSensor.java:147-186`) and the output
/// (`RSOutput.java:24-41`, `LogicChannelSettings.java:126-133`). The sensor
/// scans its mode's quantity, with one optional filter id (the jar's ghost
/// slot) for the item/fluid modes, and sets the bit of its output colour; an
/// output reads the two channel bits it names and combines them through its
/// logic filter, carrying its runtime state in [`LogicOutputState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicSettings {
    role: LogicRole,
    mode: SensorMode,
    operator: SensorOperator,
    amount: i32,
    redstone_out: u8,
    filter: Option<String>,
    colour: LogicColour,
    logic_filter: LogicFilter,
    input1: LogicColour,
    input2: LogicColour,
    counting_holder: i32,
    ticks_holder: i32,
    impulse: bool,
    impulse_duration: i32,
    rs_mode: RsMode,
    colors: ColourMask,
}

impl LogicSettings {
    /// Fresh settings for a sensor side: `>` against 0 (any positive signal
    /// reads true), the harness's explicit threshold replacing it in use.
    /// The mode stays the port's proven RS read; upstream's fresh sensor is
    /// OFF (`RSSensor.java:38`) - a recorded deviation kept for the saved
    /// entries this port wrote before a mode existed.
    pub fn new_sensor() -> Self {
        LogicSettings {
            role: LogicRole::Sensor,
            mode: SensorMode::Rs,
            operator: SensorOperator::Greater,
            amount: 0,
            redstone_out: 0,
            filter: None,
            colour: LogicColour::Off,
            logic_filter: LogicFilter::Direct,
            input1: LogicColour::Off,
            input2: LogicColour::Off,
            counting_holder: 0,
            ticks_holder: 5,
            impulse: false,
            impulse_duration: 1,
            rs_mode: RsMode::Ignored,
            colors: ColourMask::new(),
        }
    }

    /// Fresh settings for an output side, with upstream's default
    /// `redstoneOut` of 0 (`RSOutput.java:28`), filter DIRECT, both input
    /// channels OFF (`:25-27`), counter holder 0 and timer holder 5 (`:33-34`),
    /// no impulse of duration 1 (`:30-31`).
    pub fn new_output() -> Self {
        LogicSettings {
            role: LogicRole::Output,
            mode: SensorMode::Rs,
            operator: SensorOperator::Greater,
            amount: 0,
            redstone_out: 0,
            filter: None,
            colour: LogicColour::Off,
            logic_filter: LogicFilter::Direct,
            input1: LogicColour::Off,
            input2: LogicColour::Off,
            counting_holder: 0,
            ticks_holder: 5,
            impulse: false,
            impulse_duration: 1,
            rs_mode: RsMode::Ignored,
            colors: ColourMask::new(),
        }
    }

    pub const fn role(&self) -> LogicRole {
        self.role
    }

    /// What this side scans when it is a sensor.
    pub const fn sensor_mode(&self) -> SensorMode {
        self.mode
    }

    pub const fn operator(&self) -> SensorOperator {
        self.operator
    }

    pub const fn amount(&self) -> i32 {
        self.amount
    }

    pub const fn redstone_out(&self) -> u8 {
        self.redstone_out
    }

    /// The one id the item/fluid modes count, or `None` for everything
    /// (upstream's ghost slot, `RSSensor.java:44,154-160`).
    pub fn filter(&self) -> Option<&str> {
        self.filter.as_deref()
    }

    /// The bit this sensor sets when it reads true (`RSSensor.java:43,110-115`).
    pub const fn output_colour(&self) -> LogicColour {
        self.colour
    }

    /// The boolean filter this output applies (`RSOutput.java:25`).
    pub const fn logic_filter(&self) -> LogicFilter {
        self.logic_filter
    }

    /// The first channel colour this output reads (`RSOutput.java:26`).
    pub const fn input1(&self) -> LogicColour {
        self.input1
    }

    /// The second channel colour this output reads (`RSOutput.java:27`).
    pub const fn input2(&self) -> LogicColour {
        self.input2
    }

    /// The counter's holder: how many rising edges make a pulse
    /// (`RSOutput.java:33`).
    pub const fn counting_holder(&self) -> i32 {
        self.counting_holder
    }

    /// The timer's holder: how many ticks make a pulse (`RSOutput.java:34`).
    pub const fn ticks_holder(&self) -> i32 {
        self.ticks_holder
    }

    /// Whether the output stretches its answer into an impulse
    /// (`RSOutput.java:30`).
    pub const fn impulse(&self) -> bool {
        self.impulse
    }

    /// The impulse's length in ticks (`RSOutput.java:31`).
    pub const fn impulse_duration(&self) -> i32 {
        self.impulse_duration
    }

    /// The same settings scanning another quantity.
    pub fn with_sensor_mode(self, mode: SensorMode) -> Self {
        LogicSettings { mode, ..self }
    }

    /// The same settings counting only `filter` in the item/fluid modes.
    pub fn with_filter(self, filter: &str) -> Self {
        LogicSettings {
            filter: Some(filter.to_string()),
            ..self
        }
    }

    /// The same settings counting everything in the item/fluid modes.
    pub fn without_filter(self) -> Self {
        LogicSettings {
            filter: None,
            ..self
        }
    }

    /// The same settings at another comparison operator.
    pub fn with_operator(self, operator: SensorOperator) -> Self {
        LogicSettings { operator, ..self }
    }

    /// The same settings at another threshold amount.
    pub fn with_amount(self, amount: i32) -> Self {
        LogicSettings { amount, ..self }
    }

    /// The same settings at another configured output level, clamped to a
    /// redstone level (the GUI offers 0..15, `RSOutput.java:220`).
    pub fn with_redstone_out(self, level: i32) -> Self {
        LogicSettings {
            redstone_out: level.clamp(0, 15) as u8,
            ..self
        }
    }

    /// The same settings setting another colour bit as a sensor.
    pub fn with_output_colour(self, colour: LogicColour) -> Self {
        LogicSettings { colour, ..self }
    }

    /// The same settings applying another boolean filter as an output.
    pub fn with_logic_filter(self, filter: LogicFilter) -> Self {
        LogicSettings {
            logic_filter: filter,
            ..self
        }
    }

    /// The same settings reading `colour` as the first input channel.
    pub fn with_input1(self, colour: LogicColour) -> Self {
        LogicSettings {
            input1: colour,
            ..self
        }
    }

    /// The same settings reading `colour` as the second input channel.
    pub fn with_input2(self, colour: LogicColour) -> Self {
        LogicSettings {
            input2: colour,
            ..self
        }
    }

    /// The same settings pulsing every `holder` counter rising edges
    /// (`RSOutput.java:33`; the GUI's range starts at 0, `LogicFilter.java:100`).
    pub fn with_counting_holder(self, holder: i32) -> Self {
        LogicSettings {
            counting_holder: holder,
            ..self
        }
    }

    /// The same settings pulsing every `holder` timer ticks
    /// (`RSOutput.java:34`; the GUI offers 5 and up, `LogicFilter.java:107`).
    pub fn with_ticks_holder(self, holder: i32) -> Self {
        LogicSettings {
            ticks_holder: holder,
            ..self
        }
    }

    /// The same settings with the impulse modifier on or off
    /// (`RSOutput.java:30`).
    pub fn with_impulse(self, impulse: bool) -> Self {
        LogicSettings { impulse, ..self }
    }

    /// The same settings with an impulse `duration` ticks long
    /// (`RSOutput.java:31`; the GUI offers 1..9999, `LogicFilter.java:143`).
    pub fn with_impulse_duration(self, duration: i32) -> Self {
        LogicSettings {
            impulse_duration: duration,
            ..self
        }
    }

    /// The same settings under another redstone gate mode.
    pub fn with_rs_mode(self, rs_mode: RsMode) -> Self {
        LogicSettings { rs_mode, ..self }
    }

    /// The same settings naming `colour` in one of the four "enable on color"
    /// slots (`AbstractConnectorSettings`).
    pub fn with_colour(self, slot: usize, colour: LogicColour) -> Self {
        LogicSettings {
            colors: self.colors.with_colour(slot, colour),
            ..self
        }
    }

    /// The four "enable on color" slots.
    pub const fn colors(&self) -> ColourMask {
        self.colors
    }

    /// What the connector's redstone gate waits for, or ignores.
    pub const fn rs_mode(&self) -> RsMode {
        self.rs_mode
    }

    /// Whether this side, as a sensor, reads the measured quantity true: the
    /// operator matched against the amount (`RSSensor.java:177-180`). The
    /// caller measures what the mode scans (signal, stored FE, item count,
    /// fluid amount); an OFF sensor and an output side never read true.
    pub fn sensor_test(&self, measured: i32) -> bool {
        self.role == LogicRole::Sensor
            && self.mode != SensorMode::Off
            && self.operator.matches(measured, self.amount)
    }

    /// The level this side, as an output, emits for the channel colour mask,
    /// carrying `state` from tick to tick: its configured `redstoneOut` when
    /// its filter answers true, else 0 (`LogicChannelSettings.java:126-132`,
    /// `LogicOperations.java:8-17`). A sensor side emits nothing.
    pub fn output_level(&self, state: &mut LogicOutputState, colors: u16) -> u8 {
        if self.role != LogicRole::Output {
            return 0;
        }
        let input1 = colors & self.input1.bit() != 0;
        let input2 = colors & self.input2.bit() != 0;
        if self.apply_filter(state, input1, input2) {
            self.redstone_out
        } else {
            0
        }
    }

    /// One tick of the output's filter, advancing `state` as the jar's
    /// `LogicOperations.applyFilter` does (`:8-17`).
    fn apply_filter(&self, state: &mut LogicOutputState, input1: bool, input2: bool) -> bool {
        match self.logic_filter {
            // `toggleLatch` (`LogicOperations.java:41-49`).
            LogicFilter::Latch => {
                if state.last_input_true != input1 {
                    if input1 {
                        state.flip_flap = !state.flip_flap;
                    }
                    state.last_input_true = input1;
                }
                state.flip_flap
            }
            // `counting` (`LogicOperations.java:51-63`): a holder change
            // restarts the count, as loading the settings does
            // (`RSOutput.java:149-152`, `LogicConnectorSettings.java:232`).
            LogicFilter::Counter => {
                if state.counting_holder != self.counting_holder {
                    state.counting_holder = self.counting_holder;
                    state.counting_current = self.counting_holder;
                }
                if state.last_input_true != input1 {
                    if input1 {
                        state.counting_current += 1;
                    }
                    state.last_input_true = input1;
                }
                if state.counting_current >= self.counting_holder {
                    state.counting_current = 0;
                    true
                } else {
                    false
                }
            }
            // `timer` (`LogicOperations.java:65-73`), with the same restart
            // on a holder change (`RSOutput.java:154-157`).
            LogicFilter::Timer => {
                if state.ticks_holder != self.ticks_holder {
                    state.ticks_holder = self.ticks_holder;
                    state.ticks_current = self.ticks_holder;
                }
                if state.ticks_current >= self.ticks_holder {
                    state.ticks_current = 0;
                    true
                } else {
                    state.ticks_current += 1;
                    false
                }
            }
            // `STATIC` answers true without the impulse GUI or wrapper
            // (`LogicOperations.java:14`, `LogicFilter.java:111-115`).
            LogicFilter::Static => true,
            // The stateless set goes through the impulse wrapper
            // (`LogicOperations.java:10,75-102`).
            filter => match filter.apply(input1, input2) {
                Some(active) => self.apply_impulse(state, active),
                None => false,
            },
        }
    }

    /// Upstream's impulse wrapper (`LogicOperations.java:75-102`,
    /// `RSOutput.java:195-207`): a rising answer starts the duration and keeps
    /// answering true while it counts down, even after the input falls; a held
    /// answer never retriggers.
    fn apply_impulse(&self, state: &mut LogicOutputState, active: bool) -> bool {
        if !self.impulse {
            return active;
        }
        if state.last_input_true {
            state.last_input_true = active;
            return state.decrease_impulse();
        }
        state.last_input_true = active;
        if active {
            state.impulse_remaining = self.impulse_duration;
            state.impulse_remaining -= 1;
            state.last_input_true = true;
            return true;
        }
        state.decrease_impulse()
    }

    /// This side's settings as one comma-separated field list (see
    /// [`Channel::save`]): role, operator, amount, redstoneOut, sensor mode,
    /// item filter (`-` for none), output colour, logic filter, input channel
    /// 1, input channel 2, counter holder, timer holder, impulse (`on`/`off`),
    /// impulse duration, then the redstone gate mode.
    fn save(&self) -> String {
        format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.role.name(),
            self.operator.name(),
            self.amount,
            self.redstone_out,
            self.mode.name(),
            self.filter.as_deref().unwrap_or("-"),
            self.colour.name(),
            self.logic_filter.name(),
            self.input1.name(),
            self.input2.name(),
            self.counting_holder,
            self.ticks_holder,
            if self.impulse { "on" } else { "off" },
            self.impulse_duration,
            self.rs_mode.name(),
            self.colors.save()
        )
    }

    /// The settings a saved field list wrote, or `None` when it is damaged.
    /// The configured level clamps to 0..15, as a hand-edited save reads. A
    /// four-field list (0.2.22 and older) has no mode and loads as the RS
    /// read it was; a five-field list (0.2.23) has no filter; a six-field list
    /// (0.2.24) has no colour, filter or input channels and loads the jar's
    /// defaults for them (`RSOutput.java:25-27`, `RSSensor.java:43`); a
    /// ten-field list (0.2.25) has no counter/timer holders nor impulse and
    /// loads the jar's defaults for them (`RSOutput.java:30-34`); an
    /// eleven-field list (0.2.26) has no redstone gate mode and loads
    /// `IGNORED`, the jar's default (`AbstractConnectorSettings`).
    fn load(fields: &[&str]) -> Option<Self> {
        let (colors, fields) = ColourMask::peel(fields);
        let [role, operator, amount, redstone_out, rest @ ..] = fields else {
            return None;
        };
        // Only the field counts this port ever wrote are accepted; anything
        // else is a damaged save.
        if !matches!(rest.len(), 0 | 1 | 2 | 6 | 10 | 11) {
            return None;
        }
        let mode = rest.first().copied().unwrap_or("rs");
        let filter = rest.get(1).copied().unwrap_or("-");
        let colour = rest.get(2).copied().unwrap_or("off");
        let logic_filter = rest.get(3).copied().unwrap_or("direct");
        let input1 = rest.get(4).copied().unwrap_or("off");
        let input2 = rest.get(5).copied().unwrap_or("off");
        let counting_holder = rest.get(6).copied().unwrap_or("0");
        let ticks_holder = rest.get(7).copied().unwrap_or("5");
        let impulse = rest.get(8).copied().unwrap_or("off");
        let impulse_duration = rest.get(9).copied().unwrap_or("1");
        let rs_mode = rest.get(10).copied().unwrap_or("ignored");
        Some(LogicSettings {
            role: LogicRole::named(role)?,
            mode: SensorMode::named(mode)?,
            operator: SensorOperator::named(operator)?,
            amount: amount.parse().ok()?,
            redstone_out: redstone_out.parse::<i32>().ok()?.clamp(0, 15) as u8,
            filter: (filter != "-").then(|| filter.to_string()),
            colour: LogicColour::named(colour)?,
            logic_filter: LogicFilter::named(logic_filter)?,
            input1: LogicColour::named(input1)?,
            input2: LogicColour::named(input2)?,
            counting_holder: counting_holder.parse().ok()?,
            ticks_holder: ticks_holder.parse().ok()?,
            impulse: match impulse {
                "on" => true,
                "off" => false,
                _ => return None,
            },
            impulse_duration: impulse_duration.parse().ok()?,
            rs_mode: RsMode::named(rs_mode)?,
            colors,
        })
    }
}

/// One connector side on a logic channel: upstream's `SidedConsumer` and its
/// `LogicConnectorSettings` — the side is the face that looks at the block
/// the sensor reads or the output powers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogicEntry {
    pub connector: Pos,
    pub side: Face,
    pub settings: LogicSettings,
}

impl LogicEntry {
    /// The connector/side this entry serves, which is how a channel keys it.
    const fn key(&self) -> (Pos, Face) {
        (self.connector, self.side)
    }

    fn save(&self) -> String {
        format!(
            "{},{},{},{},{}",
            self.connector[0],
            self.connector[1],
            self.connector[2],
            FACE_NAMES[self.side],
            self.settings.save()
        )
    }

    fn load(fields: &[&str]) -> Option<Self> {
        let [x, y, z, side, settings @ ..] = fields else {
            return None;
        };
        Some(LogicEntry {
            connector: [x.parse().ok()?, y.parse().ok()?, z.parse().ok()?],
            side: face_named(side)?,
            settings: LogicSettings::load(settings)?,
        })
    }
}

/// The channel's colour mask for this tick: one bit per sensor side on the
/// channel that reads its measured quantity true, at that sensor's output
/// colour (`LogicChannelSettings.java:104-111`: `colors |= 1 <<
/// sensor.getOutputColor().ordinal()`). Upstream keeps sixteen bits and ORs
/// them; an output then reads the two bits its input channels name (`:126-129`).
/// `measure` reads what one sensor entry scans (its mode decides: the redstone
/// signal, the stored FE, the item count, the fluid amount); output sides are
/// never read.
pub fn channel_logic_colors<'a>(
    entries: impl Iterator<Item = &'a LogicEntry>,
    mut measure: impl FnMut(&LogicEntry) -> i32,
) -> u16 {
    entries
        .filter(|entry| entry.settings.role() == LogicRole::Sensor)
        .filter(|entry| entry.settings.sensor_test(measure(entry)))
        .fold(0, |colors, entry| {
            colors | entry.settings.output_colour().bit()
        })
}

/// One connector side on a channel: upstream's `SidedConsumer` and its
/// `IConnectorSettings` — the side is the face that looks at the inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub connector: Pos,
    pub side: Face,
    pub settings: ItemSettings,
}

impl Entry {
    /// The connector/side this entry serves, which is how a channel keys it.
    const fn key(&self) -> (Pos, Face) {
        (self.connector, self.side)
    }

    fn save(&self) -> String {
        format!(
            "{},{},{},{},{}",
            self.connector[0],
            self.connector[1],
            self.connector[2],
            FACE_NAMES[self.side],
            self.settings.save()
        )
    }

    fn load(fields: &[&str]) -> Option<Self> {
        let [x, y, z, side, settings @ ..] = fields else {
            return None;
        };
        Some(Entry {
            connector: [x.parse().ok()?, y.parse().ok()?, z.parse().ok()?],
            side: face_named(side)?,
            settings: ItemSettings::load(settings)?,
        })
    }
}

/// One controller channel: its kind, its distribution mode and its connector
/// sides. Upstream's `ChannelInfo`. Item, energy and fluid sides are kept in
/// separate lists: a channel carries one kind, and [`Channel::save`] writes
/// the list its kind reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    kind: ChannelType,
    /// Upstream `ChannelInfo.enabled`: the channel's own on/off switch. A
    /// typed channel starts enabled; the controller skips a disabled one
    /// before its tick cost (`TileEntityController.tickServer:290-300`).
    enabled: bool,
    /// Upstream `ChannelInfo.channelName`: a free-text label saved with the
    /// channel (`ChannelInfo.java:51`, the codec's optional `name` field,
    /// default ""). It names the channel in the readout and pairs remote
    /// channels between routers (`TileEntityRouter.java:162-191`); it gates
    /// nothing.
    name: String,
    mode: ChannelMode,
    entries: Vec<Entry>,
    energy_entries: Vec<EnergyEntry>,
    fluid_entries: Vec<FluidEntry>,
    logic_entries: Vec<LogicEntry>,
}

impl Channel {
    /// The mode a channel of `kind` starts in: upstream's per-kind default,
    /// round robin for a fluid channel (`FluidChannelSettings.java:49`) and
    /// priority for every other kind (`ItemChannelSettings.java:86`).
    const fn default_mode(kind: ChannelType) -> ChannelMode {
        match kind {
            ChannelType::Fluid => ChannelMode::RoundRobin,
            _ => ChannelMode::Priority,
        }
    }

    /// An unused channel of `kind` with no connector sides.
    pub const fn new(kind: ChannelType) -> Self {
        Channel {
            kind,
            // Upstream's constructor: `enabled = !isEmpty()`
            // (`ChannelInfo.java:84-88`), so a typed channel starts on and
            // the none channel starts off.
            enabled: !matches!(kind, ChannelType::None),
            name: String::new(),
            mode: Self::default_mode(kind),
            entries: Vec::new(),
            energy_entries: Vec::new(),
            fluid_entries: Vec::new(),
            logic_entries: Vec::new(),
        }
    }

    pub const fn kind(&self) -> ChannelType {
        self.kind
    }

    /// Whether the channel is on: upstream `ChannelInfo.isEnabled`. A
    /// disabled channel keeps its entries but is skipped by the controller.
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// The same channel switched on or off (upstream's setEnabled from the
    /// controller screen's channel toggle); its entries are kept.
    pub fn with_enabled(self, enabled: bool) -> Self {
        Channel { enabled, ..self }
    }

    /// The channel's own name: upstream `ChannelInfo.getChannelName`, empty
    /// when it has none (the codec's default).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The same channel under another name (upstream's `setChannelName` from
    /// the controller screen's text field); the empty string clears it.
    pub fn with_name(self, name: &str) -> Self {
        Channel {
            name: name.to_string(),
            ..self
        }
    }

    /// How this channel picks among its inserters.
    pub const fn mode(&self) -> ChannelMode {
        self.mode
    }

    /// The same channel with another distribution mode. The round-robin offset is
    /// session state (held by the caller), so it restarts with the mode, as
    /// upstream's `update` resets it.
    pub fn with_mode(self, mode: ChannelMode) -> Self {
        Channel { mode, ..self }
    }

    /// The item connector sides on this channel, in the order they were added.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The energy connector sides on this channel, in the order they were added.
    pub fn energy_entries(&self) -> &[EnergyEntry] {
        &self.energy_entries
    }

    /// The energy settings of one connector side, if it is on this channel.
    pub fn energy_entry(&self, connector: Pos, side: Face) -> Option<&EnergySettings> {
        self.energy_entries
            .iter()
            .find(|entry| entry.key() == (connector, side))
            .map(|entry| &entry.settings)
    }

    /// The fluid connector sides on this channel, in the order they were added.
    pub fn fluid_entries(&self) -> &[FluidEntry] {
        &self.fluid_entries
    }

    /// The fluid settings of one connector side, if it is on this channel.
    pub fn fluid_entry(&self, connector: Pos, side: Face) -> Option<&FluidSettings> {
        self.fluid_entries
            .iter()
            .find(|entry| entry.key() == (connector, side))
            .map(|entry| &entry.settings)
    }

    /// The settings of one connector side, if it is on this channel.
    pub fn entry(&self, connector: Pos, side: Face) -> Option<&ItemSettings> {
        self.entries
            .iter()
            .find(|entry| entry.key() == (connector, side))
            .map(|entry| &entry.settings)
    }

    /// The item the channel's filter ghost slot shows: the first filter entry
    /// of the first item connector side that has one.
    pub fn filter_slot_item(&self) -> Option<&str> {
        self.entries
            .iter()
            .find_map(|entry| entry.settings.first_filter())
    }

    /// The same channel with `item` added to every item connector side's
    /// filter, or with every side's filter emptied for `None`: the screen's
    /// one filter slot stands for upstream's per-side filter grid, so it
    /// writes them all.
    pub fn with_filtered(mut self, item: Option<&str>) -> Self {
        for entry in &mut self.entries {
            entry.settings = match item {
                Some(item) => entry.settings.clone().with_filter(item),
                None => entry.settings.clone().without_filters(),
            };
        }
        self
    }

    /// The same channel with `item` written on one connector side's filter
    /// list, or that side's list emptied for `None`: the connector screen's
    /// per-side ghost slot stands for upstream's 18-slot grid of one side, so
    /// it writes only that side's entry. A side that is not on the channel is
    /// unchanged.
    pub fn with_side_filtered(mut self, connector: Pos, side: Face, item: Option<&str>) -> Self {
        let known = self
            .entries
            .iter_mut()
            .find(|entry| entry.key() == (connector, side));
        if let Some(entry) = known {
            let settings = match item {
                Some(item) => entry.settings.clone().with_filter(item),
                None => entry.settings.clone().without_filters(),
            };
            entry.settings = settings;
        }
        self
    }

    /// The same channel with one connector side's transfer mode flipped
    /// (insert <-> extract): the connector screen's mode switch writes
    /// upstream's `TAG_MODE` on that side's entry
    /// (`ItemConnectorSettings.update:314`). A side that is not on the
    /// channel is unchanged.
    pub fn with_side_mode_flipped(mut self, connector: Pos, side: Face) -> Self {
        let known = self
            .entries
            .iter_mut()
            .find(|entry| entry.key() == (connector, side));
        if let Some(entry) = known {
            let settings = entry.settings.clone();
            let mode = settings.mode().flipped();
            entry.settings = settings.with_mode(mode);
        }
        self
    }

    /// The same channel with one connector side's priority advanced one step
    /// of the connector screen's widget cycle (0..9, then 0): upstream's
    /// `TAG_PRIORITY` field of that side's editor, stored by `update:326` and
    /// read by the destination sort on every operation. A side that is not on
    /// the channel is unchanged.
    pub fn with_side_priority_cycled(mut self, connector: Pos, side: Face) -> Self {
        let known = self
            .entries
            .iter_mut()
            .find(|entry| entry.key() == (connector, side));
        if let Some(entry) = known {
            let settings = entry.settings.clone();
            let priority = next_priority(settings.priority());
            entry.settings = settings.with_priority(priority);
        }
        self
    }

    /// The same channel with its filter slot's shown entry dropped from every
    /// item connector side's filter list: the shift-right click's write. The
    /// shown entry is the slot's first one ([`Self::filter_slot_item`]); a side
    /// that does not hold it is unchanged, and a channel whose slot is empty is
    /// returned as it is. The matcher is rebuilt from the remaining entries (as
    /// upstream's `update` invalidating it), so a dropped entry stops matching.
    pub fn with_first_filter_dropped(mut self) -> Self {
        let Some(shown) = self.filter_slot_item().map(str::to_string) else {
            return self;
        };
        for entry in &mut self.entries {
            entry.settings = entry.settings.clone().without_filter(&shown);
        }
        self
    }

    /// The same channel with every item connector side's index choice advanced
    /// one step: upstream's `filterIndex` widget is per side, and the reduced
    /// menu's one filter slot forwards its click to each, so each side moves
    /// its own Off/1/2/3/4 cycle (a side at 2 goes to 3 while one at Off goes
    /// to 1). A channel with no item sides is unchanged.
    pub fn with_cycled_filter_index(mut self) -> Self {
        for entry in &mut self.entries {
            let index = next_filter_index(entry.settings.filter_index());
            entry.settings = entry.settings.clone().with_filter_index(index);
        }
        self
    }

    /// The same channel with every item connector side's blacklist mode
    /// flipped: the reduced menu's one filter slot forwards its middle click to
    /// each side's `TAG_BLACKLIST` toggle, so a whitelist becomes an exclusion
    /// (and back) while each side keeps its own filter list. A channel with no
    /// item sides is unchanged.
    pub fn with_toggled_blacklist(mut self) -> Self {
        for entry in &mut self.entries {
            let blacklist = !entry.settings.blacklist();
            entry.settings = entry.settings.clone().with_blacklist(blacklist);
        }
        self
    }

    /// The channel with `entry` added, or with its settings replaced when that
    /// connector side is already on it.
    pub fn with_entry(mut self, entry: Entry) -> Self {
        match self
            .entries
            .iter_mut()
            .find(|known| known.key() == entry.key())
        {
            Some(known) => *known = entry,
            None => self.entries.push(entry),
        }
        self
    }

    /// The channel without that connector side.
    pub fn without(mut self, connector: Pos, side: Face) -> Self {
        self.entries
            .retain(|entry| entry.key() != (connector, side));
        self
    }

    /// The channel with `entry` added, or with its settings replaced when that
    /// connector side is already on this energy channel.
    pub fn with_energy_entry(mut self, entry: EnergyEntry) -> Self {
        match self
            .energy_entries
            .iter_mut()
            .find(|known| known.key() == entry.key())
        {
            Some(known) => *known = entry,
            None => self.energy_entries.push(entry),
        }
        self
    }

    /// The channel without that energy connector side.
    pub fn without_energy_entry(mut self, connector: Pos, side: Face) -> Self {
        self.energy_entries
            .retain(|entry| entry.key() != (connector, side));
        self
    }

    /// The channel with `entry` added, or with its settings replaced when that
    /// connector side is already on this fluid channel.
    pub fn with_fluid_entry(mut self, entry: FluidEntry) -> Self {
        match self
            .fluid_entries
            .iter_mut()
            .find(|known| known.key() == entry.key())
        {
            Some(known) => *known = entry,
            None => self.fluid_entries.push(entry),
        }
        self
    }

    /// The channel without that fluid connector side.
    pub fn without_fluid_entry(mut self, connector: Pos, side: Face) -> Self {
        self.fluid_entries
            .retain(|entry| entry.key() != (connector, side));
        self
    }

    /// The logic connector sides on this channel, in the order they were added.
    pub fn logic_entries(&self) -> &[LogicEntry] {
        &self.logic_entries
    }

    /// The logic settings of one connector side, if it is on this channel.
    pub fn logic_entry(&self, connector: Pos, side: Face) -> Option<&LogicSettings> {
        self.logic_entries
            .iter()
            .find(|entry| entry.key() == (connector, side))
            .map(|entry| &entry.settings)
    }

    /// The channel with `entry` added, or with its settings replaced when that
    /// connector side is already on this logic channel.
    pub fn with_logic_entry(mut self, entry: LogicEntry) -> Self {
        match self
            .logic_entries
            .iter_mut()
            .find(|known| known.key() == entry.key())
        {
            Some(known) => *known = entry,
            None => self.logic_entries.push(entry),
        }
        self
    }

    /// The channel without that logic connector side.
    pub fn without_logic_entry(mut self, connector: Pos, side: Face) -> Self {
        self.logic_entries
            .retain(|entry| entry.key() != (connector, side));
        self
    }

    /// Whether no connector side of this channel's kind is on it.
    pub fn is_empty(&self) -> bool {
        match self.kind {
            ChannelType::Energy => self.energy_entries.is_empty(),
            ChannelType::Fluid => self.fluid_entries.is_empty(),
            ChannelType::Logic => self.logic_entries.is_empty(),
            _ => self.entries.is_empty(),
        }
    }

    /// The channel's connector sides as one saved string: entries separated by
    /// `;`, an entry's fields by `,`, its filters after the ninth field. A
    /// resource id holds none of those characters, so the format cannot be
    /// ambiguous.
    pub fn save(&self) -> String {
        if self.kind == ChannelType::Energy {
            return self
                .energy_entries
                .iter()
                .map(EnergyEntry::save)
                .collect::<Vec<String>>()
                .join(";");
        }
        if self.kind == ChannelType::Fluid {
            return self
                .fluid_entries
                .iter()
                .map(FluidEntry::save)
                .collect::<Vec<String>>()
                .join(";");
        }
        if self.kind == ChannelType::Logic {
            return self
                .logic_entries
                .iter()
                .map(LogicEntry::save)
                .collect::<Vec<String>>()
                .join(";");
        }
        self.entries
            .iter()
            .map(Entry::save)
            .collect::<Vec<String>>()
            .join(";")
    }

    /// The channel of `kind` a saved string wrote. A damaged entry is dropped
    /// rather than read as something else, so a hand-edited or older save loads
    /// what it can and never panics.
    pub fn load(kind: ChannelType, saved: &str) -> Self {
        if kind == ChannelType::Energy {
            let energy_entries = saved
                .split(';')
                .filter(|entry| !entry.is_empty())
                .filter_map(|entry| {
                    let fields: Vec<&str> = entry.split(',').collect();
                    EnergyEntry::load(&fields)
                })
                .collect();
            return Channel {
                kind,
                enabled: !matches!(kind, ChannelType::None),
                name: String::new(),
                mode: Self::default_mode(kind),
                entries: Vec::new(),
                energy_entries,
                fluid_entries: Vec::new(),
                logic_entries: Vec::new(),
            };
        }
        if kind == ChannelType::Fluid {
            let fluid_entries = saved
                .split(';')
                .filter(|entry| !entry.is_empty())
                .filter_map(|entry| {
                    let fields: Vec<&str> = entry.split(',').collect();
                    FluidEntry::load(&fields)
                })
                .collect();
            return Channel {
                kind,
                enabled: !matches!(kind, ChannelType::None),
                name: String::new(),
                mode: Self::default_mode(kind),
                entries: Vec::new(),
                energy_entries: Vec::new(),
                fluid_entries,
                logic_entries: Vec::new(),
            };
        }
        if kind == ChannelType::Logic {
            let logic_entries = saved
                .split(';')
                .filter(|entry| !entry.is_empty())
                .filter_map(|entry| {
                    let fields: Vec<&str> = entry.split(',').collect();
                    LogicEntry::load(&fields)
                })
                .collect();
            return Channel {
                kind,
                enabled: !matches!(kind, ChannelType::None),
                name: String::new(),
                mode: Self::default_mode(kind),
                entries: Vec::new(),
                energy_entries: Vec::new(),
                fluid_entries: Vec::new(),
                logic_entries,
            };
        }
        let entries = saved
            .split(';')
            .filter(|entry| !entry.is_empty())
            .filter_map(|entry| {
                let fields: Vec<&str> = entry.split(',').collect();
                Entry::load(&fields)
            })
            .collect();
        Channel {
            kind,
            enabled: !matches!(kind, ChannelType::None),
            name: String::new(),
            mode: Self::default_mode(kind),
            entries,
            energy_entries: Vec::new(),
            fluid_entries: Vec::new(),
            logic_entries: Vec::new(),
        }
    }
}

/// One controller: eight channels, as upstream's `ControllerData`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Controller {
    channels: [Channel; MAX_CHANNELS],
    indexed_filters: [Vec<String>; INDEXED_FILTER_SLOTS],
}

impl Controller {
    /// A controller with eight unused channels and four empty indexed filters.
    pub fn new() -> Self {
        Controller {
            channels: [const { Channel::new(ChannelType::None) }; MAX_CHANNELS],
            indexed_filters: [const { Vec::new() }; INDEXED_FILTER_SLOTS],
        }
    }

    /// Channel `index`, or `None` past the eighth.
    pub fn channel(&self, index: usize) -> Option<&Channel> {
        self.channels.get(index)
    }

    /// Every channel with its index.
    pub fn channels(&self) -> impl Iterator<Item = (usize, &Channel)> {
        self.channels.iter().enumerate()
    }

    /// The controller with channel `index` replaced by `channel`, entries and
    /// all; past the eighth it is ignored.
    pub fn with_channel(mut self, index: usize, channel: Channel) -> Self {
        if let Some(slot) = self.channels.get_mut(index) {
            *slot = channel;
        }
        self
    }

    /// The four indexed filters (upstream's `FILTER_SLOTS` module slots), one
    /// item-id list per slot, empty when the slot holds none.
    pub const fn indexed_filters(&self) -> &[Vec<String>; INDEXED_FILTER_SLOTS] {
        &self.indexed_filters
    }

    /// Slot `index`'s indexed filter, or `None` past the fourth.
    pub fn indexed_filter(&self, index: usize) -> Option<&[String]> {
        self.indexed_filters.get(index).map(Vec::as_slice)
    }

    /// The same controller with slot `index`'s indexed filter replaced; past
    /// the fourth it is ignored.
    pub fn with_indexed_filter(mut self, index: usize, entries: Vec<String>) -> Self {
        if let Some(slot) = self.indexed_filters.get_mut(index) {
            *slot = entries;
        }
        self
    }
}

/// The indexed filter one entry matches, as upstream's
/// `ItemConnectorSettings.getIndexFilterMatcher` resolves it against the
/// controller's slots: `None` when the entry names no index (`-1` is off), an
/// empty list when the index is outside the four slots or the slot is empty
/// (both match nothing: upstream's false predicate), else the slot's entries.
pub fn indexed_filter_for<'a>(
    settings: &ItemSettings,
    filters: &'a [Vec<String>; INDEXED_FILTER_SLOTS],
) -> Option<&'a [String]> {
    let index = settings.filter_index();
    if index == -1 {
        return None;
    }
    Some(
        index
            .checked_sub(1)
            .and_then(|slot| usize::try_from(slot).ok())
            .and_then(|slot| filters.get(slot))
            .map_or(&[][..], Vec::as_slice),
    )
}

impl Default for Controller {
    fn default() -> Self {
        Self::new()
    }
}

/// `Config.controllerMaxRF`: the controller buffer's capacity in FE
/// (`setup/Config.java:75-77` at the analysed commit).
pub const CONTROLLER_CAPACITY_FE: u32 = 100_000;

/// `Config.controllerRfPerTick`: the most FE one insert into the controller
/// moves (`setup/Config.java:78-80`).
pub const CONTROLLER_MAX_RECEIVE_FE: u32 = 1_000;

/// `Config.wirelessRouterMaxRF`: the wireless router's buffer capacity in FE
/// (`setup/Config.java:82-84`).
pub const WIRELESS_ROUTER_CAPACITY_FE: u32 = 100_000;

/// `Config.wirelessRouterRfPerTick`: the most FE one insert into the wireless
/// router moves (`setup/Config.java:85-87`).
pub const WIRELESS_ROUTER_MAX_RECEIVE_FE: u32 = 5_000;

/// `Config.controllerChannelRFT`: FE per tick per enabled channel
/// (`setup/Config.java:128-130`).
pub const CHANNEL_COST_FE_PER_TICK: u32 = 1;

/// `Config.controllerOperationRFT`: FE per operation attempt
/// (`setup/Config.java:131-133`).
pub const OPERATION_COST_FE: u32 = 2;

/// How many channels are enabled: upstream `ChannelInfo.isEnabled`, saved per
/// channel and skipped by `TileEntityController.tickServer:298` before its
/// tick cost. A channel starts enabled unless its type is `none`
/// (`ChannelInfo.java:84-88`); the port's `/xnet channel … enabled` toggle is
/// the controller screen's switch.
pub fn enabled_channels(controller: &Controller) -> usize {
    controller
        .channels()
        .filter(|(_, channel)| channel.kind() != ChannelType::None && channel.enabled())
        .count()
}

/// `TileEntityController.checkAndConsumeRF` (`:316-326`): the buffer after
/// paying `cost`, or `None` — consuming nothing — when it is short. A zero
/// cost always succeeds, as upstream's `rft > 0` guard does.
pub fn consume(buffer: u32, cost: u32) -> Option<u32> {
    buffer.checked_sub(cost)
}

/// How much of `offered` one insert into the buffer at `buffer` accepts:
/// the room left, capped at the per-insert receive limit, as the engine's
/// buffer insert applies (`ModEnergyBuffer`).
pub fn charge_accepted(buffer: u32, offered: u32) -> u32 {
    offered
        .min(CONTROLLER_CAPACITY_FE.saturating_sub(buffer))
        .min(CONTROLLER_MAX_RECEIVE_FE)
}

/// An extractor's operation phase: the sum of its block coordinates and side,
/// which spreads a level's connectors over the interval instead of firing them
/// all on one tick (upstream ticks each channel on a saved `delay` counter,
/// which a block-entity write inside the tick would lose at this pin). It may be
/// negative; [`is_operation_tick`] takes it modulo the interval.
pub fn phase_of(pos: Pos, side: Face) -> i64 {
    i64::from(pos[0]) + i64::from(pos[1]) + i64::from(pos[2]) + side as i64
}

/// Whether this tick is the extractor's operation tick: one every `interval`
/// ticks, offset by the extractor's [`phase_of`].
pub fn is_operation_tick(game_time: u64, phase: i64, interval: u64) -> bool {
    if interval == 0 {
        return false;
    }
    let elapsed = i64::try_from(game_time).unwrap_or(i64::MAX);
    let interval = i64::try_from(interval).unwrap_or(i64::MAX);
    elapsed.saturating_add(phase).rem_euclid(interval) == 0
}

/// The order one operation tries the channel's destinations in: the inserters,
/// highest priority first, then block position and side so the same channel
/// always gives the same order, and never the extracting side itself.
pub fn destination_order(entries: &[Entry], source: &Entry) -> Vec<usize> {
    let mut order: Vec<usize> = (0..entries.len())
        .filter(|&index| {
            entries[index].settings.mode() == TransferMode::Insert
                && entries[index].key() != source.key()
        })
        .collect();
    order.sort_by(|&left, &right| {
        let (left, right) = (&entries[left], &entries[right]);
        right
            .settings
            .priority()
            .cmp(&left.settings.priority())
            .then_with(|| left.key().cmp(&right.key()))
    });
    order
}

/// The order one operation tries a channel's destinations in, for its mode:
/// [`ChannelMode::Priority`] always starts at the highest priority, while
/// [`ChannelMode::RoundRobin`] starts `offset` places further on and wraps
/// (upstream's `insertStack` starts at `(j + roundRobinOffset) % consumersSize`).
#[must_use]
pub fn destination_plan(
    entries: &[Entry],
    source: &Entry,
    mode: ChannelMode,
    offset: usize,
) -> Vec<usize> {
    rotate_plan(destination_order(entries, source), mode, offset)
}

/// Rotate a priority-ordered plan for the channel's mode: priority keeps it,
/// round robin starts `offset` places further on and wraps, an empty plan
/// stays empty.
fn rotate_plan(priority: Vec<usize>, mode: ChannelMode, offset: usize) -> Vec<usize> {
    match mode {
        ChannelMode::Priority => priority,
        ChannelMode::RoundRobin if !priority.is_empty() => {
            let mut plan = priority;
            let start = offset % plan.len();
            plan.rotate_left(start);
            plan
        }
        ChannelMode::RoundRobin => priority,
    }
}

/// The round-robin offset after one operation that put items into `used`
/// destinations: upstream advances it once per destination that accepted
/// something, and never otherwise.
#[must_use]
pub const fn next_offset(offset: usize, destinations: usize, used: usize) -> usize {
    if destinations == 0 {
        0
    } else {
        offset.saturating_add(used) % destinations
    }
}

/// How much FE one transfer between an extractor and an inserter moves in a
/// tick: the smaller of the two rates. Upstream offers each consumer
/// `min(rate, remaining)` (`EnergyChannelSettings.java:192`) from producers
/// offering at most their rate (`:135`), and debits a producer only what a
/// consumer actually took (`:157-168`), so a tick conserves FE exactly.
#[must_use]
pub fn energy_offer(extractor_rate: u32, inserter_rate: u32) -> u32 {
    extractor_rate.min(inserter_rate)
}

/// How much one extractor operation takes: its whole rate while the source
/// holds at least `minmax`, nothing below it (`EnergyChannelSettings.java:
/// 117-123` disables the connector when the connected block's level is under
/// the count; the mod's tooltip is "Disable … if energy is too low"). Unlike
/// the fluid channel's clamp this is a threshold: an operation may take the
/// level below the count.
#[must_use]
pub fn energy_extract_limit(rate: u32, level: u32, minmax: Option<u32>) -> u32 {
    match minmax {
        Some(count) if level < count => 0,
        _ => rate,
    }
}

/// How much one inserter operation adds: its rate capped by what is offered,
/// and nothing once the destination holds `minmax` (`EnergyChannelSettings.java:
/// 184-190` skips the consumer at or over the count; "Disable … if energy is
/// too high").
#[must_use]
pub fn energy_insert_limit(rate: u32, offered: u32, level: u32, minmax: Option<u32>) -> u32 {
    if minmax.is_some_and(|count| level >= count) {
        return 0;
    }
    rate.min(offered)
}

/// The order an energy tick drains its extractors in: extract mode,
/// highest priority first, then block position and side so the same channel
/// always gives the same order (`EnergyChannelSettings.updateCache:262`).
#[must_use]
pub fn energy_extractors(entries: &[EnergyEntry]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..entries.len())
        .filter(|&index| entries[index].settings.mode() == TransferMode::Extract)
        .collect();
    order.sort_by(|&left, &right| {
        let (left, right) = (&entries[left], &entries[right]);
        right
            .settings
            .priority()
            .cmp(&left.settings.priority())
            .then_with(|| left.key().cmp(&right.key()))
    });
    order
}

/// The order one extractor's FE is offered to the channel's inserters:
/// insert mode, highest priority first, then block position and side, and
/// never the extracting side itself (`EnergyChannelSettings.java:173,263`;
/// `updateCache` sorts consumers the same way).
#[must_use]
pub fn energy_inserters(entries: &[EnergyEntry], source: &EnergyEntry) -> Vec<usize> {
    let mut order: Vec<usize> = (0..entries.len())
        .filter(|&index| {
            entries[index].settings.mode() == TransferMode::Insert
                && entries[index].key() != source.key()
        })
        .collect();
    order.sort_by(|&left, &right| {
        let (left, right) = (&entries[left], &entries[right]);
        right
            .settings
            .priority()
            .cmp(&left.settings.priority())
            .then_with(|| left.key().cmp(&right.key()))
    });
    order
}

/// How much fluid one operation between an extractor and an inserter moves:
/// the smaller of the two rates. Upstream simulate-drains at the
/// extractor's rate, fills each consumer capped by its own rate, and
/// execute-drains only what was inserted (`FluidChannelSettings.java:
/// 157-169,180-189,217`), so an operation conserves fluid exactly.
#[must_use]
pub fn fluid_offer(extractor_rate: u32, inserter_rate: u32) -> u32 {
    extractor_rate.min(inserter_rate)
}

/// Whether `fluid` passes a connector's fluid filter: an empty filter is
/// upstream's null matcher and accepts any fluid, a set one only its own id
/// (`FluidConnectorSettings.java:209-217`).
#[must_use]
pub fn fluid_matches(filter: Option<&str>, fluid: &str) -> bool {
    filter.is_none_or(|wanted| wanted == fluid)
}

/// How much fluid of the tanks a filter counts: every tank whose fluid it
/// accepts, summed (upstream's `countFluid`, `FluidChannelSettings.java:
/// 296-304`: a null matcher counts every non-empty tank).
#[must_use]
pub fn matching_fluid<'a>(
    tanks: impl IntoIterator<Item = (&'a str, u32)>,
    filter: Option<&str>,
) -> u32 {
    tanks
        .into_iter()
        .filter(|(fluid, _)| fluid_matches(filter, fluid))
        .map(|(_, amount)| amount)
        .sum()
}

/// How many items of the stacks a filter counts: every stack whose item id it
/// accepts, summed (upstream's `countItem`, `RSSensor.java:204-226`: an empty
/// matcher counts everything). The jar stops at `amount + 1`; that only
/// shortens the sum (no operator's answer differs on the short count), so the
/// port sums fully.
#[must_use]
pub fn matching_items<'a>(
    stacks: impl IntoIterator<Item = (&'a str, u32)>,
    filter: Option<&str>,
) -> u32 {
    stacks
        .into_iter()
        .filter(|(item, _)| filter.is_none_or(|wanted| wanted == *item))
        .map(|(_, amount)| amount)
        .sum()
}

/// How much one extractor operation takes: its rate, capped so the handler
/// keeps `minmax` of the matching fluid (`FluidChannelSettings.java:149-157`:
/// `canextract = amount - count`, nothing at or under it).
#[must_use]
pub fn fluid_extract_limit(rate: u32, matching: u32, minmax: Option<u32>) -> u32 {
    match minmax {
        None => rate,
        Some(count) => rate.min(matching.saturating_sub(count)),
    }
}

/// How much one inserter operation adds: the offered amount capped by its
/// rate and by what `minmax` still lets the destination hold
/// (`FluidChannelSettings.java:272-294`: `toInsert = min(rate, amount)`, then
/// `min(toInsert, count - countFluid(destination, matcher))`).
#[must_use]
pub fn fluid_insert_limit(rate: u32, offered: u32, matching: u32, minmax: Option<u32>) -> u32 {
    let limit = rate.min(offered);
    match minmax {
        None => limit,
        Some(count) => limit.min(count.saturating_sub(matching)),
    }
}

/// The order a fluid tick drains its extractors in: extract mode, highest
/// priority first, then block position and side so the same channel always
/// gives the same order.
#[must_use]
pub fn fluid_extractors(entries: &[FluidEntry]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..entries.len())
        .filter(|&index| entries[index].settings.mode() == TransferMode::Extract)
        .collect();
    order.sort_by(|&left, &right| {
        let (left, right) = (&entries[left], &entries[right]);
        right
            .settings
            .priority()
            .cmp(&left.settings.priority())
            .then_with(|| left.key().cmp(&right.key()))
    });
    order
}

/// The order one extractor's fluid is offered to the channel's inserters:
/// insert mode, highest priority first, then block position and side, and
/// never the extracting side itself.
#[must_use]
pub fn fluid_inserters(entries: &[FluidEntry], source: &FluidEntry) -> Vec<usize> {
    let mut order: Vec<usize> = (0..entries.len())
        .filter(|&index| {
            entries[index].settings.mode() == TransferMode::Insert
                && entries[index].key() != source.key()
        })
        .collect();
    order.sort_by(|&left, &right| {
        let (left, right) = (&entries[left], &entries[right]);
        right
            .settings
            .priority()
            .cmp(&left.settings.priority())
            .then_with(|| left.key().cmp(&right.key()))
    });
    order
}

/// The order one fluid operation tries the channel's destinations in, for its
/// mode: [`ChannelMode::Priority`] keeps the priority order (upstream resets
/// the offset, `FluidChannelSettings.java:215-218`), [`ChannelMode::RoundRobin`]
/// starts `offset` places further on and wraps (`:219-224`).
#[must_use]
pub fn fluid_destination_plan(
    entries: &[FluidEntry],
    source: &FluidEntry,
    mode: ChannelMode,
    offset: usize,
) -> Vec<usize> {
    rotate_plan(fluid_inserters(entries, source), mode, offset)
}

/// One cable walk's visit budget: the most cells a single traversal reads. A cable network is/// player-built, so its size is not ours to trust; the walk stops at the budget and the caller
/// sees the part it reached (the review finding). 4,096 cells is far past a usable network and
/// bounds one walk's block reads.
pub const MAX_NETWORK_VISITS: usize = 4_096;

/// The most controllers one level remembers for `/xnet info`'s readout. A player-built
/// controller set is bounded work for the level tick's prune, and a set that has grown past it
/// keeps its lowest positions (a stable order across ticks).
pub const MAX_KNOWN_CONTROLLERS: usize = 256;

/// `Commands.LEVEL_GAMEMASTERS`: an operator may diagnose any network.
pub const DIAGNOSTIC_PERMISSION: u8 = 2;

/// The reach that makes a diagnostic the ordinary interaction path (the server's block reach,
/// rounded up: 4.5 standing, 5 in creative).
pub const DIAGNOSTIC_REACH: f64 = 6.0;

/// The contiguous run of wires `start` belongs to, in visit order, reading at most `budget`
/// cells. `is_wire` answers whether a position is part of the network.
#[must_use]
pub fn walk_network(start: Pos, budget: usize, is_wire: impl Fn(Pos) -> bool) -> Vec<Pos> {
    let mut seen = BTreeSet::new();
    let mut order = Vec::new();
    if budget == 0 {
        return order;
    }
    seen.insert(start);
    order.push(start);
    let mut index = 0;
    while index < order.len() {
        let current = order[index];
        index += 1;
        for face in 0..FACE_COUNT {
            if order.len() >= budget {
                return order;
            }
            let beside = step(current, face);
            if is_wire(beside) && seen.insert(beside) {
                order.push(beside);
            }
        }
    }
    order
}

/// Whether a saved connector is still on the live network.
#[must_use]
pub fn on_network(network: &BTreeSet<Pos>, connector: Pos) -> bool {
    network.contains(&connector)
}

/// Whether the controller at `own` is in upstream's ERROR state: another
/// network provider shares its blob, so the controller stops before power and
/// channels (`TileEntityController.tickServer:276-286` sets the block's `error`
/// property and returns while `worldBlob.getNetworksAt(pos).size() > 1`).
///
/// Every controller is a provider of one network id at its own position
/// (`findNeighbourConnector` -> `createNetworkProvider`, `:1082-1112`), and a
/// position's network set is the set of providers on its blob
/// (`ChunkBlob.fixNetworkAllocations`). A segment merges only with adjacent
/// segments of its colour (`ChunkBlob.createCableSegment`), so another
/// controller is on this blob exactly when it touches the blob and inherits the
/// same colour. A controller that touches no connector has no segment and is no
/// provider (`None`).
///
/// `blob` is the controller's wire run; `others` are the controller positions
/// to consider, and `colour_of` reads the colour each inherits - asked only for
/// the ones touching the blob, never for the controller itself.
#[must_use]
pub fn controller_error(
    own: Pos,
    own_colour: Option<CableColor>,
    blob: &BTreeSet<Pos>,
    others: impl Iterator<Item = Pos>,
    colour_of: impl Fn(Pos) -> Option<CableColor>,
) -> bool {
    let Some(colour) = own_colour else {
        return false;
    };
    others
        .filter(|&pos| pos != own)
        .filter(|&pos| {
            (0..FACE_COUNT).any(|face| {
                let beside = step(pos, face);
                beside == own || blob.contains(&beside)
            })
        })
        .any(|pos| colour_of(pos).is_some_and(|other| same_network_colour(other, colour)))
}

/// Drop the remembered controllers whose block is gone, then keep the set at `cap`. `live`
/// answers whether `pos` still holds a controller; the level's own block read is the caller's.
pub fn prune_known(known: &mut BTreeSet<Pos>, live: impl Fn(Pos) -> bool, cap: usize) {
    known.retain(|pos| live(*pos));
    while known.len() > cap {
        let Some(last) = known.last().copied() else {
            break;
        };
        known.remove(&last);
    }
}

/// Whether a command source may read a network diagnostic: an operator anywhere, the console
/// (no player behind it) anywhere, everyone else only within interaction reach of the target.
/// An unreadable distance is not close.
#[must_use]
pub fn diagnostics_permitted(permission: Option<u8>, distance: Option<f64>) -> bool {
    match permission {
        None => true,
        Some(level) if level >= DIAGNOSTIC_PERMISSION => true,
        Some(_) => {
            distance.is_some_and(|distance| distance.is_finite() && distance <= DIAGNOSTIC_REACH)
        }
    }
}

/// The parent item at the centre of the controller recipe (jar
/// `data/xnet/recipe/controller.json`: the `rFr` row, `F` =
/// `rftoolsbase:machine_frame`). It is carried by the `rftoolsbase` package, so
/// the recipe crafts only in a game that also loads that package.
pub const CONTROLLER_PARENT_FRAME: &str = "rftoolsbase:machine_frame";

/// The carried controller recipe: its result and the exact ingredient counts
/// its shaped pattern consumes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControllerRecipe {
    /// The result item id (`result.id`).
    pub result_id: &'static str,
    /// How many controllers one craft makes (`result.count`, 1 in the jar).
    pub result_count: u32,
    /// `(item, count)` consumed per craft, aggregated per ingredient.
    pub ingredients: &'static [(&'static str, u32)],
}

/// The controller recipe, centred on [`CONTROLLER_PARENT_FRAME`].
#[must_use]
pub fn controller_recipe() -> ControllerRecipe {
    ControllerRecipe {
        result_id: "xnet:controller",
        result_count: 1,
        // ICI / rFr / igi in the jar's recipe.
        ingredients: &[
            ("minecraft:repeater", 2),
            ("minecraft:comparator", 1),
            ("minecraft:redstone", 2),
            (CONTROLLER_PARENT_FRAME, 1),
            ("#c:ingots/iron", 2),
            ("#c:ingots/gold", 1),
        ],
    }
}

/// Whether `centre_item` in the pattern's centre cell completes the controller
/// recipe: it centres on [`CONTROLLER_PARENT_FRAME`], so any other item (the
/// stone differential) crafts nothing.
#[must_use]
pub fn controller_recipe_crafts(centre_item: &str) -> bool {
    centre_item == CONTROLLER_PARENT_FRAME
}

/// The block a blue cable item places, by item id: upstream's colour item is a
/// `BaseBlockItem`, so `xnet:connector_blue` places `xnet:connector` and
/// `xnet:netcable_blue` places `xnet:netcable`. At pin `11cd443` a content item
/// names the block it places with `"block"` (the item JSONs carry it, and the
/// blocks name the item back with `"block_item"`).
#[must_use]
pub fn blue_item_block(item: &str) -> Option<&'static str> {
    match item {
        "xnet:connector_blue" => Some("xnet:connector"),
        "xnet:netcable_blue" => Some("xnet:netcable"),
        _ => None,
    }
}

/// What a `/xnet name` argument asks for: clear the connector's saved name, or
/// set it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameEdit {
    /// Drop the name (`-`): upstream's text field emptied.
    Clear,
    /// Save this name: upstream's `ConnectorData.withName`.
    Set(String),
}

/// Parse a `/xnet name` argument: `-` clears the name, anything else sets it
/// (the greedy `text` argument keeps its spaces). An empty argument is refused.
#[must_use]
pub fn parse_name(argument: &str) -> Option<NameEdit> {
    if argument == "-" {
        return Some(NameEdit::Clear);
    }
    if argument.is_empty() {
        return None;
    }
    Some(NameEdit::Set(argument.to_string()))
}

/// The `/xnet info` fragment for a connector's saved name: `name <name>`, or
/// `name none` when it has none (upstream's `ConnectorData.name` is `""` by
/// default and `GuiConnector` shows it in its text field).
#[must_use]
pub fn name_line(name: Option<&str>) -> String {
    match name {
        Some(name) if !name.is_empty() => format!("name {name}"),
        _ => "name none".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn faces_follow_vanillas_direction_order() {
        assert_eq!(FACE_NAMES, ["down", "up", "north", "south", "west", "east"]);
        for (index, name) in FACE_NAMES.iter().enumerate() {
            assert_eq!(face_named(name), Some(index), "{name}");
        }
        assert_eq!(face_named("sideways"), None);
        assert_eq!(face_normal(NORTH), [0, 0, -1]);
        assert_eq!(face_normal(EAST), [1, 0, 0]);
        assert_eq!(face_normal(SOUTH), [0, 0, 1]);
        assert_eq!(opposite(WEST), EAST);
        assert_eq!(step([4, 5, 6], UP), [4, 6, 6]);
        assert_eq!(step([4, 5, 6], WEST), [3, 5, 6]);
    }

    #[test]
    fn access_side_follows_the_connector_kind() {
        // A normal connector reaches the inventory's face toward it
        // (`getAccessSide`'s `side.getOpposite()`); an advanced one reaches
        // the connector's own side (`getFacing()` with no GUI facing
        // override) - `ItemChannelSettings.java:548-554`.
        assert_eq!(access_side(false, DOWN), UP);
        assert_eq!(access_side(false, WEST), EAST);
        assert_eq!(access_side(true, DOWN), DOWN);
        assert_eq!(access_side(true, WEST), WEST);
        // Every face: the normal arm mirrors, the advanced arm is identity.
        for face in 0..FACE_COUNT {
            assert_eq!(access_side(false, face), opposite(face));
            assert_eq!(access_side(true, face), face);
        }
    }

    #[test]
    fn the_channel_count_and_the_default_rate_come_from_the_jar() {
        // `ChannelInfo.MAX_CHANNELS`.
        assert_eq!(MAX_CHANNELS, 8);
        // `ItemConnectorSettings.speed = 2`, and the screen shows `speed * 5`
        // ticks (`Constants.SPEEDS` starts at 10): one item every 10 ticks.
        assert_eq!(DEFAULT_INTERVAL, 10);
        // `Constants.SPEEDS` runs 10..200 in fives; the advanced connector's
        // list (`ADVANCED_SPEEDS`) starts at 5.
        assert_eq!(INTERVAL_STEP, 5);
        assert_eq!(MIN_INTERVAL, 5);
        assert_eq!(MAX_INTERVAL, 200);
        // `StackMode.SINGLE`, the default: one item per operation.
        assert_eq!(SINGLE_AMOUNT, 1);
        // `ItemConnectorSettings.priority = 0`.
        assert_eq!(DEFAULT_PRIORITY, 0);
    }

    #[test]
    fn an_operation_runs_every_interval_ticks_offset_by_position() {
        // The extractor at (1, 100, 0) on its west side: 1 + 100 + 0 + 4 == 105.
        let phase = phase_of([1, 100, 0], WEST);
        assert_eq!(phase, 105);
        assert!(is_operation_tick(5, phase, DEFAULT_INTERVAL as u64));
        assert!(!is_operation_tick(6, phase, DEFAULT_INTERVAL as u64));
        assert!(is_operation_tick(15, phase, DEFAULT_INTERVAL as u64));
        // Two sides of the same connector do not fire together.
        assert_ne!(phase_of([1, 100, 0], EAST), phase);
        // A slower connector runs on its own cadence: phase 15, interval 20.
        assert!(is_operation_tick(5, 15, 20));
        assert!(!is_operation_tick(15, 15, 20));
        assert!(is_operation_tick(25, 15, 20));
        // Negative coordinates (the End's arena is at the origin, but a world's
        // negative half must not panic or shift).
        assert_eq!(phase_of([-3, 64, -7], DOWN), 54);
        assert!(is_operation_tick(0, 54, 6));
        assert!(is_operation_tick(0, -10, 10));
        assert!(!is_operation_tick(0, -10, 6));
    }

    #[test]
    fn the_interval_is_clamped_and_rounded_as_the_screen_stores_it() {
        // `ItemConnectorSettings.update` divides the screen's ticks by five, so
        // only multiples of five exist and anything else rounds down.
        assert_eq!(
            ItemSettings::new(TransferMode::Extract).interval(),
            DEFAULT_INTERVAL
        );
        assert_eq!(
            ItemSettings::new(TransferMode::Extract)
                .with_interval(20)
                .interval(),
            20
        );
        assert_eq!(
            ItemSettings::new(TransferMode::Extract)
                .with_interval(13)
                .interval(),
            10
        );
        assert_eq!(
            ItemSettings::new(TransferMode::Extract)
                .with_interval(0)
                .interval(),
            MIN_INTERVAL
        );
        assert_eq!(
            ItemSettings::new(TransferMode::Extract)
                .with_interval(4)
                .interval(),
            MIN_INTERVAL
        );
        assert_eq!(
            ItemSettings::new(TransferMode::Extract)
                .with_interval(9_999)
                .interval(),
            MAX_INTERVAL
        );
        assert_eq!(
            ItemSettings::new(TransferMode::Extract)
                .with_interval(7)
                .interval(),
            5
        );
    }

    #[test]
    fn a_filter_matches_everything_until_one_is_set() {
        let open = ItemSettings::new(TransferMode::Extract);
        assert!(open.matches(&FilterStack::of("minecraft:stone"), &[]));
        assert!(open.matches(&FilterStack::of("minecraft:dirt"), &[]));

        let only_stone = open.with_filter("minecraft:stone");
        assert_eq!(only_stone.filters(), ["minecraft:stone"]);
        assert!(only_stone.matches(&FilterStack::of("minecraft:stone"), &[]));
        assert!(!only_stone.matches(&FilterStack::of("minecraft:dirt"), &[]));

        // Adding the same item twice keeps one entry; removing it reopens the
        // filter.
        let twice = only_stone.clone().with_filter("minecraft:stone");
        assert_eq!(twice.filters().len(), 1);
        assert!(
            twice
                .without_filter("minecraft:stone")
                .matches(&FilterStack::of("minecraft:dirt"), &[])
        );

        // A blacklist inverts the list, as upstream's `blacklist` toggle does.
        let blacklist = only_stone.clone().with_blacklist(true);
        assert!(!blacklist.matches(&FilterStack::of("minecraft:stone"), &[]));
        assert!(blacklist.matches(&FilterStack::of("minecraft:dirt"), &[]));
        assert_eq!(blacklist.with_blacklist(false), only_stone);

        // Emptying the list reopens the filter whatever it held.
        let both = only_stone.clone().with_filter("minecraft:dirt");
        assert_eq!(both.filters(), ["minecraft:stone", "minecraft:dirt"]);
        assert!(both.clone().without_filters().filters().is_empty());
        assert!(
            both.without_filters()
                .matches(&FilterStack::of("minecraft:dirt"), &[])
        );
    }

    #[test]
    fn destinations_are_the_inserters_by_priority_and_never_the_source() {
        let source = Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract),
        };
        let entries = [
            source.clone(),
            Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            },
            Entry {
                connector: [9, 100, 0],
                side: UP,
                settings: ItemSettings::new(TransferMode::Insert).with_priority(5),
            },
            Entry {
                connector: [7, 100, 0],
                side: DOWN,
                settings: ItemSettings::new(TransferMode::Insert).with_priority(5),
            },
            Entry {
                connector: [6, 100, 0],
                side: NORTH,
                settings: ItemSettings::new(TransferMode::Extract),
            },
        ];
        // Highest priority first, then block position and side, so the order is
        // the same on every tick and in every world load.
        assert_eq!(destination_order(&entries, &source), vec![3, 2, 1]);
        // Read in another order, the same destinations come out in the same order.
        let mut reversed = entries;
        reversed.reverse();
        assert_eq!(destination_order(&reversed, &source), vec![1, 2, 3]);
        // A channel of one extractor has nowhere to put anything.
        assert!(destination_order(std::slice::from_ref(&source), &source).is_empty());
    }

    #[test]
    fn a_channel_keeps_one_entry_per_connector_side() {
        let west = Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract),
        };
        let east = Entry {
            connector: [1, 100, 0],
            side: EAST,
            settings: ItemSettings::new(TransferMode::Insert),
        };
        let mut channel = Channel::new(ChannelType::Item);
        assert!(channel.is_empty());
        channel = channel.with_entry(west.clone());
        channel = channel.with_entry(east.clone());
        assert_eq!(
            channel.entries().len(),
            2,
            "two sides of one connector are two entries"
        );
        // The same connector and side replaces its settings instead of adding.
        let faster = Entry {
            settings: west.settings.clone().with_interval(20),
            ..west.clone()
        };
        channel = channel.with_entry(faster.clone());
        assert_eq!(channel.entries().len(), 2);
        assert_eq!(channel.entry([1, 100, 0], WEST), Some(&faster.settings));
        assert_eq!(channel.entry([1, 100, 0], NORTH), None);
        channel = channel.without([1, 100, 0], WEST);
        assert_eq!(channel.entry([1, 100, 0], WEST), None);
        channel = channel.without([1, 100, 0], EAST);
        assert!(channel.is_empty());
    }

    #[test]
    fn a_controller_has_eight_channels_and_ignores_the_ninth() {
        let mut controller = Controller::new();
        assert_eq!(
            controller.channel(0).map(Channel::kind),
            Some(ChannelType::None)
        );
        assert_eq!(
            controller.channel(MAX_CHANNELS - 1).map(Channel::kind),
            Some(ChannelType::None)
        );
        assert_eq!(controller.channel(MAX_CHANNELS), None);
        controller = controller.with_channel(2, Channel::new(ChannelType::Item));
        assert_eq!(
            controller.channel(2).map(Channel::kind),
            Some(ChannelType::Item)
        );
        // Out of range is ignored rather than panicking.
        controller = controller.with_channel(MAX_CHANNELS, Channel::new(ChannelType::Item));
        assert_eq!(controller.channel(MAX_CHANNELS), None);
        controller = controller.with_channel(2, Channel::new(ChannelType::None));
        assert_eq!(
            controller.channel(2).map(Channel::kind),
            Some(ChannelType::None)
        );
        // A whole channel replaces one, entries and all; the ninth is ignored.
        let item = Channel::new(ChannelType::Item).with_entry(Entry {
            connector: [2, 100, 0],
            side: UP,
            settings: ItemSettings::new(TransferMode::Insert),
        });
        controller = controller.with_channel(3, item.clone());
        assert_eq!(controller.channel(3), Some(&item));
        controller = controller.with_channel(MAX_CHANNELS, item);
        assert_eq!(controller.channel(MAX_CHANNELS), None);
    }

    #[test]
    fn the_channel_settings_round_trip_through_the_saved_string() {
        let extract = Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract)
                .with_interval(20)
                .with_filter("minecraft:stone")
                .with_filter("minecraft:dirt")
                .with_blacklist(true),
        };
        let insert = Entry {
            connector: [4, 100, -2],
            side: EAST,
            settings: ItemSettings::new(TransferMode::Insert).with_priority(3),
        };
        let channel = Channel::new(ChannelType::Item)
            .with_entry(extract.clone())
            .with_entry(insert.clone());
        let controller = Controller::new().with_channel(0, channel);
        let saved = controller.channel(0).expect("channel 0").save();
        let restored = Channel::load(ChannelType::Item, &saved);
        assert_eq!(restored.entries().len(), 2);
        assert_eq!(restored.entry([1, 100, 0], WEST), Some(&extract.settings));
        assert_eq!(restored.entry([4, 100, -2], EAST), Some(&insert.settings));

        // An empty channel and a damaged string are both a channel with no
        // entries, never a panic.
        assert_eq!(Channel::new(ChannelType::Item).save(), "");
        assert!(Channel::load(ChannelType::Item, "").is_empty());
        assert!(Channel::load(ChannelType::Item, "garbage;1,2").is_empty());
        assert_eq!(
            Channel::load(ChannelType::Item, "1,100,0,west,ext,10,0,w,minecraft:stone")
                .entries()
                .len(),
            1
        );
        assert!(Channel::load(ChannelType::Item, "1,100,0,west,nonsense,10,0,w").is_empty());
    }

    #[test]
    fn channel_and_mode_names_round_trip() {
        assert_eq!(ChannelType::named("item"), Some(ChannelType::Item));
        assert_eq!(ChannelType::named("none"), Some(ChannelType::None));
        // `energy` landed in 0.2.5, `fluid` in 0.2.6 and `logic` in 0.2.7.
        assert_eq!(ChannelType::named("energy"), Some(ChannelType::Energy));
        assert_eq!(ChannelType::named("fluid"), Some(ChannelType::Fluid));
        assert_eq!(ChannelType::named("logic"), Some(ChannelType::Logic));
        assert_eq!(ChannelType::Item.name(), "item");
        assert_eq!(ChannelType::None.name(), "none");
        assert_eq!(ChannelType::Energy.name(), "energy");
        assert_eq!(ChannelType::Fluid.name(), "fluid");
        assert_eq!(ChannelType::Logic.name(), "logic");
        assert_eq!(TransferMode::named("ins"), Some(TransferMode::Insert));
        assert_eq!(TransferMode::named("ext"), Some(TransferMode::Extract));
        assert_eq!(TransferMode::named("insert"), None);
        assert_eq!(TransferMode::Insert.name(), "ins");
        assert_eq!(TransferMode::Extract.name(), "ext");
    }

    /// The review finding: a cable network is player-built and unbounded, so the walk stops at
    /// its visit budget instead of reading every cell of a sprawling net. The control case
    /// walks a whole small net, so the budget is not simply "nothing".
    #[test]
    fn the_cable_walk_stops_at_its_budget() {
        // A line of 1,000 cables east of the start.
        let is_wire = |pos: Pos| (0..=1_000).contains(&pos[0]) && pos[1] == 0 && pos[2] == 0;
        let whole = walk_network([0, 0, 0], 2_000, is_wire);
        assert_eq!(whole.len(), 1_001, "a small net is walked whole");
        assert_eq!(whole.first(), Some(&[0, 0, 0]));
        assert!(whole.contains(&[1_000, 0, 0]));

        let bounded = walk_network([0, 0, 0], 10, is_wire);
        assert_eq!(bounded.len(), 10, "the budget caps the visited cells");
        assert!(
            !bounded.contains(&[1_000, 0, 0]),
            "the far end is not reached"
        );
        assert!(walk_network([0, 0, 0], 0, is_wire).is_empty(), "no visits");
        // A start that is not a cable still answers itself, as upstream's blob does.
        assert_eq!(walk_network([5, 5, 5], 10, |_| false), vec![[5, 5, 5]]);
    }

    /// The review finding: a saved destination is only a destination while its connector is
    /// still on the controller's live network.
    #[test]
    fn a_destination_counts_only_while_it_is_on_the_network() {
        let network: BTreeSet<Pos> = [[0, 0, 0], [1, 0, 0]].into_iter().collect();
        assert!(on_network(&network, [1, 0, 0]));
        assert!(!on_network(&network, [2, 0, 0]), "a removed connector");
    }

    /// The review finding: the known-controller set kept every position it ever saw. A prune
    /// drops the ones whose block is gone and keeps the set at the cap.
    #[test]
    fn the_known_controller_set_is_pruned_and_capped() {
        let mut known: BTreeSet<Pos> = (0..5).map(|x| [x, 0, 0]).collect();
        // Only the first three still hold a controller.
        prune_known(&mut known, |pos| pos[0] < 3, 8);
        assert_eq!(known.len(), 3);
        assert!(known.iter().all(|pos| pos[0] < 3), "the dead are gone");

        // No cap has to bite a live set.
        let mut capped: BTreeSet<Pos> = (0..10).map(|x| [x, 0, 0]).collect();
        prune_known(&mut capped, |_| true, 4);
        assert_eq!(capped.len(), 4, "the set stays bounded");
        assert!(capped.iter().any(|pos| pos[0] == 0), "the order is stable");
    }

    /// The ERROR block state: a controller whose blob carries a second network
    /// provider stops (`TileEntityController.tickServer:276-278`). A provider
    /// is on the blob only when it touches it and inherits the blob's colour;
    /// a controller without a connector is no provider at all.
    #[test]
    fn a_second_controller_on_the_blob_is_the_error() {
        let blob: BTreeSet<Pos> = [[0, 100, 0], [1, 100, 0], [2, 100, 0]]
            .into_iter()
            .collect();
        let own = [0, 101, 0];
        let blue = Some(CableColor::Blue);
        let colours = |pos: Pos| match pos {
            [1, 101, 0] => Some(CableColor::Blue),
            [2, 101, 0] => Some(CableColor::Red),
            _ => None,
        };
        // A controller touching the blob in its colour is upstream's second
        // network id on the same blob.
        assert!(controller_error(
            own,
            blue,
            &blob,
            [[1, 101, 0]].into_iter(),
            colours
        ));
        // Another colour's segment never merges into the blob.
        assert!(!controller_error(
            own,
            blue,
            &blob,
            [[2, 101, 0]].into_iter(),
            colours
        ));
        // A controller away from the blob shares nothing with it.
        assert!(!controller_error(
            own,
            blue,
            &blob,
            [[9, 101, 9]].into_iter(),
            colours
        ));
        // No connector: no segment, so no provider and no error.
        assert!(!controller_error(
            own,
            None,
            &blob,
            [[1, 101, 0]].into_iter(),
            colours
        ));
        // The controller itself is not a second provider.
        assert!(!controller_error(
            own,
            blue,
            &blob,
            [[0, 101, 0]].into_iter(),
            colours
        ));
    }

    /// Only a controller touching the blob is asked for its colour: the scan
    /// must not read a network for every remembered controller each tick.
    #[test]
    fn the_error_rule_reads_a_colour_only_where_a_controller_touches() {
        use std::cell::Cell;

        let blob: BTreeSet<Pos> = [[0, 100, 0]].into_iter().collect();
        let own = [0, 101, 0];
        let blue = Some(CableColor::Blue);
        let asked = Cell::new(0);
        let colour_of = |_: Pos| {
            asked.set(asked.get() + 1);
            Some(CableColor::Blue)
        };
        // Away from the blob: skipped before its colour is read.
        assert!(!controller_error(
            own,
            blue,
            &blob,
            [[9, 101, 9]].into_iter(),
            colour_of
        ));
        assert_eq!(asked.get(), 0);
        // Touching it: the controller itself is skipped, its neighbour is
        // read once, and the first answer ends the scan.
        let near = [[0, 101, 0], [0, 99, 0]];
        assert!(controller_error(
            own,
            blue,
            &blob,
            near.into_iter(),
            colour_of
        ));
        assert_eq!(asked.get(), 1);
    }

    /// The controller's `facing` when a player places it: `OrientationTools
    /// .getFacingFromEntity`'s general branch is the opposite of the placer's
    /// horizontal `Entity.getDirection()`, which reads yaw only
    /// (`Direction.fromYRot`: yaw 0 looks south and turning right goes west,
    /// north, east).
    #[test]
    fn the_controller_faces_the_placer_from_yaw() {
        let faces: [&str; 9] = [0.0, 44.9, 45.0, 90.0, 180.0, -90.0, 270.0, -180.0, 720.0]
            .map(|yaw| FACE_NAMES[controller_facing(yaw)]);
        assert_eq!(
            faces,
            [
                "north", "north", "east", "east", "south", "west", "west", "south", "north"
            ]
        );
    }

    /// The controller's front turns toward the player: a player standing on a
    /// side of the block (looking back at it) makes that side the facing, and
    /// the facing is never vertical.
    #[test]
    fn a_facing_is_the_side_the_player_stands_on() {
        for (yaw, expected) in [(180.0, SOUTH), (0.0, NORTH), (270.0, WEST), (90.0, EAST)] {
            assert_eq!(
                controller_facing(yaw),
                expected,
                "a player at yaw {yaw} stands on the {expected} side"
            );
        }
        for yaw in [33.0f32, 100.0, 190.0, 280.0, -33.0, 1000.0] {
            let face = controller_facing(yaw);
            assert!(
                [NORTH, SOUTH, WEST, EAST].contains(&face),
                "yaw {yaw} gave {face}, expected a horizontal face"
            );
        }
    }

    /// Slice 2: `StackMode` says how much one operation carries (`fetchItem`'s `s`,
    /// capped by the `maxamount` of 64).
    #[test]
    fn a_stack_mode_says_how_much_one_operation_carries() {
        let single = ItemSettings::new(TransferMode::Extract);
        assert_eq!(single.stack_mode(), StackMode::Single);
        assert_eq!(single.extract_amount(), SINGLE_AMOUNT);
        assert_eq!(single.count(), None);
        assert_eq!(single.take_amount(64, 64), 1);

        // STACK takes the whole slot, up to the operation cap of 64.
        let stack = single.clone().with_stack_mode(StackMode::Stack);
        assert_eq!(stack.take_amount(64, 64), 64);
        assert_eq!(
            stack.take_amount(20, 20),
            20,
            "never more than the slot holds"
        );
        assert_eq!(stack.take_amount(99, 99), OPERATION_CAPACITY);

        // COUNT takes exactly the configured amount, capped by the slot and the cap.
        let counted = single
            .clone()
            .with_stack_mode(StackMode::Count)
            .with_extract_amount(16);
        assert_eq!(counted.take_amount(64, 64), 16);
        assert_eq!(counted.take_amount(10, 10), 10);
        assert_eq!(counted.extract_amount(), 16);

        // The amount is a whole number of items, 1..=the operation cap.
        assert_eq!(single.clone().with_extract_amount(0).extract_amount(), 1);
        assert_eq!(
            single.clone().with_extract_amount(999).extract_amount(),
            OPERATION_CAPACITY
        );

        assert_eq!(StackMode::named("single"), Some(StackMode::Single));
        assert_eq!(StackMode::named("stack"), Some(StackMode::Stack));
        assert_eq!(StackMode::named("count"), Some(StackMode::Count));
        assert_eq!(StackMode::named("all"), None);
        assert_eq!(StackMode::Count.name(), "count");
    }

    /// Slice 2: `count` on an extractor keeps that many matching items in the source;
    /// on an inserter it stocks the destination to that many (`tickItemHandler`,
    /// `insertStack`).
    #[test]
    fn the_stock_count_limits_both_ends() {
        let keeping = ItemSettings::new(TransferMode::Extract).with_count(Some(5));
        assert_eq!(keeping.count(), Some(5));
        // 20 matching items in the source, 5 to keep: 15 may leave.
        assert_eq!(keeping.take_amount(20, 20), 1, "SINGLE still takes one");
        assert_eq!(
            keeping
                .clone()
                .with_stack_mode(StackMode::Stack)
                .take_amount(20, 20),
            15
        );
        // At or under the count nothing may leave, whatever the slot holds.
        assert_eq!(keeping.take_amount(5, 5), 0);
        assert_eq!(keeping.take_amount(4, 4), 0);
        assert_eq!(
            keeping
                .clone()
                .with_stack_mode(StackMode::Stack)
                .take_amount(5, 5),
            0
        );

        let stocking = ItemSettings::new(TransferMode::Insert).with_count(Some(5));
        assert_eq!(stocking.accept_amount(4, 3), 2, "5 stocked, 3 there: 2 fit");
        assert_eq!(stocking.accept_amount(64, 0), 5);
        assert_eq!(stocking.accept_amount(1, 5), 0, "already stocked");
        assert_eq!(stocking.accept_amount(1, 9), 0);
        // No count is no limit.
        assert_eq!(
            ItemSettings::new(TransferMode::Insert).accept_amount(64, 500),
            64
        );
        // A cleared count is a cleared limit.
        assert_eq!(stocking.clone().with_count(None).count(), None);
        assert_eq!(stocking.with_count(None).accept_amount(64, 500), 64);
    }

    /// Slice 2: `ROUNDROBIN` starts each operation one destination further on, while
    /// `PRIORITY` always starts at the highest (`insertStack`).
    #[test]
    fn roundrobin_rotates_the_destination_order() {
        let source = Entry {
            connector: [0, 0, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract),
        };
        let entries = [
            source.clone(),
            Entry {
                connector: [5, 0, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            },
            Entry {
                connector: [6, 0, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            },
            Entry {
                connector: [7, 0, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            },
        ];
        // The priority order of the three inserters is 1, 2, 3.
        assert_eq!(
            destination_plan(&entries, &source, ChannelMode::Priority, 0),
            vec![1, 2, 3]
        );
        // PRIORITY ignores an offset: it always starts at the first destination.
        assert_eq!(
            destination_plan(&entries, &source, ChannelMode::Priority, 2),
            vec![1, 2, 3]
        );
        // ROUNDROBIN rotates by the offset and wraps.
        assert_eq!(
            destination_plan(&entries, &source, ChannelMode::RoundRobin, 1),
            vec![2, 3, 1]
        );
        assert_eq!(
            destination_plan(&entries, &source, ChannelMode::RoundRobin, 2),
            vec![3, 1, 2]
        );
        assert_eq!(
            destination_plan(&entries, &source, ChannelMode::RoundRobin, 3),
            vec![1, 2, 3]
        );
        assert_eq!(
            destination_plan(&entries, &source, ChannelMode::RoundRobin, 4),
            vec![2, 3, 1]
        );

        // The offset advances once per destination that accepted an item.
        assert_eq!(next_offset(0, 3, 1), 1);
        assert_eq!(next_offset(2, 3, 1), 0);
        assert_eq!(next_offset(0, 3, 2), 2);
        assert_eq!(
            next_offset(2, 3, 0),
            2,
            "a refused operation does not rotate"
        );
        assert_eq!(next_offset(0, 0, 0), 0);

        assert_eq!(ChannelMode::named("priority"), Some(ChannelMode::Priority));
        assert_eq!(
            ChannelMode::named("roundrobin"),
            Some(ChannelMode::RoundRobin)
        );
        assert_eq!(ChannelMode::named("round-robin"), None);
        assert_eq!(ChannelMode::RoundRobin.name(), "roundrobin");
    }

    /// Slice 2: the new settings survive a save, and a 0.2.1 save (no stack/amount/count
    /// fields) still loads with the defaults instead of being dropped.
    #[test]
    fn the_amount_settings_round_trip_and_old_saves_still_load() {
        let stacked = ItemSettings::new(TransferMode::Extract)
            .with_stack_mode(StackMode::Stack)
            .with_count(Some(5))
            .with_filter("minecraft:stone");
        let counted = ItemSettings::new(TransferMode::Insert)
            .with_stack_mode(StackMode::Count)
            .with_extract_amount(16)
            .with_count(Some(3));
        let channel = Channel::new(ChannelType::Item)
            .with_mode(ChannelMode::RoundRobin)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: stacked.clone(),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: counted.clone(),
            });
        assert_eq!(channel.mode(), ChannelMode::RoundRobin);
        let restored = Channel::load(ChannelType::Item, &channel.save());
        assert_eq!(restored.entry([1, 100, 0], WEST), Some(&stacked));
        assert_eq!(restored.entry([4, 100, 0], EAST), Some(&counted));

        // The 0.2.1 shape: mode,interval,priority,w|b,filters…
        let old = Channel::load(ChannelType::Item, "1,100,0,west,ext,20,3,w,minecraft:stone");
        let settings = old.entry([1, 100, 0], WEST).expect("the old entry loads");
        assert_eq!(settings.interval(), 20);
        assert_eq!(settings.stack_mode(), StackMode::Single);
        assert_eq!(settings.extract_amount(), 1);
        assert_eq!(settings.count(), None);
        assert_eq!(settings.filters(), ["minecraft:stone"]);
        // A damaged new-shape entry is dropped, never read as something else.
        assert!(
            Channel::load(ChannelType::Item, "1,100,0,west,ext,10,0,w,stack,oops,-").is_empty()
        );
    }

    /// The review finding: `/xnet info` reported private network positions and filter settings
    /// at any coordinates. A source with reach may read its own network, an operator anywhere,
    /// and the console anywhere; an unreadable distance is refused.
    #[test]
    fn a_remote_diagnostic_needs_reach_or_permission() {
        assert!(!diagnostics_permitted(
            Some(0),
            Some(DIAGNOSTIC_REACH + 1.0)
        ));
        assert!(diagnostics_permitted(Some(0), Some(DIAGNOSTIC_REACH)));
        assert!(
            diagnostics_permitted(Some(0), Some(2.0)),
            "at the controller"
        );
        assert!(diagnostics_permitted(
            Some(DIAGNOSTIC_PERMISSION),
            Some(500.0)
        ));
        assert!(diagnostics_permitted(None, Some(500.0)), "the console");
        assert!(diagnostics_permitted(None, None), "the console");
        assert!(!diagnostics_permitted(Some(0), None), "unreadable");
        assert!(
            !diagnostics_permitted(Some(0), Some(f64::NAN)),
            "not a distance"
        );
    }

    // Recut slice (0.2.3, pin 11cd443) — the controller recipe in a two-package
    // game (jar `data/xnet/recipe/controller.json`).

    #[test]
    fn the_controller_recipe_centres_on_the_parent_frame() {
        let recipe = controller_recipe();
        assert_eq!(recipe.result_id, "xnet:controller");
        assert_eq!(recipe.result_count, 1, "one controller per craft");
        assert_eq!(
            recipe.ingredients,
            [
                ("minecraft:repeater", 2),
                ("minecraft:comparator", 1),
                ("minecraft:redstone", 2),
                (CONTROLLER_PARENT_FRAME, 1),
                ("#c:ingots/iron", 2),
                ("#c:ingots/gold", 1),
            ],
            "ICI/rFr/igi: 2 repeaters, 1 comparator, 2 redstone, 1 machine \
             frame, 2 iron ingots (tag), 1 gold ingot (tag)"
        );
    }

    #[test]
    fn a_stone_centre_crafts_no_controller() {
        assert!(
            controller_recipe_crafts(CONTROLLER_PARENT_FRAME),
            "the controller crafts with the parent frame in the centre"
        );
        assert!(
            !controller_recipe_crafts("minecraft:stone"),
            "a stone centre is the differential: nothing crafts"
        );
        assert!(
            !controller_recipe_crafts("minecraft:stick"),
            "a stick in the frame's cell crafts nothing (the old control)"
        );
    }

    #[test]
    fn the_controller_recipe_json_says_the_same_pattern() {
        let json = include_str!("../data/xnet/recipe/controller.json");
        for needle in [
            "\"ICI\"",
            "\"rFr\"",
            "\"igi\"",
            CONTROLLER_PARENT_FRAME,
            "\"#c:ingots/iron\"",
            "\"#c:ingots/gold\"",
            "\"xnet:controller\"",
        ] {
            assert!(json.contains(needle), "controller.json names {needle}");
        }
    }

    #[test]
    fn xnet_declares_the_iron_ingot_tag_its_controller_recipe_names() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data/c/tags/item/ingots/iron.json"
        );
        let tag = std::fs::read_to_string(path)
            .expect("xnet declares c:ingots/iron, as it declares c:ingots/gold");
        assert!(
            tag.contains("minecraft:iron_ingot"),
            "c:ingots/iron holds the iron ingot: {tag}"
        );
    }

    #[test]
    fn the_blue_items_place_their_blocks_at_the_new_pin() {
        assert_eq!(
            blue_item_block("xnet:connector_blue"),
            Some("xnet:connector")
        );
        assert_eq!(blue_item_block("xnet:netcable_blue"), Some("xnet:netcable"));
        assert_eq!(blue_item_block("xnet:controller"), None);
        assert_eq!(blue_item_block("minecraft:paper"), None);
        let connector = include_str!("../data/xnet/horizon/item/connector_blue.json");
        assert!(
            connector.contains("\"block\": \"xnet:connector\""),
            "connector_blue names its block: {connector}"
        );
        let cable = include_str!("../data/xnet/horizon/item/netcable_blue.json");
        assert!(
            cable.contains("\"block\": \"xnet:netcable\""),
            "netcable_blue names its block: {cable}"
        );
    }

    #[test]
    fn enabled_channels_are_the_non_none_ones_entries_or_not() {
        let mut controller = Controller::new();
        assert_eq!(enabled_channels(&controller), 0);
        // An item channel with no connector sides is still enabled upstream
        // (`ChannelInfo.isEmpty` is only the none type) and still pays.
        controller = controller.with_channel(0, Channel::new(ChannelType::Item));
        assert_eq!(enabled_channels(&controller), 1);
        controller = controller.with_channel(3, Channel::new(ChannelType::Item));
        assert_eq!(enabled_channels(&controller), 2);
        controller = controller.with_channel(0, Channel::new(ChannelType::None));
        assert_eq!(enabled_channels(&controller), 1);
    }

    #[test]
    fn a_channel_starts_enabled_unless_it_is_unused() {
        // Upstream's `ChannelInfo` constructor sets `enabled = !isEmpty()`
        // (`ChannelInfo.java:84-88`): on for every typed channel, off for the
        // none channel the controller starts with.
        assert!(!Channel::new(ChannelType::None).enabled());
        assert!(Channel::new(ChannelType::Item).enabled());
        assert!(Channel::new(ChannelType::Energy).enabled());
        assert!(Channel::new(ChannelType::Fluid).enabled());
        assert!(Channel::new(ChannelType::Logic).enabled());
    }

    #[test]
    fn a_disabled_channel_keeps_its_entries_and_stops_paying() {
        let entry = Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract),
        };
        let channel = Channel::new(ChannelType::Item).with_entry(entry);
        let disabled = channel.clone().with_enabled(false);
        // Disabling keeps the connector sides, as upstream's ChannelInfo does.
        assert_eq!(disabled.entries().len(), 1);
        assert!(!disabled.enabled());
        assert!(disabled.clone().with_enabled(true).enabled());
        let controller = Controller::new().with_channel(0, disabled);
        // A disabled channel pays no tick cost (`tickServer:298`).
        assert_eq!(enabled_channels(&controller), 0);
    }

    #[test]
    fn a_fresh_channel_has_no_name() {
        // Upstream's `channelName` starts empty (`ChannelInfo.java:41`) and the
        // codec reads an optional `name` field defaulting to "" (`:51`): a
        // channel loaded from its saved entries has no name until one is set.
        assert_eq!(Channel::new(ChannelType::Item).name(), "");
        assert_eq!(Channel::new(ChannelType::None).name(), "");
        assert_eq!(Channel::load(ChannelType::Item, "").name(), "");
    }

    #[test]
    fn a_channel_name_keeps_its_other_settings() {
        let entry = Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract),
        };
        let channel = Channel::new(ChannelType::Item)
            .with_entry(entry)
            .with_enabled(false)
            .with_name("Intake");
        // The name is its own field beside the switch and the settings
        // (`ChannelInfo.java:41-42` holds both), so it changes neither.
        assert_eq!(channel.name(), "Intake");
        assert!(!channel.enabled());
        assert_eq!(channel.mode(), ChannelMode::Priority);
        assert_eq!(channel.entries().len(), 1);
        // The clear word stores the empty string, the codec's own default.
        assert_eq!(channel.with_name("").name(), "");
    }

    #[test]
    fn consume_refuses_when_short_and_consumes_nothing() {
        assert_eq!(consume(10, CHANNEL_COST_FE_PER_TICK), Some(9));
        assert_eq!(consume(1, OPERATION_COST_FE), None, "1 FE cannot pay 2");
        assert_eq!(consume(0, CHANNEL_COST_FE_PER_TICK), None);
        assert_eq!(consume(0, 0), Some(0), "a zero cost always succeeds");
        assert_eq!(consume(7, 0), Some(7));
    }

    #[test]
    fn one_enabled_channel_drains_by_the_jar_formula_and_then_stops() {
        // One enabled channel, one operation attempt every tick: each tick
        // pays 1 before the channel ticks, each attempt pays 2 before it
        // runs (`TileEntityController.java:297-301,316-326`;
        // `ItemChannelSettings.java:304`).
        let mut buffer = 10;
        for expected in [7, 4, 1] {
            buffer = consume(buffer, CHANNEL_COST_FE_PER_TICK).expect("the tick cost is payable");
            buffer = consume(buffer, OPERATION_COST_FE).expect("the operation is payable");
            assert_eq!(buffer, expected);
        }
        // 1 FE left: the tick cost pays, the operation refuses.
        assert_eq!(consume(buffer, CHANNEL_COST_FE_PER_TICK), Some(0));
        assert_eq!(consume(0, OPERATION_COST_FE), None);
        // 0 FE: the channel does not tick at all, and nothing is consumed.
        assert_eq!(consume(0, CHANNEL_COST_FE_PER_TICK), None);
    }

    #[test]
    fn a_charge_is_capped_by_the_room_and_one_inserts_limit() {
        assert_eq!(charge_accepted(0, 500), 500);
        assert_eq!(
            charge_accepted(0, 5_000),
            CONTROLLER_MAX_RECEIVE_FE,
            "one insert moves at most controllerRfPerTick"
        );
        assert_eq!(
            charge_accepted(CONTROLLER_CAPACITY_FE - 300, 1_000),
            300,
            "only the room left is taken"
        );
        assert_eq!(charge_accepted(CONTROLLER_CAPACITY_FE, 500), 0);
    }

    // Energytransport slice (0.2.5) — the energy channel, moving FE on a
    // channel (`EnergyChannelSettings.java`, `EnergyConnectorSettings.java`).

    #[test]
    fn an_energy_channel_is_named_and_enabled_like_the_jars() {
        assert_eq!(ChannelType::named("energy"), Some(ChannelType::Energy));
        assert_eq!(ChannelType::Energy.name(), "energy");
        assert_eq!(ChannelType::named("fluid"), Some(ChannelType::Fluid));
        // Enabled unless none, entries or not (as upstream `ChannelInfo`).
        let controller = Controller::new().with_channel(2, Channel::new(ChannelType::Energy));
        assert_eq!(enabled_channels(&controller), 1);
    }

    #[test]
    fn a_fresh_energy_connector_uses_the_jars_default_rate() {
        // `Config.maxRfRateNormal` = 10,000 FE/tick is the rate a connector
        // with no GUI rate (`getRateOrMax`, EnergyChannelSettings.java:288-296).
        assert_eq!(DEFAULT_ENERGY_RATE_FE, 10_000);
        let settings = EnergySettings::new(TransferMode::Extract);
        assert_eq!(settings.rate(), DEFAULT_ENERGY_RATE_FE);
        assert_eq!(settings.priority(), DEFAULT_PRIORITY);
        assert_eq!(settings.mode(), TransferMode::Extract);
        // A GUI rate replaces the default; zero moves nothing.
        assert_eq!(settings.clone().with_rate(250).rate(), 250);
        assert_eq!(settings.clone().with_rate(0).rate(), 0);
        assert_eq!(settings.with_priority(-3).priority(), -3);
    }

    #[test]
    fn one_transfer_is_the_smaller_of_the_two_rates() {
        // `insertEnergy` offers each consumer min(rate, remaining) and a
        // producer is debited only what was inserted: the move is bounded
        // by both ends (EnergyChannelSettings.java:135,192).
        assert_eq!(energy_offer(10_000, 250), 250);
        assert_eq!(energy_offer(250, 10_000), 250);
        assert_eq!(energy_offer(0, 10_000), 0);
        assert_eq!(energy_offer(10_000, 0), 0);
    }

    #[test]
    fn energy_entries_order_by_priority_like_the_jars() {
        // Extractors and consumers are both sorted highest priority first
        // (`EnergyChannelSettings.updateCache:262-263`).
        let entries = [
            EnergyEntry {
                connector: [1, 100, 0],
                side: WEST,
                settings: EnergySettings::new(TransferMode::Extract).with_priority(1),
            },
            EnergyEntry {
                connector: [4, 100, 0],
                side: EAST,
                settings: EnergySettings::new(TransferMode::Insert).with_priority(0),
            },
            EnergyEntry {
                connector: [7, 100, 0],
                side: EAST,
                settings: EnergySettings::new(TransferMode::Insert).with_priority(9),
            },
            EnergyEntry {
                connector: [9, 100, 0],
                side: WEST,
                settings: EnergySettings::new(TransferMode::Extract).with_priority(5),
            },
        ];
        assert_eq!(energy_extractors(&entries), [3, 0]);
        // The extracting side itself is never its own destination.
        assert_eq!(energy_inserters(&entries, &entries[0]), [2, 1]);
    }

    #[test]
    fn the_energy_settings_round_trip_and_damaged_ones_drop() {
        let channel = Channel::new(ChannelType::Energy).with_energy_entry(EnergyEntry {
            connector: [44, 100, 6],
            side: WEST,
            settings: EnergySettings::new(TransferMode::Extract)
                .with_priority(3)
                .with_rate(250),
        });
        let saved = channel.save();
        let loaded = Channel::load(ChannelType::Energy, &saved);
        assert_eq!(loaded, channel);
        let settings = loaded
            .energy_entry([44, 100, 6], WEST)
            .expect("the energy entry loads");
        assert_eq!(settings.rate(), 250);
        assert_eq!(settings.priority(), 3);
        // An energy save cannot be read as item settings, and a damaged
        // energy entry is dropped rather than read as something else.
        assert!(Channel::load(ChannelType::Item, &saved).is_empty());
        assert!(Channel::load(ChannelType::Energy, "44,100,6,west,ext,nope,1,2").is_empty());
        // Removing the side leaves the channel empty (its tick-cost rule
        // still counts it enabled, as upstream's type-based rule does).
        assert!(channel.without_energy_entry([44, 100, 6], WEST).is_empty());
    }

    // Energyfilter slice (0.2.22) - the energy channel's `minmax` stock level
    // (`EnergyChannelSettings.java:117-123,184-190`; the connector's field is
    // `EnergyConnectorSettings.java:42,158-160`). The energy connector has no
    // filter: its GUI offers mode, priority, rate and minmax only (:114-127).

    #[test]
    fn the_energy_minmax_disables_the_extractor_below_its_level() {
        // `tick :117-123`: count = getMinmax; level = getEnergyLevel(te, side);
        // if level < count -> continue, so nothing is extracted at all.
        assert_eq!(energy_extract_limit(10_000, 400, Some(500)), 0);
        assert_eq!(energy_extract_limit(10_000, 499, Some(500)), 0);
        assert_eq!(energy_extract_limit(10_000, 500, Some(500)), 10_000);
        assert_eq!(energy_extract_limit(10_000, 600, Some(500)), 10_000);
        // No stock level: the whole rate, as before this slice.
        assert_eq!(energy_extract_limit(250, 0, None), 250);
    }

    #[test]
    fn the_energy_minmax_disables_the_inserter_at_its_level() {
        // `insertEnergy :184-190`: count = getMinmax; if level >= count ->
        // continue; else the move is min(rate, offered) (:192).
        assert_eq!(energy_insert_limit(500, 500, 499, Some(500)), 500);
        assert_eq!(energy_insert_limit(500, 500, 500, Some(500)), 0);
        assert_eq!(energy_insert_limit(500, 500, 900, Some(500)), 0);
        assert_eq!(energy_insert_limit(500, 200, 0, Some(500)), 200);
        // No stock level: the smaller of the two rates, as before.
        assert_eq!(energy_insert_limit(10_000, 250, 0, None), 250);
    }

    #[test]
    fn the_energy_minmax_round_trips_and_old_saves_still_load() {
        let settings = EnergySettings::new(TransferMode::Insert).with_minmax(500);
        assert_eq!(settings.minmax(), Some(500));
        assert_eq!(settings.clone().without_minmax().minmax(), None);
        let channel = Channel::new(ChannelType::Energy).with_energy_entry(EnergyEntry {
            connector: [44, 100, 6],
            side: WEST,
            settings,
        });
        assert_eq!(Channel::load(ChannelType::Energy, &channel.save()), channel);
        // A 0.2.21 save wrote mode, priority, rate only: it loads with no
        // stock level and keeps its rate and priority.
        let old = Channel::load(ChannelType::Energy, "44,100,6,west,ext,3,250");
        let old_settings = old
            .energy_entry([44, 100, 6], WEST)
            .expect("the old energy entry loads");
        assert_eq!(old_settings.rate(), 250);
        assert_eq!(old_settings.priority(), 3);
        assert_eq!(old_settings.minmax(), None);
        // A damaged stock level drops the entry rather than reading as 0.
        assert!(Channel::load(ChannelType::Energy, "44,100,6,west,ext,3,250,nope").is_empty());
    }

    // Fluidchannel2 slice (0.2.6) — the fluid channel, moving fluid on a
    // channel (`FluidChannelSettings.java`, `FluidConnectorSettings.java`).

    #[test]
    fn a_fluid_channel_is_named_and_enabled_like_the_jars() {
        assert_eq!(ChannelType::named("fluid"), Some(ChannelType::Fluid));
        assert_eq!(ChannelType::Fluid.name(), "fluid");
        let controller = Controller::new().with_channel(1, Channel::new(ChannelType::Fluid));
        assert_eq!(enabled_channels(&controller), 1);
    }

    #[test]
    fn a_fresh_fluid_connector_uses_the_jars_default_rate_and_speed() {
        // `Config.maxFluidRateNormal` = 1,000 mB is the rate a connector
        // with no rate (`FluidConnectorSettings.java:129-131`).
        assert_eq!(DEFAULT_FLUID_RATE_MB, 1_000);
        // `FluidConnectorSettings.speed = 2` (`:69`): one operation every
        // `speed * 10` ticks (`FluidChannelSettings.java:105-121`).
        assert_eq!(DEFAULT_FLUID_SPEED, 2);
        assert_eq!(fluid_interval(DEFAULT_FLUID_SPEED), 20);
        assert_eq!(fluid_interval(1), 10);
        assert_eq!(fluid_interval(0), 10, "a stored zero never divides");
        let settings = FluidSettings::new(TransferMode::Extract);
        assert_eq!(settings.rate(), DEFAULT_FLUID_RATE_MB);
        assert_eq!(settings.speed(), DEFAULT_FLUID_SPEED);
        assert_eq!(settings.priority(), DEFAULT_PRIORITY);
        assert_eq!(settings.mode(), TransferMode::Extract);
        assert_eq!(settings.clone().with_rate(250).rate(), 250);
        assert_eq!(settings.clone().with_rate(0).rate(), 0);
        assert_eq!(settings.clone().with_speed(5).speed(), 5);
        assert_eq!(settings.with_priority(-3).priority(), -3);
    }

    #[test]
    fn a_fluid_extractor_is_due_every_speed_times_ten_ticks() {
        // Phase 0 at the default speed: due at 0, 20, 40 — not at 10.
        assert!(is_operation_tick(0, 0, fluid_interval(2)));
        assert!(is_operation_tick(20, 0, fluid_interval(2)));
        assert!(is_operation_tick(40, 0, fluid_interval(2)));
        assert!(!is_operation_tick(10, 0, fluid_interval(2)));
        assert!(is_operation_tick(50, 0, fluid_interval(5)));
        assert!(!is_operation_tick(20, 0, fluid_interval(5)));
    }

    #[test]
    fn one_fluid_transfer_is_the_smaller_of_the_two_rates() {
        // Simulate-drain at the extractor's rate, each consumer capped by
        // its own rate, execute-drain only what was inserted
        // (`FluidChannelSettings.java:157-169,180-189,217`).
        assert_eq!(fluid_offer(1_000, 250), 250);
        assert_eq!(fluid_offer(250, 1_000), 250);
        assert_eq!(fluid_offer(0, 1_000), 0);
        assert_eq!(fluid_offer(1_000, 0), 0);
    }

    #[test]
    fn fluid_entries_order_by_priority_like_the_jars() {
        let entries = [
            FluidEntry {
                connector: [1, 100, 0],
                side: WEST,
                settings: FluidSettings::new(TransferMode::Extract).with_priority(1),
            },
            FluidEntry {
                connector: [4, 100, 0],
                side: EAST,
                settings: FluidSettings::new(TransferMode::Insert).with_priority(0),
            },
            FluidEntry {
                connector: [7, 100, 0],
                side: EAST,
                settings: FluidSettings::new(TransferMode::Insert).with_priority(9),
            },
            FluidEntry {
                connector: [9, 100, 0],
                side: WEST,
                settings: FluidSettings::new(TransferMode::Extract).with_priority(5),
            },
        ];
        assert_eq!(fluid_extractors(&entries), [3, 0]);
        assert_eq!(fluid_inserters(&entries, &entries[0]), [2, 1]);
    }

    #[test]
    fn the_fluid_settings_round_trip_and_damaged_ones_drop() {
        let channel = Channel::new(ChannelType::Fluid).with_fluid_entry(FluidEntry {
            connector: [57, 100, 8],
            side: WEST,
            settings: FluidSettings::new(TransferMode::Extract)
                .with_priority(3)
                .with_rate(250)
                .with_speed(4),
        });
        let saved = channel.save();
        let loaded = Channel::load(ChannelType::Fluid, &saved);
        assert_eq!(loaded, channel);
        let settings = loaded
            .fluid_entry([57, 100, 8], WEST)
            .expect("the fluid entry loads");
        assert_eq!(settings.rate(), 250);
        assert_eq!(settings.priority(), 3);
        assert_eq!(settings.speed(), 4);
        assert!(Channel::load(ChannelType::Item, &saved).is_empty());
        assert!(Channel::load(ChannelType::Fluid, "57,100,8,west,ext,nope,1,2,3").is_empty());
        assert!(
            channel
                .clone()
                .without_fluid_entry([57, 100, 8], WEST)
                .is_empty()
        );
        // Re-adding the same connector side replaces its settings.
        let replaced = channel.clone().with_fluid_entry(FluidEntry {
            connector: [57, 100, 8],
            side: WEST,
            settings: FluidSettings::new(TransferMode::Insert),
        });
        assert_eq!(replaced.fluid_entries().len(), 1);
        assert_eq!(
            replaced
                .fluid_entry([57, 100, 8], WEST)
                .map(FluidSettings::mode),
            Some(TransferMode::Insert)
        );
    }

    // Fluid round robin + speed slice (0.2.19) — the fluid channel's remaining
    // settings (`FluidChannelSettings.java:49,215-269`,
    // `FluidConnectorSettings.java:169-178,219-231`).

    #[test]
    fn a_fresh_fluid_channel_defaults_to_round_robin() {
        // `FluidChannelSettings.channelMode = ChannelMode.ROUNDROBIN` (`:49`);
        // the item channel starts at `PRIORITY` (`ItemChannelSettings.java:86`).
        assert_eq!(
            Channel::new(ChannelType::Fluid).mode(),
            ChannelMode::RoundRobin
        );
        assert_eq!(
            Channel::new(ChannelType::Item).mode(),
            ChannelMode::Priority
        );
        assert_eq!(
            Channel::new(ChannelType::Energy).mode(),
            ChannelMode::Priority
        );
        // A saved channel still parses its entries; the mode is a separate key.
        let saved = Channel::new(ChannelType::Fluid).save();
        assert_eq!(
            Channel::load(ChannelType::Fluid, &saved).mode(),
            ChannelMode::RoundRobin
        );
    }

    #[test]
    fn round_robin_rotates_the_fluid_destinations() {
        let entries = [
            FluidEntry {
                connector: [1, 100, 0],
                side: WEST,
                settings: FluidSettings::new(TransferMode::Extract),
            },
            FluidEntry {
                connector: [4, 100, 0],
                side: EAST,
                settings: FluidSettings::new(TransferMode::Insert),
            },
            FluidEntry {
                connector: [7, 100, 0],
                side: EAST,
                settings: FluidSettings::new(TransferMode::Insert),
            },
        ];
        // Priority order: equal priorities, so block position decides; the
        // offset is ignored (`findFluidTargets` resets it, `:215-218`).
        assert_eq!(
            fluid_destination_plan(&entries, &entries[0], ChannelMode::Priority, 1),
            [1, 2]
        );
        // Round robin starts at the offset and wraps (`:219-224`).
        assert_eq!(
            fluid_destination_plan(&entries, &entries[0], ChannelMode::RoundRobin, 0),
            [1, 2]
        );
        assert_eq!(
            fluid_destination_plan(&entries, &entries[0], ChannelMode::RoundRobin, 1),
            [2, 1]
        );
        assert_eq!(
            fluid_destination_plan(&entries, &entries[0], ChannelMode::RoundRobin, 2),
            [1, 2]
        );
        // The offset is taken modulo the destination count.
        assert_eq!(
            fluid_destination_plan(&entries, &entries[0], ChannelMode::RoundRobin, 3),
            [2, 1]
        );
    }

    #[test]
    fn the_fluid_speed_setter_snaps_to_the_screen_list() {
        // The fluid screen offers `Constants.SPEEDS`/`ADVANCED_SPEEDS` x 10
        // ticks (`FluidConnectorSettings.java:169-170,178`) and stores
        // ticks / 10 (`:219-231`).
        assert_eq!(fluid_speed_for(20, false), 2);
        assert_eq!(fluid_speed_for(0, false), 2, "the 20-tick floor");
        assert_eq!(fluid_speed_for(10, false), 2, "a normal list starts at 20");
        assert_eq!(
            fluid_speed_for(10, true),
            1,
            "an advanced list starts at 10"
        );
        assert_eq!(fluid_speed_for(25, false), 2, "the tick divisor is ten");
        assert_eq!(fluid_speed_for(40, true), 4);
        assert_eq!(fluid_speed_for(999, true), 40, "the list ends at 400 ticks");
        assert_eq!(fluid_speed_for(999, false), 40);
    }

    // Fluidfilter slice (0.2.20) - the fluid channel's filter and minmax stock
    // levels (`FluidChannelSettings.java:141-157,209-217,272-304`,
    // `FluidConnectorSettings.java:133-136,209-217`).

    #[test]
    fn a_fluid_filter_matches_only_the_named_fluid() {
        // An empty filter is upstream's null matcher: any fluid (`:209-217`).
        assert!(fluid_matches(None, "minecraft:water"));
        assert!(fluid_matches(None, "industrialforegoing:milk"));
        assert!(fluid_matches(Some("minecraft:water"), "minecraft:water"));
        assert!(!fluid_matches(Some("minecraft:water"), "minecraft:lava"));
        // The count is the matcher's total across tanks (`:296-304`): an empty
        // matcher counts every tank, a set one only its fluid.
        let tanks = [
            ("minecraft:water", 1_000),
            ("minecraft:lava", 250),
            ("minecraft:water", 500),
        ];
        assert_eq!(matching_fluid(tanks, None), 1_750);
        assert_eq!(matching_fluid(tanks, Some("minecraft:water")), 1_500);
        assert_eq!(matching_fluid(tanks, Some("minecraft:lava")), 250);
        assert_eq!(matching_fluid(tanks, Some("minecraft:milk")), 0);
        // A fresh connector has no filter; one can be set and cleared.
        let settings = FluidSettings::new(TransferMode::Extract);
        assert_eq!(settings.filter(), None);
        let filtered = settings.clone().with_filter("minecraft:water");
        assert_eq!(filtered.filter(), Some("minecraft:water"));
        assert_eq!(filtered.without_filter().filter(), None);
    }

    #[test]
    fn the_extract_minmax_keeps_the_stock_level() {
        // `tickFluidHandler :149-157`: canextract = countFluid - minmax;
        // nothing at or under it, else min(rate, canextract). No minmax: rate.
        assert_eq!(fluid_extract_limit(1_000, 8_000, Some(5_000)), 1_000);
        assert_eq!(fluid_extract_limit(1_000, 5_200, Some(5_000)), 200);
        assert_eq!(fluid_extract_limit(1_000, 5_000, Some(5_000)), 0);
        assert_eq!(fluid_extract_limit(1_000, 4_000, Some(5_000)), 0);
        assert_eq!(fluid_extract_limit(1_000, 8_000, None), 1_000);
        assert_eq!(fluid_extract_limit(250, 8_000, Some(0)), 250);
        // The setting round-trips on the entry.
        let settings = FluidSettings::new(TransferMode::Extract).with_minmax(5_000);
        assert_eq!(settings.minmax(), Some(5_000));
        assert_eq!(settings.without_minmax().minmax(), None);
    }

    #[test]
    fn the_insert_minmax_stocks_the_destination() {
        // `fillTarget :272-294`: toInsert = min(rate, amount), then capped by
        // (count - countFluid(destination, matcher) - alreadyFilled).
        assert_eq!(fluid_insert_limit(1_000, 4_000, 0, Some(500)), 500);
        assert_eq!(fluid_insert_limit(1_000, 4_000, 400, Some(500)), 100);
        assert_eq!(fluid_insert_limit(1_000, 4_000, 500, Some(500)), 0);
        assert_eq!(fluid_insert_limit(1_000, 4_000, 900, Some(500)), 0);
        assert_eq!(fluid_insert_limit(1_000, 400, 0, Some(500)), 400);
        assert_eq!(fluid_insert_limit(1_000, 4_000, 0, None), 1_000);
        assert_eq!(fluid_insert_limit(250, 4_000, 0, None), 250);
    }

    #[test]
    fn the_fluid_filter_and_minmax_round_trip_and_old_saves_still_load() {
        let channel = Channel::new(ChannelType::Fluid).with_fluid_entry(FluidEntry {
            connector: [57, 100, 8],
            side: WEST,
            settings: FluidSettings::new(TransferMode::Extract)
                .with_priority(3)
                .with_rate(250)
                .with_speed(4)
                .with_filter("minecraft:water")
                .with_minmax(5_000),
        });
        let saved = channel.save();
        let loaded = Channel::load(ChannelType::Fluid, &saved);
        assert_eq!(loaded, channel);
        let settings = loaded
            .fluid_entry([57, 100, 8], WEST)
            .expect("the fluid entry loads");
        assert_eq!(settings.filter(), Some("minecraft:water"));
        assert_eq!(settings.minmax(), Some(5_000));
        // A 0.2.19 save has four settings fields: it loads with the defaults.
        let old = "57,100,8,west,ext,3,250,4";
        let loaded = Channel::load(ChannelType::Fluid, old);
        let settings = loaded
            .fluid_entry([57, 100, 8], WEST)
            .expect("an old fluid save loads");
        assert_eq!(settings.filter(), None);
        assert_eq!(settings.minmax(), None);
        assert_eq!(settings.rate(), 250);
        assert_eq!(settings.speed(), 4);
        // A damaged extra field drops the entry, as any damaged field does.
        assert!(
            Channel::load(ChannelType::Fluid, "57,100,8,west,ext,3,250,4,water,nope").is_empty()
        );
    }

    // Logicchannel2 slice (0.2.7) — the logic channel: an RS sensor thresholds
    // the signal behind its connector to a boolean, a DIRECT output answering
    // that boolean emits its configured `redstoneOut`
    // (`LogicChannelSettings.java:84-135`, `RSSensor.java:177-180`,
    // `Operator.java:44-46`, `RSOutput.java:28,220`). No level is transported:
    // the sink level is the configured `redstoneOut` or 0, never the source.

    #[test]
    fn a_logic_channel_is_named_and_enabled_like_the_jars() {
        assert_eq!(ChannelType::named("logic"), Some(ChannelType::Logic));
        assert_eq!(ChannelType::Logic.name(), "logic");
        let controller = Controller::new().with_channel(2, Channel::new(ChannelType::Logic));
        assert_eq!(enabled_channels(&controller), 1);
    }

    #[test]
    fn an_rs_sensor_thresholds_the_signal_like_the_jars() {
        // `RSSensor` RS mode: `operator.match(world.getSignal(pos, facing), amount)`
        // (`RSSensor.java:177-180`).
        let sensor = LogicSettings::new_sensor()
            .with_operator(SensorOperator::Greater)
            .with_amount(5);
        assert!(sensor.sensor_test(12), "12 is over the threshold 5");
        assert!(!sensor.sensor_test(5), "5 is not over 5");
        assert!(!sensor.sensor_test(3), "3 is under the threshold 5");
        assert_eq!(sensor.role(), LogicRole::Sensor);
        assert_eq!(sensor.operator(), SensorOperator::Greater);
        assert_eq!(sensor.amount(), 5);
        // Every operator upstream `Operator.java:44-46` matches with.
        let all = [
            (SensorOperator::Equal, 5, 5, true),
            (SensorOperator::Equal, 4, 5, false),
            (SensorOperator::NotEqual, 4, 5, true),
            (SensorOperator::NotEqual, 5, 5, false),
            (SensorOperator::Less, 4, 5, true),
            (SensorOperator::Less, 5, 5, false),
            (SensorOperator::Greater, 6, 5, true),
            (SensorOperator::GreaterOrEqual, 5, 5, true),
            (SensorOperator::GreaterOrEqual, 4, 5, false),
            (SensorOperator::LessOrEqual, 5, 5, true),
            (SensorOperator::LessOrEqual, 6, 5, false),
        ];
        for (operator, signal, amount, expected) in all {
            assert_eq!(
                operator.matches(signal, amount),
                expected,
                "{operator:?} on signal {signal} against {amount}"
            );
            assert_eq!(SensorOperator::named(operator.name()), Some(operator));
        }
        // An output never tests as a sensor, whatever signal it is handed.
        assert!(!LogicSettings::new_output().sensor_test(15));
        assert_eq!(LogicSettings::new_output().role(), LogicRole::Output);
    }

    #[test]
    fn a_direct_output_emits_its_configured_level_not_the_source() {
        // The output emits its configured `redstoneOut` or 0 by the boolean
        // (`LogicChannelSettings.java:129`); the default is 0
        // (`RSOutput.java:28`) and the GUI range is 0..15 (`:220`).
        assert_eq!(LogicSettings::new_output().redstone_out(), 0);
        let output = LogicSettings::new_output().with_redstone_out(7);
        let mut state = LogicOutputState::default();
        // The fresh output reads the OFF bit (its default channel 1).
        assert_eq!(output.output_level(&mut state, LogicColour::Off.bit()), 7);
        assert_eq!(output.output_level(&mut state, 0), 0);
        assert_eq!(
            LogicSettings::new_output()
                .with_redstone_out(99)
                .redstone_out(),
            15,
            "the configured level clamps to a redstone level"
        );
        assert_eq!(
            LogicSettings::new_output()
                .with_redstone_out(-3)
                .redstone_out(),
            0
        );
        // A sensor sees 12 (above its gt 5) and an output configured 7 emits
        // 7 — the configured level, never the transported source level 12.
        let sensor = LogicEntry {
            connector: [56, 100, 0],
            side: WEST,
            settings: LogicSettings::new_sensor()
                .with_operator(SensorOperator::Greater)
                .with_amount(5),
        };
        let sink = LogicEntry {
            connector: [59, 100, 0],
            side: EAST,
            settings: output,
        };
        let entries = [sensor, sink];
        let above = |entry: &LogicEntry| {
            if entry.settings.role() == LogicRole::Sensor {
                12
            } else {
                0
            }
        };
        let colors = channel_logic_colors(entries.iter(), above);
        assert_ne!(
            colors, 0,
            "a source level of 12 is over the sensor threshold 5"
        );
        assert_eq!(
            entries[1]
                .settings
                .output_level(&mut LogicOutputState::default(), colors),
            7
        );
        let below = |entry: &LogicEntry| {
            if entry.settings.role() == LogicRole::Sensor {
                3
            } else {
                0
            }
        };
        let colors = channel_logic_colors(entries.iter(), below);
        assert_eq!(
            colors, 0,
            "a source level of 3 is under the sensor threshold 5"
        );
        assert_eq!(
            entries[1]
                .settings
                .output_level(&mut LogicOutputState::default(), colors),
            0
        );
        // And a sensor emits nothing as an output.
        assert_eq!(
            entries[0]
                .settings
                .output_level(&mut LogicOutputState::default(), u16::MAX),
            0
        );
    }

    #[test]
    fn the_logic_settings_round_trip_and_damaged_ones_drop() {
        let channel = Channel::new(ChannelType::Logic)
            .with_logic_entry(LogicEntry {
                connector: [56, 100, 0],
                side: WEST,
                settings: LogicSettings::new_sensor()
                    .with_operator(SensorOperator::Greater)
                    .with_amount(5),
            })
            .with_logic_entry(LogicEntry {
                connector: [59, 100, 0],
                side: EAST,
                settings: LogicSettings::new_output().with_redstone_out(7),
            });
        let saved = channel.save();
        let loaded = Channel::load(ChannelType::Logic, &saved);
        assert_eq!(loaded, channel);
        assert_eq!(loaded.logic_entries().len(), 2);
        let sensor = loaded
            .logic_entry([56, 100, 0], WEST)
            .expect("the sensor entry loads");
        assert_eq!(sensor.role(), LogicRole::Sensor);
        assert_eq!(sensor.operator(), SensorOperator::Greater);
        assert_eq!(sensor.amount(), 5);
        let output = loaded
            .logic_entry([59, 100, 0], EAST)
            .expect("the output entry loads");
        assert_eq!(output.role(), LogicRole::Output);
        assert_eq!(output.redstone_out(), 7);
        assert!(Channel::load(ChannelType::Item, &saved).is_empty());
        assert!(
            Channel::load(ChannelType::Logic, "56,100,0,west,nonsense,gt,5,0").is_empty(),
            "an entry with an unknown role drops"
        );
        assert!(
            channel
                .clone()
                .without_logic_entry([56, 100, 0], WEST)
                .logic_entry([56, 100, 0], WEST)
                .is_none()
        );
        // Re-adding the same connector side replaces its settings.
        let replaced = channel.clone().with_logic_entry(LogicEntry {
            connector: [59, 100, 0],
            side: EAST,
            settings: LogicSettings::new_output().with_redstone_out(3),
        });
        assert_eq!(replaced.logic_entries().len(), 2);
        assert_eq!(
            replaced
                .logic_entry([59, 100, 0], EAST)
                .map(|settings| settings.redstone_out()),
            Some(3)
        );
    }

    // Sensormodes slice (0.2.23) — a logic sensor scans more than the
    // redstone signal: the jar's `SensorMode` (OFF/ITEM/FLUID/ENERGY/RS,
    // `SensorMode.java`, `RSSensor.java:147-186`), with the energy mode
    // reading the FE stored in the connected block
    // (`RSSensor.java:171-175`, `EnergyChannelSettings.java:204-219`).

    #[test]
    fn a_sensor_mode_says_what_it_scans() {
        assert_eq!(SensorMode::named("rs"), Some(SensorMode::Rs));
        assert_eq!(SensorMode::named("energy"), Some(SensorMode::Energy));
        assert_eq!(SensorMode::named("item"), Some(SensorMode::Item));
        assert_eq!(SensorMode::named("fluid"), Some(SensorMode::Fluid));
        assert_eq!(SensorMode::named("off"), Some(SensorMode::Off));
        assert_eq!(SensorMode::named("warp"), None);
        for mode in [
            SensorMode::Off,
            SensorMode::Rs,
            SensorMode::Energy,
            SensorMode::Item,
            SensorMode::Fluid,
        ] {
            assert_eq!(SensorMode::named(mode.name()), Some(mode));
        }
        // A fresh sensor keeps the port's proven RS read; the jar's fresh
        // `RSSensor` starts OFF (`RSSensor.java:38`) - a recorded deviation.
        assert_eq!(LogicSettings::new_sensor().sensor_mode(), SensorMode::Rs);
    }

    #[test]
    fn the_energy_sensor_thresholds_the_stored_amount_like_the_jars() {
        // `RSSensor` ENERGY mode: `operator.match(getEnergyLevel(te, facing),
        // amount)` (`RSSensor.java:171-175`).
        let sensor = LogicSettings::new_sensor()
            .with_sensor_mode(SensorMode::Energy)
            .with_operator(SensorOperator::Greater)
            .with_amount(500);
        assert!(
            sensor.sensor_test(1000),
            "1000 FE is over the threshold 500"
        );
        assert!(!sensor.sensor_test(500), "500 FE is not over 500");
        assert!(!sensor.sensor_test(400));
        let equal = sensor
            .clone()
            .with_operator(SensorOperator::Equal)
            .with_amount(1000);
        assert!(equal.sensor_test(1000));
        assert!(!equal.sensor_test(999));
        // The OFF mode never reads true, whatever amount it is handed.
        let off = sensor.clone().with_sensor_mode(SensorMode::Off);
        assert!(!off.sensor_test(1000));
        // An output never tests as a sensor, whatever its sensor mode says.
        assert!(
            !LogicSettings::new_output()
                .with_sensor_mode(SensorMode::Energy)
                .sensor_test(1000)
        );
    }

    #[test]
    fn the_item_and_fluid_sensors_count_what_a_filter_names() {
        // `RSSensor.countItem` (`:204-226`) and `countFluid` (`:228-255`): an
        // empty matcher counts every non-empty stack/tank, a set one only the
        // matching id. The jar stops at `amount + 1`; that only shortens the
        // sum (no operator's answer differs), so the port sums fully.
        let chest = [("minecraft:stone", 10u32), ("minecraft:dirt", 5)];
        assert_eq!(matching_items(chest, None), 15);
        assert_eq!(matching_items(chest, Some("minecraft:stone")), 10);
        assert_eq!(matching_items(chest, Some("minecraft:iron_ingot")), 0);
        let tanks = [
            ("industrialforegoing:milk", 4000u32),
            ("minecraft:water", 250),
        ];
        assert_eq!(matching_fluid(tanks, None), 4250);
        assert_eq!(matching_fluid(tanks, Some("minecraft:water")), 250);
        assert_eq!(matching_fluid(tanks, Some("minecraft:lava")), 0);
        // The threshold compares whatever count the mode produced.
        let sensor = LogicSettings::new_sensor()
            .with_sensor_mode(SensorMode::Item)
            .with_operator(SensorOperator::Greater)
            .with_amount(5);
        assert!(sensor.sensor_test(10));
        assert!(!sensor.sensor_test(5));
        assert!(sensor.with_sensor_mode(SensorMode::Fluid).sensor_test(4000));
    }

    #[test]
    fn the_sensor_mode_round_trips_and_old_saves_still_load() {
        let channel = Channel::new(ChannelType::Logic).with_logic_entry(LogicEntry {
            connector: [20, 100, 16],
            side: WEST,
            settings: LogicSettings::new_sensor()
                .with_sensor_mode(SensorMode::Energy)
                .with_operator(SensorOperator::Greater)
                .with_amount(500),
        });
        let loaded = Channel::load(ChannelType::Logic, &channel.save());
        assert_eq!(loaded, channel);
        let sensor = loaded
            .logic_entry([20, 100, 16], WEST)
            .expect("the energy sensor entry loads");
        assert_eq!(sensor.sensor_mode(), SensorMode::Energy);
        // A 0.2.22 save has four fields and no mode: it loads as the RS read
        // it was set to, keeping its level.
        let old = Channel::load(ChannelType::Logic, "20,100,16,west,sensor,gt,500,7");
        let old_sensor = old
            .logic_entry([20, 100, 16], WEST)
            .expect("the old entry loads");
        assert_eq!(old_sensor.sensor_mode(), SensorMode::Rs);
        assert_eq!(old_sensor.redstone_out(), 7);
        assert_eq!(old_sensor.filter(), None);
        // A 0.2.23 save has five fields and no filter: it loads with none.
        let older = Channel::load(ChannelType::Logic, "20,100,16,west,sensor,gt,500,7,energy");
        let older_sensor = older
            .logic_entry([20, 100, 16], WEST)
            .expect("the 0.2.23 entry loads");
        assert_eq!(older_sensor.sensor_mode(), SensorMode::Energy);
        assert_eq!(older_sensor.filter(), None);
        // The sensor's ghost filter (the item/fluid matcher) round-trips.
        let filtered = Channel::new(ChannelType::Logic).with_logic_entry(LogicEntry {
            connector: [20, 100, 16],
            side: WEST,
            settings: LogicSettings::new_sensor()
                .with_sensor_mode(SensorMode::Item)
                .with_filter("minecraft:stone"),
        });
        let loaded = Channel::load(ChannelType::Logic, &filtered.save());
        assert_eq!(loaded, filtered);
        assert_eq!(
            loaded
                .logic_entry([20, 100, 16], WEST)
                .and_then(|entry| entry.filter()),
            Some("minecraft:stone")
        );
        assert_eq!(
            Channel::load(ChannelType::Logic, "20,100,16,west,sensor,gt,500,7,item,-")
                .logic_entry([20, 100, 16], WEST)
                .and_then(|entry| entry.filter()),
            None,
            "a - filter field loads as no filter"
        );
        // An unknown mode word drops the entry as damaged.
        assert!(
            Channel::load(ChannelType::Logic, "20,100,16,west,sensor,gt,500,7,warp").is_empty()
        );
    }

    // Advancedconnector slice (0.2.8) — the advanced connector: upstream's
    // second connector block (`AdvancedConnectorTileEntity.java:12-15`
    // overrides only the energy capacity) with the advanced speed list
    // (`Constants.ADVANCED_SPEEDS`, `Constants.java:11-14`: 5..200 in fives,
    // against the normal list's 10..200 in tens, `SPEEDS:6-9`).

    #[test]
    fn an_advanced_connector_stores_five_hundred_thousand_fe() {
        // `Config.maxRfAdvancedConnector` defaults to 500000
        // (`Config.java:101-103`); the normal connector stores 50000
        // (`:98-100`), ten times less.
        assert_eq!(ADVANCED_CONNECTOR_CAPACITY_FE, 500_000);
    }

    #[test]
    fn the_advanced_speed_list_starts_at_five_the_normal_at_ten() {
        assert_eq!(speed_floor(true), 5);
        assert_eq!(speed_floor(false), 10);
        // Both lists are multiples of five up to 200; anything else rounds
        // down to the list entry below it, and the floor is the list head.
        assert_eq!(clamp_speed(5, true), 5);
        assert_eq!(clamp_speed(5, false), 10);
        assert_eq!(clamp_speed(7, true), 5);
        assert_eq!(clamp_speed(7, false), 10);
        assert_eq!(clamp_speed(0, true), 5);
        assert_eq!(clamp_speed(0, false), 10);
        assert_eq!(clamp_speed(3, true), 5);
        assert_eq!(clamp_speed(12, true), 10);
        assert_eq!(clamp_speed(12, false), 10);
        assert_eq!(clamp_speed(200, true), 200);
        assert_eq!(clamp_speed(201, true), 200);
        assert_eq!(clamp_speed(999, false), 200);
    }

    // Advancedrate slice (0.2.18) — the advanced connector's rate ceilings:
    // `Config.maxRfRateAdvanced` 100,000 / `maxFluidRateAdvanced` 5,000
    // against the normal 10,000 / 1,000 (`Config.java:104-115`, read through
    // `getMaxRfRate(isAdvanced)` / `getMaxFluidRate(isAdvanced)` `:55-61`).

    #[test]
    fn an_advanced_connector_raises_the_rate_ceiling() {
        // The ceiling is per connector kind, not per colour: the block at
        // the connector decides (`ConnectorBlock.isAdvancedConnector`).
        assert_eq!(max_rate(ChannelType::Energy, false), Some(10_000));
        assert_eq!(max_rate(ChannelType::Energy, true), Some(100_000));
        assert_eq!(max_rate(ChannelType::Fluid, false), Some(1_000));
        assert_eq!(max_rate(ChannelType::Fluid, true), Some(5_000));
        // Kinds with no rate carry no ceiling.
        assert_eq!(max_rate(ChannelType::None, true), None);
        assert_eq!(max_rate(ChannelType::Item, true), None);
        assert_eq!(max_rate(ChannelType::Logic, true), None);

        // A request above the kind's ceiling is clamped to it; below stays.
        assert_eq!(clamp_rate(ChannelType::Energy, false, 100_000), 10_000);
        assert_eq!(clamp_rate(ChannelType::Energy, true, 100_000), 100_000);
        assert_eq!(clamp_rate(ChannelType::Energy, true, 250), 250);
        assert_eq!(clamp_rate(ChannelType::Fluid, false, 5_000), 1_000);
        assert_eq!(clamp_rate(ChannelType::Fluid, true, 5_000), 5_000);
        assert_eq!(clamp_rate(ChannelType::Fluid, true, 250), 250);
        // A kind with no rate keeps whatever it was given (the command
        // refuses it before this point anyway).
        assert_eq!(clamp_rate(ChannelType::Item, true, 7), 7);
    }

    #[test]
    fn an_advanced_energy_connector_starts_at_the_advanced_rate() {
        // `EnergyChannelSettings.getRateOrMax` (`:288-296`): a connector
        // with no GUI rate uses the advanced cap on an advanced connector.
        assert_eq!(
            EnergySettings::new_for(TransferMode::Extract, false).rate(),
            10_000
        );
        assert_eq!(
            EnergySettings::new_for(TransferMode::Extract, true).rate(),
            100_000
        );
        // The fluid channel's default stays the normal cap
        // (`FluidConnectorSettings.getRate` `:129-131` has no advanced
        // branch); the advanced cap is an explicit rate, which the clamp
        // admits.
        assert_eq!(FluidSettings::new(TransferMode::Extract).rate(), 1_000);
        assert_eq!(clamp_rate(ChannelType::Fluid, true, 5_000), 5_000);
    }

    // Colours slice (0.2.9) — cable colours: upstream's `CableColor`
    // (`CableColor.java:7-12`) and the blob rule that a segment joins only
    // blobs of its own colour (`ChunkBlob.java:246-300`).

    #[test]
    fn cable_colours_round_trip_their_names() {
        for colour in [
            CableColor::Blue,
            CableColor::Red,
            CableColor::Yellow,
            CableColor::Green,
            CableColor::Routing,
        ] {
            assert_eq!(CableColor::named(colour.name()), Some(colour));
        }
        assert_eq!(CableColor::Blue.name(), "blue");
        assert_eq!(CableColor::Red.name(), "red");
        assert_eq!(CableColor::Routing.name(), "routing");
        assert_eq!(CableColor::named("purple"), None);
        assert_eq!(CableColor::default(), CableColor::Blue);
    }

    #[test]
    fn a_segment_joins_only_blobs_of_its_own_colour() {
        // `ChunkBlob.createCableSegment` collects neighbour blob ids only
        // where `blobColors.get(blobId).equals(color)` (`:260`): equal
        // colours join, every other pairing — routing included — does not.
        assert!(same_network_colour(CableColor::Blue, CableColor::Blue));
        assert!(same_network_colour(CableColor::Red, CableColor::Red));
        assert!(same_network_colour(
            CableColor::Routing,
            CableColor::Routing
        ));
        assert!(!same_network_colour(CableColor::Blue, CableColor::Red));
        assert!(!same_network_colour(CableColor::Red, CableColor::Blue));
        assert!(!same_network_colour(CableColor::Routing, CableColor::Blue));
        assert!(!same_network_colour(CableColor::Blue, CableColor::Routing));
        assert!(!same_network_colour(CableColor::Yellow, CableColor::Green));
    }

    #[test]
    fn a_network_walk_stays_inside_its_colour() {
        // A straight run blue blue red red blue: the blue walk from the
        // west end stops at the red segment, and the red walk owns only
        // the red pair — touching networks never join.
        let colour_at = |pos: Pos| {
            if pos[1] == 100 && pos[2] == 0 && matches!(pos[0], 0 | 1 | 4) {
                CableColor::Blue
            } else {
                CableColor::Red
            }
        };
        let is_wire = |pos: Pos| pos[1] == 100 && pos[2] == 0 && (0..=4).contains(&pos[0]);
        let blue_walk =
            |pos: Pos| is_wire(pos) && same_network_colour(colour_at(pos), CableColor::Blue);
        let mut owned = walk_network([0, 100, 0], MAX_NETWORK_VISITS, blue_walk);
        owned.sort();
        assert_eq!(owned, vec![[0, 100, 0], [1, 100, 0]]);
        let red_walk =
            |pos: Pos| is_wire(pos) && same_network_colour(colour_at(pos), CableColor::Red);
        let mut owned = walk_network([2, 100, 0], MAX_NETWORK_VISITS, red_walk);
        owned.sort();
        assert_eq!(owned, vec![[2, 100, 0], [3, 100, 0]]);
    }

    // Colours2 slice (0.2.10) — yellow, green and routing pairs: the jar's
    // shaped recipes (`data/xnet/recipe/netcable_yellow.json` and kin at
    // the analysed tip) and walks that stay inside the new colours.

    #[test]
    fn the_yellow_green_and_routing_recipes_say_the_jars_patterns() {
        let recipe = |name: &str| {
            let path = format!(
                "{}/data/xnet/recipe/{name}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{name} recipe is carried: {e}"))
        };
        for (file, dye, id) in [
            ("netcable_yellow", "#c:dyes/yellow", "xnet:netcable_yellow"),
            (
                "connector_yellow",
                "#c:dyes/yellow",
                "xnet:connector_yellow",
            ),
            ("netcable_green", "#c:dyes/green", "xnet:netcable_green"),
            ("connector_green", "#c:dyes/green", "xnet:connector_green"),
        ] {
            let json = recipe(file);
            assert!(json.contains(dye), "{file} names {dye}: {json}");
            assert!(json.contains(id), "{file} crafts {id}: {json}");
            assert!(
                json.contains("\"s1s\"") || json.contains("\"1C1\""),
                "{file} pattern: {json}"
            );
        }
        let cable = recipe("netcable_yellow");
        assert!(cable.contains("\"count\": 16"), "yellow cable x16: {cable}");
        let routing_cable = recipe("netcable_routing");
        assert!(
            routing_cable.contains("#c:dyes/black"),
            "routing cable takes black dye: {routing_cable}"
        );
        assert!(
            routing_cable.contains("\"count\": 32"),
            "routing cable crafts x32: {routing_cable}"
        );
        assert!(
            routing_cable.contains("xnet:netcable_routing"),
            "routing cable id: {routing_cable}"
        );
        let routing_connector = recipe("connector_routing");
        assert!(
            routing_connector.contains("#xnet:connectors"),
            "routing connector upgrades any connector: {routing_connector}"
        );
        assert!(
            routing_connector.contains("\"rrr\"") && routing_connector.contains("\"gCg\""),
            "routing connector pattern: {routing_connector}"
        );
    }

    #[test]
    fn yellow_and_green_walks_stay_inside_their_colour() {
        // Two touching rows: yellow west of blue on z=0, green west of
        // red on z=1. Every colour's walk owns only its own pair, across
        // both the in-row touch and the between-row adjacency.
        let colour_at = |pos: Pos| match (pos[2], pos[0]) {
            (0, 0 | 1) => CableColor::Yellow,
            (0, _) => CableColor::Blue,
            (1, 0 | 1) => CableColor::Green,
            (2, 0 | 1) => CableColor::Routing,
            _ => CableColor::Red,
        };
        let is_wire = |pos: Pos| {
            pos[1] == 100
                && ((matches!(pos[2], 0 | 1) && (0..=3).contains(&pos[0]))
                    || (pos[2] == 2 && (0..=1).contains(&pos[0])))
        };
        for (start, own, want) in [
            (
                [0, 100, 0],
                CableColor::Yellow,
                vec![[0, 100, 0], [1, 100, 0]],
            ),
            (
                [2, 100, 0],
                CableColor::Blue,
                vec![[2, 100, 0], [3, 100, 0]],
            ),
            (
                [0, 100, 1],
                CableColor::Green,
                vec![[0, 100, 1], [1, 100, 1]],
            ),
            ([2, 100, 1], CableColor::Red, vec![[2, 100, 1], [3, 100, 1]]),
            (
                [0, 100, 2],
                CableColor::Routing,
                vec![[0, 100, 2], [1, 100, 2]],
            ),
        ] {
            let walk = |pos: Pos| is_wire(pos) && same_network_colour(colour_at(pos), own);
            let mut owned = walk_network(start, MAX_NETWORK_VISITS, walk);
            owned.sort();
            assert_eq!(owned, want, "{own:?} walk from {start:?}");
        }
    }

    // Advancedcolours slice (0.2.11) — the advanced connector in the
    // other colours: upstream's uniform advanced recipes
    // (`advanced_connector_<colour>.json`: same-colour connector,
    // diamond, ender pearl, redstone) and its 5-tick floor.

    #[test]
    fn the_advanced_colours_craft_from_their_normal_connector() {
        for colour in ["red", "yellow", "green", "routing"] {
            let path = format!(
                "{}/data/xnet/recipe/advanced_connector_{colour}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let json = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("advanced_connector_{colour} recipe is carried: {e}"));
            for needle in [
                format!("\"xnet:connector_{colour}\""),
                "\"minecraft:diamond\"".to_string(),
                "\"#c:ender_pearls\"".to_string(),
                "\"minecraft:redstone\"".to_string(),
                format!("\"xnet:advanced_connector_{colour}\""),
                "\"Co\"".to_string(),
                "\"dr\"".to_string(),
            ] {
                assert!(
                    json.contains(&needle),
                    "advanced {colour} recipe names {needle}: {json}"
                );
            }
            let block_path = format!(
                "{}/data/xnet/horizon/block/advanced_connector_{colour}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let block = std::fs::read_to_string(&block_path)
                .unwrap_or_else(|e| panic!("advanced_connector_{colour} block is declared: {e}"));
            assert!(
                block.contains(&format!(
                    "\"block_item\": \"xnet:advanced_connector_{colour}\""
                )),
                "advanced {colour} block declares its item: {block}"
            );
        }
    }

    #[test]
    fn an_advanced_connector_of_any_colour_floors_at_five_ticks() {
        // `ADVANCED_SPEEDS` starts at 5 for every colour's advanced
        // connector; the normal connector of the same colour floors
        // at 10 (`Constants.SPEEDS`). The floor is the connector
        // kind's, never the colour's.
        for _colour in [
            CableColor::Red,
            CableColor::Yellow,
            CableColor::Green,
            CableColor::Routing,
        ] {
            assert_eq!(speed_floor(true), 5);
            assert_eq!(clamp_speed(5, true), 5);
            assert_eq!(clamp_speed(1, true), 5);
            assert_eq!(clamp_speed(5, false), 10);
        }
        assert_eq!(
            ADVANCED_CONNECTOR_CAPACITY_FE, 500_000,
            "every advanced colour carries the 500,000 FE buffer"
        );
    }

    // Routers slice (0.2.12) — a router publishes one colour onto a
    // routing network (`TileEntityRouter.addPublishedChannels` upstream,
    // reduced here from published names to the colour itself).

    #[test]
    fn a_router_publishes_a_colour_or_nothing() {
        assert_eq!(parse_published("blue"), Some(CableColor::Blue));
        assert_eq!(parse_published("red"), Some(CableColor::Red));
        assert_eq!(parse_published("yellow"), Some(CableColor::Yellow));
        assert_eq!(parse_published("green"), Some(CableColor::Green));
        assert_eq!(parse_published("routing"), Some(CableColor::Routing));
        assert_eq!(parse_published("none"), None);
        assert_eq!(parse_published("purple"), None);
        assert_eq!(parse_published(""), None);
    }

    #[test]
    fn only_a_routing_network_routes_to_the_published_colour() {
        assert!(routes_through(
            true,
            Some(CableColor::Blue),
            CableColor::Blue
        ));
        assert!(routes_through(
            true,
            Some(CableColor::Routing),
            CableColor::Routing
        ));
        assert!(!routes_through(
            true,
            Some(CableColor::Blue),
            CableColor::Red
        ));
        assert!(!routes_through(true, None, CableColor::Blue));
        assert!(!routes_through(
            false,
            Some(CableColor::Blue),
            CableColor::Blue
        ));
    }

    #[test]
    fn the_router_recipe_and_block_say_the_jars_shape() {
        let recipe = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data/xnet/recipe/router.json"
        ))
        .expect("the router recipe is carried");
        for needle in [
            "rftoolsbase:machine_frame",
            "minecraft:powered_rail",
            "minecraft:comparator",
            "\"ICI\"",
            "\"rFr\"",
            "\"ioi\"",
            "\"xnet:router\"",
        ] {
            assert!(
                recipe.contains(needle),
                "router recipe names {needle}: {recipe}"
            );
        }
        let block = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data/xnet/horizon/block/router.json"
        ))
        .expect("the router block is declared");
        assert!(
            block.contains("\"block_item\": \"xnet:router\""),
            "the router block declares its item: {block}"
        );
    }

    // Wireless slice (0.2.13) — antenna tiers and range: the stack
    // above a wireless router (`TileEntityWirelessRouter.getAntennaTier`)
    // and the both-ways range check (`inRange`).

    #[test]
    fn antenna_tiers_follow_the_stack_above_the_router() {
        // No base: invalid whatever sits higher.
        assert_eq!(antenna_range(false, true, true, true), -1);
        assert_eq!(antenna_range(false, false, false, false), -1);
        // Base + dish: infinite range.
        assert_eq!(antenna_range(true, true, false, false), i32::MAX);
        // Base + antenna + antenna: tier 2.
        assert_eq!(antenna_range(true, false, true, true), 500);
        // Base + one antenna: tier 1.
        assert_eq!(antenna_range(true, false, true, false), 100);
        // Base alone: invalid.
        assert_eq!(antenna_range(true, false, false, false), -1);
    }

    #[test]
    fn wireless_range_needs_both_antennas_in_reach() {
        assert!(wireless_in_range(i32::MAX, i32::MAX, i32::MAX));
        assert!(wireless_in_range(100, 500, 100 * 100));
        assert!(!wireless_in_range(100, 500, 100 * 100 + 1));
        assert!(!wireless_in_range(-1, 500, 0));
        assert!(!wireless_in_range(100, 0, 0));
        assert!(wireless_in_range(500, 500, 0));
    }

    // Wireless owner pairing (0.2.49) — the publication key (owner+name,
    // reduced to owner+colour) and the pull-side visibility.

    #[test]
    fn a_private_publication_is_keyed_by_its_owner_and_a_public_one_by_none() {
        assert_eq!(wireless_owner_key(false, "alice"), Some("alice"));
        assert_eq!(wireless_owner_key(true, "alice"), None);
        // No owner saved: upstream's null placer UUID, so the key is public.
        assert_eq!(wireless_owner_key(false, ""), None);
    }

    #[test]
    fn a_wireless_publication_is_visible_to_its_owner_or_when_public() {
        // A public key (no owner) reaches every router.
        assert!(wireless_visible(None, "bob"));
        assert!(wireless_visible(None, ""));
        // A private key reaches only the same owner.
        assert!(wireless_visible(Some("alice"), "alice"));
        assert!(!wireless_visible(Some("alice"), "bob"));
        assert!(!wireless_visible(Some("alice"), ""));
    }

    #[test]
    fn the_access_word_is_public_or_private() {
        assert_eq!(parse_access("public"), Some(true));
        assert_eq!(parse_access("private"), Some(false));
        assert_eq!(parse_access("alice"), None);
        assert_eq!(parse_access(""), None);
    }

    // Wireless FE buffer and per-tier publish cost (0.2.50) - upstream pays
    // `Config.wirelessRouterRfPerChannel[tier]` from the router's own
    // 100,000 FE buffer on every 10-tick publish cycle
    // (`TileEntityWirelessRouter.publishChannels`).

    #[test]
    fn a_wireless_router_pays_its_antenna_tiers_publish_cost() {
        // The jar's defaults (Config.java wireless1/2/InfRfPerChannel).
        assert_eq!(WIRELESS_PUBLISH_COST_TIER1_FE, 20);
        assert_eq!(WIRELESS_PUBLISH_COST_TIER2_FE, 50);
        assert_eq!(WIRELESS_PUBLISH_COST_INF_FE, 200);
        assert_eq!(
            wireless_publish_cost(100),
            Some(WIRELESS_PUBLISH_COST_TIER1_FE)
        );
        assert_eq!(
            wireless_publish_cost(500),
            Some(WIRELESS_PUBLISH_COST_TIER2_FE)
        );
        assert_eq!(
            wireless_publish_cost(i32::MAX),
            Some(WIRELESS_PUBLISH_COST_INF_FE)
        );
        // No valid antenna publishes nothing, so there is no cost to pay.
        assert_eq!(wireless_publish_cost(-1), None);
    }

    #[test]
    fn the_publish_cycle_is_ten_ticks() {
        assert_eq!(publish_cycle(0), 0);
        assert_eq!(publish_cycle(9), 0);
        assert_eq!(publish_cycle(10), 1);
        assert_eq!(publish_cycle(25), 2);
        // The same cycle pays once, whatever tick inside it asks.
        assert_eq!(publish_cycle(20), publish_cycle(29));
    }

    #[test]
    fn the_wireless_family_recipes_say_the_jars_shapes() {
        let recipe = |name: &str| {
            let path = format!(
                "{}/data/xnet/recipe/{name}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{name} recipe is carried: {e}"))
        };
        let router = recipe("wireless_router");
        for needle in [
            "\"oCo\"",
            "\"rFr\"",
            "\"oro\"",
            "rftoolsbase:machine_frame",
            "\"xnet:wireless_router\"",
        ] {
            assert!(
                router.contains(needle),
                "wireless_router names {needle}: {router}"
            );
        }
        let antenna = recipe("antenna");
        assert!(
            antenna.contains("minecraft:iron_bars"),
            "antenna bars: {antenna}"
        );
        let base = recipe("antenna_base");
        assert!(
            base.contains("minecraft:iron_block"),
            "antenna_base block: {base}"
        );
        let dish = recipe("antenna_dish");
        assert!(
            dish.contains("minecraft:iron_trapdoor"),
            "antenna_dish trapdoor: {dish}"
        );
    }

    // Facadesproxy slice (0.2.14) — the facade item recipes and the
    // redstone proxy level clamp (vanilla signal range).

    #[test]
    fn a_proxy_level_clamps_to_the_redstone_range() {
        assert_eq!(clamp_proxy_level(-3), 0);
        assert_eq!(clamp_proxy_level(0), 0);
        assert_eq!(clamp_proxy_level(7), 7);
        assert_eq!(clamp_proxy_level(15), 15);
        assert_eq!(clamp_proxy_level(16), 15);
        assert_eq!(clamp_proxy_level(99), 15);
    }

    #[test]
    fn the_facade_and_proxy_recipes_say_the_jars_shapes() {
        let recipe = |name: &str| {
            let path = format!(
                "{}/data/xnet/recipe/{name}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{name} recipe is carried: {e}"))
        };
        let facade = recipe("facade");
        for needle in [
            "\"#c:glass_blocks\"",
            "\"#minecraft:wool\"",
            "minecraft:paper",
            "\"count\": 16",
            "\"xnet:facade\"",
        ] {
            assert!(
                facade.contains(needle),
                "facade recipe names {needle}: {facade}"
            );
        }
        let proxy = recipe("redstone_proxy");
        for needle in [
            "rftoolsbase:machine_frame",
            "minecraft:redstone",
            "\"rrr\"",
            "\"rFr\"",
            "\"xnet:redstone_proxy\"",
        ] {
            assert!(
                proxy.contains(needle),
                "proxy recipe names {needle}: {proxy}"
            );
        }
        let upd = recipe("redstone_proxy_upd");
        for needle in [
            "xnet:redstone_proxy",
            "minecraft:redstone_torch",
            "xnet:redstone_proxy_upd",
        ] {
            assert!(
                upd.contains(needle),
                "proxy upd recipe names {needle}: {upd}"
            );
        }
    }

    // Screens slice (0.2.15) — the controller screen's pure rules: the
    // channel-kind cycle a slot click applies and the item each kind
    // shows in its slot (upstream's channel toggle buttons, reduced).

    #[test]
    fn a_screen_click_cycles_the_channel_kind() {
        assert_eq!(cycle_channel_kind(ChannelType::None), ChannelType::Item);
        assert_eq!(cycle_channel_kind(ChannelType::Item), ChannelType::Energy);
        assert_eq!(cycle_channel_kind(ChannelType::Energy), ChannelType::Fluid);
        assert_eq!(cycle_channel_kind(ChannelType::Fluid), ChannelType::Logic);
        assert_eq!(cycle_channel_kind(ChannelType::Logic), ChannelType::None);
    }

    #[test]
    fn each_channel_kind_shows_its_own_screen_item() {
        assert_eq!(channel_slot_item(ChannelType::None), None);
        assert_eq!(
            channel_slot_item(ChannelType::Item),
            Some("xnet:connector_blue")
        );
        assert_eq!(
            channel_slot_item(ChannelType::Energy),
            Some("minecraft:redstone")
        );
        assert_eq!(
            channel_slot_item(ChannelType::Fluid),
            Some("minecraft:water_bucket")
        );
        assert_eq!(
            channel_slot_item(ChannelType::Logic),
            Some("minecraft:comparator")
        );
    }

    #[test]
    fn screen_slots_are_the_eight_channels_only() {
        assert_eq!(screen_channel(0), Some(0));
        assert_eq!(screen_channel(7), Some(7));
        assert_eq!(screen_channel(8), None);
        assert_eq!(screen_channel(-1), None);
    }

    // Screentoggle slice (0.2.37) - the controller screen's channel switch:
    // the button a click carries decides between the kind cycle and the
    // channel's own on/off toggle (upstream's `GuiController` draws a type
    // button and a `TAG_ENABLED` toggle per channel; the reduced menu carries
    // both on the channel's one slot).

    #[test]
    fn a_left_click_cycles_a_right_click_toggles_and_a_middle_click_removes_the_channel() {
        assert_eq!(screen_click(0, 0), Some(ScreenClick::CycleKind));
        assert_eq!(screen_click(1, 0), Some(ScreenClick::ToggleEnabled));
        assert_eq!(screen_click(2, 3), Some(ScreenClick::Remove));
        assert_eq!(screen_click(2, 0), None, "a middle click is CLONE");
        assert_eq!(screen_click(-1, 0), None);
    }

    // Screenmode slice (0.2.38) - the controller screen's distribution-mode
    // switch: the shift click (ClickType QUICK_MOVE, mode 1, button 0) flips
    // the channel's PRIORITY/ROUNDROBIN mode (the jar's channel editor draws
    // it in the settings panel; the reduced menu carries it on the same slot).

    #[test]
    fn a_shift_click_toggles_the_channel_mode() {
        assert_eq!(screen_click(0, 1), Some(ScreenClick::ToggleMode));
        assert_eq!(
            screen_click(1, 1),
            Some(ScreenClick::Clipboard),
            "shift-right is the clipboard gesture, not a mode toggle"
        );
        assert_eq!(screen_click(0, 2), None, "a swap click changes nothing");
        assert_eq!(screen_click(0, 5), None, "a drag click changes nothing");
    }

    #[test]
    fn a_screen_mode_toggle_flips_the_mode_and_keeps_the_channel() {
        let entry = Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract),
        };
        let channel = Channel::new(ChannelType::Item)
            .with_entry(entry)
            .with_name("Intake");
        assert_eq!(channel.mode(), ChannelMode::Priority);
        let round = toggled_mode(&channel).expect("an item channel has a mode switch");
        // The mode is the only change: kind, name, entries and the switch stay,
        // as upstream's `setMode` writes its own field beside them.
        assert_eq!(round.mode(), ChannelMode::RoundRobin);
        assert_eq!(round.kind(), ChannelType::Item);
        assert_eq!(round.name(), "Intake");
        assert_eq!(round.entries().len(), 1);
        assert!(round.enabled());
        assert_eq!(
            toggled_mode(&round)
                .expect("a typed channel stays typed")
                .mode(),
            ChannelMode::Priority
        );
        // The editor draws the mode button only for a channel that exists.
        assert_eq!(toggled_mode(&Channel::new(ChannelType::None)), None);
    }

    #[test]
    fn a_screen_toggle_flips_the_switch_and_keeps_the_channel() {
        let entry = Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract),
        };
        let channel = Channel::new(ChannelType::Item)
            .with_entry(entry)
            .with_name("Intake");
        let off = toggled_channel(&channel).expect("an item channel has a switch");
        // The switch is the only change: kind, name and entries stay, as
        // upstream's `setEnabled` writes its own field beside them.
        assert!(!off.enabled());
        assert_eq!(off.kind(), ChannelType::Item);
        assert_eq!(off.name(), "Intake");
        assert_eq!(off.entries().len(), 1);
        let on = toggled_channel(&off).expect("a typed channel stays typed");
        assert!(on.enabled());
        // Upstream draws the editor's toggle only for a channel that exists
        // (`ChannelClientInfo != null`), so an unused channel has none.
        assert_eq!(toggled_channel(&Channel::new(ChannelType::None)), None);
    }

    // Screenremove slice (0.2.41) - the controller screen's channel remove
    // button: upstream's `GuiController` draws an "x" beside the channel
    // editor for a used channel (`refreshChannelEditor:364-368`), its event
    // sends `CMD_REMOVECHANNEL`, and `TileEntityController.removeChannel`
    // writes `ChannelInfo.EMPTY` back over the channel, dropping its
    // connectors. The reduced menu carries it on the channel's one slot as
    // the middle click (button 2; the creative pick-block sends CLONE, mode
    // 3, so that is the pair `screen_click` maps).

    #[test]
    fn a_screen_remove_returns_a_used_channel_to_none() {
        let entry = Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract),
        };
        let channel = Channel::new(ChannelType::Item)
            .with_entry(entry)
            .with_name("Intake");
        let removed = removed_channel(&channel).expect("a used channel has a remove button");
        assert_eq!(removed.kind(), ChannelType::None);
        assert!(
            removed.entries().is_empty(),
            "a removed channel keeps no entries"
        );
        assert_eq!(removed.name(), "");
        assert!(!removed.enabled());
        // Upstream draws the remove button only for a channel that exists.
        assert_eq!(removed_channel(&Channel::new(ChannelType::None)), None);
    }

    // Screenfilter slice (0.2.39) - the controller screen's filter ghost
    // slots: the reduced menu's second row carries one slot per channel, a
    // click with a carried stack writes that item on every item connector
    // side of the channel and a click without one (or a right click) empties
    // them (upstream's `ItemConnectorSettings.createGui` 18-slot ghost grid
    // per side, `FILTER_SIZE` at `:46`, reduced).

    #[test]
    fn filter_ghost_slots_follow_the_channel_row() {
        assert_eq!(screen_filter_slot(9), Some(0));
        assert_eq!(screen_filter_slot(16), Some(7));
        assert_eq!(
            screen_filter_slot(17),
            None,
            "the second row's last slot is unused"
        );
        assert_eq!(screen_filter_slot(8), None, "slot 8 is no filter slot");
        assert_eq!(
            screen_filter_slot(0),
            None,
            "the channel row is not the filter row"
        );
        assert_eq!(screen_filter_slot(-1), None);
    }

    #[test]
    fn a_filter_click_adds_the_carried_item_and_clears_without_one() {
        assert_eq!(filter_click(0, 0, true), Some(FilterClick::Add));
        assert_eq!(filter_click(0, 0, false), Some(FilterClick::Clear));
        assert_eq!(
            filter_click(1, 0, true),
            Some(FilterClick::Clear),
            "the right click clears even while carrying"
        );
        assert_eq!(
            filter_click(0, 1, true),
            None,
            "a shift click is not a filter edit"
        );
        assert_eq!(filter_click(2, 0, true), None, "the middle button is not");
    }

    #[test]
    fn a_channel_filter_slot_writes_every_entry_and_shows_the_first_item() {
        let channel = Channel::new(ChannelType::Item)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: ItemSettings::new(TransferMode::Extract),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            });
        assert_eq!(channel.filter_slot_item(), None);
        let filtered = channel.with_filtered(Some("minecraft:dirt"));
        assert_eq!(filtered.filter_slot_item(), Some("minecraft:dirt"));
        // Every item side of the channel got it: the one slot stands for the
        // per-side grid, so it writes them all.
        for (connector, side) in [([1, 100, 0], WEST), ([4, 100, 0], EAST)] {
            assert_eq!(
                filtered.entry(connector, side).map(ItemSettings::filters),
                Some(vec!["minecraft:dirt"])
            );
        }
        // The slot shows one item while the list keeps both.
        let both = filtered.with_filtered(Some("minecraft:stone"));
        assert_eq!(
            both.entry([1, 100, 0], WEST).map(ItemSettings::filters),
            Some(vec!["minecraft:dirt", "minecraft:stone"])
        );
        assert_eq!(both.filter_slot_item(), Some("minecraft:dirt"));
        // The clear empties every side.
        let cleared = both.with_filtered(None);
        assert_eq!(cleared.filter_slot_item(), None);
        assert_eq!(
            cleared.entry([4, 100, 0], EAST).map(ItemSettings::filters),
            Some(vec![])
        );
    }

    // The filter ghost slot's entry removal (0.2.44) - upstream's ghost slot
    // empties on a click without a carried stack: the entry leaves the filter
    // list and the settings drop their cached matcher
    // (`ItemConnectorSettings.update`), so `getMatcher` rebuilds
    // `ItemFilterCache` from what remains. The reduced slot carries that on the
    // shift-right click, the gesture the add/clear rule and the index cycle
    // leave free.

    #[test]
    fn a_shift_right_click_on_the_filter_slot_drops_the_shown_entry() {
        assert!(
            drop_click(1, 1),
            "the shift-right click drops the shown entry"
        );
        assert!(!drop_click(0, 0), "the left click edits the filter");
        assert!(!drop_click(0, 1), "the right click clears the filter");
        assert!(!drop_click(1, 0), "the shift-left click cycles the index");
        assert!(!drop_click(3, 2), "the middle click removes the channel");
    }

    #[test]
    fn dropping_the_shown_entry_leaves_the_rest_on_every_side() {
        let channel = Channel::new(ChannelType::Item)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: ItemSettings::new(TransferMode::Extract)
                    .with_filter("minecraft:stone")
                    .with_filter("minecraft:dirt"),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert).with_filter("minecraft:stone"),
            });
        assert_eq!(channel.filter_slot_item(), Some("minecraft:stone"));
        let once = channel.with_first_filter_dropped();
        // The shown entry goes from every side that holds it, the rest stays.
        assert_eq!(
            once.entry([1, 100, 0], WEST).map(ItemSettings::filters),
            Some(vec!["minecraft:dirt"])
        );
        assert_eq!(
            once.entry([4, 100, 0], EAST).map(ItemSettings::filters),
            Some(vec![])
        );
        assert_eq!(
            once.filter_slot_item(),
            Some("minecraft:dirt"),
            "the slot shows the next entry"
        );
        let twice = once.with_first_filter_dropped();
        assert_eq!(twice.filter_slot_item(), None);
        assert_eq!(
            twice.entry([1, 100, 0], WEST).map(ItemSettings::filters),
            Some(vec![])
        );
        // An empty slot has nothing to drop, and a channel with no item sides
        // has no slot at all.
        assert_eq!(twice.with_first_filter_dropped().filter_slot_item(), None);
        let energy = Channel::new(ChannelType::Energy);
        assert_eq!(
            energy.with_first_filter_dropped().kind(),
            ChannelType::Energy
        );
    }

    // Screenblacklist slice (0.2.45) - the filter's blacklist toggle from the
    // controller screen: upstream's item connector editor draws the
    // `TAG_BLACKLIST` toggle beside its filter grid
    // (`ItemConnectorSettings.createGui:199-203`) and `update:325,332` stores
    // the boolean and drops the cached matcher, so `getMatcher` rebuilds an
    // `ItemFilterCache` whose `match` answers `match != blacklistMode`. The
    // reduced menu carries it on the middle click of the channel's filter
    // ghost slot, forwarded to every item side's toggle.

    #[test]
    fn a_middle_click_on_the_filter_slot_flips_the_blacklist() {
        assert!(
            blacklist_click(2, 3),
            "the middle click flips the blacklist (CLONE)"
        );
        assert!(!blacklist_click(0, 0), "the left click edits the filter");
        assert!(!blacklist_click(1, 0), "the right click clears the filter");
        assert!(!blacklist_click(0, 1), "the shift click cycles the index");
        assert!(!blacklist_click(1, 1), "the shift-right drops the entry");
        assert!(
            !blacklist_click(2, 0),
            "a middle press without infinite materials is not CLONE"
        );
    }

    #[test]
    fn toggling_the_blacklist_inverts_every_item_sides_filter() {
        let channel = Channel::new(ChannelType::Item)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: ItemSettings::new(TransferMode::Extract).with_filter("minecraft:stone"),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            });
        let stone = FilterStack::of("minecraft:stone");
        let dirt = FilterStack::of("minecraft:dirt");
        // The whitelist takes only what it names.
        let west = channel.entry([1, 100, 0], WEST).expect("west is on it");
        assert!(west.matches(&stone, &[]));
        assert!(!west.matches(&dirt, &[]));
        // One click flips every item side's toggle, as the one slot forwards
        // to each per-side widget.
        let flipped = channel.with_toggled_blacklist();
        let west = flipped.entry([1, 100, 0], WEST).expect("west is on it");
        assert!(west.blacklist(), "the west side is a blacklist now");
        assert!(!west.matches(&stone, &[]), "a blacklist excludes its entry");
        assert!(west.matches(&dirt, &[]), "and accepts everything else");
        let east = flipped.entry([4, 100, 0], EAST).expect("east is on it");
        assert!(east.blacklist());
        assert!(
            east.matches(&stone, &[]),
            "an empty list accepts everything whatever the toggle (getMatcher)"
        );
        // The save keeps the flipped mode (the `b` field), so a reload is a
        // blacklist too, and a second click restores the whitelist.
        let restored = Channel::load(ChannelType::Item, &flipped.save());
        assert!(
            restored
                .entry([1, 100, 0], WEST)
                .expect("west survives the save")
                .blacklist()
        );
        let back = flipped.with_toggled_blacklist();
        let west = back.entry([1, 100, 0], WEST).expect("west is on it");
        assert!(!west.blacklist());
        assert!(west.matches(&stone, &[]));
        // A channel with no item sides has no toggle to click.
        let energy = Channel::new(ChannelType::Energy);
        assert_eq!(energy.clone().with_toggled_blacklist(), energy);
    }

    // Connectorfilter slice (0.2.46) - the connector screen's per-side filter
    // ghost slot: upstream's per-side item editor is opened from the
    // controller's channel editor (`GuiController.refreshConnectorEditor` ->
    // `ItemConnectorSettings.createGui`), which draws an 18-slot ghost filter
    // grid for one connector side, and `update:330-331` writes each slot back
    // with `matcher = null` (:332) so `getMatcher` rebuilds from what remains.
    // The reduced connector menu carries it as a second row, one slot per
    // side, writing only that side's entry.

    #[test]
    fn the_connector_filter_row_is_the_menus_second_row() {
        assert_eq!(CONNECTOR_MENU_ROWS, 2, "the connector menu grows one row");
        assert_eq!(CONNECTOR_FILTER_SLOT_START, 9, "the second row starts at 9");
        assert_eq!(screen_connector_filter_slot(9), Some(DOWN));
        assert_eq!(
            screen_connector_filter_slot(13),
            Some(WEST),
            "west is the second row's fifth slot"
        );
        assert_eq!(screen_connector_filter_slot(14), Some(EAST));
        assert_eq!(
            screen_connector_filter_slot(8),
            None,
            "the first row's last slot is not a filter slot"
        );
        assert_eq!(
            screen_connector_filter_slot(15),
            None,
            "the second row carries six filter slots"
        );
        assert_eq!(screen_connector_filter_slot(-1), None);
        assert_eq!(
            screen_side(13),
            None,
            "a filter slot is never read as a side toggle"
        );
        assert!(
            CONNECTOR_FILTER_SLOT_START + FACE_COUNT <= usize::from(CONNECTOR_MENU_ROWS) * 9,
            "the filter row must fit the menu"
        );
    }

    #[test]
    fn a_connector_side_filter_slot_writes_only_that_side() {
        let channel = Channel::new(ChannelType::Item)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: ItemSettings::new(TransferMode::Extract),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            });
        let dirt = Some("minecraft:dirt");
        let written = channel.clone().with_side_filtered([1, 100, 0], WEST, dirt);
        assert_eq!(
            written.entry([1, 100, 0], WEST).map(ItemSettings::filters),
            Some(vec!["minecraft:dirt"])
        );
        assert_eq!(
            written.entry([4, 100, 0], EAST).map(ItemSettings::filters),
            Some(vec![]),
            "the other side keeps its own list"
        );
        // A second write on the same side adds to that side's list only.
        let stone = Some("minecraft:stone");
        let both = written.clone().with_side_filtered([1, 100, 0], WEST, stone);
        assert_eq!(
            both.entry([1, 100, 0], WEST).map(ItemSettings::filters),
            Some(vec!["minecraft:dirt", "minecraft:stone"])
        );
        assert_eq!(
            both.entry([4, 100, 0], EAST).map(ItemSettings::filters),
            Some(vec![])
        );
        // A clear empties that side (the right click).
        let cleared = both.with_side_filtered([1, 100, 0], WEST, None);
        assert_eq!(
            cleared.entry([1, 100, 0], WEST).map(ItemSettings::filters),
            Some(vec![])
        );
        // A side not on the channel is unchanged.
        let unchanged = channel.clone().with_side_filtered([2, 100, 0], NORTH, dirt);
        assert_eq!(unchanged, channel);
    }

    // Connectormode slice (0.2.47) - the connector screen's per-side transfer
    // mode switch: upstream's per-side editor draws the `TAG_MODE` choice
    // (`ItemConnectorSettings.createGui:181`, INS/EXT) and `update:314`
    // stores the clicked value, so one click flips that side's mode.

    #[test]
    fn a_shift_click_on_a_connector_side_switches_its_mode() {
        assert!(
            side_mode_click(0, 1),
            "the shift-left click flips the side's mode"
        );
        assert!(!side_mode_click(0, 0), "the plain click toggles the arm");
        assert!(
            !side_mode_click(1, 1),
            "the shift-right click is not the mode switch"
        );
        assert!(!side_mode_click(2, 3), "the middle click is not one either");
        assert_eq!(TransferMode::Extract.flipped(), TransferMode::Insert);
        assert_eq!(TransferMode::Insert.flipped(), TransferMode::Extract);
        assert_eq!(
            TransferMode::Extract.flipped().flipped(),
            TransferMode::Extract,
            "two clicks restore the mode"
        );
    }

    #[test]
    fn switching_a_side_mode_leaves_the_other_sides() {
        let channel = Channel::new(ChannelType::Item)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: ItemSettings::new(TransferMode::Extract),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            });
        let flipped = channel.clone().with_side_mode_flipped([1, 100, 0], WEST);
        assert_eq!(
            flipped.entry([1, 100, 0], WEST).map(ItemSettings::mode),
            Some(TransferMode::Insert),
            "the clicked side flips to insert"
        );
        assert_eq!(
            flipped.entry([4, 100, 0], EAST).map(ItemSettings::mode),
            Some(TransferMode::Insert),
            "the other side keeps its own mode"
        );
        // The save keeps the flipped mode, so a reload reads it back, and a
        // second click restores the extract.
        let restored = Channel::load(ChannelType::Item, &flipped.save());
        assert_eq!(
            restored.entry([1, 100, 0], WEST).map(ItemSettings::mode),
            Some(TransferMode::Insert)
        );
        let back = flipped.with_side_mode_flipped([1, 100, 0], WEST);
        assert_eq!(
            back.entry([1, 100, 0], WEST).map(ItemSettings::mode),
            Some(TransferMode::Extract)
        );
        // A side not on the channel is unchanged.
        assert_eq!(
            channel.clone().with_side_mode_flipped([2, 100, 0], NORTH),
            channel
        );
    }

    // Connectorpriority slice (0.2.48) - the connector screen's per-side
    // priority widget: upstream's per-side editor draws `TAG_PRIORITY` as an
    // integer field (`ItemConnectorSettings.createGui:191`) and `update:326`
    // stores it; the channel's inserters are re-sorted by priority on every
    // operation (`ItemChannelSettings.updateCache:480`), so the click changes
    // the destination order at once.

    #[test]
    fn a_shift_right_click_on_a_connector_side_cycles_its_priority() {
        assert!(
            side_priority_click(1, 1),
            "the shift-right click cycles the priority"
        );
        assert!(
            !side_priority_click(1, 0),
            "the shift-left click is the mode switch"
        );
        assert!(
            !side_priority_click(0, 1),
            "the plain right click is not the priority cycle"
        );
        assert!(
            !side_priority_click(0, 0),
            "the plain click toggles the arm"
        );
        assert!(
            !side_priority_click(2, 3),
            "the middle click is not one either"
        );
    }

    #[test]
    fn cycling_a_side_priority_leaves_the_other_sides() {
        let channel = Channel::new(ChannelType::Item)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: ItemSettings::new(TransferMode::Extract),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            });
        let mut cycled = channel.clone();
        let mut seen = Vec::new();
        for _ in 0..10 {
            cycled = cycled.with_side_priority_cycled([4, 100, 0], EAST);
            let east = cycled.entry([4, 100, 0], EAST).expect("east stays");
            seen.push(east.priority());
        }
        assert_eq!(
            seen,
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 0],
            "the widget cycles 0..9 and wraps"
        );
        let west = cycled.entry([1, 100, 0], WEST).expect("west stays");
        assert_eq!(west.priority(), 0, "the other side keeps its priority");
        // The save keeps the cycled value, so a reload reads it back.
        let saved = cycled.with_side_priority_cycled([4, 100, 0], EAST);
        let reloaded = Channel::load(ChannelType::Item, &saved.save());
        let east = reloaded.entry([4, 100, 0], EAST).expect("east reloads");
        assert_eq!(east.priority(), 1);
        // A saved value outside the widget's range restarts the cycle at 0.
        let odd = channel
            .clone()
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert).with_priority(12),
            })
            .with_side_priority_cycled([4, 100, 0], EAST);
        let odd_east = odd.entry([4, 100, 0], EAST).expect("east stays");
        assert_eq!(
            odd_east.priority(),
            0,
            "an out-of-range priority restarts at 0"
        );
        // A side not on the channel is unchanged.
        assert_eq!(
            channel
                .clone()
                .with_side_priority_cycled([2, 100, 0], NORTH),
            channel
        );
    }

    #[test]
    fn the_held_item_is_the_selected_hotbar_stack() {
        let slots = [
            (0u32, "minecraft:dirt".to_string()),
            (3, "minecraft:stone".to_string()),
        ];
        assert_eq!(held_item(&slots, 0), Some("minecraft:dirt"));
        assert_eq!(held_item(&slots, 3), Some("minecraft:stone"));
        assert_eq!(held_item(&slots, 1), None, "an empty slot holds nothing");
    }

    // Screenindex slice (0.2.42) - the controller screen's four indexed
    // filter ghost slots: upstream's `FILTER_SLOTS` filter-module slots
    // (`TileEntityController.CONTAINER_FACTORY` boxes four
    // `FilterModuleItem`s at 17,5 and `getIndexedFilter` answers an entry's
    // `filterIndex` from their caches), reduced to ghost slots on the menu's
    // third row - eight channels, eight filter slots and four indexed ones
    // no longer fit two rows of nine.

    #[test]
    fn the_indexed_filter_row_is_the_menus_third_row() {
        assert_eq!(MENU_ROWS, 3);
        assert_eq!(INDEX_SLOT_START, 18, "the third row starts at 2 x 9");
        assert_eq!(screen_index_slot(18), Some(0));
        assert_eq!(screen_index_slot(21), Some(3));
        assert_eq!(
            screen_index_slot(17),
            None,
            "the second row's last slot is unused"
        );
        assert_eq!(
            screen_index_slot(22),
            None,
            "the third row carries four indexed slots"
        );
        assert_eq!(
            screen_index_slot(9),
            None,
            "the filter row is not the indexed row"
        );
        assert_eq!(screen_index_slot(-1), None);
        assert!(
            INDEX_SLOT_START + INDEXED_FILTER_SLOTS <= usize::from(MENU_ROWS) * 9,
            "the indexed row must fit the menu"
        );
    }

    #[test]
    fn an_indexed_filter_slot_takes_the_clicked_item_and_clears() {
        // The channel filter slot's click rule, applied to the controller's
        // indexed filter: the item is added once, a clear empties the slot.
        let filled = indexed_filter_after(Vec::new(), FilterClick::Add, Some("minecraft:stone"));
        assert_eq!(filled, vec!["minecraft:stone".to_string()]);
        let again = indexed_filter_after(filled.clone(), FilterClick::Add, Some("minecraft:stone"));
        assert_eq!(again, filled, "the same item is added once");
        let both = indexed_filter_after(again, FilterClick::Add, Some("minecraft:dirt"));
        assert_eq!(
            both,
            vec!["minecraft:stone".to_string(), "minecraft:dirt".to_string()]
        );
        // A right click (or a click without an item) empties the slot.
        let cleared = indexed_filter_after(both.clone(), FilterClick::Clear, None);
        assert!(cleared.is_empty());
        let cleared = indexed_filter_after(both, FilterClick::Clear, Some("minecraft:dirt"));
        assert!(cleared.is_empty());
        // Adding nothing changes nothing.
        assert_eq!(
            indexed_filter_after(vec!["minecraft:stone".to_string()], FilterClick::Add, None),
            vec!["minecraft:stone".to_string()]
        );
    }

    // Screenpaste slice (0.2.40) - the controller screen's channel copy/paste:
    // upstream's channel editor draws a copy button on a used channel and a
    // paste button on an unused one (`GuiController.refreshChannelEditor`), and
    // the paste writes the saved channel over the clicked one
    // (`TileEntityController.pasteChannel`). The reduced menu carries both on
    // the channel's one slot as the shift-right click.

    #[test]
    fn a_used_channel_copies_and_an_unused_one_pastes() {
        // The copy button is in a used channel's editor, whatever is saved.
        assert_eq!(
            clipboard_action(ChannelType::Item, false),
            Some(ClipboardAction::Copy)
        );
        assert_eq!(
            clipboard_action(ChannelType::Logic, true),
            Some(ClipboardAction::Copy),
            "a used channel copies, overwriting the clip"
        );
        // The paste button is in an unused channel's editor, and only when
        // something was copied.
        assert_eq!(
            clipboard_action(ChannelType::None, true),
            Some(ClipboardAction::Paste)
        );
        assert_eq!(
            clipboard_action(ChannelType::None, false),
            None,
            "nothing saved, nothing to paste"
        );
    }

    #[test]
    fn a_paste_writes_the_saved_channel_and_starts_it_disabled() {
        let saved = Channel::new(ChannelType::Item)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: ItemSettings::new(TransferMode::Extract),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert),
            })
            .with_name("Intake")
            .with_mode(ChannelMode::RoundRobin);
        let pasted = pasted_channel(&saved);
        // The whole settings object travels: kind, name, mode and the entries.
        assert_eq!(pasted.kind(), ChannelType::Item);
        assert_eq!(pasted.name(), "Intake");
        assert_eq!(pasted.mode(), ChannelMode::RoundRobin);
        assert_eq!(
            pasted.entries().iter().map(Entry::key).collect::<Vec<_>>(),
            vec![([1, 100, 0], WEST), ([4, 100, 0], EAST)]
        );
        // Upstream's pasteChannel starts the pasted channel switched off
        // (`chan.setEnabled(false)` after it reads the clip's settings).
        assert!(!pasted.enabled());
        assert!(saved.enabled(), "the saved channel itself is untouched");
    }

    // Screenentryindex slice (0.2.43) - the item entry's indexed-filter
    // selection from the controller screen: upstream's item connector editor
    // draws the `filterIndex` Off/1/2/3/4 choice beside its filter grid
    // (`ItemConnectorSettings.createGui:204-205`, a McJtyLib `ChoiceLabel`
    // that advances one choice per click and wraps) and stores the chosen
    // string as an int (`update:319-320`, `safeIntOrValue(idx, -1)`). The
    // reduced menu carries it on the shift click of the channel's filter
    // ghost slot, forwarded to every item side's widget.

    #[test]
    fn a_shift_click_on_the_filter_slot_cycles_the_index_off_1_2_3_4() {
        assert!(index_click(0, 1), "the shift click cycles the index");
        assert!(!index_click(0, 0), "the left click edits the filter");
        assert!(!index_click(1, 0), "the right click clears the filter");
        assert!(!index_click(1, 1), "the shift-right copies the channel");
        assert!(!index_click(0, 5), "a drag click changes nothing");
        // Upstream's choice list is Off, 1, 2, 3, 4 and the label wraps.
        assert_eq!(next_filter_index(-1), 1);
        assert_eq!(next_filter_index(1), 2);
        assert_eq!(next_filter_index(2), 3);
        assert_eq!(next_filter_index(3), 4);
        assert_eq!(next_filter_index(4), -1, "4 wraps back to Off");
        // A saved value outside the list (the command stores any int) finds
        // no choice, so the label's next step is the first one, Off.
        assert_eq!(next_filter_index(0), -1);
        assert_eq!(next_filter_index(5), -1);
    }

    #[test]
    fn an_index_click_advances_every_channel_entry_on_its_own_cycle() {
        let channel = Channel::new(ChannelType::Item)
            .with_entry(Entry {
                connector: [1, 100, 0],
                side: WEST,
                settings: ItemSettings::new(TransferMode::Extract),
            })
            .with_entry(Entry {
                connector: [4, 100, 0],
                side: EAST,
                settings: ItemSettings::new(TransferMode::Insert).with_filter_index(2),
            });
        let once = channel.with_cycled_filter_index();
        let west = once.entry([1, 100, 0], WEST).expect("west is on it");
        assert_eq!(west.filter_index(), 1);
        // Each side's widget advances its own choice: a side at 2 goes to 3
        // while the other goes from Off to 1 - the click is forwarded, not
        // copied, so per-side differences stay.
        let east = once.entry([4, 100, 0], EAST).expect("east is on it");
        assert_eq!(east.filter_index(), 3);
        let twice = once.with_cycled_filter_index();
        let west = twice.entry([1, 100, 0], WEST).expect("west is on it");
        assert_eq!(west.filter_index(), 2);
        let east = twice.entry([4, 100, 0], EAST).expect("east is on it");
        assert_eq!(east.filter_index(), 4);
        // A channel with no item sides has no widget to click.
        let energy = Channel::new(ChannelType::Energy);
        assert_eq!(energy.clone().with_cycled_filter_index(), energy);
    }

    // Connectorscreen slice (0.2.16) — the connector screen's pure
    // rules: upstream's six direction toggles (`GuiConnector`), here
    // the arm state each slot shows and applies.

    #[test]
    fn a_connector_screen_click_toggles_the_side() {
        assert!(!toggle_side(true));
        assert!(toggle_side(false));
    }

    #[test]
    fn each_side_shows_its_enabled_state_as_an_item() {
        assert_eq!(side_slot_item(true), "minecraft:lime_dye");
        assert_eq!(side_slot_item(false), "minecraft:gray_dye");
    }

    #[test]
    fn connector_screen_slots_are_the_six_faces_only() {
        assert_eq!(screen_side(0), Some(0));
        assert_eq!(screen_side(5), Some(5));
        assert_eq!(screen_side(6), None);
        assert_eq!(screen_side(-1), None);
        assert_eq!(FACE_NAMES[screen_side(0).unwrap()], "down");
        assert_eq!(FACE_NAMES[screen_side(4).unwrap()], "west");
    }

    // Namefield slice (0.2.17) — the connector name's pure rules:
    // upstream's `GuiConnector` text field writes `ConnectorData.name`
    // through a server command; here the command stands in for the field
    // (the pin's server-built menu carries clicks only).

    #[test]
    fn the_name_argument_sets_or_clears_the_name() {
        assert_eq!(
            parse_name("Main Intake"),
            Some(NameEdit::Set("Main Intake".to_string()))
        );
        assert_eq!(parse_name("-"), Some(NameEdit::Clear));
        assert_eq!(parse_name(""), None, "an empty name is refused");
    }

    #[test]
    fn a_connectors_name_reads_back_or_none() {
        assert_eq!(name_line(Some("Main Intake")), "name Main Intake");
        assert_eq!(name_line(Some("")), "name none");
        assert_eq!(name_line(None), "name none");
    }

    // Logicfilter slice (0.2.25) - the logic channel's sixteen colour bits and
    // its non-DIRECT boolean filters: `Color` is the bit set
    // (`LogicChannelSettings.java:104-111`: a true sensor ORs
    // `1 << sensor.getOutputColor().ordinal()`), each output reads the two bits
    // its input channels name (`:126-129`), and `LogicFilter` combines them
    // (`RSOutput.java:25-28`, `LogicOperations.java:8-17,75-102`).

    #[test]
    fn the_logic_channel_carries_sixteen_colour_bits() {
        // Upstream's `Color` order (`rftoolsbase .../channels/Color.java`):
        // OFF, WHITE, RED, ... DARK_PURPLE - the ordinal is the bit index.
        let colours = [
            LogicColour::Off,
            LogicColour::White,
            LogicColour::Red,
            LogicColour::Green,
            LogicColour::Blue,
            LogicColour::Yellow,
            LogicColour::Cyan,
            LogicColour::Purple,
            LogicColour::Orange,
            LogicColour::Gray,
            LogicColour::DarkRed,
            LogicColour::DarkGreen,
            LogicColour::DarkBlue,
            LogicColour::DarkYellow,
            LogicColour::DarkCyan,
            LogicColour::DarkPurple,
        ];
        let mut seen = 0u16;
        for colour in colours {
            assert_eq!(LogicColour::named(colour.name()), Some(colour));
            assert_eq!(seen & colour.bit(), 0, "{} shares a bit", colour.name());
            seen |= colour.bit();
        }
        assert_eq!(seen, u16::MAX, "sixteen colours are sixteen bits");
        assert_eq!(LogicColour::named("dark_red"), Some(LogicColour::DarkRed));
        assert_eq!(LogicColour::named("warp"), None);
        assert_eq!(
            LogicColour::default(),
            LogicColour::Off,
            "the jar's fresh sensor colour is OFF (RSSensor.java:43)"
        );
        assert_eq!(LogicColour::Off.bit(), 1);
        assert_eq!(LogicColour::Red.bit(), 1 << 2);
        assert_eq!(LogicColour::DarkPurple.bit(), 1 << 15);

        // A true red sensor and a true OFF one set their bits; a sensor whose
        // threshold does not match sets none, whatever its colour.
        let sensor = |colour: LogicColour, amount: i32| LogicEntry {
            connector: [1, 100, 0],
            side: WEST,
            settings: LogicSettings::new_sensor()
                .with_output_colour(colour)
                .with_amount(amount),
        };
        let entries = [
            sensor(LogicColour::Red, 0),
            sensor(LogicColour::Blue, 20),
            sensor(LogicColour::Off, 0),
            LogicEntry {
                connector: [4, 100, 0],
                side: EAST,
                settings: LogicSettings::new_output(),
            },
        ];
        let mask = channel_logic_colors(entries.iter(), |_| 15);
        assert_eq!(mask, LogicColour::Red.bit() | LogicColour::Off.bit());
        assert_eq!(mask & LogicColour::Blue.bit(), 0);
        // No true sensor is an empty mask, not a false bit.
        let quiet = [sensor(LogicColour::Red, 20)];
        assert_eq!(channel_logic_colors(quiet.iter(), |_| 15), 0);
    }

    #[test]
    fn a_non_direct_output_filter_combines_its_two_channel_bits() {
        // `LogicOperations.applyFilter` (`:8-17`) over
        // `processImpulseMode`'s boolean set (`:75-102`, impulse off): the
        // stateless filters are a pure function of the two input bits.
        let red = LogicColour::Red.bit(); // a true red sensor, nothing else
        let output = |filter: LogicFilter| {
            LogicSettings::new_output()
                .with_redstone_out(7)
                .with_logic_filter(filter)
                .with_input1(LogicColour::Red)
                .with_input2(LogicColour::Blue)
        };
        // A fresh state per call: the stateless filters are a pure function
        // of the two input bits.
        let level = |filter: LogicFilter, colors: u16| {
            output(filter).output_level(&mut LogicOutputState::default(), colors)
        };
        assert_eq!(level(LogicFilter::Direct, red), 7);
        assert_eq!(
            level(LogicFilter::Inverted, red),
            0,
            "red is set, so inverted is false"
        );
        assert_eq!(level(LogicFilter::Or, red), 7);
        assert_eq!(level(LogicFilter::And, red), 0, "blue is not set");
        assert_eq!(level(LogicFilter::Nor, red), 0);
        assert_eq!(level(LogicFilter::Nand, red), 7);
        assert_eq!(level(LogicFilter::Xor, red), 7);
        assert_eq!(level(LogicFilter::Xnor, red), 0);
        // With both bits set the two-input answers change together.
        let both = red | LogicColour::Blue.bit();
        assert_eq!(level(LogicFilter::And, both), 7);
        assert_eq!(level(LogicFilter::Xor, both), 0);
        assert_eq!(level(LogicFilter::Nor, both), 0);
        assert_eq!(level(LogicFilter::Xnor, both), 7);
        // Every filter round-trips its name; only the two-input ones show a
        // second channel.
        for filter in [
            LogicFilter::Direct,
            LogicFilter::Inverted,
            LogicFilter::Or,
            LogicFilter::And,
            LogicFilter::Nor,
            LogicFilter::Nand,
            LogicFilter::Xor,
            LogicFilter::Xnor,
            LogicFilter::Latch,
            LogicFilter::Counter,
            LogicFilter::Timer,
            LogicFilter::Static,
        ] {
            assert_eq!(LogicFilter::named(filter.name()), Some(filter));
        }
        assert_eq!(LogicFilter::named("warp"), None);
        assert!(!LogicFilter::Direct.two_input());
        assert!(LogicFilter::And.two_input());
        assert!(LogicFilter::Xnor.two_input());
        // The stateful filters are carried now (0.2.26): a first set input
        // flips the latch on; its hold and the other state machines are
        // covered by the logicstate tests.
        assert_eq!(level(LogicFilter::Latch, both), 7);
        // A sensor emits nothing even with a filter set.
        assert_eq!(
            LogicSettings::new_sensor()
                .with_logic_filter(LogicFilter::Inverted)
                .output_level(&mut LogicOutputState::default(), red),
            0
        );
    }

    #[test]
    fn the_logic_filter_settings_round_trip_and_old_saves_still_load() {
        let channel = Channel::new(ChannelType::Logic)
            .with_logic_entry(LogicEntry {
                connector: [20, 100, 16],
                side: WEST,
                settings: LogicSettings::new_sensor().with_output_colour(LogicColour::DarkCyan),
            })
            .with_logic_entry(LogicEntry {
                connector: [23, 100, 16],
                side: EAST,
                settings: LogicSettings::new_output()
                    .with_redstone_out(9)
                    .with_logic_filter(LogicFilter::Xor)
                    .with_input1(LogicColour::Red)
                    .with_input2(LogicColour::White),
            });
        let loaded = Channel::load(ChannelType::Logic, &channel.save());
        assert_eq!(loaded, channel);
        assert_eq!(
            loaded
                .logic_entry([20, 100, 16], WEST)
                .map(|s| s.output_colour()),
            Some(LogicColour::DarkCyan)
        );
        let output = loaded
            .logic_entry([23, 100, 16], EAST)
            .expect("the output loads");
        assert_eq!(output.logic_filter(), LogicFilter::Xor);
        assert_eq!(output.input1(), LogicColour::Red);
        assert_eq!(output.input2(), LogicColour::White);
        // A 0.2.24 save has six fields: it loads with the jar's defaults
        // (colour OFF, filter DIRECT, both inputs OFF).
        let old = Channel::load(
            ChannelType::Logic,
            "20,100,16,west,sensor,gt,500,7,energy,-",
        );
        let old_sensor = old
            .logic_entry([20, 100, 16], WEST)
            .expect("the 0.2.24 entry loads");
        assert_eq!(old_sensor.output_colour(), LogicColour::Off);
        assert_eq!(old_sensor.logic_filter(), LogicFilter::Direct);
        assert_eq!(old_sensor.input1(), LogicColour::Off);
        assert_eq!(old_sensor.input2(), LogicColour::Off);
        // An unknown colour or filter word drops the entry as damaged.
        assert!(
            Channel::load(
                ChannelType::Logic,
                "20,100,16,west,sensor,gt,500,7,energy,-,warp,direct,off,off"
            )
            .is_empty()
        );
        assert!(
            Channel::load(
                ChannelType::Logic,
                "20,100,16,west,sensor,gt,500,7,energy,-,red,nonsense,off,off"
            )
            .is_empty()
        );
    }

    // Logicstate slice (0.2.26) - the stateful filters (LATCH/COUNTER/TIMER)
    // and the impulse modifier (`LogicOperations.java:41-73,75-102`,
    // `RSOutput.java:30-41`, `:195-207`).

    #[test]
    fn a_latch_toggles_on_rising_edges_and_holds_its_answer() {
        // `toggleLatch` (`LogicOperations.java:41-49`): the flip state moves
        // only when the input changes to true, and is answered every tick.
        let output = LogicSettings::new_output()
            .with_redstone_out(7)
            .with_logic_filter(LogicFilter::Latch)
            .with_input1(LogicColour::Red);
        let red = LogicColour::Red.bit();
        let mut state = LogicOutputState::default();
        assert_eq!(output.output_level(&mut state, 0), 0, "no edge, no flip");
        assert_eq!(
            output.output_level(&mut state, red),
            7,
            "the first rising edge flips it on"
        );
        assert_eq!(
            output.output_level(&mut state, red),
            7,
            "a held input does not flip again"
        );
        assert_eq!(
            output.output_level(&mut state, 0),
            7,
            "the falling edge holds the state"
        );
        assert_eq!(output.output_level(&mut state, 0), 7);
        assert_eq!(
            output.output_level(&mut state, red),
            0,
            "the second rising edge flips it off"
        );
        assert_eq!(output.output_level(&mut state, 0), 0);
        assert_eq!(output.output_level(&mut state, red), 7);
    }

    #[test]
    fn a_counter_pulses_every_holder_rising_edges() {
        // `counting` (`LogicOperations.java:51-63`): a rising edge advances
        // the count, and the holder'th edge answers true once and restarts.
        let counter = |holder: i32| {
            LogicSettings::new_output()
                .with_redstone_out(7)
                .with_logic_filter(LogicFilter::Counter)
                .with_input1(LogicColour::Red)
                .with_counting_holder(holder)
        };
        let red = LogicColour::Red.bit();
        let mut state = LogicOutputState::default();
        let output = counter(2);
        assert_eq!(
            output.output_level(&mut state, 0),
            7,
            "a holder change restarts the count at the holder, so it pulses once"
        );
        assert_eq!(
            output.output_level(&mut state, 0),
            0,
            "no second pulse without an edge"
        );
        assert_eq!(output.output_level(&mut state, red), 0, "edge 1 of 2");
        assert_eq!(output.output_level(&mut state, 0), 0);
        assert_eq!(
            output.output_level(&mut state, red),
            7,
            "edge 2 of 2 pulses"
        );
        assert_eq!(
            output.output_level(&mut state, red),
            0,
            "the pulse is one tick"
        );
        assert_eq!(output.output_level(&mut state, 0), 0);
        assert_eq!(output.output_level(&mut state, red), 0, "edge 3 of 2");
        assert_eq!(output.output_level(&mut state, 0), 0);
        assert_eq!(
            output.output_level(&mut state, red),
            7,
            "edge 4 of 2 pulses"
        );
        // Holder 1 pulses on every rising edge.
        let mut every = LogicOutputState::default();
        assert_eq!(counter(1).output_level(&mut every, red), 7);
        assert_eq!(counter(1).output_level(&mut every, red), 0);
        assert_eq!(counter(1).output_level(&mut every, 0), 0);
        assert_eq!(counter(1).output_level(&mut every, red), 7);
        // The holder is what the count restarts at: after a pulse, changing it
        // pulses again at once, keeping it does not (`RSOutput.java:149-152`).
        let mut changed = LogicOutputState::default();
        assert_eq!(counter(5).output_level(&mut changed, 0), 7);
        assert_eq!(counter(5).output_level(&mut changed, 0), 0);
        assert_eq!(
            counter(2).output_level(&mut changed, 0),
            7,
            "the new holder restarted the count"
        );
    }

    #[test]
    fn a_timer_pulses_on_the_holders_schedule() {
        // `timer` (`LogicOperations.java:65-73`): every tick checks the
        // current against the holder, answers true and restarts, else counts.
        // The jar's fields start at 5 (`RSOutput.java:34,41`), so a fresh
        // holder-5 timer answers true at once and then every six ticks.
        let timer = |holder: i32| {
            LogicSettings::new_output()
                .with_redstone_out(7)
                .with_logic_filter(LogicFilter::Timer)
                .with_ticks_holder(holder)
        };
        let mut state = LogicOutputState::default();
        let output = timer(5);
        let mut seen = String::new();
        for _ in 0..13 {
            seen.push(if output.output_level(&mut state, 0) == 7 {
                'T'
            } else {
                'F'
            });
        }
        assert_eq!(seen, "TFFFFFTFFFFFT", "the timer ignores its input bits");
        // A longer holder stretches the period: the setter restarts the
        // current at the holder, so holder 10 answers at ticks 0, 11 and 22.
        let mut stretched = LogicOutputState::default();
        let slow = timer(10);
        let mut pulses = Vec::new();
        for tick in 0..23 {
            if slow.output_level(&mut stretched, 0) == 7 {
                pulses.push(tick);
            }
        }
        assert_eq!(pulses, [0, 11, 22]);
    }

    #[test]
    fn an_impulse_holds_the_filter_answer_for_its_duration() {
        // `processImpulseMode` (`LogicOperations.java:75-102`): a rising
        // answer starts the duration and keeps answering true while it counts
        // down, even after the input falls; the jar's decrease answers true
        // only while a remainder was left (`RSOutput.java:195-207`).
        let impulse = |duration: i32, on: bool| {
            LogicSettings::new_output()
                .with_redstone_out(7)
                .with_logic_filter(LogicFilter::Direct)
                .with_input1(LogicColour::Red)
                .with_impulse(on)
                .with_impulse_duration(duration)
        };
        let red = LogicColour::Red.bit();
        let mut state = LogicOutputState::default();
        let output = impulse(3, true);
        assert_eq!(
            output.output_level(&mut state, red),
            7,
            "the edge starts it"
        );
        assert_eq!(
            output.output_level(&mut state, red),
            7,
            "still counting, input held"
        );
        assert_eq!(
            output.output_level(&mut state, 0),
            7,
            "the fall does not cut it"
        );
        assert_eq!(
            output.output_level(&mut state, 0),
            0,
            "the duration ran out"
        );
        assert_eq!(
            output.output_level(&mut state, red),
            7,
            "a new edge retriggers"
        );
        // A held input does not retrigger: three ticks of impulse, no more.
        let mut held = LogicOutputState::default();
        let trues = (0..8)
            .filter(|_| impulse(3, true).output_level(&mut held, red) == 7)
            .count();
        assert_eq!(trues, 3);
        // Without impulse the filter is plain.
        let mut plain = LogicOutputState::default();
        let off = impulse(3, false);
        assert_eq!(off.output_level(&mut plain, red), 7);
        assert_eq!(
            off.output_level(&mut plain, 0),
            0,
            "no hold without impulse"
        );
    }

    #[test]
    fn the_stateful_settings_round_trip_and_old_saves_still_load() {
        let channel = Channel::new(ChannelType::Logic).with_logic_entry(LogicEntry {
            connector: [30, 100, 24],
            side: EAST,
            settings: LogicSettings::new_output()
                .with_redstone_out(11)
                .with_logic_filter(LogicFilter::Counter)
                .with_input1(LogicColour::Green)
                .with_counting_holder(4)
                .with_ticks_holder(9)
                .with_impulse(true)
                .with_impulse_duration(12),
        });
        let loaded = Channel::load(ChannelType::Logic, &channel.save());
        assert_eq!(loaded, channel);
        let output = loaded
            .logic_entry([30, 100, 24], EAST)
            .expect("the output loads");
        assert_eq!(output.counting_holder(), 4);
        assert_eq!(output.ticks_holder(), 9);
        assert!(output.impulse());
        assert_eq!(output.impulse_duration(), 12);
        // A 0.2.25 save (ten fields) loads the jar's defaults for the four
        // new fields (`RSOutput.java:30-34`).
        let old = Channel::load(
            ChannelType::Logic,
            "30,100,24,east,output,gt,0,7,rs,-,red,direct,red,blue",
        );
        let old_output = old
            .logic_entry([30, 100, 24], EAST)
            .expect("the 0.2.25 entry loads");
        assert_eq!(old_output.counting_holder(), 0);
        assert_eq!(old_output.ticks_holder(), 5);
        assert!(!old_output.impulse());
        assert_eq!(old_output.impulse_duration(), 1);
    }

    // Redstone gate slice (0.2.27) - the shared `checkRedstone` rule of every
    // channel kind (`DefaultChannelSettings.checkRedstone:33-43`, `RSMode`).

    #[test]
    fn the_redstone_gate_follows_its_mode() {
        // IGNORED ignores the power; ON needs power; OFF needs none; PULSE
        // opens once per new count and consumes it.
        for power in [0, 7, 15] {
            assert_eq!(rs_gate(RsMode::Ignored, power, 3, 3), (true, 3));
        }
        assert_eq!(rs_gate(RsMode::On, 0, 0, 0), (false, 0));
        assert_eq!(rs_gate(RsMode::On, 7, 0, 0), (true, 0));
        assert_eq!(rs_gate(RsMode::Off, 0, 0, 0), (true, 0));
        assert_eq!(rs_gate(RsMode::Off, 7, 0, 0), (false, 0));
        // No new pulse since the last look: closed, and the count kept.
        assert_eq!(rs_gate(RsMode::Pulse, 15, 3, 3), (false, 3));
        // A new pulse: open once, and the count is consumed.
        assert_eq!(rs_gate(RsMode::Pulse, 15, 4, 3), (true, 4));
        assert_eq!(rs_gate(RsMode::Pulse, 15, 4, 4), (false, 4));
        // The mode round-trips its name; an unknown one is refused.
        for mode in [RsMode::Ignored, RsMode::Off, RsMode::On, RsMode::Pulse] {
            assert_eq!(RsMode::named(mode.name()), Some(mode));
        }
        assert_eq!(RsMode::named("high"), None);
        assert_eq!(RsMode::default(), RsMode::Ignored);
    }

    #[test]
    fn a_pulse_counter_counts_each_rising_edge() {
        // `ConnectorTileEntity.setPowerInput:156-162`: the counter rises only
        // on a 0 -> >0 edge, whatever the level.
        let mut counter = PulseCounter::default();
        assert_eq!(counter.observe(0), 0);
        assert_eq!(counter.observe(15), 1);
        assert_eq!(counter.observe(15), 1, "a held signal is not a new pulse");
        assert_eq!(
            counter.observe(3),
            1,
            "a level change while powered is none"
        );
        assert_eq!(counter.observe(0), 1);
        assert_eq!(counter.observe(9), 2, "a weaker rise is still an edge");
        assert_eq!(counter.counter(), 2);
    }

    #[test]
    fn every_channel_settings_round_trips_its_redstone_mode() {
        let item = Channel::new(ChannelType::Item).with_entry(Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract)
                .with_rs_mode(RsMode::On)
                .with_filter("minecraft:stone"),
        });
        let energy = Channel::new(ChannelType::Energy).with_energy_entry(EnergyEntry {
            connector: [2, 100, 0],
            side: EAST,
            settings: EnergySettings::new(TransferMode::Insert).with_rs_mode(RsMode::Pulse),
        });
        let fluid = Channel::new(ChannelType::Fluid).with_fluid_entry(FluidEntry {
            connector: [3, 100, 0],
            side: WEST,
            settings: FluidSettings::new(TransferMode::Extract).with_rs_mode(RsMode::Off),
        });
        let logic = Channel::new(ChannelType::Logic).with_logic_entry(LogicEntry {
            connector: [4, 100, 0],
            side: EAST,
            settings: LogicSettings::new_output().with_rs_mode(RsMode::On),
        });
        for channel in [item.clone(), energy, fluid, logic.clone()] {
            let loaded = Channel::load(channel.kind(), &channel.save());
            assert_eq!(loaded, channel, "{} round trip", channel.kind().name());
        }
        let loaded_logic = Channel::load(ChannelType::Logic, &logic.save());
        assert_eq!(
            loaded_logic
                .logic_entry([4, 100, 0], EAST)
                .map(LogicSettings::rs_mode),
            Some(RsMode::On)
        );
        let loaded_item = Channel::load(ChannelType::Item, &item.save());
        assert_eq!(
            loaded_item
                .entry([1, 100, 0], WEST)
                .map(ItemSettings::rs_mode),
            Some(RsMode::On),
            "the mode rides before the filters, which stay"
        );
        assert_eq!(
            loaded_item
                .entry([1, 100, 0], WEST)
                .map(ItemSettings::filters),
            Some(vec!["minecraft:stone"])
        );
    }

    #[test]
    fn an_older_save_loads_its_redstone_gate_as_ignored() {
        // Saves written before 0.2.27 carry no gate field: each kind keeps its
        // own settings and the gate defaults to IGNORED, as the jar's fresh
        // connector does (`AbstractConnectorSettings.DEFAULT_SETTINGS`).
        let item = Channel::load(
            ChannelType::Item,
            "1,100,0,west,ext,10,0,w,single,1,-,minecraft:stone",
        );
        let item_settings = item.entry([1, 100, 0], WEST).expect("the item entry loads");
        assert_eq!(item_settings.rs_mode(), RsMode::Ignored);
        assert_eq!(item_settings.filters(), vec!["minecraft:stone"]);
        let energy = Channel::load(ChannelType::Energy, "2,100,0,east,ins,0,10000,500");
        assert_eq!(
            energy
                .energy_entry([2, 100, 0], EAST)
                .expect("the energy entry loads")
                .rs_mode(),
            RsMode::Ignored
        );
        let fluid = Channel::load(
            ChannelType::Fluid,
            "3,100,0,west,ext,0,1000,2,minecraft:water,500",
        );
        assert_eq!(
            fluid
                .fluid_entry([3, 100, 0], WEST)
                .expect("the fluid entry loads")
                .rs_mode(),
            RsMode::Ignored
        );
        let logic = Channel::load(
            ChannelType::Logic,
            "4,100,0,east,output,gt,0,7,rs,-,red,direct,red,blue",
        );
        assert_eq!(
            logic
                .logic_entry([4, 100, 0], EAST)
                .expect("the logic entry loads")
                .rs_mode(),
            RsMode::Ignored
        );
    }

    // Extract-mode cursor slice (0.2.28) - `ExtractMode.FIRST/RND/ORDER` and
    // the saved `extractIndices` (`ItemConnectorSettings.getExtractMode`,
    // `ItemChannelSettings.getStartExtractIndex:233-269`, `:151-155`).

    #[test]
    fn extract_modes_are_named_and_round_trip_through_a_save() {
        // The three choices of the jar's enum (`ExtractMode.java:12-15`).
        assert_eq!(ExtractMode::named("first"), Some(ExtractMode::First));
        assert_eq!(ExtractMode::named("rnd"), Some(ExtractMode::Rnd));
        assert_eq!(ExtractMode::named("order"), Some(ExtractMode::Order));
        assert_eq!(ExtractMode::named("random"), None);
        for mode in [ExtractMode::First, ExtractMode::Rnd, ExtractMode::Order] {
            assert_eq!(ExtractMode::named(mode.name()), Some(mode));
        }
        assert_eq!(ExtractMode::default(), ExtractMode::First);
        let channel = Channel::new(ChannelType::Item).with_entry(Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract)
                .with_extract_mode(ExtractMode::Order)
                .with_filter("minecraft:stone"),
        });
        let loaded = Channel::load(ChannelType::Item, &channel.save());
        assert_eq!(
            loaded
                .entry([1, 100, 0], WEST)
                .map(ItemSettings::extract_mode),
            Some(ExtractMode::Order),
            "the extract mode rides in the entry's field list"
        );
        assert_eq!(
            loaded.entry([1, 100, 0], WEST).map(ItemSettings::filters),
            Some(vec!["minecraft:stone"]),
            "the filters after it stay"
        );
        // A 0.2.27 save has no extract-mode field: its first filter follows
        // the redstone gate, and the mode reads FIRST, as a fresh connector's
        // does (`ItemConnectorSettings:49`).
        let old = Channel::load(
            ChannelType::Item,
            "1,100,0,west,ext,10,0,w,single,1,-,ignored,minecraft:stone",
        );
        let old_settings = old.entry([1, 100, 0], WEST).expect("the old entry loads");
        assert_eq!(old_settings.extract_mode(), ExtractMode::First);
        assert_eq!(old_settings.filters(), vec!["minecraft:stone"]);
    }

    #[test]
    fn the_extract_start_follows_first_order_and_rnd() {
        let mut no_draw = || panic!("FIRST and ORDER draw no random number");
        assert_eq!(
            start_extract_index(ExtractMode::First, 7, &[0, 3], 9, &mut no_draw),
            0,
            "FIRST ignores the remembered cursor"
        );
        assert_eq!(
            start_extract_index(ExtractMode::Order, 7, &[0, 3], 9, &mut no_draw),
            7,
            "ORDER starts where the last operation left the cursor"
        );
        assert_eq!(
            start_extract_index(ExtractMode::Order, 11, &[0, 3], 9, &mut no_draw),
            2,
            "a cursor past a shrunken handler wraps"
        );
        // RND: five tries over the slots, then one draw from the list of
        // non-empty slots (`ItemChannelSettings.java:239-263`).
        let mut draws = [0, 7, 9, 1, 4, 3].into_iter();
        let mut draw = move || draws.next().expect("enough draws");
        assert_eq!(
            start_extract_index(ExtractMode::Rnd, 0, &[2, 5], 10, &mut draw),
            5,
            "five misses, then the list's second entry (3 % 2 = 1)"
        );
        let mut draws = [5].into_iter();
        let mut draw = move || draws.next().expect("enough draws");
        assert_eq!(
            start_extract_index(ExtractMode::Rnd, 0, &[2, 5], 10, &mut draw),
            5,
            "a first-try hit uses one draw"
        );
        let mut drawn = 0;
        let mut draw = || {
            drawn += 1;
            0
        };
        assert_eq!(
            start_extract_index(ExtractMode::Rnd, 0, &[], 10, &mut draw),
            0,
            "an empty handler starts at 0"
        );
        assert_eq!(drawn, 5, "the empty-handler path draws five times, not six");
    }

    #[test]
    fn the_extract_walk_visits_every_slot_once_from_its_start() {
        // `fetchItem`'s loop runs `i` from the start index to slots+start and
        // reads `i % slots`: every slot once, starting at the start index.
        assert_eq!(slot_walk(3, 5).collect::<Vec<_>>(), vec![3, 4, 0, 1, 2]);
        assert_eq!(slot_walk(0, 4).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
        assert_eq!(slot_walk(0, 0).count(), 0);
    }

    #[test]
    fn rnd_draws_reach_both_full_slots_within_a_window() {
        // The e2e's RND leg: a 27-slot chest with slots 0 and 1 full. The
        // deterministic sequence, seeded from the connector's position, must
        // pick both slots within the 20 operations of the window, or the
        // in-game leg could never prove that RND drains both.
        let mut state = extract_seed([1, 100, 0]);
        let mut picks = Vec::new();
        for _ in 0..20 {
            let mut draw = || {
                state = next_random(state);
                state
            };
            picks.push(start_extract_index(
                ExtractMode::Rnd,
                0,
                &[0, 1],
                27,
                &mut draw,
            ));
        }
        assert!(picks.contains(&0), "RND never picked slot 0: {picks:?}");
        assert!(picks.contains(&1), "RND never picked slot 1: {picks:?}");
    }

    // Filtermode slice (0.2.29) - the item filter's matching toggles.

    #[test]
    fn the_filter_matching_toggles_round_trip_and_old_saves_still_load() {
        let channel = Channel::new(ChannelType::Item).with_entry(Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract)
                .with_filter("minecraft:oak_planks")
                .with_blacklist(true)
                .with_tags_mode(true)
                .with_meta_mode(true)
                .with_component_mode(true),
        });
        let loaded = Channel::load(ChannelType::Item, &channel.save());
        let settings = loaded.entry([1, 100, 0], WEST).expect("the entry loads");
        assert!(
            settings.tags_mode(),
            "tags matching rides in the field list"
        );
        assert!(
            settings.meta_mode(),
            "metadata matching rides in the field list"
        );
        assert!(
            settings.component_mode(),
            "component matching rides in the field list"
        );
        assert_eq!(settings.filters(), vec!["minecraft:oak_planks"]);
        assert!(settings.blacklist());

        // A 0.2.28 save has no toggle fields: its first filter follows the
        // extract mode, and all three read off.
        let old = Channel::load(
            ChannelType::Item,
            "1,100,0,west,ext,10,0,w,single,1,-,ignored,first,minecraft:stone",
        );
        let old_settings = old.entry([1, 100, 0], WEST).expect("the old entry loads");
        assert!(!old_settings.tags_mode());
        assert!(!old_settings.meta_mode());
        assert!(!old_settings.component_mode());
        assert_eq!(old_settings.filters(), vec!["minecraft:stone"]);
    }

    #[test]
    fn a_tags_filter_matches_a_shared_tag_and_falls_back_on_a_tagless_stack() {
        let planks = ["minecraft:planks".to_string()];
        let tagged = ItemSettings::new(TransferMode::Extract)
            .with_filter("minecraft:oak_planks")
            .with_tags_mode(true);
        // A birch plank shares #minecraft:planks with the oak entry.
        assert!(tagged.matches(
            &FilterStack::of("minecraft:birch_planks").with_tags(["minecraft:planks"]),
            &planks
        ));
        // With tags matching off, only the named id matches.
        let plain = tagged.clone().with_tags_mode(false);
        assert!(!plain.matches(
            &FilterStack::of("minecraft:birch_planks").with_tags(["minecraft:planks"]),
            &planks
        ));
        // A tagged stack with no shared tag does not match.
        assert!(!tagged.matches(
            &FilterStack::of("minecraft:stone").with_tags(["minecraft:stone_bricks"]),
            &planks
        ));
        // A tagless stack falls back to the item-id match (upstream's
        // `tags.isEmpty()` branch).
        assert!(tagged.matches(&FilterStack::of("minecraft:oak_planks"), &planks));
        // The blacklist inverts the whole answer, tag match included.
        let blacklist = tagged.clone().with_blacklist(true);
        assert!(!blacklist.matches(
            &FilterStack::of("minecraft:birch_planks").with_tags(["minecraft:planks"]),
            &planks
        ));
        assert!(blacklist.matches(&FilterStack::of("minecraft:stone"), &planks));
    }

    #[test]
    fn meta_and_component_matching_narrow_a_filter() {
        let pickaxe =
            ItemSettings::new(TransferMode::Extract).with_filter("minecraft:diamond_pickaxe");
        let worn = FilterStack::of("minecraft:diamond_pickaxe").with_damage(5);
        let pristine = FilterStack::of("minecraft:diamond_pickaxe");
        assert!(pickaxe.matches(&worn, &[]), "damage is ignored by default");
        assert!(!pickaxe.clone().with_meta_mode(true).matches(&worn, &[]));
        assert!(pickaxe.clone().with_meta_mode(true).matches(&pristine, &[]));

        let modified = FilterStack::of("minecraft:diamond_pickaxe").with_custom_components(true);
        assert!(
            pickaxe.matches(&modified, &[]),
            "components are ignored by default"
        );
        assert!(
            !pickaxe
                .clone()
                .with_component_mode(true)
                .matches(&modified, &[])
        );
        assert!(pickaxe.with_component_mode(true).matches(&pristine, &[]));
    }

    // Filterindex slice (0.2.30) - the item channel's indexed filter.

    #[test]
    fn the_filter_index_round_trips_and_old_saves_still_load() {
        let channel = Channel::new(ChannelType::Item).with_entry(Entry {
            connector: [1, 100, 0],
            side: WEST,
            settings: ItemSettings::new(TransferMode::Extract)
                .with_filter("minecraft:stone")
                .with_filter_index(2),
        });
        let loaded = Channel::load(ChannelType::Item, &channel.save());
        let settings = loaded.entry([1, 100, 0], WEST).expect("the entry loads");
        assert_eq!(
            settings.filter_index(),
            2,
            "the index rides in the field list"
        );
        assert_eq!(settings.filters(), vec!["minecraft:stone"]);

        // A 0.2.29 save has no index field: its first filter follows the
        // matching toggles, and an item id is never a number, so it reads off.
        let old = Channel::load(
            ChannelType::Item,
            "1,100,0,west,ext,10,0,w,single,1,-,ignored,first,off,off,off,minecraft:stone",
        );
        let old_settings = old.entry([1, 100, 0], WEST).expect("the old entry loads");
        assert_eq!(old_settings.filter_index(), -1);
        assert_eq!(old_settings.filters(), vec!["minecraft:stone"]);
    }

    #[test]
    fn an_indexed_filter_stands_alone_when_the_entry_filter_is_empty() {
        let settings = ItemSettings::new(TransferMode::Extract).with_filter_index(1);
        let indexed = ["minecraft:stone".to_string()];
        assert!(settings.matches_with_index(
            &FilterStack::of("minecraft:stone"),
            &[],
            Some(&indexed)
        ));
        assert!(!settings.matches_with_index(
            &FilterStack::of("minecraft:dirt"),
            &[],
            Some(&indexed)
        ));
        // No index named: the empty entry filter accepts everything.
        assert!(settings.matches_with_index(&FilterStack::of("minecraft:dirt"), &[], None));
    }

    #[test]
    fn an_indexed_filter_widens_a_nonempty_entry_filter() {
        // Upstream ORs the index matcher with the entry's own ItemFilterCache.
        let settings = ItemSettings::new(TransferMode::Extract)
            .with_filter("minecraft:dirt")
            .with_filter_index(2);
        let indexed = ["minecraft:stone".to_string()];
        assert!(settings.matches_with_index(
            &FilterStack::of("minecraft:dirt"),
            &[],
            Some(&indexed)
        ));
        assert!(settings.matches_with_index(
            &FilterStack::of("minecraft:stone"),
            &[],
            Some(&indexed)
        ));
        assert!(!settings.matches_with_index(
            &FilterStack::of("minecraft:gold_ingot"),
            &[],
            Some(&indexed)
        ));
        // Without the index the entry filter alone decides.
        assert!(!settings.matches_with_index(&FilterStack::of("minecraft:stone"), &[], None));
    }

    #[test]
    fn an_indexed_filter_out_of_range_matches_nothing() {
        // getIndexedFilter answers a false predicate for an index outside the
        // four slots or an empty slot: the entry then matches nothing alone...
        let settings = ItemSettings::new(TransferMode::Extract).with_filter_index(5);
        let table: [Vec<String>; INDEXED_FILTER_SLOTS] = Default::default();
        let indexed = indexed_filter_for(&settings, &table);
        assert_eq!(indexed, Some(&[][..]));
        assert!(!settings.matches_with_index(&FilterStack::of("minecraft:stone"), &[], indexed));
        // ...but still ORs with a non-empty entry filter.
        let with_filter = settings.with_filter("minecraft:stone");
        assert!(with_filter.matches_with_index(&FilterStack::of("minecraft:stone"), &[], indexed));
    }

    #[test]
    fn the_indexed_filter_table_reads_the_slot_the_entry_names() {
        let controller = Controller::new()
            .with_indexed_filter(0, vec!["minecraft:stone".to_string()])
            .with_indexed_filter(1, vec!["minecraft:dirt".to_string()]);
        assert_eq!(
            controller.indexed_filter(0),
            Some(&["minecraft:stone".to_string()][..])
        );
        assert_eq!(controller.indexed_filter(3), Some(&[][..]));
        assert_eq!(controller.indexed_filter(4), None);
        let first = ItemSettings::new(TransferMode::Extract).with_filter_index(1);
        let second = ItemSettings::new(TransferMode::Extract).with_filter_index(2);
        assert_eq!(
            indexed_filter_for(&first, controller.indexed_filters()),
            Some(&["minecraft:stone".to_string()][..])
        );
        assert_eq!(
            indexed_filter_for(&second, controller.indexed_filters()),
            Some(&["minecraft:dirt".to_string()][..])
        );
        // Off names nothing, so the entry's own filter alone decides.
        let off = ItemSettings::new(TransferMode::Extract);
        assert_eq!(indexed_filter_for(&off, controller.indexed_filters()), None);
    }

    #[test]
    fn a_colour_mask_lights_the_bit_of_every_colour_it_names() {
        // Upstream `AbstractConnectorSettings.calculateColorsMask`: one bit
        // per non-OFF colour, the enum ordinal as the bit index
        // (`Color.java`), OFF contributing nothing.
        let empty = ColourMask::new();
        assert_eq!(empty.bits(), 0);
        assert!(empty.is_empty());
        assert_eq!(empty.names(), Vec::<&str>::new());
        let red_blue = empty
            .with_colour(0, LogicColour::Red)
            .with_colour(1, LogicColour::Off)
            .with_colour(2, LogicColour::Blue)
            .with_colour(3, LogicColour::Red);
        assert_eq!(
            red_blue.bits(),
            LogicColour::Red.bit() | LogicColour::Blue.bit()
        );
        assert_eq!(red_blue.names(), vec!["red", "blue"]);
        assert!(!red_blue.is_empty());
        assert_eq!(red_blue.colour(0), Some(LogicColour::Red));
        assert_eq!(red_blue.colour(1), Some(LogicColour::Off));
        assert_eq!(red_blue.colour(4), None);
        // A slot outside the four changes nothing.
        assert_eq!(red_blue.with_colour(4, LogicColour::White), red_blue);
    }

    #[test]
    fn an_entry_passes_the_controller_gate_only_with_all_its_colours() {
        // Upstream `TileEntityController.matchColor:261-264`:
        // `(colors & colorMask) == colorMask`.
        let red = LogicColour::Red.bit();
        let blue = LogicColour::Blue.bit();
        assert!(match_color(0, 0), "no demand always passes");
        assert!(!match_color(0, red), "an empty controller gates red");
        assert!(match_color(red, red));
        assert!(
            match_color(red | blue, red),
            "extra controller bits do not hurt"
        );
        assert!(!match_color(red, red | blue), "the entry demands every bit");
        assert!(match_color(red | blue, red | blue));
        assert!(!match_color(blue, red));
    }

    #[test]
    fn the_controller_mask_gathers_only_enabled_logic_channels() {
        // Upstream `TileEntityController.tickServer:295-307` ORs every enabled
        // channel's `getColors()`; only the logic channel answers non-zero
        // (`LogicChannelSettings.getColors`, every other kind returns 0).
        let red = LogicColour::Red.bit();
        let blue = LogicColour::Blue.bit();
        assert_eq!(channel_colors(ChannelType::Item, red), 0);
        assert_eq!(channel_colors(ChannelType::Energy, red), 0);
        assert_eq!(channel_colors(ChannelType::Fluid, red), 0);
        assert_eq!(channel_colors(ChannelType::None, red), 0);
        assert_eq!(channel_colors(ChannelType::Logic, red), red);
        let channels = [
            (ChannelType::Item, red),
            (ChannelType::Logic, blue),
            (ChannelType::None, red),
            (ChannelType::Logic, red),
        ];
        assert_eq!(controller_colors(channels.into_iter()), blue | red);
        assert_eq!(controller_colors(std::iter::empty()), 0);
    }

    #[test]
    fn the_colour_slots_round_trip_in_every_channel_kind_and_old_saves_still_load() {
        // The four "enable on color" slots ride each connector's saved field
        // list as four trailing colour words (`AbstractConnectorSettings`
        // writes color0..color3), in every channel kind.
        let item = ItemSettings::new(TransferMode::Extract)
            .with_filter("minecraft:stone")
            .with_colour(0, LogicColour::Red)
            .with_colour(2, LogicColour::Blue);
        let loaded = ItemSettings::load(&item.save().split(',').collect::<Vec<_>>())
            .expect("the item settings load");
        assert_eq!(loaded, item);
        assert_eq!(loaded.filters(), vec!["minecraft:stone"]);
        // A 0.2.30 save has no colour fields; its filters are namespaced and
        // never colour words, so it loads with all four slots off.
        let old = ItemSettings::load(&[
            "ext",
            "10",
            "0",
            "w",
            "single",
            "1",
            "-",
            "ignored",
            "first",
            "off",
            "off",
            "off",
            "minecraft:stone",
        ])
        .expect("the old item save loads");
        assert_eq!(old.colors(), ColourMask::new());

        let energy = EnergySettings::new(TransferMode::Extract).with_colour(1, LogicColour::Green);
        assert_eq!(
            EnergySettings::load(&energy.save().split(',').collect::<Vec<_>>()),
            Some(energy)
        );
        assert_eq!(
            EnergySettings::load(&["ext", "0", "10000"]).map(|s| s.colors()),
            Some(ColourMask::new())
        );

        let fluid = FluidSettings::new(TransferMode::Extract).with_colour(3, LogicColour::Yellow);
        assert_eq!(
            FluidSettings::load(&fluid.save().split(',').collect::<Vec<_>>()),
            Some(fluid)
        );
        assert_eq!(
            FluidSettings::load(&["ext", "0", "1000", "2", "-", "-", "ignored"])
                .map(|s| s.colors()),
            Some(ColourMask::new())
        );

        let logic = LogicSettings::new_sensor().with_colour(0, LogicColour::Purple);
        assert_eq!(
            LogicSettings::load(&logic.save().split(',').collect::<Vec<_>>()),
            Some(logic)
        );
        assert_eq!(
            LogicSettings::load(&[
                "sensor", "gt", "5", "0", "rs", "-", "red", "direct", "off", "off", "0", "5",
                "off", "1", "ignored",
            ])
            .map(|s| s.colors()),
            Some(ColourMask::new())
        );
    }

    // Connectorsides slice (0.2.32) - the connector's six enabled sides
    // (upstream `ConnectorData.enabled`, `EMPTY = 0x3f` all on, gating
    // `isConnectable`).

    #[test]
    fn a_fresh_connector_has_every_side_enabled() {
        // `ConnectorData.EMPTY = new ConnectorData("", (byte) 0x3f)`: one bit
        // per `Direction` ordinal, all six on until a player toggles one.
        let mask = saved_sides(None);
        assert_eq!(mask, CONNECTOR_SIDES);
        assert_eq!(mask, 0x3f);
        for (face, name) in FACE_NAMES.iter().enumerate() {
            assert!(side_enabled(mask, face), "{name} is enabled");
        }
        assert!(
            !side_enabled(mask, FACE_COUNT),
            "a seventh side does not exist"
        );
    }

    #[test]
    fn one_connector_side_toggles_without_touching_the_others() {
        // `ConnectorTileEntity.setEnabled:117-129` sets or clears one bit.
        let off_west = side_with(CONNECTOR_SIDES, WEST, false);
        assert_eq!(off_west, CONNECTOR_SIDES & !(1 << WEST));
        assert!(!side_enabled(off_west, WEST));
        for face in [DOWN, UP, NORTH, SOUTH, EAST] {
            assert!(
                side_enabled(off_west, face),
                "{} stays on",
                FACE_NAMES[face]
            );
        }
        assert_eq!(side_with(off_west, WEST, true), CONNECTOR_SIDES);
        // An unknown face changes nothing.
        assert_eq!(side_with(off_west, FACE_COUNT, true), off_west);
        assert_eq!(side_with(off_west, FACE_COUNT, false), off_west);
    }

    #[test]
    fn a_saved_side_mask_keeps_only_the_six_sides() {
        // The saved byte may carry junk in its high bits; `isEnabled` reads
        // only the six direction bits, so they are dropped on read.
        assert_eq!(saved_sides(Some(0)), 0);
        assert_eq!(saved_sides(Some(0x05)), 0x05);
        assert_eq!(saved_sides(Some(0x7f)), CONNECTOR_SIDES);
        assert_eq!(saved_sides(Some(-1)), CONNECTOR_SIDES);
    }

    #[test]
    fn the_enabled_sides_read_back_in_face_order() {
        // The readout lists the enabled sides in `Direction` order, the same
        // order the mask's bits use.
        assert_eq!(
            side_names(CONNECTOR_SIDES),
            vec!["down", "up", "north", "south", "west", "east"]
        );
        assert_eq!(side_names(0), Vec::<&str>::new());
        let mask = side_with(side_with(CONNECTOR_SIDES, NORTH, false), EAST, false);
        assert_eq!(side_names(mask), vec!["down", "up", "south", "west"]);
    }
}
