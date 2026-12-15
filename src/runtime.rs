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

/// The antenna range above a wireless router, from its stack
/// (`TileEntityWirelessRouter.getAntennaTier`/`getAntennaRange`
/// upstream): no base is invalid (-1); a dish second is infinite;
/// two antennas are tier 2 (500); one antenna is tier 1 (100).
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
        return 500;
    }
    if second_is_antenna {
        return 100;
    }
    -1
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
}

/// One connector side's item settings: upstream `ItemConnectorSettings`, of
/// which this slice keeps the mode, the interval, the priority and the filter
/// (the rest — stack mode, count, extract mode, the tag/meta/component toggles —
/// are gaps recorded in `notes.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSettings {
    mode: TransferMode,
    interval: u32,
    priority: i32,
    blacklist: bool,
    filters: Vec<String>,
    stack_mode: StackMode,
    extract_amount: u32,
    count: Option<u32>,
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
            stack_mode: StackMode::Single,
            extract_amount: SINGLE_AMOUNT,
            count: None,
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

    /// The same settings at another priority.
    pub fn with_priority(self, priority: i32) -> Self {
        ItemSettings { priority, ..self }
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

    /// Whether `item` passes this connector's filter: an empty filter accepts
    /// everything, and a blacklist inverts the list (`getMatcher`).
    pub fn matches(&self, item: &str) -> bool {
        if self.filters.is_empty() {
            return true;
        }
        let listed = self.filters.iter().any(|known| known == item);
        listed != self.blacklist
    }

    /// This side's settings as one comma-separated field list (see
    /// [`Channel::save`]): mode, interval, priority, `w`/`b`, stack mode, the
    /// `COUNT` amount, the stock count (`-` for none), then the filters.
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
        ];
        fields.extend(self.filters.iter().cloned());
        fields.join(",")
    }

    /// The settings a saved field list wrote, or `None` when it is damaged.
    ///
    /// A 0.2.1 save wrote the four settings fields and then the filters, with no
    /// stack mode; a saved stack list is recognised by its fifth field naming one,
    /// so an older world keeps its connector settings instead of losing them.
    fn load(fields: &[&str]) -> Option<Self> {
        let [mode, interval, priority, list, rest @ ..] = fields else {
            return None;
        };
        let (stack_mode, extract_amount, count, filters) = match rest {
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
                    filters,
                ),
                None => (StackMode::Single, SINGLE_AMOUNT, None, rest),
            },
            _ => (StackMode::Single, SINGLE_AMOUNT, None, rest),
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
            stack_mode,
            extract_amount,
            count,
        })
    }
}

/// `Config.maxRfRateNormal`: FE per tick a connector with no GUI rate
/// inputs or outputs (`setup/Config.java:104-106`; `getRateOrMax` in
/// `EnergyChannelSettings.java:288-296`).
pub const DEFAULT_ENERGY_RATE_FE: u32 = 10_000;

/// One connector side's energy settings: upstream `EnergyConnectorSettings`,
/// of which this slice keeps the mode, the priority and the rate (FE per
/// tick). The `minmax` stock level stays a gap, as the item channel's
/// redstone gates do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnergySettings {
    mode: TransferMode,
    priority: i32,
    rate: u32,
}

impl EnergySettings {
    /// Fresh settings for one connector side, with upstream's defaults:
    /// priority 0 and no GUI rate, so the connector rate is
    /// [`DEFAULT_ENERGY_RATE_FE`].
    pub fn new(mode: TransferMode) -> Self {
        EnergySettings {
            mode,
            priority: DEFAULT_PRIORITY,
            rate: DEFAULT_ENERGY_RATE_FE,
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

    /// This side's settings as one comma-separated field list (see
    /// [`Channel::save`]): mode, priority, rate.
    fn save(&self) -> String {
        format!("{},{},{}", self.mode.name(), self.priority, self.rate)
    }

    /// The settings a saved field list wrote, or `None` when it is damaged.
    fn load(fields: &[&str]) -> Option<Self> {
        let [mode, priority, rate] = fields else {
            return None;
        };
        Some(EnergySettings {
            mode: TransferMode::named(mode)?,
            priority: priority.parse().ok()?,
            rate: rate.parse().ok()?,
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

/// One connector side's fluid settings: upstream `FluidConnectorSettings`,
/// of which this slice keeps the mode, the priority, the rate (mB per
/// operation) and the speed. The fluid filter and `minmax` stock level
/// stay gaps, as the energy channel's do (an empty upstream filter accepts
/// any fluid, which is all this slice moves).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidSettings {
    mode: TransferMode,
    priority: i32,
    rate: u32,
    speed: u32,
}

impl FluidSettings {
    /// Fresh settings for one connector side, with upstream's defaults:
    /// priority 0, no GUI rate (so [`DEFAULT_FLUID_RATE_MB`]), speed
    /// [`DEFAULT_FLUID_SPEED`].
    pub fn new(mode: TransferMode) -> Self {
        FluidSettings {
            mode,
            priority: DEFAULT_PRIORITY,
            rate: DEFAULT_FLUID_RATE_MB,
            speed: DEFAULT_FLUID_SPEED,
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

    /// This side's settings as one comma-separated field list (see
    /// [`Channel::save`]): mode, priority, rate, speed.
    fn save(&self) -> String {
        format!(
            "{},{},{},{}",
            self.mode.name(),
            self.priority,
            self.rate,
            self.speed
        )
    }

    /// The settings a saved field list wrote, or `None` when it is damaged.
    fn load(fields: &[&str]) -> Option<Self> {
        let [mode, priority, rate, speed] = fields else {
            return None;
        };
        Some(FluidSettings {
            mode: TransferMode::named(mode)?,
            priority: priority.parse().ok()?,
            rate: rate.parse().ok()?,
            speed: speed.parse().ok()?,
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

/// One connector side's logic settings: upstream's `LogicConnectorSettings`
/// reduced to the RS sensor (`RSSensor.java:147-186`) and the DIRECT output
/// (`RSOutput.java:28,220`, `LogicChannelSettings.java:129`). The sensor's
/// ITEM/FLUID/ENERGY modes, the other boolean filters and the advanced
/// impulse pulse stay gaps (see `notes.md`); the output filter carried here
/// is DIRECT, so the bit passes through unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogicSettings {
    role: LogicRole,
    operator: SensorOperator,
    amount: i32,
    redstone_out: u8,
}

impl LogicSettings {
    /// Fresh settings for a sensor side: `>` against 0 (any positive signal
    /// reads true), the harness's explicit threshold replacing it in use.
    pub fn new_sensor() -> Self {
        LogicSettings {
            role: LogicRole::Sensor,
            operator: SensorOperator::Greater,
            amount: 0,
            redstone_out: 0,
        }
    }

    /// Fresh settings for an output side, with upstream's default
    /// `redstoneOut` of 0 (`RSOutput.java:28`).
    pub fn new_output() -> Self {
        LogicSettings {
            role: LogicRole::Output,
            operator: SensorOperator::Greater,
            amount: 0,
            redstone_out: 0,
        }
    }

    pub const fn role(self) -> LogicRole {
        self.role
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

    /// Whether this side, as an RS sensor, reads `signal` true: the operator
    /// matched against the amount (`RSSensor.java:177-180`). An output side
    /// never reads true.
    pub fn sensor_test(&self, signal: i32) -> bool {
        self.role == LogicRole::Sensor && self.operator.matches(signal, self.amount)
    }

    /// The level this side, as an output, emits for the channel `bit`: its
    /// configured `redstoneOut` when the bit holds, else 0
    /// (`LogicChannelSettings.java:129`, DIRECT filter). A sensor side
    /// emits nothing.
    pub fn output_level(&self, bit: bool) -> u8 {
        match (self.role, bit) {
            (LogicRole::Output, true) => self.redstone_out,
            _ => 0,
        }
    }

    /// This side's settings as one comma-separated field list (see
    /// [`Channel::save`]): role, operator, amount, redstoneOut.
    fn save(&self) -> String {
        format!(
            "{},{},{},{}",
            self.role.name(),
            self.operator.name(),
            self.amount,
            self.redstone_out
        )
    }

    /// The settings a saved field list wrote, or `None` when it is damaged.
    /// The configured level clamps to 0..15, as a hand-edited save reads.
    fn load(fields: &[&str]) -> Option<Self> {
        let [role, operator, amount, redstone_out] = fields else {
            return None;
        };
        Some(LogicSettings {
            role: LogicRole::named(role)?,
            operator: SensorOperator::named(operator)?,
            amount: amount.parse().ok()?,
            redstone_out: redstone_out.parse::<i32>().ok()?.clamp(0, 15) as u8,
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

/// The channel's boolean for this tick: true when any sensor side on the
/// channel reads its signal true (`RSSensor` sets its colour bit,
/// `LogicChannelSettings.java:103-110`; upstream keeps sixteen colour bits,
/// this slice carries the one implicit colour, so the bits OR). `signal`
/// reads the level behind one sensor entry; output sides are never read.
pub fn channel_logic_bit<'a>(
    entries: impl Iterator<Item = &'a LogicEntry>,
    signal: impl Fn(&LogicEntry) -> i32,
) -> bool {
    entries
        .filter(|entry| entry.settings.role() == LogicRole::Sensor)
        .any(|entry| entry.settings.sensor_test(signal(entry)))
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
    mode: ChannelMode,
    entries: Vec<Entry>,
    energy_entries: Vec<EnergyEntry>,
    fluid_entries: Vec<FluidEntry>,
    logic_entries: Vec<LogicEntry>,
}

impl Channel {
    /// An unused channel of `kind` with no connector sides.
    pub const fn new(kind: ChannelType) -> Self {
        Channel {
            kind,
            mode: ChannelMode::Priority,
            entries: Vec::new(),
            energy_entries: Vec::new(),
            fluid_entries: Vec::new(),
            logic_entries: Vec::new(),
        }
    }

    pub const fn kind(&self) -> ChannelType {
        self.kind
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
    /// `;`, an entry's fields by `,`, its filters after the eighth field. A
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
                mode: ChannelMode::Priority,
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
                mode: ChannelMode::Priority,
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
                mode: ChannelMode::Priority,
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
            mode: ChannelMode::Priority,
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
}

impl Controller {
    /// A controller with eight unused channels.
    pub fn new() -> Self {
        Controller {
            channels: [const { Channel::new(ChannelType::None) }; MAX_CHANNELS],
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

/// `Config.controllerChannelRFT`: FE per tick per enabled channel
/// (`setup/Config.java:128-130`).
pub const CHANNEL_COST_FE_PER_TICK: u32 = 1;

/// `Config.controllerOperationRFT`: FE per operation attempt
/// (`setup/Config.java:131-133`).
pub const OPERATION_COST_FE: u32 = 2;

/// How many channels are enabled: upstream `ChannelInfo.isEnabled`, which a
/// channel has unless its type is `none` (`ChannelInfo.java:84-87,100-102`).
/// This port has no per-channel enable toggle (the controller screen is a
/// gap), so every non-`none` channel is enabled, entries or not.
pub fn enabled_channels(controller: &Controller) -> usize {
    controller
        .channels()
        .filter(|(_, channel)| channel.kind() != ChannelType::None)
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
    let priority = destination_order(entries, source);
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
        assert!(open.matches("minecraft:stone"));
        assert!(open.matches("minecraft:dirt"));

        let only_stone = open.with_filter("minecraft:stone");
        assert_eq!(only_stone.filters(), ["minecraft:stone"]);
        assert!(only_stone.matches("minecraft:stone"));
        assert!(!only_stone.matches("minecraft:dirt"));

        // Adding the same item twice keeps one entry; removing it reopens the
        // filter.
        let twice = only_stone.clone().with_filter("minecraft:stone");
        assert_eq!(twice.filters().len(), 1);
        assert!(
            twice
                .without_filter("minecraft:stone")
                .matches("minecraft:dirt")
        );

        // A blacklist inverts the list, as upstream's `blacklist` toggle does.
        let blacklist = only_stone.clone().with_blacklist(true);
        assert!(!blacklist.matches("minecraft:stone"));
        assert!(blacklist.matches("minecraft:dirt"));
        assert_eq!(blacklist.with_blacklist(false), only_stone);

        // Emptying the list reopens the filter whatever it held.
        let both = only_stone.clone().with_filter("minecraft:dirt");
        assert_eq!(both.filters(), ["minecraft:stone", "minecraft:dirt"]);
        assert!(both.clone().without_filters().filters().is_empty());
        assert!(both.without_filters().matches("minecraft:dirt"));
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
        assert_eq!(output.output_level(true), 7);
        assert_eq!(output.output_level(false), 0);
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
        let bit = channel_logic_bit(entries.iter(), above);
        assert!(bit, "a source level of 12 is over the sensor threshold 5");
        assert_eq!(entries[1].settings.output_level(bit), 7);
        let below = |entry: &LogicEntry| {
            if entry.settings.role() == LogicRole::Sensor {
                3
            } else {
                0
            }
        };
        let bit = channel_logic_bit(entries.iter(), below);
        assert!(!bit, "a source level of 3 is under the sensor threshold 5");
        assert_eq!(entries[1].settings.output_level(bit), 0);
        // And a sensor emits nothing as an output.
        assert_eq!(entries[0].settings.output_level(true), 0);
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
                .map(LogicSettings::redstone_out),
            Some(3)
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
            ("connector_yellow", "#c:dyes/yellow", "xnet:connector_yellow"),
            ("netcable_green", "#c:dyes/green", "xnet:netcable_green"),
            ("connector_green", "#c:dyes/green", "xnet:connector_green"),
        ] {
            let json = recipe(file);
            assert!(json.contains(dye), "{file} names {dye}: {json}");
            assert!(json.contains(id), "{file} crafts {id}: {json}");
            assert!(json.contains("\"s1s\"") || json.contains("\"1C1\""), "{file} pattern: {json}");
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
            ([0, 100, 0], CableColor::Yellow, vec![[0, 100, 0], [1, 100, 0]]),
            ([2, 100, 0], CableColor::Blue, vec![[2, 100, 0], [3, 100, 0]]),
            ([0, 100, 1], CableColor::Green, vec![[0, 100, 1], [1, 100, 1]]),
            ([2, 100, 1], CableColor::Red, vec![[2, 100, 1], [3, 100, 1]]),
            ([0, 100, 2], CableColor::Routing, vec![[0, 100, 2], [1, 100, 2]]),
        ] {
            let walk =
                |pos: Pos| is_wire(pos) && same_network_colour(colour_at(pos), own);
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
                assert!(json.contains(&needle), "advanced {colour} recipe names {needle}: {json}");
            }
            let block_path = format!(
                "{}/data/xnet/horizon/block/advanced_connector_{colour}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let block = std::fs::read_to_string(&block_path)
                .unwrap_or_else(|e| panic!("advanced_connector_{colour} block is declared: {e}"));
            assert!(
                block.contains(&format!("\"block_item\": \"xnet:advanced_connector_{colour}\"")),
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
            ADVANCED_CONNECTOR_CAPACITY_FE,
            500_000,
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
        assert!(routes_through(true, Some(CableColor::Blue), CableColor::Blue));
        assert!(routes_through(true, Some(CableColor::Routing), CableColor::Routing));
        assert!(!routes_through(true, Some(CableColor::Blue), CableColor::Red));
        assert!(!routes_through(true, None, CableColor::Blue));
        assert!(!routes_through(false, Some(CableColor::Blue), CableColor::Blue));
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
            assert!(recipe.contains(needle), "router recipe names {needle}: {recipe}");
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
        for needle in ["\"oCo\"", "\"rFr\"", "\"oro\"", "rftoolsbase:machine_frame", "\"xnet:wireless_router\""] {
            assert!(router.contains(needle), "wireless_router names {needle}: {router}");
        }
        let antenna = recipe("antenna");
        assert!(antenna.contains("minecraft:iron_bars"), "antenna bars: {antenna}");
        let base = recipe("antenna_base");
        assert!(base.contains("minecraft:iron_block"), "antenna_base block: {base}");
        let dish = recipe("antenna_dish");
        assert!(dish.contains("minecraft:iron_trapdoor"), "antenna_dish trapdoor: {dish}");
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
            assert!(facade.contains(needle), "facade recipe names {needle}: {facade}");
        }
        let proxy = recipe("redstone_proxy");
        for needle in [
            "rftoolsbase:machine_frame",
            "minecraft:redstone",
            "\"rrr\"",
            "\"rFr\"",
            "\"xnet:redstone_proxy\"",
        ] {
            assert!(proxy.contains(needle), "proxy recipe names {needle}: {proxy}");
        }
        let upd = recipe("redstone_proxy_upd");
        for needle in ["xnet:redstone_proxy", "minecraft:redstone_torch", "xnet:redstone_proxy_upd"] {
            assert!(upd.contains(needle), "proxy upd recipe names {needle}: {upd}");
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
        assert_eq!(channel_slot_item(ChannelType::Item), Some("xnet:connector_blue"));
        assert_eq!(channel_slot_item(ChannelType::Energy), Some("minecraft:redstone"));
        assert_eq!(channel_slot_item(ChannelType::Fluid), Some("minecraft:water_bucket"));
        assert_eq!(channel_slot_item(ChannelType::Logic), Some("minecraft:comparator"));
    }

    #[test]
    fn screen_slots_are_the_eight_channels_only() {
        assert_eq!(screen_channel(0), Some(0));
        assert_eq!(screen_channel(7), Some(7));
        assert_eq!(screen_channel(8), None);
        assert_eq!(screen_channel(-1), None);
    }
}
