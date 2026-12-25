// Game-side glue for XNet's controller, connectors and cables: the controller's
// block entity, the network walk, the per-tick item pass and the `/xnet`
// commands (the retired module `xnet_state`).
//
// Upstream a controller owns one network: it inherits the colour of an adjacent
// connector (`findNeighbourConnector`) and its channels hold connector/side
// pairs whose item settings say insert or extract, how fast, at what priority
// and through which filter. After the level's tick each channel runs the
// extractors that are due, handing one item per operation to the channel's
// inserters, highest priority first.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockKey, BlockPart,
    BlockSignalEvent, BlockState, BlockUpdateFlags, Capability, Command, CommandArgumentValue,
    CommandInvocation, Compound, Direction, ENERGY, FLUIDS, Flow, FluidKey, FluidResource, Host,
    HostBlockStates, HostTransaction, ITEMS, Identifier, InteractionResult, IsSignalSourceEvent,
    ItemKey, ItemResource, ItemStack, LevelHost, LevelRef, MenuClickedEvent, MenuClosedEvent,
    MenuReplace, MenuSlotBacking, NeighbourUpdate, RegisterCommandsEvent, ResourceHandler,
    ServerHost, SetPlacedByEvent, StateForPlacementEvent, Tag, Tags, Text, UseItemOnEvent,
    UseWithoutItemEvent, move_energy, move_resources,
};

use crate::runtime::{
    ADVANCED_CONNECTOR_CAPACITY_FE, CHANNEL_COST_FE_PER_TICK, CONNECTOR_FILTER_SLOT_START,
    CONNECTOR_MENU_ROWS, CONTROLLER_CAPACITY_FE, CONTROLLER_MAX_RECEIVE_FE, CableColor, Channel,
    ChannelMode, ChannelType, ClipboardAction, Controller, EnergyEntry, EnergySettings, Entry,
    ExtractMode, FACE_COUNT, FACE_NAMES, FILTER_SLOT_START, FilterClick, FilterStack, FluidEntry,
    FluidSettings, INDEX_SLOT_START, INDEXED_FILTER_SLOTS, ItemSettings, LogicColour, LogicEntry,
    LogicFilter, LogicOutputState, LogicRole, LogicSettings, MAX_CHANNELS, MAX_KNOWN_CONTROLLERS,
    MAX_NETWORK_VISITS, MENU_ROWS, NORTH, NameEdit, OPERATION_CAPACITY, OPERATION_COST_FE, Pos,
    PulseCounter, RsMode, SINGLE_AMOUNT, ScreenClick, SensorMode, SensorOperator, StackMode,
    TransferMode, WIRELESS_ROUTER_CAPACITY_FE, access_side, antenna_range, blacklist_click,
    channel_logic_colors, channel_slot_item, clamp_proxy_level, clamp_rate, clamp_speed,
    clipboard_action, colour_names, consume, controller_colors, controller_error,
    controller_facing, cycle_channel_kind, destination_plan, diagnostics_permitted, drop_click,
    enabled_channels, energy_extract_limit, energy_extractors, energy_insert_limit,
    energy_inserters, energy_offer, extract_seed, face_named, face_normal, filter_click,
    fluid_destination_plan, fluid_extract_limit, fluid_extractors, fluid_insert_limit,
    fluid_interval, fluid_offer, fluid_speed_for, index_click, indexed_filter_after,
    indexed_filter_for, is_operation_tick, match_color, matching_fluid, matching_items, name_line,
    next_offset, next_random, on_network, opposite, parse_access, parse_name, parse_published,
    pasted_channel, phase_of, prune_known, publish_cycle, removed_channel, routes_through, rs_gate,
    same_network_colour, screen_channel, screen_click, screen_connector_filter_slot,
    screen_filter_slot, screen_index_slot, screen_side, side_mode_click, side_priority_click,
    side_slot_item, slot_walk, start_extract_index, step, toggle_side, toggled_channel,
    toggled_mode, walk_network, wireless_in_range, wireless_owner_key, wireless_publish_cost,
    wireless_visible,
};
use crate::runtime::{
    CONNECTOR_SIDES, held_item, saved_sides, side_enabled, side_with, toggle_state,
};

/// The controller block (and its item).
pub(crate) const CONTROLLER: &str = "xnet:controller";
/// The connector block; its item is `xnet:connector_blue`.
pub(crate) const CONNECTOR: &str = "xnet:connector";
/// The advanced connector block; its item is `xnet:advanced_connector_blue`.
pub(crate) const ADVANCED_CONNECTOR: &str = "xnet:advanced_connector";
/// The red advanced connector block; its item is `xnet:advanced_connector_red`.
pub(crate) const ADVANCED_RED: &str = "xnet:advanced_connector_red";
/// The yellow advanced connector block; its item is `xnet:advanced_connector_yellow`.
pub(crate) const ADVANCED_YELLOW: &str = "xnet:advanced_connector_yellow";
/// The green advanced connector block; its item is `xnet:advanced_connector_green`.
pub(crate) const ADVANCED_GREEN: &str = "xnet:advanced_connector_green";
/// The routing advanced connector block; its item is `xnet:advanced_connector_routing`.
pub(crate) const ADVANCED_ROUTING: &str = "xnet:advanced_connector_routing";
/// The router block; its item is `xnet:router`.
pub(crate) const ROUTER: &str = "xnet:router";
/// The facade block; its item is `xnet:facade`. It replaces a cable
/// keeping the cable's colour (saved in its block entity by
/// `/xnet facade`); the mimic it saves is not rendered (no facade
/// render surface at this pin).
pub(crate) const FACADE: &str = "xnet:facade";
/// The redstone proxy block; its item is `xnet:redstone_proxy`.
pub(crate) const REDSTONE_PROXY: &str = "xnet:redstone_proxy";
/// The updating redstone proxy block; its item is `xnet:redstone_proxy_upd`.
pub(crate) const REDSTONE_PROXY_UPD: &str = "xnet:redstone_proxy_upd";
/// The wireless router block; its item is `xnet:wireless_router`.
pub(crate) const WIRELESS_ROUTER: &str = "xnet:wireless_router";
/// The antenna block above a wireless router.
pub(crate) const ANTENNA: &str = "xnet:antenna";
/// The antenna base block directly above a wireless router.
pub(crate) const ANTENNA_BASE: &str = "xnet:antenna_base";
/// The antenna dish block; second in the stack means infinite range.
pub(crate) const ANTENNA_DISH: &str = "xnet:antenna_dish";
/// The cable block; its item is `xnet:netcable_blue`.
pub(crate) const CABLE: &str = "xnet:netcable";
/// The red cable block; its item is `xnet:netcable_red`.
pub(crate) const CABLE_RED: &str = "xnet:netcable_red";
/// The red connector block; its item is `xnet:connector_red`.
pub(crate) const CONNECTOR_RED: &str = "xnet:connector_red";
/// The yellow cable block; its item is `xnet:netcable_yellow`.
pub(crate) const CABLE_YELLOW: &str = "xnet:netcable_yellow";
/// The yellow connector block; its item is `xnet:connector_yellow`.
pub(crate) const CONNECTOR_YELLOW: &str = "xnet:connector_yellow";
/// The green cable block; its item is `xnet:netcable_green`.
pub(crate) const CABLE_GREEN: &str = "xnet:netcable_green";
/// The green connector block; its item is `xnet:connector_green`.
pub(crate) const CONNECTOR_GREEN: &str = "xnet:connector_green";
/// The routing cable block; its item is `xnet:netcable_routing`.
pub(crate) const CABLE_ROUTING: &str = "xnet:netcable_routing";
/// The routing connector block; its item is `xnet:connector_routing`.
pub(crate) const CONNECTOR_ROUTING: &str = "xnet:connector_routing";

/// The engine's block identities, resolved once per pass (`BlockKey` is the
/// engine's own identity: comparing it costs no string).
struct Keys {
    controller: BlockKey,
    router: BlockKey,
    facade: BlockKey,
    redstone_proxy: BlockKey,
    redstone_proxy_upd: BlockKey,
    wireless_router: BlockKey,
    antenna: BlockKey,
    antenna_base: BlockKey,
    antenna_dish: BlockKey,
    connector: BlockKey,
    connector_red: BlockKey,
    connector_yellow: BlockKey,
    connector_green: BlockKey,
    connector_routing: BlockKey,
    advanced_connector: BlockKey,
    advanced_red: BlockKey,
    advanced_yellow: BlockKey,
    advanced_green: BlockKey,
    advanced_routing: BlockKey,
    cable: BlockKey,
    cable_red: BlockKey,
    cable_yellow: BlockKey,
    cable_green: BlockKey,
    cable_routing: BlockKey,
}

/// The blocks this mod is about, or `None` while the game has not registered them.
fn keys(host: &dyn Host) -> Option<Keys> {
    Some(Keys {
        controller: host.block_key(CONTROLLER)?,
        router: host.block_key(ROUTER)?,
        facade: host.block_key(FACADE)?,
        redstone_proxy: host.block_key(REDSTONE_PROXY)?,
        redstone_proxy_upd: host.block_key(REDSTONE_PROXY_UPD)?,
        wireless_router: host.block_key(WIRELESS_ROUTER)?,
        antenna: host.block_key(ANTENNA)?,
        antenna_base: host.block_key(ANTENNA_BASE)?,
        antenna_dish: host.block_key(ANTENNA_DISH)?,
        connector: host.block_key(CONNECTOR)?,
        connector_red: host.block_key(CONNECTOR_RED)?,
        connector_yellow: host.block_key(CONNECTOR_YELLOW)?,
        connector_green: host.block_key(CONNECTOR_GREEN)?,
        connector_routing: host.block_key(CONNECTOR_ROUTING)?,
        advanced_connector: host.block_key(ADVANCED_CONNECTOR)?,
        advanced_red: host.block_key(ADVANCED_RED)?,
        advanced_yellow: host.block_key(ADVANCED_YELLOW)?,
        advanced_green: host.block_key(ADVANCED_GREEN)?,
        advanced_routing: host.block_key(ADVANCED_ROUTING)?,
        cable: host.block_key(CABLE)?,
        cable_red: host.block_key(CABLE_RED)?,
        cable_yellow: host.block_key(CABLE_YELLOW)?,
        cable_green: host.block_key(CABLE_GREEN)?,
        cable_routing: host.block_key(CABLE_ROUTING)?,
    })
}

impl Keys {
    /// Whether `block` is an advanced connector of any colour (upstream's
    /// one `AdvancedConnectorBlock` under per-colour items): the 5-tick
    /// speed floor and the 500,000 FE buffer ride on the kind, not the
    /// colour.
    fn is_advanced(&self, block: BlockKey) -> bool {
        block == self.advanced_connector
            || block == self.advanced_red
            || block == self.advanced_yellow
            || block == self.advanced_green
            || block == self.advanced_routing
    }
}

/// One item extractor's extract-mode cursor: the slot upstream remembers in
/// `extractIndices` (`ItemChannelSettings:86,151-155`) and the state of its
/// RND sequence.
#[derive(Debug, Clone, Copy)]
struct ExtractCursor {
    index: usize,
    rnd: u64,
}

impl ExtractCursor {
    /// A fresh cursor at slot 0, its RND sequence seeded from the connector's
    /// position so the sequence is reproducible and per-extractor.
    fn new(connector: Pos) -> Self {
        ExtractCursor {
            index: 0,
            rnd: extract_seed(connector),
        }
    }
}

/// Controllers known to the level tick, per level.
///
/// `pending` is drained at the end of each level tick. `known` keeps every
/// controller whose block entity has ticked at least once: the engine has no
/// level-wide block-entity list, so the `/xnet info` readout walks this set and
/// checks each position against the level before using it.
#[derive(Default)]
pub(crate) struct Controllers {
    pending: HashMap<LevelRef, BTreeSet<Pos>>,
    known: HashMap<LevelRef, BTreeSet<Pos>>,
    /// Each channel's round-robin offset, by controller and channel: session state,
    /// as upstream keeps `roundRobinOffset` on the channel's settings object in
    /// memory. A write into the block entity from the pass would be reverted at this
    /// pin, and upstream's offset restarts at zero on load too.
    offsets: HashMap<(LevelRef, Pos, usize), usize>,
    /// Each item extractor's extract-mode cursor, upstream's
    /// `ItemChannelSettings.extractIndices` (saved in the channel's NBT there),
    /// keyed by controller, channel and connector - its `ConsumerId` - with the
    /// RND sequence's state. Session state: a block-entity write inside the tick
    /// is reverted at this pin, and the indices start at zero on load as the
    /// jar's map does.
    extract_cursors: HashMap<(LevelRef, Pos, usize, Pos), ExtractCursor>,
    /// Paid operation attempts per controller, for the `/xnet info` readout:
    /// session state like the offsets (the buffer itself is saved; the count
    /// of what was spent is a diagnostic, not machine state).
    operations: HashMap<(LevelRef, Pos), u64>,
    /// The per-side power each logic output connector currently emits
    /// (upstream's `powerOut[side]`, `ConnectorTileEntity.java:105-115`), by
    /// dimension name and connector position: a session mirror, because the
    /// `block_signal` hook that answers it gets no block-entity read, so the
    /// level-tick pass keeps the answer here (the integrateddynamics cable
    /// precedent). Indexed by the entry's side, the emitting face.
    power: HashMap<(&'static str, Pos), [u8; FACE_COUNT]>,
    /// The output sides each logic channel drove on its last paid tick, by
    /// controller and channel: an output removed (or a channel re-kinded)
    /// must fall silent on the next tick instead of holding its last level
    /// forever, and this set is what the pass zeroes.
    logic_outputs: HashMap<(LevelRef, Pos, usize), BTreeSet<(Pos, usize)>>,
    /// The runtime state of each logic output, by controller, channel,
    /// connector and side: upstream keeps it on the connector's settings and
    /// saves it in its NBT (`RSOutput.java:36-41`, `:244-258`), but a
    /// block-entity write inside a tick is reverted at this pin, so the port
    /// keeps it here (the round-robin offsets' precedent); it starts fresh
    /// on load, as the jar's constructor does.
    logic_state: HashMap<(LevelRef, Pos, usize, Pos, usize), LogicOutputState>,
    /// The redstone pulse counter at each connector a gate consults:
    /// upstream's `ConnectorTileEntity.pulseCounter`, which rises on each
    /// 0 -> >0 edge of the connector's power (`:156-162`). Session state:
    /// upstream saves it in the connector's NBT, but a block-entity write
    /// inside the tick is reverted at this pin.
    pulses: HashMap<(LevelRef, Pos), PulseCounter>,
    /// Each gated entry's previous pulse count, upstream's
    /// `AbstractConnectorSettings.prevPulse` (saved in its NBT upstream):
    /// session state for the same reason, so it starts equal to the counter
    /// on load instead of firing a false pulse.
    prev_pulses: HashMap<(LevelRef, Pos, usize, Pos, usize), u32>,
    /// The controller's derived colour mask, upstream's `ControllerData.colors`
    /// (recomputed every tick from the enabled channels' `getColors()`,
    /// `TileEntityController.java:295-307`): session state, because a
    /// block-entity write inside the tick is reverted at this pin. It starts at
    /// 0 on load, where the jar's saved value would persist until the first tick.
    colours: HashMap<(LevelRef, Pos), u16>,
    /// Each logic channel's sensor-derived colour mask from its last tick,
    /// upstream's `LogicChannelSettings.colors` field (saved in its NBT there).
    logic_colours: HashMap<(LevelRef, Pos, usize), u16>,
    /// Redstone proxies queued by their block-entity tick for the
    /// level-tick mirror pass (their saved level re-enters the power
    /// map after a relaunch, when the session mirror is empty).
    pending_proxies: HashMap<LevelRef, BTreeSet<Pos>>,
    /// Open controller screens by player: window id, controller
    /// position and dimension id (the elevatorid options-menu pattern).
    menus: HashMap<u128, (i32, Pos, String)>,
    /// Open connector screens by player: window id, connector
    /// position and dimension id.
    conn_menus: HashMap<u128, (i32, Pos, String)>,
    /// The controller screen's channel clipboard, upstream's system clipboard
    /// for a copied channel (`GuiController.toClipboard`): one saved channel
    /// for every screen. Session state like the offsets; a `Channel` clone
    /// keeps the whole settings object, which `Channel::save`/`load` would not
    /// (they write the entries of one kind only, not the kind, mode, name or
    /// switch).
    channel_clipboard: Option<Channel>,
    /// The last 10-tick publish cycle each wireless router paid for, by
    /// router position: upstream pays `Config.wirelessRouterRfPerChannel`
    /// out of the router's own buffer on every cycle it publishes; the port
    /// pays when the bridge is resolved and remembers the cycle so one cycle
    /// is paid once. Session state: the buffer is saved, the cycle record is
    /// not (the jar's `counter` restarts on load too).
    publish_cycles: HashMap<(LevelRef, Pos), u64>,
}

impl Controllers {
    /// Note `pos` as a controller of `level`, queued for this tick's pass.
    fn push(&mut self, level: LevelRef, pos: Pos) {
        self.pending.entry(level).or_default().insert(pos);
        self.known.entry(level).or_default().insert(pos);
    }

    /// The controllers queued for `level`, in position order (empty afterwards).
    pub(crate) fn take(&mut self, level: LevelRef) -> BTreeSet<Pos> {
        self.pending.remove(&level).unwrap_or_default()
    }

    /// Note a redstone proxy's tick for the level-tick mirror pass.
    fn push_proxy(&mut self, level: LevelRef, pos: Pos) {
        self.pending_proxies.entry(level).or_default().insert(pos);
    }

    /// The publish cycle the wireless router at `pos` last paid for.
    fn paid_publish_cycle(&self, level: LevelRef, pos: Pos) -> Option<u64> {
        self.publish_cycles.get(&(level, pos)).copied()
    }

    /// Remember that the wireless router at `pos` paid its publish cost for
    /// `cycle`.
    fn remember_publish_cycle(&mut self, level: LevelRef, pos: Pos, cycle: u64) {
        self.publish_cycles.insert((level, pos), cycle);
    }

    /// The proxies queued for `level`, in position order (empty afterwards).
    fn take_proxies(&mut self, level: LevelRef) -> BTreeSet<Pos> {
        self.pending_proxies.remove(&level).unwrap_or_default()
    }

    /// Channel `channel`'s round-robin offset for the controller at `pos`.
    pub(crate) fn offset(&self, level: LevelRef, pos: Pos, channel: usize) -> usize {
        self.offsets
            .get(&(level, pos, channel))
            .copied()
            .unwrap_or(0)
    }

    /// The controller at `pos`'s derived colour mask, as its last tick left it.
    fn colour_mask_at(&self, level: LevelRef, pos: Pos) -> u16 {
        self.colours.get(&(level, pos)).copied().unwrap_or(0)
    }

    /// Remember the controller's derived colour mask for the next tick.
    fn remember_colour_mask(&mut self, level: LevelRef, pos: Pos, mask: u16) {
        self.colours.insert((level, pos), mask);
    }

    /// Logic channel `channel`'s colour mask from its last tick.
    fn logic_colours_at(&self, level: LevelRef, pos: Pos, channel: usize) -> u16 {
        self.logic_colours
            .get(&(level, pos, channel))
            .copied()
            .unwrap_or(0)
    }

    /// Remember a logic channel's sensor-derived colour mask.
    fn remember_logic_colours(&mut self, level: LevelRef, pos: Pos, channel: usize, mask: u16) {
        self.logic_colours.insert((level, pos, channel), mask);
    }

    /// Recompute the controller at `pos`'s colour mask from its channels, as
    /// upstream's tick does after its channel loop
    /// (`TileEntityController.java:295-307`): every enabled channel's
    /// `getColors()` ORed, which only the logic channel fills (its last tick's
    /// sensor bits). A disabled channel contributes nothing, as upstream's
    /// loop never reaches `newcolors |= …` for it.
    fn derive_colour_mask(&mut self, level: LevelRef, pos: Pos, controller: &Controller) {
        let mut channels = Vec::with_capacity(MAX_CHANNELS);
        for (index, channel) in controller.channels() {
            if !channel.enabled() {
                continue;
            }
            channels.push((channel.kind(), self.logic_colours_at(level, pos, index)));
        }
        self.remember_colour_mask(level, pos, controller_colors(channels.into_iter()));
    }

    /// Remember `offset` as channel `channel`'s round-robin offset.
    pub(crate) fn remember_offset(
        &mut self,
        level: LevelRef,
        pos: Pos,
        channel: usize,
        offset: usize,
    ) {
        self.offsets.insert((level, pos, channel), offset);
    }

    /// One item extractor's cursor, created at its seed on first use.
    fn extract_cursor(&mut self, key: (LevelRef, Pos, usize, Pos)) -> &mut ExtractCursor {
        let connector = key.3;
        self.extract_cursors
            .entry(key)
            .or_insert_with(|| ExtractCursor::new(connector))
    }

    /// Paid operation attempts of the controller at `pos` this session.
    fn operations(&self, level: LevelRef, pos: Pos) -> u64 {
        self.operations.get(&(level, pos)).copied().unwrap_or(0)
    }

    /// Add `attempts` paid operations to the controller at `pos`.
    fn note_operations(&mut self, level: LevelRef, pos: Pos, attempts: u64) {
        *self.operations.entry((level, pos)).or_insert(0) += attempts;
    }

    /// The power the connector at `pos` in `dimension` currently emits on
    /// each face (all dark when it never drove an output).
    fn power_at(&self, dimension: &'static str, pos: Pos) -> [u8; FACE_COUNT] {
        self.power
            .get(&(dimension, pos))
            .copied()
            .unwrap_or([0; FACE_COUNT])
    }

    /// Set the power `pos` emits on `side`; answers whether the answer changed.
    fn set_power(&mut self, dimension: &'static str, pos: Pos, side: usize, value: u8) -> bool {
        let faces = self.power.entry((dimension, pos)).or_default();
        let changed = faces[side] != value;
        faces[side] = value;
        changed
    }

    /// Replace what one logic channel drives with `now`, answering what it
    /// drove last tick (so the pass can silence the sides it no longer owns).
    fn replace_logic_outputs(
        &mut self,
        level: LevelRef,
        pos: Pos,
        channel: usize,
        now: BTreeSet<(Pos, usize)>,
    ) -> BTreeSet<(Pos, usize)> {
        self.logic_outputs
            .insert((level, pos, channel), now)
            .unwrap_or_default()
    }

    /// The runtime state of one logic output, created fresh on first use.
    fn logic_state(
        &mut self,
        level: LevelRef,
        pos: Pos,
        channel: usize,
        connector: Pos,
        side: usize,
    ) -> &mut LogicOutputState {
        self.logic_state
            .entry((level, pos, channel, connector, side))
            .or_default()
    }

    /// Observe the power reaching the connector at `pos` and answer its pulse
    /// count (upstream's `pulseCounter`, one per rising edge).
    fn observe_pulse(&mut self, level: LevelRef, pos: Pos, power: i32) -> u32 {
        self.pulses.entry((level, pos)).or_default().observe(power)
    }

    /// One gated entry's previous pulse count (upstream's `prevPulse`).
    fn prev_pulse(&self, key: (LevelRef, Pos, usize, Pos, usize)) -> u32 {
        self.prev_pulses.get(&key).copied().unwrap_or(0)
    }

    /// Remember one gated entry's consumed pulse count.
    fn set_prev_pulse(&mut self, key: (LevelRef, Pos, usize, Pos, usize), value: u32) {
        self.prev_pulses.insert(key, value);
    }

    /// Every controller of `level` seen so far, in position order.
    fn known(&self, level: LevelRef) -> Vec<Pos> {
        self.known
            .get(&level)
            .map(|positions| positions.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Forget the controllers of `level` that no longer hold a controller block, and keep the
    /// set at its cap: a player can place and remove controllers for a whole session, and the
    /// readout's index is not a place for that history to live. Their round-robin offsets go
    /// with them.
    fn prune(&mut self, level: LevelRef, still_there: impl Fn(Pos) -> bool) {
        if let Some(known) = self.known.get_mut(&level) {
            prune_known(known, still_there, MAX_KNOWN_CONTROLLERS);
            if known.is_empty() {
                self.known.remove(&level);
            }
        }
        let live = self.known.get(&level);
        self.offsets.retain(|(offset_level, pos, _), _| {
            *offset_level != level || live.is_some_and(|live| live.contains(pos))
        });
        self.extract_cursors.retain(|(cursor_level, pos, _, _), _| {
            *cursor_level != level || live.is_some_and(|live| live.contains(pos))
        });
        self.operations.retain(|(ops_level, pos), _| {
            *ops_level != level || live.is_some_and(|live| live.contains(pos))
        });
        self.logic_outputs.retain(|(out_level, pos, _), _| {
            *out_level != level || live.is_some_and(|live| live.contains(pos))
        });
        self.logic_state.retain(|(state_level, pos, _, _, _), _| {
            *state_level != level || live.is_some_and(|live| live.contains(pos))
        });
        // The per-entry pulse memory is controller-keyed like the logic state;
        // the per-connector counters are keyed by the connector itself (the
        // `power` mirror's shape) and live for the session.
        self.prev_pulses.retain(|(prev_level, pos, _, _, _), _| {
            *prev_level != level || live.is_some_and(|live| live.contains(pos))
        });
    }
}

/// The part attached to the controller's block entity type: it makes a
/// controller tick, and its tick only queues it for the level tick's end.
pub(crate) struct ControllerEntity {
    controllers: Arc<Mutex<Controllers>>,
}

impl ControllerEntity {
    pub(crate) fn new(controllers: Arc<Mutex<Controllers>>) -> ControllerEntity {
        ControllerEntity { controllers }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ControllerEntity {}

/// The part attached to the advanced connector's block entity type: it never
/// ticks (the connector's FE buffer is passive storage, as upstream's
/// `energy` int is), it only makes the entity exist so the declared energy
/// buffer has its saved compound to live in — the fluxnetworks buffer
/// precedent of a part per declared buffer block.
pub(crate) struct AdvancedConnectorEntity;

/// The part attached to the router's block entity type: it never ticks
/// (the published colour is passive saved state, written by `/xnet
/// publish`), it only makes the entity exist so that state has a
/// compound to live in — the advanced connector precedent.
pub(crate) struct RouterEntity;

/// The part attached to the wireless router's block entity type: it
/// never ticks in this port (upstream tick-publishes into a global
/// registry every 10 ticks paid per channel; the reduced model resolves
/// the bridge from the saved published colour and pays that cycle's cost
/// from the router's own saved FE buffer), it only makes the entity
/// exist so that state has a compound to live in.
pub(crate) struct WirelessRouterEntity;

#[mod_api::horizon_part]
impl BlockPart for AdvancedConnectorEntity {}

#[mod_api::horizon_part]
impl BlockPart for RouterEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for RouterEntity {}

#[mod_api::horizon_part]
impl BlockPart for WirelessRouterEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for WirelessRouterEntity {}

/// The part attached to the facade's block entity type: it never
/// ticks; the entity only saves the fitted colour and mimic block
/// (`/xnet facade` writes them).
pub(crate) struct FacadeEntity;

#[mod_api::horizon_part]
impl BlockPart for FacadeEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for FacadeEntity {}

/// The part attached to the connectors' block entity types: it never
/// ticks; the entity saves the connector's name and its six enabled sides
/// (upstream's `ConnectorData`, written by `/xnet name` and `/xnet side`
/// from the connector GUI's text field and direction toggles).
pub(crate) struct ConnectorEntity;

#[mod_api::horizon_part]
impl BlockPart for ConnectorEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for ConnectorEntity {}

/// The part attached to the redstone proxies' shared block entity
/// type: it ticks only to queue the proxy for the level-tick mirror
/// pass, which re-reads its saved level into the power map the
/// signal part answers from.
#[derive(Default)]
pub(crate) struct ProxyEntity {
    controllers: Arc<Mutex<Controllers>>,
}

impl ProxyEntity {
    pub(crate) fn new(controllers: Arc<Mutex<Controllers>>) -> ProxyEntity {
        ProxyEntity { controllers }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ProxyEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for ProxyEntity {
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        self.controllers
            .lock()
            .expect("the proxy queue lock is held for one insert")
            .push_proxy(level, event.pos);
    }
}

/// The click part on the controller block: a right click (item in hand
/// or empty) opens its screen (upstream's controller GUI open).
pub(crate) struct ControllerClick {
    controllers: Arc<Mutex<Controllers>>,
}

impl ControllerClick {
    pub(crate) fn new(controllers: Arc<Mutex<Controllers>>) -> ControllerClick {
        ControllerClick { controllers }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ControllerClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        open_controller_screen(host, &self.controllers, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_controller_screen(host, &self.controllers, event.click)
    }
}

/// The placement part on the controller block: it sets the block's `facing`
/// from the placer's direction (`BaseBlock.getStateForPlacement` in McJtyLib,
/// `RotationType.ROTATION` -> `OrientationTools.getFacingFromEntity`), so the
/// front of the model turns toward the player who placed it.
pub(crate) struct ControllerPlacement;

#[mod_api::horizon_part]
impl BlockPart for ControllerPlacement {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let face = match event.context.source {
            mod_api::PlacementSource::Player { yaw, .. } => controller_facing(yaw),
            // A directional placer (a dispenser) has no view angle; upstream's
            // null-player branch faces north, and the non-exhaustive enum's
            // future sources keep that default.
            _ => NORTH,
        };
        level
            .state_with_property(event.state, "facing", FACE_NAMES[face])
            .map(Some)
    }
}

/// The placement part on the wireless router block: it saves the placing
/// player as the router's owner (upstream's `getOwnerUUID`, which the
/// wireless channel key carries at publish time), so a player's own
/// publication is private to them until `/xnet access` makes it public.
pub(crate) struct WirelessRouterPlacement;

#[mod_api::horizon_part]
impl BlockPart for WirelessRouterPlacement {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(placer) = event.placer else {
            return;
        };
        let Some(uuid) = placer.known_uuid(host) else {
            return;
        };
        let Some(entity) = host.block_entity(event.level, event.pos) else {
            return;
        };
        let mut data = Compound::new();
        // The UUID as 32 lowercase hex digits: one stable text form the
        // pairing compares and `/xnet owner` accepts back.
        let hex = format!("{uuid:032x}");
        data.insert(OWNER_KEY.into(), Tag::String(hex.as_str().into()));
        let _ = entity.merge_data(host, data);
    }
}

/// The click part on every connector block: a right click opens that
/// connector's screen (upstream's `GuiConnector` open).
pub(crate) struct ConnectorClick {
    controllers: Arc<Mutex<Controllers>>,
}

impl ConnectorClick {
    pub(crate) fn new(controllers: Arc<Mutex<Controllers>>) -> ConnectorClick {
        ConnectorClick { controllers }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ConnectorClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        open_connector_screen(host, &self.controllers, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        open_connector_screen(host, &self.controllers, event.click)
    }
}

/// Whether `pos` holds a connector of any colour or kind (the blocks
/// the connector screen attaches to).
fn is_connector_at(host: &dyn Host, keys: &Keys, level: LevelRef, pos: Pos) -> bool {
    let Some(block) = level.block(host, pos) else {
        return false;
    };
    block == keys.connector
        || block == keys.connector_red
        || block == keys.connector_yellow
        || block == keys.connector_green
        || block == keys.connector_routing
        || keys.is_advanced(block)
}

/// Whether one side of the connector at `pos` is enabled: the bit in its
/// saved mask (upstream's `ConnectorData.enabled` read through
/// `ConnectorTileEntity.isEnabled`).
fn side_enabled_at(host: &dyn Host, level: LevelRef, pos: Pos, face: usize) -> bool {
    side_enabled(connector_mask_at(host, level, pos), face)
}

/// The block-entity key a connector saves its six enabled sides under
/// (upstream's `ConnectorData.enabled` byte, `Constants.TAG_ENABLED`).
const CONNECTOR_SIDES_KEY: &str = "enabled";

/// The enabled-side mask saved on the connector at `pos`: all six sides on
/// when the key is absent (upstream's `ConnectorData.EMPTY`), only the six
/// side bits kept from a saved value.
fn connector_mask_at(host: &dyn Host, level: LevelRef, pos: Pos) -> u8 {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host))
        .and_then(|data| match data.get(&CONNECTOR_SIDES_KEY.into()) {
            Some(Tag::Byte(value)) => Some(i64::from(*value)),
            Some(Tag::Short(value)) => Some(i64::from(*value)),
            Some(Tag::Int(value)) => Some(i64::from(*value)),
            Some(Tag::Long(value)) => Some(*value),
            _ => None,
        });
    saved_sides(saved)
}

/// Save one connector's enabled-side mask, merging only that key (as
/// `/xnet name` merges the name): the connector's other data is untouched.
fn write_connector_mask(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, mask: u8) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    let mut data = Compound::new();
    data.insert(
        CONNECTOR_SIDES_KEY.into(),
        Tag::Byte(i8::try_from(mask & CONNECTOR_SIDES).unwrap_or(0x3f)),
    );
    entity.merge_data(host, data).is_ok()
}

/// Set one connector side on or off: the saved mask bit (upstream's
/// `ConnectorData.enabled`, the state) and the block's visual arm (upstream
/// derives the arm from the same mask in `calculateState`). The mask is
/// written first; the arm is only its display at this port. Answers the new
/// state, or `None` when the connector refused the write.
fn set_connector_side(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    face: usize,
    on: bool,
) -> Option<bool> {
    let next = side_with(connector_mask_at(host, level, pos), face, on);
    if !write_connector_mask(host, level, pos, next) {
        return None;
    }
    let _ = host.set_block_property(pos, FACE_NAMES[face], if on { "true" } else { "false" });
    Some(side_enabled(next, face))
}

/// The connector screen items: the first row's slots 0..6 are the six faces,
/// lime dye for an enabled side, gray dye for a disabled one; the second row's
/// slots 9..14 are the same sides' filter ghost slots, each showing the first
/// filter entry of the item channel entries that name it.
fn connector_screen_items(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    controllers: &Mutex<Controllers>,
) -> Vec<Option<ItemStack>> {
    let mut items: Vec<Option<ItemStack>> = vec![None; usize::from(CONNECTOR_MENU_ROWS) * 9];
    for (face, slot) in items.iter_mut().take(FACE_COUNT).enumerate() {
        let id = side_slot_item(side_enabled_at(host, level, pos, face));
        if let Ok(parsed) = Identifier::parse(id)
            && let Some(key) = host.item_key(&parsed)
        {
            *slot = Some(ItemStack::of(key));
        }
    }
    for face in 0..FACE_COUNT {
        let Some(id) = connector_side_filter(host, level, pos, controllers, face) else {
            continue;
        };
        if let Ok(parsed) = Identifier::parse(&id)
            && let Some(key) = host.item_key(&parsed)
        {
            items[CONNECTOR_FILTER_SLOT_START + face] = Some(ItemStack::of(key));
        }
    }
    items
}

/// The item one connector side's filter ghost slot shows: the first filter
/// entry of the first item channel entry naming that side, across the
/// controllers the level tick has seen (upstream keeps the per-side settings
/// on the controller's channel connector map).
fn connector_side_filter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    controllers: &Mutex<Controllers>,
    face: usize,
) -> Option<String> {
    let keys = keys(host)?;
    for controller_pos in known_controllers(host, &keys, level, controllers) {
        let Some(controller) = controller_at(host, &keys, level, controller_pos) else {
            continue;
        };
        for (_, channel) in controller.channels() {
            if let Some(item) = channel
                .entry(pos, face)
                .and_then(ItemSettings::first_filter)
            {
                return Some(item.to_string());
            }
        }
    }
    None
}

/// Write one connector side's filter ghost slot: every item channel entry
/// naming that side (across the controllers the level tick has seen) takes
/// `item` into its filter list, or loses its list for `None`; each edited
/// channel's round-robin offset restarts, as upstream's `update` resets it.
/// Answers whether any entry was written.
fn write_connector_filter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    controllers: &Mutex<Controllers>,
    face: usize,
    item: Option<&str>,
) -> bool {
    let Some(keys) = keys(host) else {
        return false;
    };
    let mut targets = Vec::new();
    for controller_pos in known_controllers(host, &keys, level, controllers) {
        let Some(controller) = controller_at(host, &keys, level, controller_pos) else {
            continue;
        };
        for (index, channel) in controller.channels() {
            if channel.entry(pos, face).is_some() {
                targets.push((controller_pos, index));
            }
        }
    }
    let mut written = false;
    for (controller_pos, index) in targets {
        let edited = edit_channel(host, level, controller_pos, index, |channel| {
            let settings = channel.entry(pos, face)?.clone();
            let settings = match item {
                Some(item) => settings.with_filter(item),
                None => settings.without_filters(),
            };
            Some(channel.with_entry(Entry {
                connector: pos,
                side: face,
                settings,
            }))
        });
        if edited.is_ok() {
            reset_offset(controllers, level, controller_pos, index);
            written = true;
        }
    }
    written
}

/// Flip one connector side's transfer mode: every item channel entry naming
/// that side (across the controllers the level tick has seen) switches
/// insert <-> extract, upstream's `TAG_MODE` choice of the per-side connector
/// editor. Each edited channel's round-robin offset restarts, as upstream's
/// `update` resets it. Answers whether any entry was written.
fn write_connector_mode(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    controllers: &Mutex<Controllers>,
    face: usize,
) -> bool {
    let Some(keys) = keys(host) else {
        return false;
    };
    let mut targets = Vec::new();
    for controller_pos in known_controllers(host, &keys, level, controllers) {
        let Some(controller) = controller_at(host, &keys, level, controller_pos) else {
            continue;
        };
        for (index, channel) in controller.channels() {
            if channel.entry(pos, face).is_some() {
                targets.push((controller_pos, index));
            }
        }
    }
    let mut written = false;
    for (controller_pos, index) in targets {
        let edited = edit_channel(host, level, controller_pos, index, |channel| {
            Some(channel.with_side_mode_flipped(pos, face))
        });
        if edited.is_ok() {
            reset_offset(controllers, level, controller_pos, index);
            written = true;
        }
    }
    written
}

/// Cycle one connector side's priority: every item channel entry naming that
/// side (across the controllers the level tick has seen) advances one step of
/// the connector screen's 0..9 widget cycle, upstream's `TAG_PRIORITY` field
/// of the per-side connector editor. The channel re-sorts its inserters by
/// priority on every operation, so the next window reads the new order; the
/// round-robin offset is left alone, as upstream's `update` leaves it.
/// Answers whether any entry was written.
fn write_connector_priority(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    controllers: &Mutex<Controllers>,
    face: usize,
) -> bool {
    let Some(keys) = keys(host) else {
        return false;
    };
    let mut targets = Vec::new();
    for controller_pos in known_controllers(host, &keys, level, controllers) {
        let Some(controller) = controller_at(host, &keys, level, controller_pos) else {
            continue;
        };
        for (index, channel) in controller.channels() {
            if channel.entry(pos, face).is_some() {
                targets.push((controller_pos, index));
            }
        }
    }
    let mut written = false;
    for (controller_pos, index) in targets {
        let edited = edit_channel(host, level, controller_pos, index, |channel| {
            Some(channel.with_side_priority_cycled(pos, face))
        });
        if edited.is_ok() {
            written = true;
        }
    }
    written
}

/// Open the clicked connector's screen on the server.
fn open_connector_screen(
    host: &mut dyn ServerHost,
    controllers: &Mutex<Controllers>,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let dimension = click.dimension.key().id();
    let level = host.level(dimension)?;
    let keys = keys(host)?;
    if !is_connector_at(host, &keys, level, click.pos) {
        return None;
    }
    let items = connector_screen_items(host, level, click.pos, controllers);
    let window = match host.open_menu(
        click.player,
        CONNECTOR_MENU_ROWS,
        Text::literal("XNet Connector"),
        items,
        MenuReplace::CloseFirst,
    ) {
        Ok(Some(window)) => window,
        _ => return None,
    };
    controllers
        .lock()
        .expect("the menu lock is held for one insert")
        .conn_menus
        .insert(click.player, (window, click.pos, dimension.to_owned()));
    Some(InteractionResult::SuccessServer)
}

/// A connector screen click: on a side slot, the plain click toggles the bound
/// side's arm property (upstream's `CMD_ENABLE` direction toggles), the
/// shift-left click flips that side's transfer mode (upstream's `TAG_MODE`
/// INS/EXT choice) and the shift-right click cycles its priority (upstream's
/// `TAG_PRIORITY` integer field); on a filter ghost slot, write the held or
/// carried item on that side's entry (the right click clears it), upstream's
/// per-side ghost filter grid. The menu is redrawn after either.
pub(crate) fn on_connector_menu_clicked(
    host: &mut dyn ServerHost,
    controllers: &Mutex<Controllers>,
    event: &MenuClickedEvent,
) {
    let bound = controllers
        .lock()
        .expect("the menu lock is held for one read")
        .conn_menus
        .get(&event.uuid)
        .cloned();
    let Some((window, pos, dimension)) = bound else {
        return;
    };
    if window != event.window {
        return;
    }
    let Some(menu) = host.menu(event.uuid, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    let Some(MenuSlotBacking::Native(index)) = menu.slot_backing(host, slot) else {
        return;
    };
    let index = i32::try_from(index).unwrap_or(-1);
    let Some(level) = host.level(&dimension) else {
        return;
    };
    if let Some(face) = screen_side(index) {
        if side_priority_click(event.button, event.mode) {
            if !write_connector_priority(host, level, pos, controllers, face) {
                return;
            }
        } else if side_mode_click(event.button, event.mode) {
            if !write_connector_mode(host, level, pos, controllers, face) {
                return;
            }
        } else {
            let next = toggle_side(side_enabled_at(host, level, pos, face));
            if set_connector_side(host, level, pos, face, next).is_none() {
                return;
            }
        }
    } else if let Some(face) = screen_connector_filter_slot(index) {
        // The slot's source: the click's carried stack, or the held item when
        // the cursor is empty (as on the controller screen).
        let carried = menu
            .carried(host)
            .flatten()
            .map(|stack| stack.item().id(host));
        let source = match carried {
            Some(id) => Some(id),
            None => held_item_at(host, event.uuid),
        };
        let Some(action) = filter_click(event.button, event.mode, source.is_some()) else {
            return;
        };
        let item = match action {
            FilterClick::Add => source.as_deref(),
            FilterClick::Clear => None,
        };
        if !write_connector_filter(host, level, pos, controllers, face, item) {
            return;
        }
    } else {
        return;
    }
    let items = connector_screen_items(host, level, pos, controllers);
    let _ = host.menu_set_items(event.uuid, window, items);
}

/// A connector screen close: forget its binding for that window only.
pub(crate) fn on_connector_menu_closed(controllers: &Mutex<Controllers>, event: &MenuClosedEvent) {
    let mut guard = controllers
        .lock()
        .expect("the menu lock is held for one forget");
    if guard
        .conn_menus
        .get(&event.uuid)
        .is_some_and(|(window, _, _)| *window == event.window)
    {
        guard.conn_menus.remove(&event.uuid);
    }
}

/// The item in the clicked player's main hand: the filter ghost slot's source
/// when the cursor is empty.
fn held_item_at(host: &dyn ServerHost, uuid: u128) -> Option<String> {
    let player = host.player(uuid)?;
    let selected = player.selected_slot(host)?;
    let slots: Vec<(u32, String)> = player
        .inventory_slots(host)?
        .into_iter()
        .map(|(slot, stack)| (slot, stack.item().id(host)))
        .collect();
    held_item(&slots, selected).map(|id| id.to_string())
}

/// The screen items for a controller: the first row is one slot per channel,
/// the item encoding its kind (an unused channel is empty); the second row is
/// one filter ghost slot per channel, the item its first filter entry; the
/// third row is the controller's four indexed filter slots, each showing its
/// first entry.
fn screen_items(host: &dyn ServerHost, controller: &Controller) -> Vec<Option<ItemStack>> {
    let mut items: Vec<Option<ItemStack>> = vec![None; INDEX_SLOT_START + INDEXED_FILTER_SLOTS];
    for (index, channel) in controller.channels() {
        if let Some(id) = channel_slot_item(channel.kind())
            && let Ok(parsed) = Identifier::parse(id)
            && let Some(key) = host.item_key(&parsed)
        {
            items[index] = Some(ItemStack::of(key));
        }
        if let Some(id) = channel.filter_slot_item()
            && let Ok(parsed) = Identifier::parse(id)
            && let Some(key) = host.item_key(&parsed)
        {
            items[FILTER_SLOT_START + index] = Some(ItemStack::of(key));
        }
    }
    for (slot, entries) in controller.indexed_filters().iter().enumerate() {
        if let Some(id) = entries.first()
            && let Ok(parsed) = Identifier::parse(id)
            && let Some(key) = host.item_key(&parsed)
        {
            items[INDEX_SLOT_START + slot] = Some(ItemStack::of(key));
        }
    }
    items
}

/// Open the clicked controller's screen on the server: a three-row menu whose
/// first row is its channels, second row their filter ghost slots and third
/// row the four indexed filter ghost slots (upstream's `GuiController` plus
/// its filter-module slots, reduced). The click is consumed only when the menu
/// actually opened.
fn open_controller_screen(
    host: &mut dyn ServerHost,
    controllers: &Mutex<Controllers>,
    click: &BlockClick<'_>,
) -> Option<InteractionResult> {
    let dimension = click.dimension.key().id();
    let level = host.level(dimension)?;
    let keys = keys(host)?;
    let controller = controller_at(host, &keys, level, click.pos)?;
    let items = screen_items(host, &controller);
    let window = match host.open_menu(
        click.player,
        MENU_ROWS,
        Text::literal("XNet Controller"),
        items,
        MenuReplace::CloseFirst,
    ) {
        Ok(Some(window)) => window,
        _ => return None,
    };
    controllers
        .lock()
        .expect("the menu lock is held for one insert")
        .menus
        .insert(click.player, (window, click.pos, dimension.to_owned()));
    Some(InteractionResult::SuccessServer)
}

/// A screen click: on a channel slot, cycle the bound channel's kind on the
/// left button, flip its own switch on the right, flip its distribution mode
/// on a shift click, copy or paste on a shift-right click and remove it (back
/// to none, dropping its entries) on the middle click; on a filter
/// ghost slot, add the carried item on a left click, empty the filter on a
/// left click without one or on a right click, advance the item entries'
/// index choice (Off/1/2/3/4) on a shift click, drop the shown entry on a
/// shift-right click and flip every item side's blacklist on the middle
/// click; on an indexed filter ghost
/// slot, the same add/clear click rule writing the controller's indexed
/// filter. Every edit goes through the same save path `/xnet channel`,
/// `/xnet filter` and `/xnet indexfilter` use, then the menu is redrawn.
/// Clicks that are not channel or filter slots (the player's inventory below
/// the menu) change nothing.
pub(crate) fn on_menu_clicked(
    host: &mut dyn ServerHost,
    controllers: &Mutex<Controllers>,
    event: &MenuClickedEvent,
) {
    let bound = controllers
        .lock()
        .expect("the menu lock is held for one read")
        .menus
        .get(&event.uuid)
        .cloned();
    let Some((window, pos, dimension)) = bound else {
        return;
    };
    if window != event.window {
        return;
    }
    let Some(menu) = host.menu(event.uuid, window) else {
        return;
    };
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    let Some(MenuSlotBacking::Native(index)) = menu.slot_backing(host, slot) else {
        return;
    };
    let index = i32::try_from(index).unwrap_or(-1);
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let Some(keys) = keys(host) else {
        return;
    };
    if let Some(channel_index) = screen_channel(index) {
        let Some(click) = screen_click(event.button, event.mode) else {
            return;
        };
        let Some(controller) = controller_at(host, &keys, level, pos) else {
            return;
        };
        let Some((_, channel)) = controller.channels().find(|(i, _)| *i == channel_index) else {
            return;
        };
        // The clipboard gesture (shift-right): upstream's channel editor
        // copies a used channel and pastes onto an unused one.
        if click == ScreenClick::Clipboard {
            let saved = {
                controllers
                    .lock()
                    .expect("the clipboard lock is held for one read")
                    .channel_clipboard
                    .clone()
            };
            match clipboard_action(channel.kind(), saved.is_some()) {
                Some(ClipboardAction::Copy) => {
                    controllers
                        .lock()
                        .expect("the clipboard lock is held for one write")
                        .channel_clipboard = Some(channel.clone());
                    return;
                }
                Some(ClipboardAction::Paste) => {
                    let Some(saved) = saved else { return };
                    // The paste replaces the channel wholesale, as a kind
                    // change in `/xnet channel` does: the new settings restart
                    // the offset and the extract cursors, and a channel that
                    // stops being logic stops driving its outputs.
                    if edit_channel(host, level, pos, channel_index, |_| {
                        Some(pasted_channel(&saved))
                    })
                    .is_err()
                    {
                        return;
                    }
                    reset_offset(controllers, level, pos, channel_index);
                    reset_extract_cursors(controllers, level, pos, channel_index);
                    if channel.kind() == ChannelType::Logic {
                        silence_logic_outputs(host, level, controllers, pos, channel_index);
                    }
                }
                None => return,
            }
        } else {
            let (edited, was_logic) = match click {
                ScreenClick::CycleKind => {
                    let next = cycle_channel_kind(channel.kind());
                    let was_logic = channel.kind() == ChannelType::Logic;
                    (
                        edit_channel(host, level, pos, channel_index, |_| {
                            Some(Channel::new(next))
                        }),
                        was_logic,
                    )
                }
                ScreenClick::ToggleEnabled => {
                    let Some(toggled) = toggled_channel(channel) else {
                        return;
                    };
                    (
                        edit_channel(host, level, pos, channel_index, |_| Some(toggled)),
                        false,
                    )
                }
                ScreenClick::ToggleMode => {
                    let Some(toggled) = toggled_mode(channel) else {
                        return;
                    };
                    (
                        edit_channel(host, level, pos, channel_index, |_| Some(toggled)),
                        false,
                    )
                }
                ScreenClick::Remove => {
                    let was_logic = channel.kind() == ChannelType::Logic;
                    let removed = removed_channel(channel);
                    let saved = edit_channel(host, level, pos, channel_index, |_| removed);
                    (saved, was_logic)
                }
                // Handled above.
                ScreenClick::Clipboard => return,
            };
            if edited.is_err() {
                return;
            }
            reset_offset(controllers, level, pos, channel_index);
            if was_logic {
                silence_logic_outputs(host, level, controllers, pos, channel_index);
            }
        }
    } else if let Some(channel_index) = screen_filter_slot(index) {
        let edited = if index_click(event.button, event.mode) {
            // The shift click carries the item entry's Off/1/2/3/4 index
            // choice: one click on the slot forwards to every item side's
            // widget, so each side advances its own cycle.
            edit_channel(host, level, pos, channel_index, |channel| {
                Some(channel.with_cycled_filter_index())
            })
        } else if drop_click(event.button, event.mode) {
            // The shift-right click drops the slot's shown entry from every
            // item side's filter list: upstream's ghost slot empties on a
            // click without a carried stack, and the settings rebuild their
            // matcher from what remains.
            edit_channel(host, level, pos, channel_index, |channel| {
                Some(channel.with_first_filter_dropped())
            })
        } else if blacklist_click(event.button, event.mode) {
            // The middle click carries the `TAG_BLACKLIST` toggle: upstream's
            // item connector editor draws it beside the filter grid, and its
            // `update` stores the boolean and drops the cached matcher, so
            // every item side's filter flips at once.
            edit_channel(host, level, pos, channel_index, |channel| {
                Some(channel.with_toggled_blacklist())
            })
        } else {
            // The filter ghost slot's source: the click's carried stack (a
            // native menu moves nothing, so the cursor is still what the
            // player holds when the hook hears the click), or the held item
            // when the cursor is empty (a screen close returns the cursor
            // stack to the inventory, so a carried stack cannot reach a menu
            // opened afterwards).
            let carried = menu
                .carried(host)
                .flatten()
                .map(|stack| stack.item().id(host));
            let source = match carried {
                Some(id) => Some(id),
                None => held_item_at(host, event.uuid),
            };
            let Some(action) = filter_click(event.button, event.mode, source.is_some()) else {
                return;
            };
            let item = match action {
                FilterClick::Add => source.as_deref(),
                FilterClick::Clear => None,
            };
            edit_channel(host, level, pos, channel_index, |channel| {
                Some(channel.with_filtered(item))
            })
        };
        if edited.is_err() {
            return;
        }
        reset_offset(controllers, level, pos, channel_index);
    } else if let Some(slot) = screen_index_slot(index) {
        // The indexed filter's ghost slot, the same click rule as the channel
        // filter: a click with an item adds it to the slot, a right click (or
        // a click without one) empties it. The write merges only that slot's
        // key, the same path `/xnet indexfilter` uses, so no channel changes.
        let carried = menu
            .carried(host)
            .flatten()
            .map(|stack| stack.item().id(host));
        let source = match carried {
            Some(id) => Some(id),
            None => held_item_at(host, event.uuid),
        };
        let Some(action) = filter_click(event.button, event.mode, source.is_some()) else {
            return;
        };
        let edited = edit_indexed_filter(host, level, pos, slot, |entries| {
            indexed_filter_after(entries, action, source.as_deref())
        });
        if edited.is_err() {
            return;
        }
    } else {
        return;
    }
    let Some(updated) = controller_at(host, &keys, level, pos) else {
        return;
    };
    let _ = host.menu_set_items(event.uuid, window, screen_items(host, &updated));
}

/// A screen close: forget its binding, but only for the window it
/// named (a superseded window's close must not drop the live one).
pub(crate) fn on_menu_closed(controllers: &Mutex<Controllers>, event: &MenuClosedEvent) {
    let mut guard = controllers
        .lock()
        .expect("the menu lock is held for one forget");
    if guard
        .menus
        .get(&event.uuid)
        .is_some_and(|(window, _, _)| *window == event.window)
    {
        guard.menus.remove(&event.uuid);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AdvancedConnectorEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for ControllerEntity {
    /// A controller ticks, so the level tick's end can run its channels.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One controller tick: queue it for the level tick's end. The tick itself
    /// writes no block entity data; the pass at the end of the tick does.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = level_in_place(host) else {
            return;
        };
        // Only this expression runs under the lock: one insert on the port's own
        // state, which cannot panic and so cannot poison it.
        self.controllers
            .lock()
            .expect("the controller queue lock is held for one insert")
            .push(level, event.pos);
    }
}

/// The level the server is ticking now: the one a block-entity tick runs in.
fn level_in_place(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|&level| level.in_place(host))
}

/// The part attached to the connector block: it answers the redstone signal
/// a logic channel's output drives on it (upstream's `ConnectorBlock`
/// `getSignal`/`getDirectSignal`, `ConnectorBlock.java:186-208`). The hook
/// is asked very often and gets no block-entity read, so it answers from the
/// pass's session mirror (`Controllers::power`), per emitting face, weak and
/// direct alike — upstream returns `powerOut` for both. Every connector is
/// a signal source, as upstream's block is, so redstone wire beside one
/// connects.
pub(crate) struct ConnectorSignal {
    controllers: Arc<Mutex<Controllers>>,
}

impl ConnectorSignal {
    pub(crate) fn new(controllers: Arc<Mutex<Controllers>>) -> ConnectorSignal {
        ConnectorSignal { controllers }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ConnectorSignal {
    fn block_signal(&self, _level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        // The hook's `face` is the side that touches the block reading it
        // (the emitting face), as `block_signal` documents.
        let normal = event.face.normal();
        let Some(face) = (0..FACE_COUNT).find(|&face| face_normal(face) == normal) else {
            return;
        };
        let dimension = event.dimension.key().id();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        // Only this expression runs under the lock: one read of the port's
        // own state.
        let power = self
            .controllers
            .lock()
            .expect("the signal lock is held for one read")
            .power_at(dimension, pos);
        event.signal = i32::from(power[face]);
    }

    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }
}

/// The five keys one channel saves under: its kind, its connector sides, its
/// distribution mode, its own enabled switch and its name (upstream's
/// `ChannelInfo` codec fields, `ChannelInfo.java:49-54`).
fn channel_keys(index: usize) -> (String, String, String, String, String) {
    (
        format!("ch{index}.type"),
        format!("ch{index}"),
        format!("ch{index}.mode"),
        format!("ch{index}.enabled"),
        format!("ch{index}.name"),
    )
}

/// The block-entity key one indexed filter slot saves under (upstream's four
/// filter module slots of the controller).
fn indexed_filter_key(slot: usize) -> String {
    format!("filter{slot}")
}

/// The string a compound holds under `name`, if it holds one.
fn text(nbt: &Compound, name: &str) -> Option<String> {
    match nbt.get(&name.into()) {
        Some(Tag::String(value)) => Some(value.to_string_lossy()),
        _ => None,
    }
}

/// The boolean a compound holds under `name`, if it holds one: upstream saves
/// `ChannelInfo.enabled` as a boolean codec field, which is a byte in NBT. A
/// missing key answers `default` (an old save keeps the behaviour it had).
fn flag(nbt: &Compound, name: &str, default: bool) -> bool {
    match nbt.get(&name.into()) {
        Some(Tag::Byte(value)) => *value != 0,
        Some(Tag::Short(value)) => *value != 0,
        Some(Tag::Int(value)) => *value != 0,
        Some(Tag::Long(value)) => *value != 0,
        _ => default,
    }
}

/// The channels a controller's block entity holds; a fresh controller has eight
/// unused ones.
fn read_controller(nbt: &Compound) -> Controller {
    let mut controller = Controller::new();
    for index in 0..MAX_CHANNELS {
        let (type_key, entries_key, mode_key, enabled_key, name_key) = channel_keys(index);
        let Some(kind) = text(nbt, &type_key).and_then(|name| ChannelType::named(&name)) else {
            continue;
        };
        if kind == ChannelType::None {
            continue;
        }
        let saved = text(nbt, &entries_key).unwrap_or_default();
        let channel = Channel::load(kind, &saved);
        // A missing mode key keeps the kind's own default (a fluid channel is
        // round robin upstream, `FluidChannelSettings.java:49`).
        let channel = match text(nbt, &mode_key).and_then(|name| ChannelMode::named(&name)) {
            Some(mode) => channel.with_mode(mode),
            None => channel,
        };
        // A missing enabled key is an old save, where every typed channel ran.
        let channel = channel.with_enabled(flag(nbt, &enabled_key, true));
        // A missing name key is an old save: the codec's own "" default.
        let channel = match text(nbt, &name_key) {
            Some(name) => channel.with_name(&name),
            None => channel,
        };
        controller = controller.with_channel(index, channel);
    }
    // The controller's four indexed filters: one comma-joined item-id list per
    // slot, absent when the slot holds none.
    for slot in 0..INDEXED_FILTER_SLOTS {
        let entries = text(nbt, &indexed_filter_key(slot))
            .map(|saved| {
                saved
                    .split(',')
                    .filter(|entry| !entry.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        controller = controller.with_indexed_filter(slot, entries);
    }
    controller
}

/// The data that sets every channel of `controller` in its block entity, in
/// merge form: an unused channel is written as `none`, which the reader skips,
/// so a merge can never leave a channel the player removed behind.
fn controller_data(controller: &Controller) -> Compound {
    let mut data = Compound::new();
    for index in 0..MAX_CHANNELS {
        let (type_key, entries_key, mode_key, enabled_key, name_key) = channel_keys(index);
        let (kind, saved, mode, enabled, name) = match controller.channel(index) {
            Some(channel) => (
                channel.kind(),
                channel.save(),
                channel.mode(),
                channel.enabled(),
                channel.name().to_string(),
            ),
            None => (
                ChannelType::None,
                String::new(),
                ChannelMode::Priority,
                false,
                String::new(),
            ),
        };
        data.insert(type_key.as_str().into(), Tag::String(kind.name().into()));
        data.insert(mode_key.as_str().into(), Tag::String(mode.name().into()));
        // Always written, like the type and mode, so a merge can never leave a
        // switched-on or -off channel behind.
        data.insert(
            enabled_key.as_str().into(),
            Tag::Byte(if enabled { 1 } else { 0 }),
        );
        // Always written too: an empty name clears a renamed channel.
        data.insert(name_key.as_str().into(), Tag::String(name.as_str().into()));
        // And the entries: a channel set back to none must clear the previous
        // kind's saved connector sides, or cycling it to item again would
        // resurrect them (upstream replaces the whole ChannelInfo).
        data.insert(
            entries_key.as_str().into(),
            Tag::String(saved.as_str().into()),
        );
    }
    // The indexed filters are always written (an empty list clears a slot), so
    // a channel edit can never leave a removed filter behind.
    for slot in 0..INDEXED_FILTER_SLOTS {
        let entries = controller.indexed_filter(slot).unwrap_or(&[]).join(",");
        data.insert(
            indexed_filter_key(slot).as_str().into(),
            Tag::String(entries.as_str().into()),
        );
    }
    data
}

/// A controller's channels, read out of its block entity; `None` when `pos`
/// holds no controller or its entity has no data yet.
/// Whether `pos` holds a block whose screen opens on a sneaking click:
/// a controller or any connector.
pub(crate) fn is_screen_block_at(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> bool {
    let Some(keys) = keys(host) else {
        return false;
    };
    level.block(host, pos) == Some(keys.controller) || is_connector_at(host, &keys, level, pos)
}

fn controller_at(host: &dyn Host, keys: &Keys, level: LevelRef, pos: Pos) -> Option<Controller> {
    if level.block(host, pos) != Some(keys.controller) {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    entity.data(host).map(|data| read_controller(&data))
}

/// The block-entity key the pin's declared energy buffer (`ModEnergyBuffer`)
/// keeps its amount under, as upstream's storage saves it: `energy`.
const ENERGY_KEY: &str = "energy";

/// The FE the energy block at `pos` holds: the saved `energy` int of its
/// block entity, clamped to `capacity` (a hand-edited save reads as what it
/// can hold, never more). The controller and the wireless router both declare
/// the pin's energy buffer, which keeps the amount under the same key.
fn energy_at(host: &dyn Host, keys: &Keys, level: LevelRef, pos: Pos, capacity: u32) -> u32 {
    let block = level.block(host, pos);
    if block != Some(keys.controller) && block != Some(keys.wireless_router) {
        return 0;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let Some(data) = entity.data(host) else {
        return 0;
    };
    let held = match data.get(&ENERGY_KEY.into()) {
        Some(Tag::Int(energy)) => i64::from(*energy),
        Some(Tag::Long(energy)) => *energy,
        _ => 0,
    };
    u32::try_from(held.clamp(0, i64::from(capacity))).unwrap_or(0)
}

/// Save `amount` as the controller at `pos`'s buffer, merging only the
/// `energy` key so the channel settings are never touched. The pass writes
/// at the level tick's end, never inside the controller's own tick (a write
/// there is reverted at this pin).
fn write_energy(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, amount: u32) {
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let mut data = Compound::new();
    data.insert(
        ENERGY_KEY.into(),
        Tag::Int(i32::try_from(amount).unwrap_or(i32::MAX)),
    );
    let _ = entity.merge_data(host, data);
}

/// Whether `pos` holds a cable or a connector, the two blocks a network is made
/// of (upstream's blob holds both; the controller is the network's provider).
fn is_wire(host: &dyn Host, keys: &Keys, level: LevelRef, pos: Pos) -> bool {
    matches!(level.block(host, pos), Some(block) if block == keys.cable || block == keys.cable_red || block == keys.cable_yellow || block == keys.cable_green || block == keys.cable_routing || block == keys.connector || block == keys.connector_red || block == keys.connector_yellow || block == keys.connector_green || block == keys.connector_routing || block == keys.facade || keys.is_advanced(block))
}

/// The block-entity key a facade saves its fitted colour under.
const FACADE_COLOUR_KEY: &str = "colour";
/// The block-entity key a facade saves its mimic block id under.
const FACADE_MIMIC_KEY: &str = "mimic";
/// The block-entity key a redstone proxy saves its level under.
const PROXY_LEVEL_KEY: &str = "level";
/// The block-entity key a connector saves its name under (upstream's
/// `ConnectorData.name`, written by the connector GUI's text field, here by
/// `/xnet name`).
const CONNECTOR_NAME_KEY: &str = "name";

/// The name saved on the connector at `pos`, or `None` when it has none
/// (upstream's default is the empty string).
fn connector_name_at(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<String> {
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    text(&data, CONNECTOR_NAME_KEY).filter(|name| !name.is_empty())
}

/// The colour saved on the facade at `pos` (its fitted cable colour;
/// upstream keeps it in the block state, the port in the entity).
fn facade_colour_at(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<CableColor> {
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    match data.get(&FACADE_COLOUR_KEY.into()) {
        Some(Tag::String(value)) => CableColor::named(&value.to_string_lossy()),
        _ => None,
    }
}

/// The level saved on the proxy at `pos`, clamped to the redstone range.
fn proxy_level_at(host: &dyn Host, level: LevelRef, pos: Pos) -> u8 {
    let Some(entity) = host.block_entity(level, pos) else {
        return 0;
    };
    let Some(data) = entity.data(host) else {
        return 0;
    };
    match data.get(&PROXY_LEVEL_KEY.into()) {
        Some(Tag::Int(level)) => clamp_proxy_level(*level),
        Some(Tag::Long(level)) => clamp_proxy_level(i32::try_from(*level).unwrap_or(15)),
        _ => 0,
    }
}

/// Re-read every queued proxy's saved level into the session power map
/// the signal parts answer from (the relaunch restore; `/xnet proxy`
/// writes the map directly when it saves).
pub(crate) fn mirror_proxies(
    host: &mut dyn ServerHost,
    level: LevelRef,
    controllers: &Mutex<Controllers>,
) {
    let queued = {
        let mut guard = controllers
            .lock()
            .expect("the proxy queue lock is held for one drain");
        guard.take_proxies(level)
    };
    if queued.is_empty() {
        return;
    }
    let Some(keys) = keys(host) else {
        return;
    };
    let dimension = host.dimension();
    let mut changed: Vec<Pos> = Vec::new();
    {
        let mut guard = controllers
            .lock()
            .expect("the signal lock is held for one mirror");
        for pos in queued {
            let block = level.block(host, pos);
            if block != Some(keys.redstone_proxy) && block != Some(keys.redstone_proxy_upd) {
                continue;
            }
            let saved = proxy_level_at(host, level, pos);
            for face in 0..FACE_COUNT {
                if guard.set_power(dimension, pos, face, saved) {
                    changed.push(pos);
                    break;
                }
            }
        }
    }
    // A changed answer notifies the neighbours, so a lamp re-reads it
    // (the logic pass precedent).
    for pos in changed {
        if let Some(state) = level.block_state(host, pos) {
            let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
        }
    }
}

/// The colour of the wire at `pos`, read off its block identity (upstream
/// colours a segment by its item at placement; this port registers
/// per-colour blocks, the blue pair keeping the original ids).
fn colour_at(host: &dyn Host, keys: &Keys, level: LevelRef, pos: Pos) -> Option<CableColor> {
    if level.block(host, pos) == Some(keys.facade) {
        return facade_colour_at(host, level, pos);
    }
    match level.block(host, pos) {
        Some(block)
            if block == keys.cable_red
                || block == keys.connector_red
                || block == keys.advanced_red =>
        {
            Some(CableColor::Red)
        }
        Some(block)
            if block == keys.cable_yellow
                || block == keys.connector_yellow
                || block == keys.advanced_yellow =>
        {
            Some(CableColor::Yellow)
        }
        Some(block)
            if block == keys.cable_green
                || block == keys.connector_green
                || block == keys.advanced_green =>
        {
            Some(CableColor::Green)
        }
        Some(block)
            if block == keys.cable_routing
                || block == keys.connector_routing
                || block == keys.advanced_routing =>
        {
            Some(CableColor::Routing)
        }
        Some(block)
            if block == keys.cable
                || block == keys.connector
                || block == keys.advanced_connector =>
        {
            Some(CableColor::Blue)
        }
        _ => None,
    }
}

/// The contiguous run of cables and connectors `start` belongs to, in a stable order, read
/// through [`walk_network`]'s visit budget. The walk stays inside `start`'s colour
/// (upstream's blob rule, `ChunkBlob.java:260`): touching networks of
/// different colours never join. The budget keeps a player-built net from
/// turning one tick into a whole-server walk.
fn network_of(host: &dyn Host, keys: &Keys, level: LevelRef, start: Pos) -> Vec<Pos> {
    let colour = colour_at(host, keys, level, start);
    walk_network(start, MAX_NETWORK_VISITS, |pos| {
        is_wire(host, keys, level, pos)
            && colour.is_some_and(|own| {
                colour_at(host, keys, level, pos).is_some_and(|at| same_network_colour(at, own))
            })
    })
}

/// The colour a controller inherits from the connector it touches
/// (upstream's `findNeighbourConnector`,
/// `TileEntityController.java:1082-1112`): the first touched connector in
/// position order, as [`controller_network`] picks its start. `None` when
/// it touches no connector (no network).
fn controller_colour(
    host: &dyn Host,
    keys: &Keys,
    level: LevelRef,
    controller: Pos,
) -> Option<CableColor> {
    let mut connectors: Vec<Pos> = (0..FACE_COUNT)
        .map(|face| step(controller, face))
        .filter(|&beside| {
            matches!(level.block(host, beside), Some(block) if block == keys.connector || block == keys.connector_red || block == keys.connector_yellow || block == keys.connector_green || block == keys.connector_routing || keys.is_advanced(block))
        })
        .collect();
    connectors.sort_unstable();
    connectors
        .first()
        .and_then(|&start| colour_at(host, keys, level, start))
}

/// The network a controller owns: the run through the connector it touches, or
/// none when it touches no connector (upstream's `findNeighbourConnector` looks
/// for a `ConnectorBlock`; a controller beside a bare cable has no network and
/// its channels never run).
fn controller_network(
    host: &dyn Host,
    keys: &Keys,
    level: LevelRef,
    controller: Pos,
) -> Option<Vec<Pos>> {
    let mut connectors: Vec<Pos> = (0..FACE_COUNT)
        .map(|face| step(controller, face))
        .filter(|&beside| {
            matches!(level.block(host, beside), Some(block) if block == keys.connector || block == keys.connector_red || block == keys.connector_yellow || block == keys.connector_green || block == keys.connector_routing || keys.is_advanced(block))
        })
        .collect();
    connectors.sort_unstable();
    let start = connectors.first().copied()?;
    Some(network_of(host, keys, level, start))
}

/// The controller at `pos`'s ERROR state, upstream's
/// `worldBlob.getNetworksAt(pos).size() > 1` (`TileEntityController.tickServer`
/// `:276-286`): the blob it owns carries a second network provider. Every
/// controller is a provider of its own network id at its position
/// (`findNeighbourConnector` -> `createNetworkProvider`, `:1082-1112`), and a
/// position's network set is the providers on its blob
/// (`ChunkBlob.fixNetworkAllocations`). The blob is the wire run through every
/// connector touching `pos` in its colour - its own segment merges all of them
/// (`ChunkBlob.createCableSegment`) - and `pos` itself is part of it too.
fn controller_in_error(
    host: &dyn Host,
    keys: &Keys,
    level: LevelRef,
    pos: Pos,
    colour: Option<CableColor>,
    controllers: &Mutex<Controllers>,
) -> bool {
    let Some(colour) = colour else {
        return false;
    };
    let mut blob: BTreeSet<Pos> = BTreeSet::new();
    for face in 0..FACE_COUNT {
        let beside = step(pos, face);
        let beside_colour = colour_at(host, keys, level, beside);
        if is_connector_at(host, keys, level, beside)
            && beside_colour.is_some_and(|at| same_network_colour(at, colour))
        {
            blob.extend(network_of(host, keys, level, beside));
        }
    }
    let known = controllers
        .lock()
        .expect("the controller list lock is held for one read")
        .known(level);
    controller_error(pos, Some(colour), &blob, known.into_iter(), |other| {
        if level.block(host, other) == Some(keys.controller) {
            controller_colour(host, keys, level, other)
        } else {
            None
        }
    })
}

/// The item tags of `item`, by name (`ItemStack.getTags`). The merged-tag
/// service answers none before the world's tags load, which reads as no tags.
fn item_tag_names(tags: &dyn Tags, item: ItemKey) -> Vec<String> {
    tags.item_tags(item)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|tag| tags.name(tag))
        .map(|name| name.to_string())
        .collect()
}

/// The item tags of every filter entry as one list, by name (upstream
/// `ItemFilterCache`'s `tagMatches`, the union over its ghost stacks). An id
/// the registry does not know contributes nothing. Empty unless tag matching
/// is on.
fn filter_tags(host: &dyn Host, settings: &ItemSettings) -> Vec<String> {
    if !settings.tags_mode() {
        return Vec::new();
    }
    let tags = host.tags();
    let mut names: Vec<String> = Vec::new();
    for id in settings.filters() {
        let Some(item) = Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) else {
            continue;
        };
        for name in item_tag_names(tags, item) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

/// A stack as the item filter's toggles read it: its id, its damage, whether
/// its components differ from the item's default, and - only when a tags
/// filter asks - its item tags.
fn filter_stack(host: &dyn Host, settings: &ItemSettings, resource: &ItemResource) -> FilterStack {
    let item = resource.item();
    let stack = resource.as_stack();
    let facts = FilterStack::of(&item.id(host))
        .with_damage(stack.damage())
        .with_custom_components(!stack.same_components(&ItemStack::of(item)));
    if settings.tags_mode() && !settings.filters().is_empty() {
        facts.with_tags(item_tag_names(host.tags(), item))
    } else {
        facts
    }
}

/// How many items a container holds that pass `settings`' filter (upstream's
/// `countItems`, which a stock-keeping count reads). An empty filter matches
/// everything, as `getMatcher` does, so a count with no filter limits the whole
/// container.
fn count_matching(
    host: &mut dyn ServerHost,
    container: &Capability<dyn ResourceHandler<ItemResource>>,
    settings: &ItemSettings,
    filters: &[Vec<String>; INDEXED_FILTER_SLOTS],
) -> u32 {
    let tags = filter_tags(host, settings);
    let indexed = indexed_filter_for(settings, filters);
    let mut total: u32 = 0;
    for slot in 0..container.size(host) {
        let Some(resource) = container.resource(host, slot) else {
            continue;
        };
        let stack = filter_stack(host, settings, &resource);
        if settings.matches_with_index(&stack, &tags, indexed) {
            total = total.saturating_add(container.amount(host, slot));
        }
    }
    total
}

/// One extractor's operation: the channel it belongs to, its connector sides, the
/// controller's live network, the destination order this operation tries and
/// the controller's remaining FE, which each paid attempt deducts from.
struct Operation<'a> {
    level: LevelRef,
    network: &'a BTreeSet<Pos>,
    routed_network: &'a BTreeSet<Pos>,
    entries: &'a [Entry],
    plan: &'a [usize],
    energy: &'a mut u32,
    /// The channel's identity, for the redstone gate's per-entry session state.
    controllers: &'a Mutex<Controllers>,
    controller: Pos,
    channel: usize,
    /// The controller's four indexed filters, which an entry's `filterIndex`
    /// matches through.
    indexed_filters: &'a [Vec<String>; INDEXED_FILTER_SLOTS],
}

/// One channel of one controller, for this tick: where it lives, its network and the
/// session state its round-robin offset is kept in.
struct ChannelRun<'a> {
    level: LevelRef,
    network: &'a BTreeSet<Pos>,
    keys: &'a Keys,
    controller: Pos,
    index: usize,
    controllers: &'a Mutex<Controllers>,
    game_time: u64,
    energy: &'a mut u32,
    /// The controller's four indexed filters, read with its channels.
    indexed_filters: &'a [Vec<String>; INDEXED_FILTER_SLOTS],
}

/// Run one extractor's operation: the first matching slot whose items a destination
/// accepts, up to what the settings say one operation carries (`StackMode`), handed
/// to the channel's inserters in the operation's plan order. An item no destination
/// accepts stays where it is, and the next matching slot is tried, as upstream's
/// `tickItemHandler` does. Returns how many destinations accepted something (which
/// advances a round-robin channel's offset) and how many candidate attempts were
/// paid for: upstream pays `controllerOperationRFT` before each attempt, moves
/// nothing or not, and stops the extractor when the buffer cannot pay
/// (`ItemChannelSettings.java:304-316`).
fn run_operation(
    host: &mut dyn ServerHost,
    operation: &mut Operation<'_>,
    index: usize,
) -> (usize, u64) {
    let source = &operation.entries[index];
    let from = step(source.connector, source.side);
    // The face the extractor reaches: an advanced connector's own entry side,
    // a normal connector's opposite face (upstream `getAccessSide`).
    let from_face = Direction::ALL[access_side(
        connector_is_advanced(host, operation.level, source.connector),
        source.side,
    )];
    let Some(source_container) = operation
        .level
        .capability(host, &ITEMS, from, Some(from_face))
    else {
        return (0, 0);
    };
    let slots = source_container.size(host);
    if slots == 0 {
        return (0, 0);
    }
    let key = (
        operation.level,
        operation.controller,
        operation.channel,
        source.connector,
    );
    // The extract-mode cursor and the RND sequence, read once and written back
    // once: a block-entity write inside the tick is reverted at this pin, so the
    // cursor is session state, as the round-robin offset is.
    let (remembered, mut rnd) = {
        let mut held = operation
            .controllers
            .lock()
            .expect("the extract-mode lock is held for one read");
        let cursor = held.extract_cursor(key);
        (cursor.index, cursor.rnd)
    };
    let non_empty: Vec<usize> = (0..slots)
        .filter(|&slot| source_container.resource(host, slot).is_some())
        .collect();
    let start = start_extract_index(
        source.settings.extract_mode(),
        remembered,
        &non_empty,
        slots,
        &mut || {
            rnd = next_random(rnd);
            rnd
        },
    );
    // Where the scan resumes if the operation ends without a move: upstream's
    // `fetchItem` index, one past the last slot it tried.
    let mut resume = start;
    let mut attempts: u64 = 0;
    let tags = filter_tags(host, &source.settings);
    let indexed = indexed_filter_for(&source.settings, operation.indexed_filters);
    for slot in slot_walk(start, slots) {
        let Some(resource) = source_container.resource(host, slot) else {
            continue;
        };
        // The filter matches the stack itself (id, and with its toggles the
        // damage, components or item tags, ORed with the controller's indexed
        // filter): the stack (components and all) is what moves.
        let stack = filter_stack(host, &source.settings, &resource);
        if !source.settings.matches_with_index(&stack, &tags, indexed) {
            continue;
        }
        // A stock-keeping count needs the whole source's total of this item, not
        // just the slot's; with no count it is never read.
        let matching_total = match source.settings.count() {
            Some(_) => count_matching(
                host,
                &source_container,
                &source.settings,
                operation.indexed_filters,
            ),
            None => 0,
        };
        let take = source
            .settings
            .take_amount(source_container.amount(host, slot), matching_total);
        if take == 0 {
            resume = (slot + 1) % slots;
            continue;
        }
        // The operation cost is paid before the attempt, as upstream pays
        // `controllerOperationRFT` before `insertStack`; a buffer that
        // cannot pay stops this extractor for the tick.
        match consume(*operation.energy, OPERATION_COST_FE) {
            Some(rest) => {
                *operation.energy = rest;
                attempts += 1;
            }
            None => {
                remember_extract_index(operation.controllers, key, slot, rnd, slots);
                return (0, attempts);
            }
        }
        let used = move_up_to(host, operation, &source_container, slot, &resource, take);
        if used > 0 {
            remember_extract_index(operation.controllers, key, slot, rnd, slots);
            return (used, attempts);
        }
        resume = (slot + 1) % slots;
    }
    remember_extract_index(operation.controllers, key, resume, rnd, slots);
    (0, attempts)
}

/// Remember where the next operation of this extractor starts: upstream saves
/// `(index + 1) % slots` after every operation, whatever the mode
/// (`ItemChannelSettings:226-228`); only `ORDER` reads it back.
fn remember_extract_index(
    controllers: &Mutex<Controllers>,
    key: (LevelRef, Pos, usize, Pos),
    tried: usize,
    rnd: u64,
    slots: usize,
) {
    let mut held = controllers
        .lock()
        .expect("the extract-mode lock is held for one write");
    let cursor = held.extract_cursor(key);
    cursor.index = (tried + 1) % slots;
    cursor.rnd = rnd;
}

/// Move up to `take` of `resource` from `slot` of `from` into the plan's destinations,
/// in order, each as far as its own stock count allows; whatever no destination takes
/// stays in its slot. One transaction, as upstream's `insertStack` plus its
/// `fetchItem` correction leaves the source with only what was inserted. Returns how
/// many destinations accepted an item.
fn move_up_to(
    host: &mut dyn ServerHost,
    operation: &Operation<'_>,
    from: &Capability<dyn ResourceHandler<ItemResource>>,
    slot: usize,
    resource: &ItemResource,
    take: u32,
) -> usize {
    // Where this operation may go, with each destination's room: resolved before the
    // transaction, because a capability is a read of the level.
    let mut targets: Vec<(Capability<dyn ResourceHandler<ItemResource>>, u32)> = Vec::new();
    let mut unplaced = take;
    for &destination in operation.plan {
        if unplaced == 0 {
            break;
        }
        let target = &operation.entries[destination];
        // A saved connector is only a destination while it is still on the
        // controller's live network: its cable or connector may be gone since the
        // channel was saved (the review finding).
        let stack = filter_stack(host, &target.settings, resource);
        let tags = filter_tags(host, &target.settings);
        let indexed = indexed_filter_for(&target.settings, operation.indexed_filters);
        if !target.settings.matches_with_index(&stack, &tags, indexed)
            || !(on_network(operation.network, target.connector)
                || on_network(operation.routed_network, target.connector))
        {
            continue;
        }
        // The destination's redstone gate (`ItemChannelSettings.java:355`).
        if !rs_open(
            &*host,
            operation.controllers,
            (
                operation.level,
                operation.controller,
                operation.channel,
                target.connector,
                target.side,
            ),
            target.settings.rs_mode(),
            target.settings.colors().bits(),
        ) {
            continue;
        }
        let to = step(target.connector, target.side);
        let to_face = Direction::ALL[access_side(
            connector_is_advanced(host, operation.level, target.connector),
            target.side,
        )];
        let Some(container) = operation.level.capability(host, &ITEMS, to, Some(to_face)) else {
            continue;
        };
        let stocked = match target.settings.count() {
            Some(_) => count_matching(
                host,
                &container,
                &target.settings,
                operation.indexed_filters,
            ),
            None => 0,
        };
        let room = target.settings.accept_amount(unplaced, stocked);
        if room == 0 {
            continue;
        }
        unplaced -= room;
        targets.push((container, room));
    }
    if targets.is_empty() {
        return 0;
    }
    host.transaction(|host, tx| {
        let taken = from.extract(host, tx, slot, resource, take);
        if taken == 0 {
            return Err(());
        }
        let mut inserted = 0;
        let mut used = 0;
        for (container, room) in &targets {
            let allowed = (*room).min(taken - inserted);
            if allowed == 0 {
                continue;
            }
            let went = container.insert_any(host, tx, resource, allowed);
            if went > 0 {
                used += 1;
            }
            inserted += went;
            if inserted >= taken {
                break;
            }
        }
        // Whatever did not arrive stays in its slot, as `ItemHandlerHelper.insertItem`'s
        // contract leaves it; a source that cannot take it back aborts the transaction,
        // so nothing leaves a container without arriving somewhere.
        let keep = taken - inserted;
        if keep > 0 && from.insert(host, tx, slot, resource, keep) != keep {
            return Err(());
        }
        Ok(used)
    })
    .unwrap_or(0)
}

/// The block-entity key a router saves its published colour under.
const PUBLISHED_KEY: &str = "published";
/// The block-entity key a wireless router saves its owner under: the
/// placing player's UUID (`getOwnerUUID` upstream), or what `/xnet owner`
/// writes.
const OWNER_KEY: &str = "owner";
/// The block-entity key a wireless router saves its access under,
/// `public` or `private` (upstream's `WirelessRouterData.publicAccess`,
/// the wireless router GUI's toggle, here `/xnet access`).
const ACCESS_KEY: &str = "access";

/// The colour the router at `pos` publishes, read from its saved state:
/// `None` publishes nothing (upstream's published-name map reduced to
/// the colour; `/xnet publish` is the writer).
fn published_at(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<CableColor> {
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    match data.get(&PUBLISHED_KEY.into()) {
        Some(Tag::String(value)) => parse_published(&value.to_string_lossy()),
        _ => None,
    }
}

/// The owner saved on the block entity at `pos`: empty when none was
/// written (a setblock'd router, or one placed by a dispenser).
fn owner_at(host: &dyn Host, level: LevelRef, pos: Pos) -> String {
    let Some(data) = host.block_entity(level, pos).and_then(|e| e.data(host)) else {
        return String::new();
    };
    match data.get(&OWNER_KEY.into()) {
        Some(Tag::String(value)) => value.to_string_lossy(),
        _ => String::new(),
    }
}

/// Whether the wireless router at `pos` published publicly
/// (`WirelessRouterData.publicAccess`; private is the default).
fn is_public_at(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    let Some(data) = host.block_entity(level, pos).and_then(|e| e.data(host)) else {
        return false;
    };
    matches!(data.get(&ACCESS_KEY.into()), Some(Tag::String(value)) if value.to_string_lossy() == "public")
}

/// The owner key the wireless publication at `pos` is filed under
/// (upstream's `WirelessChannelKey(name, type, owner)`): no owner for a
/// public router or one nobody owns, its owner otherwise.
fn publication_owner_at(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<String> {
    wireless_owner_key(is_public_at(host, level, pos), &owner_at(host, level, pos))
        .map(str::to_owned)
}

/// Every router block standing next to a position of `network`
/// (upstream's `LogicTools.forEachRouter(level, networkId)`: routers
/// adjacent to any consumer position of the network).
fn routers_on_network(
    host: &dyn Host,
    keys: &Keys,
    level: LevelRef,
    network: &BTreeSet<Pos>,
) -> Vec<Pos> {
    let mut routers = BTreeSet::new();
    for &pos in network {
        for face in 0..FACE_COUNT {
            let beside = step(pos, face);
            if level.block(host, beside) == Some(keys.router) {
                routers.insert(beside);
            }
        }
    }
    routers.into_iter().collect()
}

/// The wireless routers standing next to a position of `network`
/// (the wireless twin of [`routers_on_network`]).
fn wireless_routers_on_network(
    host: &dyn Host,
    keys: &Keys,
    level: LevelRef,
    network: &BTreeSet<Pos>,
) -> Vec<Pos> {
    let mut routers = BTreeSet::new();
    for &pos in network {
        for face in 0..FACE_COUNT {
            let beside = step(pos, face);
            if level.block(host, beside) == Some(keys.wireless_router) {
                routers.insert(beside);
            }
        }
    }
    routers.into_iter().collect()
}

/// The antenna range of the wireless router at `pos`, from the stack
/// above it (`TileEntityWirelessRouter.getAntennaTier` upstream):
/// base at +1, dish or antenna at +2, antenna at +3.
fn wireless_range_at(host: &dyn Host, keys: &Keys, level: LevelRef, pos: Pos) -> i32 {
    let at = |dy: i32| level.block(host, [pos[0], pos[1] + dy, pos[2]]);
    antenna_range(
        at(1) == Some(keys.antenna_base),
        at(2) == Some(keys.antenna_dish),
        at(2) == Some(keys.antenna),
        at(3) == Some(keys.antenna),
    )
}

/// Whether wireless routers at `a` and `b` reach each other at their
/// antenna ranges (`inRange` upstream, same level here).
fn wireless_reachable(host: &dyn Host, keys: &Keys, level: LevelRef, a: Pos, b: Pos) -> bool {
    let dist_sq = (0..3).fold(0i64, |acc, i| acc + i64::from(a[i] - b[i]).pow(2));
    wireless_in_range(
        wireless_range_at(host, keys, level, a),
        wireless_range_at(host, keys, level, b),
        i32::try_from(dist_sq).unwrap_or(i32::MAX),
    )
}

/// Pay the wireless publish cost of the router at `pos` for the current
/// 10-tick cycle, once per cycle: upstream's `publishChannels` checks the
/// router's own buffer for `Config.wirelessRouterRfPerChannel[tier]` before
/// transmitting each published channel. `channels` is how many channels the
/// cycle publishes. Returns whether the publication is funded.
fn pay_wireless_publish(
    host: &mut dyn ServerHost,
    run: &ChannelRun<'_>,
    pos: Pos,
    channels: usize,
) -> bool {
    let range = wireless_range_at(host, run.keys, run.level, pos);
    let Some(cost) = wireless_publish_cost(range) else {
        return false;
    };
    let cycle = publish_cycle(run.game_time);
    {
        let paid = run
            .controllers
            .lock()
            .expect("the publish-cycle lock is held for one read");
        if paid.paid_publish_cycle(run.level, pos) == Some(cycle) {
            return true;
        }
    }
    let channels = u32::try_from(channels.max(1)).unwrap_or(u32::MAX);
    let Some(total) = cost.checked_mul(channels) else {
        return false;
    };
    let held = energy_at(host, run.keys, run.level, pos, WIRELESS_ROUTER_CAPACITY_FE);
    let Some(rest) = consume(held, total) else {
        return false;
    };
    write_energy(host, run.level, pos, rest);
    run.controllers
        .lock()
        .expect("the publish-cycle lock is held for one write")
        .remember_publish_cycle(run.level, pos, cycle);
    true
}

/// The connectors a routing network's channel reaches through its
/// routers (upstream's `getRoutedConnectors`, reduced): for each colour
/// a router on this routing network publishes, the same-index item
/// channel entries of colour-matching controllers that themselves have
/// a router publishing that colour on their network. Returns the extra
/// entries and the remote network positions they live on.
fn routed_entries(
    host: &mut dyn ServerHost,
    run: &ChannelRun<'_>,
    own_entries: &[Entry],
) -> (Vec<Entry>, BTreeSet<Pos>) {
    let mut routed: Vec<Entry> = Vec::new();
    let mut routed_network: BTreeSet<Pos> = BTreeSet::new();
    let own_colour = controller_colour(host, run.keys, run.level, run.controller);
    if own_colour != Some(CableColor::Routing) {
        return (routed, routed_network);
    }
    let own_published: Vec<Option<CableColor>> =
        routers_on_network(host, run.keys, run.level, run.network)
            .into_iter()
            .map(|pos| published_at(host, run.level, pos))
            .collect();
    for remote_pos in known_controllers(host, run.keys, run.level, run.controllers) {
        if remote_pos == run.controller {
            continue;
        }
        let Some(remote_colour) = controller_colour(host, run.keys, run.level, remote_pos) else {
            continue;
        };
        if !own_published
            .iter()
            .any(|&published| routes_through(true, published, remote_colour))
        {
            continue;
        }
        let Some(remote_network) = controller_network(host, run.keys, run.level, remote_pos) else {
            continue;
        };
        let remote_network: BTreeSet<Pos> = remote_network.into_iter().collect();
        let remote_publishes = routers_on_network(host, run.keys, run.level, &remote_network)
            .into_iter()
            .any(|pos| routes_through(true, published_at(host, run.level, pos), remote_colour));
        // The wireless path: a wireless router publishing the colour on
        // the remote network, reached by a wireless router publishing
        // the same colour on this routing network within antenna range
        // (upstream's registry pull, reduced to the saved colours).
        let wireless_publishes = {
            let own_wireless: Vec<Pos> =
                wireless_routers_on_network(host, run.keys, run.level, run.network)
                    .into_iter()
                    .filter(|&pos| {
                        routes_through(true, published_at(host, run.level, pos), remote_colour)
                            && wireless_range_at(host, run.keys, run.level, pos) >= 0
                    })
                    .collect();
            let remote_wireless: Vec<Pos> =
                wireless_routers_on_network(host, run.keys, run.level, &remote_network)
                    .into_iter()
                    .filter(|&pos| {
                        routes_through(true, published_at(host, run.level, pos), remote_colour)
                            && wireless_range_at(host, run.keys, run.level, pos) >= 0
                    })
                    .collect();
            // Owner pairing (upstream's pull side, `forEachChannel`): the
            // remote publication must be public or filed under this
            // router's own owner, never another owner's.
            let mut pulling: Option<Pos> = None;
            for &own in &own_wireless {
                let own_owner = owner_at(host, run.level, own);
                for &remote in &remote_wireless {
                    if wireless_reachable(host, run.keys, run.level, own, remote)
                        && wireless_visible(
                            publication_owner_at(host, run.level, remote).as_deref(),
                            &own_owner,
                        )
                    {
                        pulling = Some(own);
                        break;
                    }
                }
                if pulling.is_some() {
                    break;
                }
            }
            // Upstream pays each published channel of the routers on the
            // network from the wireless router's own buffer, once per
            // 10-tick publish cycle (`publishChannels`); this model has one
            // publication per router, so the count is the published routers.
            let channels = own_published
                .iter()
                .filter(|colour| colour.is_some())
                .count();
            match pulling {
                Some(own) => pay_wireless_publish(host, run, own, channels),
                None => false,
            }
        };
        if !remote_publishes && !wireless_publishes {
            continue;
        }
        let Some(remote_controller) = controller_at(host, run.keys, run.level, remote_pos) else {
            continue;
        };
        let Some((_, remote_channel)) = remote_controller
            .channels()
            .find(|(index, _)| *index == run.index)
        else {
            continue;
        };
        if remote_channel.kind() != ChannelType::Item {
            continue;
        }
        for entry in remote_channel.entries() {
            let known = own_entries
                .iter()
                .chain(routed.iter())
                .any(|e| e.connector == entry.connector && e.side == entry.side);
            if !known {
                routed.push(entry.clone());
            }
        }
        routed_network.extend(remote_network);
    }
    (routed, routed_network)
}

/// The redstone power reaching the connector from blocks other than the sides
/// it emits on: the live `getBestNeighborSignal`, with the connector's own
/// output faces skipped.
///
/// Upstream reads the full signal cached on the connector's `powerLevel`
/// (`ConnectorBlock.checkRedstone:175-180`). A live full read here also sees
/// the connector's own output conducted back through the block it powers (a
/// dropper is a solid conductor, and a connector answers direct signal too),
/// which makes the `OFF` gate oscillate the moment its output turns on.
/// Excluding the emitting faces is the smallest faithful fix; the cached
/// upstream value is the same external power as long as nothing changes.
fn external_power(
    host: &dyn Host,
    level: LevelRef,
    controllers: &Mutex<Controllers>,
    dimension: &'static str,
    connector: Pos,
) -> i32 {
    // Only this expression runs under the lock: one read of the port's own state.
    let own = controllers
        .lock()
        .expect("the signal lock is held for one read")
        .power_at(dimension, connector);
    let mut best = 0;
    for (face, &emitted) in own.iter().enumerate() {
        if emitted != 0 {
            continue;
        }
        let direction = Direction::ALL[face];
        best = best.max(
            level
                .signal(host, step(connector, face), direction)
                .unwrap_or(0),
        );
    }
    best
}

/// Whether the redstone gate of the entry at `(connector, side)` is open this
/// tick: upstream's `checkRedstone` (`DefaultChannelSettings.java:33-43`),
/// shared by every channel kind. It is both halves:
///
/// - the colour half, `context.matchColor(settings.getColorsMask())`
///   (`TileEntityController.java:261-264`): the controller's derived colour
///   mask must hold every bit the entry demands ([`match_color`]);
/// - the redstone half: the connector's power is [`external_power`]; the pulse
///   count and each entry's consumed count are session state, as
///   `ConnectorTileEntity.pulseCounter` and `AbstractConnectorSettings.prevPulse`
///   are upstream (see [`Controllers`]).
///
/// Upstream computes the redstone condition before it ANDs the colour answer,
/// so a PULSE consumes its counter even when the colour gate refuses; the
/// order here keeps that side effect.
///
/// `key` names the entry: level, controller, channel, connector and side.
fn rs_open(
    host: &dyn Host,
    controllers: &Mutex<Controllers>,
    key: (LevelRef, Pos, usize, Pos, usize),
    mode: RsMode,
    mask: u16,
) -> bool {
    let (level, controller, _, connector, _) = key;
    // Only this expression runs under the lock: one read of the port's own state.
    let colours_open = {
        let state = controllers
            .lock()
            .expect("the colour gate lock is held for one read");
        match_color(state.colour_mask_at(level, controller), mask)
    };
    if mode == RsMode::Ignored {
        return colours_open;
    }
    let power = external_power(host, level, controllers, host.dimension(), connector);
    // Only these expressions run under the lock: the port's own state.
    let mut state = controllers
        .lock()
        .expect("the redstone gate lock is held for one read");
    let pulse = state.observe_pulse(level, connector, power);
    let prev = state.prev_pulse(key);
    let (open, next) = rs_gate(mode, power, pulse, prev);
    state.set_prev_pulse(key, next);
    colours_open && open
}

/// Run every extractor of one channel that is due this tick and still on the
/// controller's network, advancing the channel's round-robin offset as upstream's
/// `insertStack` does. Each candidate attempt pays the operation cost out of
/// the controller's remaining FE (`run.energy`).
fn run_channel(host: &mut dyn ServerHost, run: &mut ChannelRun<'_>, channel: &Channel) {
    if channel.is_empty() {
        return;
    }
    // A routing network's channel also reaches the connectors its
    // routers bridge to (upstream's routed connectors); on every other
    // network the routed pool is empty.
    let (routed, routed_network) = routed_entries(host, run, channel.entries());
    let mut combined: Vec<Entry> = channel.entries().to_vec();
    combined.extend(routed);
    let entries: &[Entry] = &combined;
    for (index, entry) in entries.iter().enumerate() {
        if entry.settings.mode() != TransferMode::Extract
            || !(on_network(run.network, entry.connector)
                || on_network(&routed_network, entry.connector))
            || !is_operation_tick(
                run.game_time,
                phase_of(entry.connector, entry.side),
                u64::from(entry.settings.interval()),
            )
        {
            continue;
        }
        // The extractor's redstone gate (`ItemChannelSettings.java:219`).
        if !rs_open(
            &*host,
            run.controllers,
            (
                run.level,
                run.controller,
                run.index,
                entry.connector,
                entry.side,
            ),
            entry.settings.rs_mode(),
            entry.settings.colors().bits(),
        ) {
            continue;
        }
        // Only this expression runs under the lock: one read of the port's own state.
        let offset = run
            .controllers
            .lock()
            .expect("the round-robin lock is held for one read")
            .offset(run.level, run.controller, run.index);
        let plan = destination_plan(entries, entry, channel.mode(), offset);
        let mut operation = Operation {
            level: run.level,
            network: run.network,
            routed_network: &routed_network,
            entries,
            plan: &plan,
            energy: &mut *run.energy,
            controllers: run.controllers,
            controller: run.controller,
            channel: run.index,
            indexed_filters: run.indexed_filters,
        };
        let (used, attempts) = run_operation(host, &mut operation, index);
        if attempts > 0 {
            run.controllers
                .lock()
                .expect("the operations lock is held for one write")
                .note_operations(run.level, run.controller, attempts);
        }
        if used > 0 {
            let next = next_offset(offset, plan.len(), used);
            run.controllers
                .lock()
                .expect("the round-robin lock is held for one write")
                .remember_offset(run.level, run.controller, run.index, next);
        }
    }
}

/// Run one tick of one energy channel: pay the operation cost once
/// (`EnergyChannelSettings.java:84-86` — before any distribution, spent
/// whether or not a producer holds FE), then move FE from its extractors to
/// its inserters, each transfer bounded by both ends' rates and atomic in
/// one transaction (`move_energy`), so a source loses exactly what a sink
/// gains. The entries' `minmax` stock level gates both ends (`:117-123,
/// 184-190`): an extractor under its count is disabled and an inserter at
/// its count is skipped. A side whose block answers no `ENERGY` handler, or a
/// connector off the live network, is skipped, as upstream's cache requires
/// an energy block entity behind the connector (`:107-109,180`).
fn run_energy_channel(host: &mut dyn ServerHost, run: &mut ChannelRun<'_>, channel: &Channel) {
    let entries = channel.energy_entries();
    if entries.is_empty() {
        return;
    }
    match consume(*run.energy, OPERATION_COST_FE) {
        Some(rest) => *run.energy = rest,
        None => return,
    }
    run.controllers
        .lock()
        .expect("the operations lock is held for one write")
        .note_operations(run.level, run.controller, 1);
    // What each inserter may still take this tick (its rate), by entry index.
    let mut budgets: Vec<u32> = entries.iter().map(|entry| entry.settings.rate()).collect();
    for &source_index in &energy_extractors(entries) {
        let source = &entries[source_index];
        if !on_network(run.network, source.connector) {
            continue;
        }
        // The extractor's redstone gate (`EnergyChannelSettings.java:113`).
        if !rs_open(
            &*host,
            run.controllers,
            (
                run.level,
                run.controller,
                run.index,
                source.connector,
                source.side,
            ),
            source.settings.rs_mode(),
            source.settings.colors().bits(),
        ) {
            continue;
        }
        let from = step(source.connector, source.side);
        let from_face = Direction::ALL[opposite(source.side)];
        let Some(source_cap) = run.level.capability(host, &ENERGY, from, Some(from_face)) else {
            continue;
        };
        // The extractor's minmax gate (`:117-123`): under the count the
        // source side is disabled for this tick.
        let mut offered = energy_extract_limit(
            source.settings.rate(),
            source_cap.amount(host),
            source.settings.minmax(),
        );
        if offered == 0 {
            continue;
        }
        for &target_index in &energy_inserters(entries, source) {
            if offered == 0 {
                break;
            }
            let target = &entries[target_index];
            if !on_network(run.network, target.connector) {
                continue;
            }
            // The inserter's redstone gate (`EnergyChannelSettings.java:180`).
            if !rs_open(
                &*host,
                run.controllers,
                (
                    run.level,
                    run.controller,
                    run.index,
                    target.connector,
                    target.side,
                ),
                target.settings.rs_mode(),
                target.settings.colors().bits(),
            ) {
                continue;
            }
            let to = step(target.connector, target.side);
            let to_face = Direction::ALL[opposite(target.side)];
            let Some(target_cap) = run.level.capability(host, &ENERGY, to, Some(to_face)) else {
                continue;
            };
            // The destination's minmax gate (`:184-190`): a sink at the
            // count is skipped.
            let want = energy_insert_limit(
                budgets[target_index],
                energy_offer(offered, budgets[target_index]),
                target_cap.amount(host),
                target.settings.minmax(),
            );
            if want == 0 {
                continue;
            }
            let moved = host
                .transaction(|host, tx| {
                    move_energy(host, &source_cap, &target_cap, want, tx).map_err(|_| ())
                })
                .unwrap_or(0);
            offered -= moved;
            budgets[target_index] -= moved;
        }
    }
}

/// Run one tick of one fluid channel: for each extractor that is due this
/// tick (one operation every `speed * 10` ticks, spread by the extractor's
/// phase as the item channel's are), pay the operation cost once
/// (`FluidChannelSettings.java:139-145` — before the transfer, spent even
/// when the source simulates empty), then move fluid to its inserters in the
/// channel's mode order, each transfer bounded by both ends' rates and atomic
/// in one transaction (`move_resources` over the `FLUIDS` capability), so a
/// source loses exactly what a sink gains. The extractor's filter is the
/// matcher of its drain and its count, and its `minmax` keeps that much
/// (`:145-157`); a destination whose filter names another fluid is skipped
/// and its `minmax` stocks it (`:208-211,272-294`). Round robin advances the
/// channel's session offset once per destination that accepted fluid
/// (`:255-269`), as the item channel does. A side whose block answers no
/// `FLUIDS` handler, or a connector off the live network, moves nothing.
fn run_fluid_channel(host: &mut dyn ServerHost, run: &mut ChannelRun<'_>, channel: &Channel) {
    let entries = channel.fluid_entries();
    if entries.is_empty() {
        return;
    }
    // What each inserter may still take this tick (its rate), by entry index.
    let mut budgets: Vec<u32> = entries.iter().map(|entry| entry.settings.rate()).collect();
    for &source_index in &fluid_extractors(entries) {
        let source = &entries[source_index];
        if !on_network(run.network, source.connector)
            || !is_operation_tick(
                run.game_time,
                phase_of(source.connector, source.side),
                fluid_interval(source.settings.speed()),
            )
        {
            continue;
        }
        // The extractor's redstone gate (`FluidChannelSettings.java:128`).
        if !rs_open(
            &*host,
            run.controllers,
            (
                run.level,
                run.controller,
                run.index,
                source.connector,
                source.side,
            ),
            source.settings.rs_mode(),
            source.settings.colors().bits(),
        ) {
            continue;
        }
        match consume(*run.energy, OPERATION_COST_FE) {
            Some(rest) => *run.energy = rest,
            None => continue,
        }
        run.controllers
            .lock()
            .expect("the operations lock is held for one write")
            .note_operations(run.level, run.controller, 1);
        let from = step(source.connector, source.side);
        let from_face = Direction::ALL[opposite(source.side)];
        let Some(source_cap) = run.level.capability(host, &FLUIDS, from, Some(from_face)) else {
            continue;
        };
        // The extractor's filter resolved once: an unknown saved id stops the
        // operation (the command refuses unknown fluids; a hand-edited save
        // matches nothing). Its canonical id is what the minmax counts.
        let source_key = match source.settings.filter() {
            Some(id) => match host.fluid_key(id) {
                Some(key) => Some(key),
                None => continue,
            },
            None => None,
        };
        let source_id = source_key.map(|key| key.id(host));
        let source_matching = matching_fluid_at(host, &source_cap, source_id.as_deref());
        let take = fluid_extract_limit(
            source.settings.rate(),
            source_matching,
            source.settings.minmax(),
        );
        if take == 0 {
            continue;
        }
        let Some(offered_key) = first_matching_fluid(host, &source_cap, source_key) else {
            continue;
        };
        // Only this expression runs under the lock: one read of the port's own state.
        let offset = run
            .controllers
            .lock()
            .expect("the round-robin lock is held for one read")
            .offset(run.level, run.controller, run.index);
        let plan = fluid_destination_plan(entries, source, channel.mode(), offset);
        let mut offered = take;
        let mut used = 0;
        for &target_index in &plan {
            if offered == 0 {
                break;
            }
            let target = &entries[target_index];
            if !on_network(run.network, target.connector) {
                continue;
            }
            // The destination's redstone gate (`FluidChannelSettings.java:238`).
            if !rs_open(
                &*host,
                run.controllers,
                (
                    run.level,
                    run.controller,
                    run.index,
                    target.connector,
                    target.side,
                ),
                target.settings.rs_mode(),
                target.settings.colors().bits(),
            ) {
                continue;
            }
            // The destination's filter (`:208-211`): set and not the offered
            // fluid, it takes nothing (an unknown saved id matches nothing).
            let target_key = match target.settings.filter() {
                Some(id) => match host.fluid_key(id) {
                    Some(key) => Some(key),
                    None => continue,
                },
                None => None,
            };
            if target_key.is_some_and(|wanted| wanted != offered_key) {
                continue;
            }
            let want = fluid_offer(offered, budgets[target_index]);
            if want == 0 {
                continue;
            }
            let to = step(target.connector, target.side);
            let to_face = Direction::ALL[opposite(target.side)];
            let Some(target_cap) = run.level.capability(host, &FLUIDS, to, Some(to_face)) else {
                continue;
            };
            // The destination's minmax (`:272-294`) stocks it to the count.
            let target_id = target_key.map(|key| key.id(host));
            let target_matching = matching_fluid_at(host, &target_cap, target_id.as_deref());
            let want = fluid_insert_limit(
                budgets[target_index],
                want,
                target_matching,
                target.settings.minmax(),
            );
            if want == 0 {
                continue;
            }
            let moved = host
                .transaction(|host, tx| {
                    move_resources(
                        host,
                        &source_cap,
                        &target_cap,
                        |resource| source_key.is_none_or(|key| resource.fluid().key() == Some(key)),
                        want,
                        tx,
                    )
                    .map_err(|_| ())
                })
                .unwrap_or(0);
            if moved > 0 {
                used += 1;
            }
            offered -= moved;
            budgets[target_index] -= moved;
        }
        if used > 0 {
            let next = next_offset(offset, plan.len(), used);
            run.controllers
                .lock()
                .expect("the round-robin lock is held for one write")
                .remember_offset(run.level, run.controller, run.index, next);
        }
    }
}

/// How much fluid in `handler`'s tanks `filter` accepts, as the canonical id
/// text (`countFluid`, `FluidChannelSettings.java:296-304`): the matcher's
/// total a `minmax` compares against.
fn matching_fluid_at(
    host: &mut dyn ServerHost,
    handler: &Capability<dyn ResourceHandler<FluidResource>>,
    filter: Option<&str>,
) -> u32 {
    let mut tanks: Vec<(String, u32)> = Vec::new();
    for index in 0..handler.size(host) {
        let Some(resource) = handler.resource(host, index) else {
            continue;
        };
        let Some(key) = resource.fluid().key() else {
            continue;
        };
        tanks.push((key.id(host), handler.amount(host, index)));
    }
    matching_fluid(
        tanks.iter().map(|(id, amount)| (id.as_str(), *amount)),
        filter,
    )
}

/// The fluid in `handler`'s tanks that `filter` accepts, first tank wins: the
/// fluid one operation moves (upstream's simulated drain stack).
fn first_matching_fluid(
    host: &mut dyn ServerHost,
    handler: &Capability<dyn ResourceHandler<FluidResource>>,
    filter: Option<FluidKey>,
) -> Option<FluidKey> {
    for index in 0..handler.size(host) {
        let Some(resource) = handler.resource(host, index) else {
            continue;
        };
        let Some(key) = resource.fluid().key() else {
            continue;
        };
        if handler.amount(host, index) > 0 && filter.is_none_or(|wanted| wanted == key) {
            return Some(key);
        }
    }
    None
}

/// How many items the container holds that `filter` accepts: the logic
/// sensor's item mode (upstream's `countItem`, `RSSensor.java:204-226`, read
/// through the `ITEMS` capability on the connector's access side).
fn count_items_at(
    host: &mut dyn ServerHost,
    container: &Capability<dyn ResourceHandler<ItemResource>>,
    filter: Option<&str>,
) -> u32 {
    let mut stacks: Vec<(String, u32)> = Vec::new();
    for slot in 0..container.size(host) {
        let Some(resource) = container.resource(host, slot) else {
            continue;
        };
        let item = resource.item().id(host);
        stacks.push((item, container.amount(host, slot)));
    }
    matching_items(
        stacks.iter().map(|(item, amount)| (item.as_str(), *amount)),
        filter,
    )
}

/// Run one tick of one logic channel: first its sensors, then its outputs,
/// every paid tick (`LogicChannelSettings.java:84-135` — no delay divisor,
/// and **no operation cost**: the logic package pays no `checkAndConsumeRF`,
/// so nothing is deducted here beyond the 1 FE per enabled channel the
/// caller already paid, and the paid-operation counter does not move).
/// A sensor scans what its mode names (`RSSensor.java:147-186`) and, when
/// it reads true, sets the bit of its output colour (`:104-111`): the
/// redstone signal of the block behind its connector (`:177-180`), the FE
/// stored there (`:171-175`), or the items/fluid counted there
/// (`:149-170`). Each output reads the two channel bits it names and
/// combines them through its filter (`:126-132`, `LogicOperations.java:8-17`),
/// emitting its configured `redstoneOut` or 0 on its own side, mirrored for
/// the connector's `block_signal` part; sides this channel drove last tick
/// but no longer drives fall silent.
fn run_logic_channel(host: &mut dyn ServerHost, run: &mut ChannelRun<'_>, channel: &Channel) {
    let entries = channel.logic_entries();
    if entries.is_empty() {
        // A ticking logic channel with no sensors answers 0 colours
        // (`LogicChannelSettings.tick` resets the field), so a removed
        // sensor stops feeding the controller's mask.
        run.controllers
            .lock()
            .expect("the logic colours lock is held for one write")
            .remember_logic_colours(run.level, run.controller, run.index, 0);
        return;
    }
    let dimension = host.dimension();
    // The sensor read passes the entry's own side: `signal(pos, direction)`
    // takes the direction from the reader toward `pos` (the pin's
    // `best_neighbor_signal` reads `signal(rel(pos, d), d)`,
    // `level/redstone.rs:1438-1448`), so the block behind the west side is
    // asked with `West`, and the part hook is handed the flipped emitting
    // face. (Measured in game: the opposite direction read a permanent 0
    // from a writer cable whose probe read 12.) The energy read follows the
    // energy channel's measured convention (the capability is queried on the
    // face of the target block that faces the connector,
    // `opposite(entry.side)`; `run_energy_channel`), not upstream's literal
    // `getFacing()` in the sensor.
    // One redstone-gate answer per entry for this tick: upstream asks
    // `checkRedstone` once for each sensor and once for each output
    // (`LogicChannelSettings.java:101,124`), and the gated entry neither sets
    // its colour bit nor drives its level.
    let mut gates: BTreeMap<(Pos, usize), bool> = BTreeMap::new();
    for entry in entries
        .iter()
        .filter(|entry| on_network(run.network, entry.connector))
    {
        let open = rs_open(
            &*host,
            run.controllers,
            (
                run.level,
                run.controller,
                run.index,
                entry.connector,
                entry.side,
            ),
            entry.settings.rs_mode(),
            entry.settings.colors().bits(),
        );
        gates.insert((entry.connector, entry.side), open);
    }
    let colors = channel_logic_colors(
        entries
            .iter()
            .filter(|entry| on_network(run.network, entry.connector))
            .filter(|entry| {
                gates
                    .get(&(entry.connector, entry.side))
                    .copied()
                    .unwrap_or(true)
            }),
        |entry| {
            let target = step(entry.connector, entry.side);
            // The item/fluid modes read the container on the connector's
            // access side, exactly as the item and fluid channels do
            // (`ItemChannelSettings.getAccessSide`, `run_operation`): the
            // entry side on an advanced connector, its opposite otherwise.
            let access = Direction::ALL[access_side(
                connector_is_advanced(host, run.level, entry.connector),
                entry.side,
            )];
            match entry.settings.sensor_mode() {
                SensorMode::Rs => run
                    .level
                    .signal(&*host, target, Direction::ALL[entry.side])
                    .unwrap_or(0),
                SensorMode::Energy => {
                    let face = Direction::ALL[opposite(entry.side)];
                    run.level
                        .capability(&mut *host, &ENERGY, target, Some(face))
                        .map_or(0, |cap| {
                            i32::try_from(cap.amount(&mut *host)).unwrap_or(i32::MAX)
                        })
                }
                SensorMode::Item => run
                    .level
                    .capability(&mut *host, &ITEMS, target, Some(access))
                    .map_or(0, |cap| {
                        let count = count_items_at(&mut *host, &cap, entry.settings.filter());
                        i32::try_from(count).unwrap_or(i32::MAX)
                    }),
                SensorMode::Fluid => run
                    .level
                    .capability(&mut *host, &FLUIDS, target, Some(access))
                    .map_or(0, |cap| {
                        let count = matching_fluid_at(&mut *host, &cap, entry.settings.filter());
                        i32::try_from(count).unwrap_or(i32::MAX)
                    }),
                SensorMode::Off => 0,
            }
        },
    );
    // The channel's `getColors()` for the controller's own mask: the jar keeps
    // this field on the channel settings and the controller ORs it after every
    // channel ticked (`LogicChannelSettings.java:78-80`,
    // `TileEntityController.java:295-307`).
    run.controllers
        .lock()
        .expect("the logic colours lock is held for one write")
        .remember_logic_colours(run.level, run.controller, run.index, colors);
    let mut now: BTreeSet<(Pos, usize)> = BTreeSet::new();
    let mut changed: BTreeSet<Pos> = BTreeSet::new();
    for entry in entries {
        if entry.settings.role() != LogicRole::Output || !on_network(run.network, entry.connector) {
            continue;
        }
        now.insert((entry.connector, entry.side));
        now.insert((entry.connector, opposite(entry.side)));
        // Deviation (recorded in notes.md): upstream stores `powerOut` per
        // side only (`ConnectorTileEntity.java:105-115`), but the measured
        // sink reader at this pin queries the flipped face — it passes
        // `signal(target, opposite(face))` (integrateddynamics
        // `support.rs:907-908`), so the hook is handed the face opposite
        // the entry side and a per-side-only mirror reads 0 there. The
        // mirror therefore also carries the opposite face, which a
        // correctly-reading neighbour on that side would not see upstream.
        // The output's filter carries its runtime state (the latch's flip,
        // the counter and timer currents, the impulse remainder) in the
        // session map, one entry per connector side.
        // The output's redstone gate (`LogicChannelSettings.java:124`): a
        // closed gate drives 0 and does not advance the filter's state, as
        // upstream's `else powerOut = 0` skips `applyFilter`.
        let open = gates
            .get(&(entry.connector, entry.side))
            .copied()
            .unwrap_or(true);
        let level = {
            let mut controllers = run
                .controllers
                .lock()
                .expect("the signal lock is held for one write");
            let state = controllers.logic_state(
                run.level,
                run.controller,
                run.index,
                entry.connector,
                entry.side,
            );
            if open {
                entry.settings.output_level(state, colors)
            } else {
                0
            }
        };
        for side in [entry.side, opposite(entry.side)] {
            let did = run
                .controllers
                .lock()
                .expect("the signal lock is held for one write")
                .set_power(dimension, entry.connector, side, level);
            if did {
                changed.insert(entry.connector);
            }
        }
    }
    // One lock for the swap of what this channel drives; the silenced sides
    // are zeroed under a second short lock each, as the other writes are.
    let previous = run
        .controllers
        .lock()
        .expect("the signal lock is held for one write")
        .replace_logic_outputs(run.level, run.controller, run.index, now.clone());
    for &(pos, side) in previous.difference(&now) {
        let was = run
            .controllers
            .lock()
            .expect("the signal lock is held for one write")
            .set_power(dimension, pos, side, 0);
        if was {
            changed.insert(pos);
        }
    }
    // A changed answer notifies the neighbours, so a reader that only wakes
    // on neighbour changes (redstone wire, a lamp) re-reads the new level;
    // a polling reader sees it on its next tick either way.
    for pos in changed {
        if let Some(state) = run.level.block_state(host, pos) {
            let _ = run
                .level
                .update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
        }
    }
}

/// Silence every output `channel` of the controller at `pos` last drove:
/// the settings path calls this when a channel stops being a logic channel,
/// so its connectors stop answering a level nobody drives any more.
fn silence_logic_outputs(
    host: &mut dyn ServerHost,
    level: LevelRef,
    controllers: &Mutex<Controllers>,
    pos: Pos,
    channel: usize,
) {
    let dimension = host.dimension();
    let driven = controllers
        .lock()
        .expect("the signal lock is held for one write")
        .replace_logic_outputs(level, pos, channel, BTreeSet::new());
    let mut changed: BTreeSet<Pos> = BTreeSet::new();
    for (connector, side) in driven {
        let was = controllers
            .lock()
            .expect("the signal lock is held for one write")
            .set_power(dimension, connector, side, 0);
        if was {
            changed.insert(connector);
        }
    }
    for connector in changed {
        if let Some(state) = level.block_state(host, connector) {
            let _ = level.update_neighbors(host, connector, state, NeighbourUpdate::Neighbours);
        }
    }
}

/// After the level's tick: run every item channel of every controller queued
/// this tick.
pub(crate) fn run_controllers(
    host: &mut dyn ServerHost,
    level: LevelRef,
    queued: BTreeSet<Pos>,
    controllers: &Mutex<Controllers>,
) {
    if queued.is_empty() {
        return;
    }
    let Some(keys) = keys(host) else {
        return;
    };
    let Some(game_time) = level.game_time(host) else {
        return;
    };
    let game_time = game_time.max(0) as u64;
    for controller_pos in queued {
        // Read the channels out before the transfer borrows the game mutably, and before the
        // network walk: a controller with no item channel has no transfer to make, so its
        // cable net is never read (the review finding).
        let Some(controller) = controller_at(host, &keys, level, controller_pos) else {
            continue;
        };
        // Upstream's ERROR (`TileEntityController.tickServer:276-286`): a
        // controller sharing its blob with another network provider has the
        // block's `error` property set and returns before power, channels and
        // colour. Written every tick as upstream writes it on a change: an
        // unchanged property writes nothing (`native_set_block_property` returns
        // false for it, vanilla's `Level.setBlock`).
        let colour = controller_colour(host, &keys, level, controller_pos);
        let error = controller_in_error(host, &keys, level, controller_pos, colour, controllers);
        let _ = host.set_block_property(
            controller_pos,
            "error",
            if error { "true" } else { "false" },
        );
        if error {
            continue;
        }
        // The controller's power, as upstream's `tickServer` pays it
        // (`TileEntityController.java:297-301`): per enabled channel, 1 FE
        // before that channel ticks, nothing when the buffer is short. A
        // channel that cannot pay does not tick this tick at all.
        let mut buffer = energy_at(host, &keys, level, controller_pos, CONTROLLER_CAPACITY_FE);
        let stored = buffer;
        let mut runnable: Vec<(usize, Channel)> = Vec::new();
        for (index, channel) in controller.channels() {
            // Upstream's `if (data.channels().get(i).isEnabled())`
            // (`TileEntityController.java:298`): a disabled channel pays
            // nothing and does not tick, entries or not.
            if channel.kind() == ChannelType::None || !channel.enabled() {
                continue;
            }
            if let Some(rest) = consume(buffer, CHANNEL_COST_FE_PER_TICK) {
                buffer = rest;
                runnable.push((index, channel.clone()));
            }
        }
        if !runnable.iter().all(|(_, channel)| channel.is_empty())
            && let Some(network) = controller_network(host, &keys, level, controller_pos)
        {
            let network: BTreeSet<Pos> = network.into_iter().collect();
            for (index, channel) in runnable {
                let mut run = ChannelRun {
                    level,
                    network: &network,
                    keys: &keys,
                    controller: controller_pos,
                    index,
                    controllers,
                    game_time,
                    energy: &mut buffer,
                    indexed_filters: controller.indexed_filters(),
                };
                match channel.kind() {
                    ChannelType::Energy => run_energy_channel(host, &mut run, &channel),
                    ChannelType::Fluid => run_fluid_channel(host, &mut run, &channel),
                    ChannelType::Logic => run_logic_channel(host, &mut run, &channel),
                    ChannelType::Item | ChannelType::None => run_channel(host, &mut run, &channel),
                }
            }
        }
        // The controller's colour mask for the next tick, derived after its
        // channels ran (upstream recomputes it at the end of `tickServer`; the
        // gate reads the previous tick's value).
        controllers
            .lock()
            .expect("the colour mask lock is held for one write")
            .derive_colour_mask(level, controller_pos, &controller);
        // One merge for the tick's whole spend (tick costs and operation
        // costs alike), only when something was deducted.
        if buffer != stored {
            write_energy(host, level, controller_pos, buffer);
        }
    }
}

/// A mode's word in the readout: upstream stores `ins`/`ext` and the screen says
/// Insert/Extract.
fn mode_word(mode: TransferMode) -> &'static str {
    match mode {
        TransferMode::Insert => "insert",
        TransferMode::Extract => "extract",
    }
}

/// How much one operation carries, as the readout words it: `SINGLE` one item, `STACK`
/// the whole slot up to the operation cap, `COUNT` the configured amount.
fn amount_phrase(settings: &ItemSettings) -> String {
    let amount = match settings.stack_mode() {
        StackMode::Single => SINGLE_AMOUNT,
        StackMode::Stack => OPERATION_CAPACITY,
        StackMode::Count => settings.extract_amount(),
    };
    let noun = if amount == 1 { "item" } else { "items" };
    format!("{amount} {noun}")
}

/// A connector side's stack mode and stock count, as the readout adds them: the
/// mode's name, and `keep` for an extractor's or `stock` for an inserter's count.
fn stock_phrase(entry: &Entry) -> String {
    let mut phrase = entry.settings.stack_mode().name().to_string();
    if let Some(count) = entry.settings.count() {
        let word = match entry.settings.mode() {
            TransferMode::Extract => "keep",
            TransferMode::Insert => "stock",
        };
        phrase.push_str(&format!(", {word} {count}"));
    }
    phrase
}

/// The redstone gate mode as the readout adds it, when it is not the
/// default: `, rs on`. The default `IGNORED` stays out so a line that does
/// not use the gate reads exactly as it did before the slice.
fn rs_phrase(mode: RsMode) -> String {
    if mode == RsMode::Ignored {
        String::new()
    } else {
        format!(", rs {}", mode.name())
    }
}

/// The "enable on color" slots as the readout adds them: `, enable on red blue`
/// when any is set, in slot order. All off adds nothing, so a line that does
/// not use them reads exactly as it did before the slice.
fn colour_phrase(mask: u16) -> String {
    let names = colour_names(mask);
    if names.is_empty() {
        String::new()
    } else {
        format!(", enable on {}", names.join(" "))
    }
}

/// The extract mode as the readout adds it, when it is not the default:
/// `, xm order`. `FIRST` stays out, as the gate's default does.
fn extract_mode_phrase(mode: ExtractMode) -> String {
    if mode == ExtractMode::First {
        String::new()
    } else {
        format!(", xm {}", mode.name())
    }
}

/// The matching toggles as the readout adds them, in the jar's screen order:
/// `, tags`, `, meta`, `, nbt` for each one on. All off adds nothing, so a
/// line that does not use them reads exactly as it did before the slice.
fn match_mode_phrase(settings: &ItemSettings) -> String {
    let mut phrase = String::new();
    for (on, word) in [
        (settings.tags_mode(), "tags"),
        (settings.meta_mode(), "meta"),
        (settings.component_mode(), "nbt"),
    ] {
        if on {
            phrase.push_str(&format!(", {word}"));
        }
    }
    phrase
}

/// The indexed filter as the readout adds it: `, idx N` when the entry names
/// one (the jar's Off/1/2/3/4 choice). Off adds nothing, so a line that does
/// not use it reads exactly as it did before the slice.
fn index_phrase(settings: &ItemSettings) -> String {
    match settings.filter_index() {
        -1 => String::new(),
        index => format!(", idx {index}"),
    }
}

/// A connector side's settings as one readout line: side, mode, rate, priority,
/// filter, and how much one operation carries.
fn settings_line(entry: &Entry) -> String {
    let filter = match (
        entry.settings.filters().is_empty(),
        entry.settings.blacklist(),
    ) {
        (true, _) => "all".to_string(),
        (false, false) => entry.settings.filters().join(" "),
        (false, true) => format!("not {}", entry.settings.filters().join(" ")),
    };
    format!(
        "{x},{y},{z} {side} {mode}, {amount} every {interval} ticks, priority {priority}, filter {filter}{toggles}{idx}, {stock}{rs}{xm}{col}",
        x = entry.connector[0],
        y = entry.connector[1],
        z = entry.connector[2],
        side = FACE_NAMES[entry.side],
        mode = mode_word(entry.settings.mode()),
        amount = amount_phrase(&entry.settings),
        interval = entry.settings.interval(),
        priority = entry.settings.priority(),
        toggles = match_mode_phrase(&entry.settings),
        idx = index_phrase(&entry.settings),
        stock = stock_phrase(entry),
        rs = rs_phrase(entry.settings.rs_mode()),
        xm = extract_mode_phrase(entry.settings.extract_mode()),
        col = colour_phrase(entry.settings.colors().bits()),
    )
}

/// An energy connector side's settings as one readout line: side, mode,
/// rate in FE per tick, priority and, when set, the `minmax` stock level.
fn energy_settings_line(entry: &EnergyEntry) -> String {
    let mut line = format!(
        "{x},{y},{z} {side} {mode}, {rate} FE/tick, priority {priority}",
        x = entry.connector[0],
        y = entry.connector[1],
        z = entry.connector[2],
        side = FACE_NAMES[entry.side],
        mode = mode_word(entry.settings.mode()),
        rate = entry.settings.rate(),
        priority = entry.settings.priority(),
    );
    if let Some(minmax) = entry.settings.minmax() {
        line.push_str(&format!(", minmax {minmax}"));
    }
    line.push_str(&rs_phrase(entry.settings.rs_mode()));
    line.push_str(&colour_phrase(entry.settings.colors().bits()));
    line
}

/// A fluid connector side's settings as one readout line: side, mode,
/// rate in mB per operation, the ticks between operations, priority, the
/// fluid filter and, when set, the `minmax` stock level.
fn fluid_settings_line(entry: &FluidEntry) -> String {
    let mut line = format!(
        "{x},{y},{z} {side} {mode}, {rate} mB per operation every {interval} ticks, priority {priority}, filter {filter}",
        x = entry.connector[0],
        y = entry.connector[1],
        z = entry.connector[2],
        side = FACE_NAMES[entry.side],
        mode = mode_word(entry.settings.mode()),
        rate = entry.settings.rate(),
        interval = fluid_interval(entry.settings.speed()),
        priority = entry.settings.priority(),
        filter = entry.settings.filter().unwrap_or("all"),
    );
    if let Some(minmax) = entry.settings.minmax() {
        line.push_str(&format!(", minmax {minmax}"));
    }
    line.push_str(&rs_phrase(entry.settings.rs_mode()));
    line.push_str(&colour_phrase(entry.settings.colors().bits()));
    line
}

/// A logic connector side's settings as one readout line: side, role, and
/// the sensor's mode, operator and amount (with its filter and colour when
/// set) or the output's configured level, filter and the input channels it
/// reads.
fn logic_settings_line(entry: &LogicEntry) -> String {
    let mut role = match entry.settings.role() {
        LogicRole::Sensor => {
            let mut line = format!(
                "sensor {} {} {}",
                entry.settings.sensor_mode().name(),
                entry.settings.operator().name(),
                entry.settings.amount()
            );
            if let Some(filter) = entry.settings.filter() {
                line.push_str(&format!(", filter {filter}"));
            }
            if entry.settings.output_colour() != LogicColour::Off {
                line.push_str(&format!(
                    ", colour {}",
                    entry.settings.output_colour().name()
                ));
            }
            line
        }
        LogicRole::Output => {
            let mut line = format!(
                "output {} {} {}",
                entry.settings.redstone_out(),
                entry.settings.logic_filter().name(),
                entry.settings.input1().name()
            );
            if entry.settings.logic_filter().two_input() {
                line.push_str(&format!(" {}", entry.settings.input2().name()));
            }
            match entry.settings.logic_filter() {
                LogicFilter::Counter => {
                    line.push_str(&format!(", counter {}", entry.settings.counting_holder()));
                }
                LogicFilter::Timer => {
                    line.push_str(&format!(", timer {}", entry.settings.ticks_holder()));
                }
                _ => {}
            }
            if entry.settings.impulse() {
                line.push_str(&format!(", impulse {}", entry.settings.impulse_duration()));
            }
            line
        }
    };
    role.push_str(&rs_phrase(entry.settings.rs_mode()));
    role.push_str(&colour_phrase(entry.settings.colors().bits()));
    format!(
        "{x},{y},{z} {side} {role}",
        x = entry.connector[0],
        y = entry.connector[1],
        z = entry.connector[2],
        side = FACE_NAMES[entry.side],
    )
}

/// The network members as one readout field.
fn members(network: &[Pos]) -> String {
    if network.is_empty() {
        return "none".to_string();
    }
    network
        .iter()
        .map(|member| format!("{},{},{}", member[0], member[1], member[2]))
        .collect::<Vec<String>>()
        .join(" ")
}

/// Answer the command's source (its silence, track-output and swapped-in player
/// rules apply, as for any command).
fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

/// The controllers of `level` the level tick has seen, checked against the level
/// (a position whose controller is gone is left out of the readout).
fn known_controllers(
    host: &mut dyn ServerHost,
    keys: &Keys,
    level: LevelRef,
    controllers: &Mutex<Controllers>,
) -> Vec<Pos> {
    let mut guard = controllers
        .lock()
        .expect("the controller list lock is held for one vist");
    // The readout is the one consumer of this index, so it is also where the index is cleaned:
    // a position whose controller is gone is dropped instead of filtered again on every run,
    // and the set stays at its cap (the review finding).
    let live = |pos: Pos| level.block(&*host, pos) == Some(keys.controller);
    guard.prune(level, live);
    guard.known(level)
}

/// The refusal `/xnet info` answers a source that is too far away and not an operator.
const INFO_DENIED: &str =
    "XNet: too far away; stand within 6 blocks of the network or ask an operator";

/// Whether the command's source may read a network at `pos`: the acting player needs reach or
/// an operator's permission (the network is private: its positions and filters are the owner's
/// build), and the console may read anywhere.
fn diagnostics_allowed(host: &dyn ServerHost, pos: Pos) -> bool {
    let Some(player) = host.players().acting_player() else {
        return diagnostics_permitted(None, None);
    };
    let permission = player.permission_level(host);
    let distance = player
        .entity()
        .distance_to_sqr(
            host,
            [
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.5,
                f64::from(pos[2]) + 0.5,
            ],
        )
        .map(f64::sqrt);
    diagnostics_permitted(permission, distance)
}

/// A controller's readout: its network, its channels and every connector side.
fn controller_info(
    host: &mut dyn ServerHost,
    keys: &Keys,
    level: LevelRef,
    pos: Pos,
    controllers: &Mutex<Controllers>,
) {
    let Some(controller) = controller_at(host, keys, level, pos) else {
        feedback(host, "XNet: no controller there.");
        return;
    };
    let network = controller_network(host, keys, level, pos).unwrap_or_default();
    let enabled = enabled_channels(&controller);
    let colour = controller_colour(host, keys, level, pos).map_or("none", CableColor::name);
    // The derived colour mask (upstream TOP's "Color mask"), as its colours.
    let mask = controllers
        .lock()
        .expect("the colour mask lock is held for one read")
        .colour_mask_at(level, pos);
    let names = colour_names(mask);
    let mask = if names.is_empty() {
        "none".to_string()
    } else {
        names.join(" ")
    };
    feedback(
        host,
        &format!(
            "XNet controller at {},{},{}: network {}, colour {colour}, {enabled} channel(s) enabled, color mask {mask}",
            pos[0],
            pos[1],
            pos[2],
            members(&network)
        ),
    );
    // The buffer as one consistent snapshot with the session's paid-attempt
    // count and the level tick: the exact-delta readout (one enabled
    // channel drops 1 FE a tick plus 2 FE a paid attempt).
    let operations = controllers
        .lock()
        .expect("the operations lock is held for one read")
        .operations(level, pos);
    let tick = level.game_time(host).unwrap_or(0);
    let held = energy_at(host, keys, level, pos, CONTROLLER_CAPACITY_FE);
    feedback(
        host,
        &format!(
            "XNet controller at {},{},{}: energy {held}/{CONTROLLER_CAPACITY_FE} FE, {operations} operation(s), tick {tick}",
            pos[0], pos[1], pos[2]
        ),
    );
    for (index, channel) in controller.channels() {
        if channel.kind() == ChannelType::None {
            continue;
        }
        let sides = match channel.kind() {
            ChannelType::Energy => channel.energy_entries().len(),
            ChannelType::Fluid => channel.fluid_entries().len(),
            ChannelType::Logic => channel.logic_entries().len(),
            _ => channel.entries().len(),
        };
        // The channel's own switch and name, as the controller screen shows
        // them: each suffix appears only when it is set, so a plain channel
        // reads as before.
        let state = if channel.enabled() { "" } else { ", disabled" };
        let named = if channel.name().is_empty() {
            String::new()
        } else {
            format!(", named {}", channel.name())
        };
        feedback(
            host,
            &format!(
                "XNet controller at {},{},{}: channel {index} {}, {} connector(s), {}{state}{named}",
                pos[0],
                pos[1],
                pos[2],
                channel.kind().name(),
                sides,
                channel.mode().name()
            ),
        );
        for entry in channel.entries() {
            feedback(
                host,
                &format!(
                    "XNet controller at {},{},{}: channel {index} {}",
                    pos[0],
                    pos[1],
                    pos[2],
                    settings_line(entry)
                ),
            );
        }
        for entry in channel.energy_entries() {
            feedback(
                host,
                &format!(
                    "XNet controller at {},{},{}: channel {index} {}",
                    pos[0],
                    pos[1],
                    pos[2],
                    energy_settings_line(entry)
                ),
            );
        }
        for entry in channel.fluid_entries() {
            feedback(
                host,
                &format!(
                    "XNet controller at {},{},{}: channel {index} {}",
                    pos[0],
                    pos[1],
                    pos[2],
                    fluid_settings_line(entry)
                ),
            );
        }
        for entry in channel.logic_entries() {
            feedback(
                host,
                &format!(
                    "XNet controller at {},{},{}: channel {index} {}",
                    pos[0],
                    pos[1],
                    pos[2],
                    logic_settings_line(entry)
                ),
            );
        }
    }
    // The indexed filters the item entries can name (upstream's four filter
    // module slots), one line per non-empty slot.
    for (slot, entries) in controller.indexed_filters().iter().enumerate() {
        if entries.is_empty() {
            continue;
        }
        feedback(
            host,
            &format!(
                "XNet controller at {},{},{}: indexed filter {}: {}",
                pos[0],
                pos[1],
                pos[2],
                slot + 1,
                entries.join(" ")
            ),
        );
    }
}

/// A connector's readout: its network, and every controller channel that uses it.
fn connector_info(
    host: &mut dyn ServerHost,
    keys: &Keys,
    level: LevelRef,
    pos: Pos,
    controllers: &Mutex<Controllers>,
) {
    let network = network_of(host, keys, level, pos);
    feedback(
        host,
        &format!(
            "XNet connector at {},{},{}: network {}",
            pos[0],
            pos[1],
            pos[2],
            members(&network)
        ),
    );
    // The enabled sides (the connector screen's toggles; upstream's
    // ConnectorData enabled bitmask, saved on the connector's block entity).
    let sides: Vec<String> = (0..FACE_COUNT)
        .map(|face| {
            format!(
                "{}={}",
                FACE_NAMES[face],
                side_enabled_at(host, level, pos, face)
            )
        })
        .collect();
    feedback(
        host,
        &format!(
            "XNet connector at {},{},{}: sides {}",
            pos[0],
            pos[1],
            pos[2],
            sides.join(" ")
        ),
    );
    // Its saved name (upstream's `ConnectorData.name`, the connector GUI's
    // text field; here `/xnet name`): `name <name>` or `name none`.
    let name = connector_name_at(host, level, pos);
    feedback(
        host,
        &format!(
            "XNet connector at {},{},{}: {}",
            pos[0],
            pos[1],
            pos[2],
            name_line(name.as_deref())
        ),
    );
    // The power this connector currently emits, per emitting face (upstream's
    // `powerOut[side]`): the mirror the `block_signal` part answers from.
    let dimension = host.dimension();
    let power = controllers
        .lock()
        .expect("the signal lock is held for one read")
        .power_at(dimension, pos);
    let faces: Vec<String> = (0..FACE_COUNT)
        .filter(|&face| power[face] > 0)
        .map(|face| format!("{}={}", FACE_NAMES[face], power[face]))
        .collect();
    feedback(
        host,
        &format!(
            "XNet connector at {},{},{}: power {}",
            pos[0],
            pos[1],
            pos[2],
            if faces.is_empty() {
                "none".to_string()
            } else {
                faces.join(",")
            }
        ),
    );
    // An advanced connector's own FE buffer (upstream's `energy` store,
    // `ConnectorTileEntity.java:186,200`, capacity `Config.java:101-103`),
    // read through its declared ENERGY buffer: the parsed capacity proof.
    if level
        .block(host, pos)
        .is_some_and(|block| keys.is_advanced(block))
    {
        let held = level
            .capability(host, &ENERGY, pos, Some(Direction::Up))
            .map_or(0, |handler| handler.amount(host));
        feedback(
            host,
            &format!(
                "XNet connector at {},{},{}: energy {held}/{ADVANCED_CONNECTOR_CAPACITY_FE} FE",
                pos[0], pos[1], pos[2]
            ),
        );
    }
    let mut listed = 0;
    for controller_pos in known_controllers(host, keys, level, controllers) {
        let Some(controller) = controller_at(host, keys, level, controller_pos) else {
            continue;
        };
        for (index, channel) in controller.channels() {
            for entry in channel.entries() {
                if entry.connector != pos {
                    continue;
                }
                listed += 1;
                feedback(
                    host,
                    &format!(
                        "XNet connector at {},{},{}: channel {index} {}",
                        pos[0],
                        pos[1],
                        pos[2],
                        settings_line(entry)
                    ),
                );
            }
            for entry in channel.energy_entries() {
                if entry.connector != pos {
                    continue;
                }
                listed += 1;
                feedback(
                    host,
                    &format!(
                        "XNet connector at {},{},{}: channel {index} {}",
                        pos[0],
                        pos[1],
                        pos[2],
                        energy_settings_line(entry)
                    ),
                );
            }
            for entry in channel.fluid_entries() {
                if entry.connector != pos {
                    continue;
                }
                listed += 1;
                feedback(
                    host,
                    &format!(
                        "XNet connector at {},{},{}: channel {index} {}",
                        pos[0],
                        pos[1],
                        pos[2],
                        fluid_settings_line(entry)
                    ),
                );
            }
            for entry in channel.logic_entries() {
                if entry.connector != pos {
                    continue;
                }
                listed += 1;
                feedback(
                    host,
                    &format!(
                        "XNet connector at {},{},{}: channel {index} {}",
                        pos[0],
                        pos[1],
                        pos[2],
                        logic_settings_line(entry)
                    ),
                );
            }
        }
    }
    if listed == 0 {
        feedback(
            host,
            &format!(
                "XNet connector at {},{},{}: no channel uses it",
                pos[0], pos[1], pos[2]
            ),
        );
    }
}

/// Declare `/xnet info` and the operator commands that edit a channel. `info` is
/// a readout for every player; the editors stand in for the controller screen,
/// which is a gap in this slice, so they are operator-only (level 2), like a
/// command that changes a machine's settings.
pub(crate) fn register_commands(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("xnet info <pos:block_pos>"));
    for usage in [
        // A channel's kind, then optionally its own on/off switch (upstream's
        // `ChannelInfo.enabled`, the controller screen's channel toggle):
        // `/xnet channel <pos> <channel> enabled <on|off>`, or its name
        // (`ChannelInfo.channelName`, the screen's text field):
        // `/xnet channel <pos> <channel> name <text>` (`-` clears it). The
        // switch and the name are arguments of the same root rather than
        // literal branches, because a literal `enabled` beside the
        // `<kind:word>` argument did not parse in game (measured, run
        // 50566562924). The trailing argument is a greedy `text`, so a name
        // keeps its spaces.
        "xnet channel <pos:block_pos> <channel:integer> <kind:word> [on:text]",
        "xnet connector <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <mode:word>",
        "xnet remove <pos:block_pos> <channel:integer> <connector:block_pos> <side:word>",
        "xnet speed <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <ticks:integer>",
        "xnet priority <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <priority:integer>",
        // The shared redstone gate of every channel kind's entry (upstream's
        // RSMode, `DefaultChannelSettings.checkRedstone`).
        "xnet redstone <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <mode:word>",
        // The entry's four "enable on color" slots (upstream's connector GUI
        // colour selectors, `AbstractConnectorSettings`): the controller's
        // derived mask must hold every colour an entry names.
        "xnet enablecolor <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <slot:integer> <colour:word>",
        // The item extractor's slot cursor (upstream's ExtractMode on the
        // connector settings, its index saved on the channel).
        "xnet extractmode <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <mode:word>",
        "xnet stack <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <stack:word>",
        "xnet amount <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <amount:integer>",
        "xnet count <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <count:word>",
        "xnet mode <pos:block_pos> <channel:integer> <mode:word>",
        "xnet rate <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <amount:integer>",
        "xnet threshold <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <amount:integer>",
        "xnet operator <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <op:word>",
        // What a logic sensor scans (upstream's SensorMode choice): off, rs,
        // energy, item or fluid.
        "xnet sensormode <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <mode:word>",
        "xnet redstoneout <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <level:integer>",
        // The logic channel's colour mask and its output filter: a sensor's
        // colour bit (upstream's RSSensor output colour), an output's
        // LogicFilter and the two input channel colours it reads.
        "xnet color <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <colour:word>",
        "xnet logicfilter <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <filter:word>",
        "xnet input <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <input:integer> <colour:word>",
        // The stateful filters' own fields (upstream's output GUI): the
        // counter's holder, the timer's holder, the impulse toggle and how
        // long its impulse lasts.
        "xnet counter <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <holder:integer>",
        "xnet timer <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <ticks:integer>",
        "xnet impulse <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <on:word>",
        "xnet impulseduration <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <ticks:integer>",
        "xnet charge <pos:block_pos> <amount:integer>",
        "xnet publish <pos:block_pos> <colour:word>",
        // The wireless router's owner and its public/private access
        // (upstream's placer UUID and the wireless GUI's public toggle).
        "xnet owner <pos:block_pos> <owner:word>",
        "xnet access <pos:block_pos> <access:word>",
        "xnet facade <pos:block_pos> <colour:word> <mimic:text>",
        "xnet proxy <pos:block_pos> <level:integer>",
        // The connector's name (upstream's GuiConnector text field): a greedy
        // text argument, so a name keeps its spaces; `-` clears it.
        "xnet name <pos:block_pos> <name:text>",
        // The connector's six enabled sides (upstream's GuiConnector direction
        // toggles, `ConnectorData.enabled`): `on` or `off` per face.
        "xnet side <pos:block_pos> <side:word> <on:word>",
        // The item is a `text` argument: an item id contains `:`, which a `word` argument ends at.
        "xnet filter <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <item:text>",
        "xnet unfilter <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <item:text>",
        "xnet blacklist <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <on:word>",
        // The item filter's matching toggles (upstream's Tags/Meta/NBT buttons).
        "xnet filtermode <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <mode:word> <on:word>",
        // The indexed filter: which of the controller's four slots an entry
        // also matches (upstream's filterIndex), and the slots' own entries.
        "xnet filterindex <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <index:word>",
        "xnet indexfilter <pos:block_pos> <index:integer> <item:text>",
        // The fluid channel's stock level (upstream's minmax field): a count,
        // or - to clear it.
        "xnet minmax <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <count:word>",
    ] {
        event.commands.push(Command::op(usage, 2));
    }
}

/// The `pos`-style argument of a command as a block position.
fn arg_pos(command: &CommandInvocation, name: &str) -> Option<Pos> {
    match command.argument(name)? {
        CommandArgumentValue::BlockPos(pos) => Some(*pos),
        _ => None,
    }
}

/// An `integer` argument of a command.
fn arg_int(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name)? {
        CommandArgumentValue::Integer(value) => Some(*value),
        _ => None,
    }
}

/// A `word` argument of a command.
fn arg_word<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match command.argument(name)? {
        CommandArgumentValue::String(word) => Some(word),
        _ => None,
    }
}

/// A greedy `text` argument (the usage's last one): it keeps its spaces.
fn arg_text<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match command.argument(name)? {
        CommandArgumentValue::String(text) => Some(text),
        _ => None,
    }
}

/// Which saved field of a wireless router `/xnet owner` or `/xnet access`
/// edits.
#[derive(Clone, Copy)]
enum WirelessField {
    /// The owner the wireless channel key carries (`getOwnerUUID`).
    Owner,
    /// The public/private access (`WirelessRouterData.publicAccess`).
    Access,
}

/// `/xnet owner <pos> <owner|->` and `/xnet access <pos> <public|private>`:
/// write one saved field on a wireless router's block entity and report the
/// read-back. Both always cancel the command; a bad argument reports the
/// usage instead of a write.
fn edit_wireless_router(
    host: &mut dyn ServerHost,
    level: LevelRef,
    command: &CommandInvocation,
    field: WirelessField,
) -> Flow {
    let (name, usage) = match field {
        WirelessField::Owner => ("owner", "Usage: /xnet owner <x> <y> <z> <owner|->"),
        WirelessField::Access => ("access", "Usage: /xnet access <x> <y> <z> <public|private>"),
    };
    let (Some(pos), Some(value)) = (arg_pos(command, "pos"), arg_word(command, name)) else {
        feedback(host, usage);
        return Flow::Cancel;
    };
    let Some(keys) = keys(host) else {
        feedback(host, "XNet: the blocks are not registered.");
        return Flow::Cancel;
    };
    if level.block(host, pos) != Some(keys.wireless_router) {
        feedback(host, "XNet: no wireless router there.");
        return Flow::Cancel;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        feedback(host, "XNet: no wireless router there.");
        return Flow::Cancel;
    };
    let mut data = Compound::new();
    let read_back = match field {
        WirelessField::Owner => {
            let owner = if value == "-" { "" } else { value };
            data.insert(OWNER_KEY.into(), Tag::String(owner.into()));
            if owner.is_empty() {
                "owner none".to_string()
            } else {
                format!("owner {owner}")
            }
        }
        WirelessField::Access => {
            let Some(public) = parse_access(value) else {
                feedback(host, "XNet: the access is public or private.");
                return Flow::Cancel;
            };
            let access = if public { "public" } else { "private" };
            data.insert(ACCESS_KEY.into(), Tag::String(access.into()));
            format!("access {access}")
        }
    };
    let _ = entity.merge_data(host, data);
    feedback(
        host,
        &format!(
            "XNet: wireless router at {},{},{} {read_back}",
            pos[0], pos[1], pos[2]
        ),
    );
    Flow::Cancel
}

/// The four arguments every channel editor shares: the controller, its channel,
/// the connector and the side facing the container.
fn entry_args(command: &CommandInvocation) -> Option<(Pos, usize, Pos, usize)> {
    let index = usize::try_from(arg_int(command, "channel")?).ok()?;
    let side = face_named(arg_word(command, "side")?)?;
    Some((
        arg_pos(command, "pos")?,
        index,
        arg_pos(command, "connector")?,
        side,
    ))
}

/// The level a command acts in: the acting player's own.
fn acting_level(host: &dyn ServerHost) -> Option<LevelRef> {
    let player = host.players().acting_player()?;
    player.level(host)
}

/// The kind of the channel `index` of the controller at `pos`, if there is one.
fn kind_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    index: usize,
) -> Option<ChannelType> {
    keys(host)
        .and_then(|keys| controller_at(host, &keys, level, pos))
        .and_then(|controller| controller.channel(index).map(|channel| channel.kind()))
}

/// Replace one channel of the controller at `pos` with what `edit` returns.
fn edit_channel(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    index: usize,
    edit: impl FnOnce(Channel) -> Option<Channel>,
) -> Result<Channel, &'static str> {
    let Some(keys) = keys(host) else {
        return Err("XNet: the blocks are not registered.");
    };
    let Some(controller) = controller_at(host, &keys, level, pos) else {
        return Err("XNet: no controller there.");
    };
    let Some(channel) = controller.channel(index) else {
        return Err("XNet: the channel is 0 to 7.");
    };
    let Some(updated) = edit(channel.clone()) else {
        return Err("XNet: that connector side is not on the channel.");
    };
    let next = controller.with_channel(index, updated.clone());
    let Some(entity) = host.block_entity(level, pos) else {
        return Err("XNet: no controller there.");
    };
    entity
        .merge_data(host, controller_data(&next))
        .map_err(|_| "XNet: the controller refused the settings.")?;
    Ok(updated)
}

/// Merge one indexed filter slot of the controller at `pos`, writing only that
/// slot's own key so its channels are never touched.
fn edit_indexed_filter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    slot: usize,
    edit: impl FnOnce(Vec<String>) -> Vec<String>,
) -> Result<Vec<String>, &'static str> {
    let Some(keys) = keys(host) else {
        return Err("XNet: the blocks are not registered.");
    };
    let Some(controller) = controller_at(host, &keys, level, pos) else {
        return Err("XNet: no controller there.");
    };
    let next = edit(controller.indexed_filter(slot).unwrap_or(&[]).to_vec());
    let Some(entity) = host.block_entity(level, pos) else {
        return Err("XNet: no controller there.");
    };
    let mut data = Compound::new();
    data.insert(
        indexed_filter_key(slot).as_str().into(),
        Tag::String(next.join(",").as_str().into()),
    );
    entity
        .merge_data(host, data)
        .map_err(|_| "XNet: the controller refused the filter.")?;
    Ok(next)
}

/// Edit one logic output's settings: the shared shape of the output editors
/// (`counter`, `timer`, `impulse`, `impulseduration`). `edit` changes the
/// entry's settings and `done` words the answer after the successful edit.
fn edit_logic_output(
    host: &mut dyn ServerHost,
    level: LevelRef,
    command: &CommandInvocation,
    usage: &str,
    edit: impl FnOnce(LogicSettings) -> LogicSettings,
    done: impl FnOnce(&LogicSettings) -> String,
) -> Flow {
    let Some((pos, index, connector, side)) = entry_args(command) else {
        feedback(host, usage);
        return Flow::Cancel;
    };
    let role = keys(host)
        .and_then(|keys| controller_at(host, &keys, level, pos))
        .and_then(|controller| controller.channel(index).cloned())
        .and_then(|channel| channel.logic_entry(connector, side).cloned())
        .map(|settings| settings.role());
    if role != Some(LogicRole::Output) {
        feedback(host, "XNet: that connector side is not a logic output.");
        return Flow::Cancel;
    }
    let edited = edit_channel(host, level, pos, index, |channel| {
        let settings = edit(channel.logic_entry(connector, side)?.clone());
        Some(channel.with_logic_entry(LogicEntry {
            connector,
            side,
            settings,
        }))
    });
    match edited {
        Ok(channel) => {
            let line = channel
                .logic_entry(connector, side)
                .map_or_else(String::new, done);
            feedback(
                host,
                &format!(
                    "XNet: {},{},{} {} {line}",
                    connector[0], connector[1], connector[2], FACE_NAMES[side]
                ),
            );
        }
        Err(message) => feedback(host, message),
    }
    Flow::Cancel
}

/// Restart a channel's round-robin offset, as upstream's `update` does when the
/// channel's settings change.
fn reset_offset(controllers: &Mutex<Controllers>, level: LevelRef, pos: Pos, index: usize) {
    controllers
        .lock()
        .expect("the round-robin lock is held for one write")
        .remember_offset(level, pos, index, 0);
}

/// Forget one channel's extract-mode cursors: a channel of a new kind is new
/// settings upstream, and its `extractIndices` live on that settings object.
fn reset_extract_cursors(
    controllers: &Mutex<Controllers>,
    level: LevelRef,
    pos: Pos,
    index: usize,
) {
    controllers
        .lock()
        .expect("the extract-mode lock is held for one write")
        .extract_cursors
        .retain(|(cursor_level, cursor_pos, cursor_channel, _), _| {
            *cursor_level != level || *cursor_pos != pos || *cursor_channel != index
        });
}

/// Push up to `amount` FE into the block at `pos` through its `ENERGY`
/// capability, one capped insert at a time in one transaction (the surface a
/// generator or an energy channel fills: the controller, or any block
/// answering `ENERGY`, such as a sibling mod's storage). Returns how much
/// went in.
fn charge_at(host: &mut dyn ServerHost, level: LevelRef, pos: Pos, amount: u32) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let Some(handler) = level.capability(host, &ENERGY, pos, Some(Direction::Up)) else {
            return Ok(0);
        };
        let mut moved: u32 = 0;
        let mut remaining = amount;
        while remaining > 0 {
            let chunk = remaining.min(CONTROLLER_MAX_RECEIVE_FE);
            let went = handler.insert(host, tx, chunk);
            if went == 0 {
                break;
            }
            moved += went;
            remaining -= went;
        }
        Ok(moved)
    })
    .unwrap_or(0)
}

/// Whether the block actually standing at a connector position is one of the
/// advanced connector kinds: their speed list floors at 5 ticks and their rate
/// ceilings are the advanced ones (upstream `ConnectorBlock.isAdvancedConnector`
/// reads the block at the connector, `:367-371`).
fn connector_is_advanced(host: &dyn ServerHost, level: LevelRef, connector: Pos) -> bool {
    keys(host).is_some_and(|keys| {
        level
            .block(host, connector)
            .is_some_and(|block| keys.is_advanced(block))
    })
}

/// Run one `/xnet` command: the readout and the settings path that stands in for
/// the controller screen.
pub(crate) fn run_command(
    host: &mut dyn ServerHost,
    controllers: &Mutex<Controllers>,
    command: &CommandInvocation,
) -> Flow {
    let literals: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if !matches!(literals.first(), Some(&"xnet")) {
        return Flow::Continue;
    }
    let Some(level) = acting_level(host) else {
        feedback(host, "XNet: no level to act in.");
        return Flow::Cancel;
    };
    match literals.as_slice() {
        ["xnet", "info"] => {
            let Some(pos) = arg_pos(command, "pos") else {
                feedback(host, "Usage: /xnet info <x> <y> <z>");
                return Flow::Cancel;
            };
            // A network's positions and its filters are its owner's build, so the diagnostic is
            // a nearby read or an operator's, not a remote probe (the review finding).
            if !diagnostics_allowed(host, pos) {
                feedback(host, INFO_DENIED);
                return Flow::Cancel;
            }
            let block = keys(host).zip(level.block(host, pos));
            match block {
                Some((keys, block)) if block == keys.controller => {
                    controller_info(host, &keys, level, pos, controllers);
                }
                Some((keys, block)) if block == keys.connector || keys.is_advanced(block) => {
                    connector_info(host, &keys, level, pos, controllers);
                }
                Some((keys, block)) if block == keys.facade => {
                    let colour = facade_colour_at(host, level, pos)
                        .map_or("none".to_string(), |c| c.name().to_string());
                    let mimic = host
                        .block_entity(level, pos)
                        .and_then(|entity| entity.data(host))
                        .and_then(|data| match data.get(&FACADE_MIMIC_KEY.into()) {
                            Some(Tag::String(value)) => Some(value.to_string_lossy()),
                            _ => None,
                        })
                        .unwrap_or_else(|| "none".to_string());
                    feedback(
                        host,
                        &format!(
                            "XNet facade at {},{},{}: colour {colour} mimicking {mimic}",
                            pos[0], pos[1], pos[2]
                        ),
                    );
                }
                Some((keys, block)) if block == keys.router => {
                    let word = published_at(host, level, pos).map_or("none", CableColor::name);
                    feedback(
                        host,
                        &format!(
                            "XNet router at {},{},{}: published {word}",
                            pos[0], pos[1], pos[2]
                        ),
                    );
                }
                Some((keys, block))
                    if block == keys.redstone_proxy || block == keys.redstone_proxy_upd =>
                {
                    let saved = proxy_level_at(host, level, pos);
                    feedback(
                        host,
                        &format!(
                            "XNet redstone proxy at {},{},{}: level {saved}",
                            pos[0], pos[1], pos[2]
                        ),
                    );
                }
                Some((keys, block)) if block == keys.wireless_router => {
                    let word = published_at(host, level, pos).map_or("none", CableColor::name);
                    let range = wireless_range_at(host, &keys, level, pos);
                    let antenna = if range < 0 {
                        "no antenna".to_string()
                    } else if range == i32::MAX {
                        "antenna infinite".to_string()
                    } else {
                        format!("antenna range {range}")
                    };
                    let owner = owner_at(host, level, pos);
                    let owner = if owner.is_empty() {
                        "none".to_string()
                    } else {
                        owner
                    };
                    let access = if is_public_at(host, level, pos) {
                        "public"
                    } else {
                        "private"
                    };
                    let energy = energy_at(host, &keys, level, pos, WIRELESS_ROUTER_CAPACITY_FE);
                    feedback(
                        host,
                        &format!(
                            "XNet wireless router at {},{},{}: published {word}, {antenna}, owner {owner}, {access}, energy {energy}/{WIRELESS_ROUTER_CAPACITY_FE} FE",
                            pos[0], pos[1], pos[2]
                        ),
                    );
                }
                _ => feedback(host, "XNet: no controller or connector at that position."),
            }
            Flow::Cancel
        }
        ["xnet", "channel"] => {
            let (Some(pos), Some(index)) = (arg_pos(command, "pos"), arg_int(command, "channel"))
            else {
                feedback(
                    host,
                    "Usage: /xnet channel <x> <y> <z> <channel> <none|item|energy|fluid|logic> | enabled <on|off> | name <text>",
                );
                return Flow::Cancel;
            };
            let Ok(index) = usize::try_from(index) else {
                feedback(host, "XNet: the channel is 0 to 7.");
                return Flow::Cancel;
            };
            let Some(kind) = arg_word(command, "kind") else {
                feedback(
                    host,
                    "Usage: /xnet channel <x> <y> <z> <channel> <none|item|energy|fluid|logic> | enabled <on|off> | name <text>",
                );
                return Flow::Cancel;
            };
            // The channel's own switch, `channel <pos> <channel> enabled <on|off>`
            // (upstream's `ChannelInfo.setEnabled`, the controller screen's toggle).
            if kind == "enabled" {
                let on = match arg_text(command, "on") {
                    Some("on" | "true") => true,
                    Some("off" | "false") => false,
                    _ => {
                        feedback(host, "XNet: the channel switch is on or off.");
                        return Flow::Cancel;
                    }
                };
                let edited = edit_channel(host, level, pos, index, |channel| {
                    if channel.kind() == ChannelType::None {
                        None
                    } else {
                        Some(channel.with_enabled(on))
                    }
                });
                match edited {
                    Ok(channel) => {
                        // A new state is new settings for the round-robin offset,
                        // as upstream's `update` resets it.
                        reset_offset(controllers, level, pos, index);
                        let word = if channel.enabled() {
                            "enabled"
                        } else {
                            "disabled"
                        };
                        feedback(host, &format!("XNet: channel {index} is {word}"));
                    }
                    Err(message) => feedback(host, message),
                }
                return Flow::Cancel;
            }
            // The channel's own name, `channel <pos> <channel> name <text>`
            // (upstream's `ChannelInfo.setChannelName`, the controller screen's
            // text field; `-` clears it, like the connector's name command).
            if kind == "name" {
                let Some(name) = arg_text(command, "on") else {
                    feedback(
                        host,
                        "XNet: the channel name is missing (use `-` to clear it).",
                    );
                    return Flow::Cancel;
                };
                let name = if name == "-" { "" } else { name };
                let edited = edit_channel(host, level, pos, index, |channel| {
                    if channel.kind() == ChannelType::None {
                        None
                    } else {
                        Some(channel.with_name(name))
                    }
                });
                match edited {
                    Ok(channel) => {
                        let word = if channel.name().is_empty() {
                            "unnamed".to_string()
                        } else {
                            format!("named {}", channel.name())
                        };
                        feedback(host, &format!("XNet: channel {index} is {word}"));
                    }
                    Err(message) => feedback(host, message),
                }
                return Flow::Cancel;
            }
            if arg_text(command, "on").is_some() {
                feedback(
                    host,
                    "XNet: the trailing word applies only to `enabled` and `name` (e.g. /xnet channel <x> <y> <z> <channel> enabled off).",
                );
                return Flow::Cancel;
            }
            let Some(kind) = ChannelType::named(kind) else {
                feedback(
                    host,
                    "XNet: the channel kind is none, item, energy, fluid or logic.",
                );
                return Flow::Cancel;
            };
            // Changing the kind replaces the channel's settings, as the channel
            // editor does; naming the same kind keeps them.
            let edited = edit_channel(host, level, pos, index, |channel| {
                Some(if channel.kind() == kind {
                    channel
                } else {
                    Channel::new(kind)
                })
            });
            match edited {
                Ok(_) => {
                    // A new kind is new settings, so the offset restarts with them.
                    reset_offset(controllers, level, pos, index);
                    reset_extract_cursors(controllers, level, pos, index);
                    if kind != ChannelType::Logic {
                        // A channel that stops being logic stops driving its
                        // outputs, so they fall silent now rather than holding
                        // their last level.
                        silence_logic_outputs(host, level, controllers, pos, index);
                    }
                    feedback(
                        host,
                        &format!("XNet: channel {index} is now {}", kind.name()),
                    )
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "connector"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet connector <x> <y> <z> <channel> <cx> <cy> <cz> <side> <ins|ext>",
                );
                return Flow::Cancel;
            };
            // Upstream's controller screen lists only connectable sides
            // (`ConnectorBlock.isConnectable`), and a disabled connector side
            // is never connectable (`ConnectorTileEntity.isEnabled`): an entry
            // cannot be created on it. An entry already on the channel keeps
            // running, as the jar never re-reads the mask when it ticks.
            if !side_enabled_at(host, level, connector, side) {
                feedback(
                    host,
                    &format!(
                        "XNet: the connector side {} is not enabled (use /xnet side {},{},{} {} on).",
                        FACE_NAMES[side],
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side]
                    ),
                );
                return Flow::Cancel;
            }
            // A logic channel's sides are sensors and outputs, not ins/ext.
            let kind = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).map(|channel| channel.kind()));
            if kind == Some(ChannelType::Logic) {
                let Some(role) = arg_word(command, "mode").and_then(LogicRole::named) else {
                    feedback(host, "XNet: the mode is sensor or output.");
                    return Flow::Cancel;
                };
                let settings = match role {
                    LogicRole::Sensor => LogicSettings::new_sensor(),
                    LogicRole::Output => LogicSettings::new_output(),
                };
                let edited = edit_channel(host, level, pos, index, |channel| {
                    Some(channel.with_logic_entry(LogicEntry {
                        connector,
                        side,
                        settings,
                    }))
                });
                match edited {
                    Ok(_) => feedback(
                        host,
                        &format!(
                            "XNet: channel {index} uses {},{},{} {} as a {} side",
                            connector[0],
                            connector[1],
                            connector[2],
                            FACE_NAMES[side],
                            role.name()
                        ),
                    ),
                    Err(message) => feedback(host, message),
                }
                return Flow::Cancel;
            }
            let Some(mode) = arg_word(command, "mode").and_then(TransferMode::named) else {
                feedback(host, "XNet: the mode is ins or ext.");
                return Flow::Cancel;
            };
            let advanced = connector_is_advanced(host, level, connector);
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Energy {
                    Some(channel.with_energy_entry(EnergyEntry {
                        connector,
                        side,
                        settings: EnergySettings::new_for(mode, advanced),
                    }))
                } else if channel.kind() == ChannelType::Fluid {
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings: FluidSettings::new(mode),
                    }))
                } else {
                    Some(channel.with_entry(Entry {
                        connector,
                        side,
                        settings: ItemSettings::new(mode),
                    }))
                }
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: channel {index} uses {},{},{} {} as an {} side",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        mode_word(mode)
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "remove"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet remove <x> <y> <z> <channel> <cx> <cy> <cz> <side>",
                );
                return Flow::Cancel;
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Energy {
                    channel.energy_entry(connector, side)?;
                    Some(channel.without_energy_entry(connector, side))
                } else if channel.kind() == ChannelType::Fluid {
                    channel.fluid_entry(connector, side)?;
                    Some(channel.without_fluid_entry(connector, side))
                } else if channel.kind() == ChannelType::Logic {
                    channel.logic_entry(connector, side)?;
                    Some(channel.without_logic_entry(connector, side))
                } else {
                    channel.entry(connector, side)?;
                    Some(channel.without(connector, side))
                }
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: channel {index} no longer uses {},{},{} {}",
                        connector[0], connector[1], connector[2], FACE_NAMES[side]
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "speed"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet speed <x> <y> <z> <channel> <cx> <cy> <cz> <side> <ticks>",
                );
                return Flow::Cancel;
            };
            let Some(ticks) = arg_int(command, "ticks").and_then(|ticks| u32::try_from(ticks).ok())
            else {
                feedback(host, "XNet: the interval is a whole number of ticks.");
                return Flow::Cancel;
            };
            // The speed list depends on the connector kind: an advanced
            // connector floors at 5 ticks, a normal one at 10 (upstream
            // `Constants.SPEEDS`/`ADVANCED_SPEEDS`), judged by the block
            // actually standing at the connector position. A fluid entry uses
            // the fluid screen's own list (its ticks are the item list's x 2,
            // `FluidConnectorSettings.java:169-170`).
            let advanced = connector_is_advanced(host, level, connector);
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Fluid {
                    let settings = channel
                        .fluid_entry(connector, side)?
                        .clone()
                        .with_speed(fluid_speed_for(ticks, advanced));
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings,
                    }))
                } else {
                    let settings = channel
                        .entry(connector, side)?
                        .clone()
                        .with_interval(clamp_speed(ticks, advanced));
                    Some(channel.with_entry(Entry {
                        connector,
                        side,
                        settings,
                    }))
                }
            });
            match edited {
                Ok(channel) => {
                    let line = if channel.kind() == ChannelType::Fluid {
                        format!(
                            "XNet: {},{},{} {} moves fluid every {} ticks",
                            connector[0],
                            connector[1],
                            connector[2],
                            FACE_NAMES[side],
                            channel
                                .fluid_entry(connector, side)
                                .map_or(0, |settings| fluid_interval(settings.speed()))
                        )
                    } else {
                        format!(
                            "XNet: {},{},{} {} moves {SINGLE_AMOUNT} item every {} ticks",
                            connector[0],
                            connector[1],
                            connector[2],
                            FACE_NAMES[side],
                            channel
                                .entry(connector, side)
                                .map_or(0, ItemSettings::interval)
                        )
                    };
                    feedback(host, &line);
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "priority"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet priority <x> <y> <z> <channel> <cx> <cy> <cz> <side> <priority>",
                );
                return Flow::Cancel;
            };
            let Some(priority) = arg_int(command, "priority") else {
                feedback(host, "XNet: the priority is a whole number.");
                return Flow::Cancel;
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Energy {
                    let settings = channel
                        .energy_entry(connector, side)?
                        .clone()
                        .with_priority(priority);
                    Some(channel.with_energy_entry(EnergyEntry {
                        connector,
                        side,
                        settings,
                    }))
                } else if channel.kind() == ChannelType::Fluid {
                    let settings = channel
                        .fluid_entry(connector, side)?
                        .clone()
                        .with_priority(priority);
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings,
                    }))
                } else {
                    let settings = channel
                        .entry(connector, side)?
                        .clone()
                        .with_priority(priority);
                    Some(channel.with_entry(Entry {
                        connector,
                        side,
                        settings,
                    }))
                }
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} has priority {priority}",
                        connector[0], connector[1], connector[2], FACE_NAMES[side]
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "redstone"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet redstone <x> <y> <z> <channel> <cx> <cy> <cz> <side> <ignored|off|on|pulse>",
                );
                return Flow::Cancel;
            };
            let Some(mode) = arg_word(command, "mode").and_then(RsMode::named) else {
                feedback(
                    host,
                    "XNet: the redstone mode is ignored, off, on or pulse.",
                );
                return Flow::Cancel;
            };
            // The gate is on the connector settings, shared by every kind
            // (`AbstractConnectorSettings`), so the channel's own entry list
            // decides which settings object is edited.
            let edited = edit_channel(host, level, pos, index, |channel| match channel.kind() {
                ChannelType::Energy => {
                    let settings = channel
                        .energy_entry(connector, side)?
                        .clone()
                        .with_rs_mode(mode);
                    Some(channel.with_energy_entry(EnergyEntry {
                        connector,
                        side,
                        settings,
                    }))
                }
                ChannelType::Fluid => {
                    let settings = channel
                        .fluid_entry(connector, side)?
                        .clone()
                        .with_rs_mode(mode);
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings,
                    }))
                }
                ChannelType::Logic => {
                    let settings = channel
                        .logic_entry(connector, side)?
                        .clone()
                        .with_rs_mode(mode);
                    Some(channel.with_logic_entry(LogicEntry {
                        connector,
                        side,
                        settings,
                    }))
                }
                _ => {
                    let settings = channel.entry(connector, side)?.clone().with_rs_mode(mode);
                    Some(channel.with_entry(Entry {
                        connector,
                        side,
                        settings,
                    }))
                }
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} redstone gate {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        mode.name()
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "enablecolor"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet enablecolor <x> <y> <z> <channel> <cx> <cy> <cz> <side> <slot> <colour|off>",
                );
                return Flow::Cancel;
            };
            let Some(slot) = arg_int(command, "slot")
                .and_then(|slot| usize::try_from(slot).ok())
                .filter(|slot| *slot < 4)
            else {
                feedback(host, "XNet: the colour slot is 0 to 3.");
                return Flow::Cancel;
            };
            let Some(colour) = arg_word(command, "colour").and_then(LogicColour::named) else {
                feedback(
                    host,
                    "XNet: the colour is off, white, red, green, blue, yellow, cyan, purple, orange, gray, dark_red, dark_green, dark_blue, dark_yellow, dark_cyan or dark_purple.",
                );
                return Flow::Cancel;
            };
            // The four "enable on color" slots are on the connector settings,
            // shared by every kind (`AbstractConnectorSettings`), so the
            // channel's own entry list decides which settings object is edited.
            let edited = edit_channel(host, level, pos, index, |channel| match channel.kind() {
                ChannelType::Energy => {
                    let settings = channel
                        .energy_entry(connector, side)?
                        .clone()
                        .with_colour(slot, colour);
                    Some(channel.with_energy_entry(EnergyEntry {
                        connector,
                        side,
                        settings,
                    }))
                }
                ChannelType::Fluid => {
                    let settings = channel
                        .fluid_entry(connector, side)?
                        .clone()
                        .with_colour(slot, colour);
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings,
                    }))
                }
                ChannelType::Logic => {
                    let settings = channel
                        .logic_entry(connector, side)?
                        .clone()
                        .with_colour(slot, colour);
                    Some(channel.with_logic_entry(LogicEntry {
                        connector,
                        side,
                        settings,
                    }))
                }
                _ => {
                    let settings = channel
                        .entry(connector, side)?
                        .clone()
                        .with_colour(slot, colour);
                    Some(channel.with_entry(Entry {
                        connector,
                        side,
                        settings,
                    }))
                }
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} color slot {slot} {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        colour.name()
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "extractmode"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet extractmode <x> <y> <z> <channel> <cx> <cy> <cz> <side> <first|rnd|order>",
                );
                return Flow::Cancel;
            };
            let Some(mode) = arg_word(command, "mode").and_then(ExtractMode::named) else {
                feedback(host, "XNet: the extract mode is first, rnd or order.");
                return Flow::Cancel;
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .entry(connector, side)?
                    .clone()
                    .with_extract_mode(mode);
                Some(channel.with_entry(Entry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} extract mode {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        mode.name()
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "stack"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet stack <x> <y> <z> <channel> <cx> <cy> <cz> <side> <single|stack|count>",
                );
                return Flow::Cancel;
            };
            let Some(stack) = arg_word(command, "stack").and_then(StackMode::named) else {
                feedback(host, "XNet: the stack mode is single, stack or count.");
                return Flow::Cancel;
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .entry(connector, side)?
                    .clone()
                    .with_stack_mode(stack);
                Some(channel.with_entry(Entry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(channel) => {
                    let shown = channel
                        .entry(connector, side)
                        .map_or_else(String::new, amount_phrase);
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} moves {shown} per operation ({})",
                            connector[0],
                            connector[1],
                            connector[2],
                            FACE_NAMES[side],
                            stack.name()
                        ),
                    );
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "amount"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet amount <x> <y> <z> <channel> <cx> <cy> <cz> <side> <amount>",
                );
                return Flow::Cancel;
            };
            let Some(amount) =
                arg_int(command, "amount").and_then(|amount| u32::try_from(amount).ok())
            else {
                feedback(host, "XNet: the amount is 1 to 64 items.");
                return Flow::Cancel;
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .entry(connector, side)?
                    .clone()
                    .with_extract_amount(amount);
                Some(channel.with_entry(Entry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(channel) => {
                    let shown = channel
                        .entry(connector, side)
                        .map_or(0, ItemSettings::extract_amount);
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} takes {shown} items per operation in count mode",
                            connector[0], connector[1], connector[2], FACE_NAMES[side]
                        ),
                    );
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "count"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet count <x> <y> <z> <channel> <cx> <cy> <cz> <side> <count|->",
                );
                return Flow::Cancel;
            };
            let Some(word) = arg_word(command, "count") else {
                feedback(host, "XNet: a whole number, or - to clear the count.");
                return Flow::Cancel;
            };
            let count = match word {
                "-" | "none" => None,
                number => match number.parse::<u32>() {
                    Ok(count) => Some(count),
                    Err(_) => {
                        feedback(host, "XNet: a whole number, or - to clear the count.");
                        return Flow::Cancel;
                    }
                },
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel.entry(connector, side)?.clone().with_count(count);
                Some(channel.with_entry(Entry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(channel) => {
                    let shown = channel
                        .entry(connector, side)
                        .and_then(ItemSettings::count)
                        .map_or_else(
                            || "has no count".to_string(),
                            |count| format!("keeps {count}"),
                        );
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} {shown}",
                            connector[0], connector[1], connector[2], FACE_NAMES[side]
                        ),
                    );
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "mode"] => {
            let (Some(pos), Some(index)) = (arg_pos(command, "pos"), arg_int(command, "channel"))
            else {
                feedback(
                    host,
                    "Usage: /xnet mode <x> <y> <z> <channel> <priority|roundrobin>",
                );
                return Flow::Cancel;
            };
            let Ok(index) = usize::try_from(index) else {
                feedback(host, "XNet: the channel is 0 to 7.");
                return Flow::Cancel;
            };
            let Some(mode) = arg_word(command, "mode").and_then(ChannelMode::named) else {
                feedback(host, "XNet: the channel mode is priority or roundrobin.");
                return Flow::Cancel;
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                Some(channel.with_mode(mode))
            });
            match edited {
                Ok(_) => {
                    // Upstream's `update` resets the offset when the channel's settings
                    // change, so the next operation starts at the first destination.
                    reset_offset(controllers, level, pos, index);
                    feedback(
                        host,
                        &format!("XNet: channel {index} distributes by {}", mode.name()),
                    );
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "unfilter"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet unfilter <x> <y> <z> <channel> <cx> <cy> <cz> <side> <item>",
                );
                return Flow::Cancel;
            };
            let Some(item) = arg_word(command, "item") else {
                feedback(host, "XNet: name the item to take out of the filter.");
                return Flow::Cancel;
            };
            let item = item.to_string();
            let kind = kind_at(host, level, pos, index);
            if kind == Some(ChannelType::Energy) {
                feedback(
                    host,
                    "XNet: an energy connector has no filter (mode, rate, priority and the stock level only).",
                );
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Fluid {
                    let settings = channel.fluid_entry(connector, side)?.clone();
                    let settings = match settings.filter() {
                        Some(fluid) if fluid == item => settings.without_filter(),
                        _ => settings,
                    };
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings,
                    }))
                } else {
                    let settings = channel
                        .entry(connector, side)?
                        .clone()
                        .without_filter(&item);
                    Some(channel.with_entry(Entry {
                        connector,
                        side,
                        settings,
                    }))
                }
            });
            match edited {
                Ok(channel) => {
                    let line = if kind == Some(ChannelType::Fluid) {
                        fluid_filter_line(channel.fluid_entry(connector, side))
                    } else {
                        filter_line(channel.entry(connector, side))
                    };
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} filter {}",
                            connector[0], connector[1], connector[2], FACE_NAMES[side], line
                        ),
                    )
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "filter"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet filter <x> <y> <z> <channel> <cx> <cy> <cz> <side> <item|fluid|->",
                );
                return Flow::Cancel;
            };
            let Some(item) = arg_word(command, "item") else {
                feedback(
                    host,
                    "XNet: name an item or fluid, or - to clear the filter.",
                );
                return Flow::Cancel;
            };
            let item = item.to_string();
            let kind = kind_at(host, level, pos, index);
            if kind == Some(ChannelType::Energy) {
                feedback(
                    host,
                    "XNet: an energy connector has no filter (mode, rate, priority and the stock level only).",
                );
                return Flow::Cancel;
            }
            if kind == Some(ChannelType::Logic) {
                // The logic sensor's ghost filter (`RSSensor.java:44,154-160`):
                // one id, matched verbatim against what the item/fluid mode
                // counts; `-` clears it.
                let edited = edit_channel(host, level, pos, index, |channel| {
                    let settings = channel.logic_entry(connector, side)?.clone();
                    let settings = if item == "-" {
                        settings.without_filter()
                    } else {
                        settings.with_filter(&item)
                    };
                    Some(channel.with_logic_entry(LogicEntry {
                        connector,
                        side,
                        settings,
                    }))
                });
                match edited {
                    Ok(_) => {
                        let line = if item == "-" { "all" } else { item.as_str() };
                        feedback(
                            host,
                            &format!(
                                "XNet: {},{},{} {} sensor filter {line}",
                                connector[0], connector[1], connector[2], FACE_NAMES[side]
                            ),
                        );
                    }
                    Err(message) => feedback(host, message),
                }
                return Flow::Cancel;
            }
            // A fluid filter is one fluid id: resolve and canonicalise it, so
            // `water` and `minecraft:water` are the same entry and an unknown
            // name is refused instead of stored as a filter that never matches.
            let fluid = if kind == Some(ChannelType::Fluid) && item != "-" {
                match host.fluid_key(&item) {
                    Some(key) => Some(key.id(host)),
                    None => {
                        feedback(host, &format!("XNet: no fluid named {item}."));
                        return Flow::Cancel;
                    }
                }
            } else {
                None
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Fluid {
                    let settings = channel.fluid_entry(connector, side)?.clone();
                    let settings = match (&fluid, item.as_str()) {
                        (Some(fluid), _) => settings.with_filter(fluid),
                        (None, "-") => settings.without_filter(),
                        (None, _) => settings,
                    };
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings,
                    }))
                } else {
                    let settings = channel.entry(connector, side)?.clone();
                    let settings = if item == "-" {
                        settings.without_filters()
                    } else {
                        settings.with_filter(&item)
                    };
                    Some(channel.with_entry(Entry {
                        connector,
                        side,
                        settings,
                    }))
                }
            });
            match edited {
                Ok(channel) => {
                    let line = if kind == Some(ChannelType::Fluid) {
                        fluid_filter_line(channel.fluid_entry(connector, side))
                    } else {
                        filter_line(channel.entry(connector, side))
                    };
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} filter {}",
                            connector[0], connector[1], connector[2], FACE_NAMES[side], line
                        ),
                    )
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "minmax"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet minmax <x> <y> <z> <channel> <cx> <cy> <cz> <side> <count|->",
                );
                return Flow::Cancel;
            };
            let Some(count) = arg_word(command, "count") else {
                feedback(host, "XNet: name a stock level, or - to clear it.");
                return Flow::Cancel;
            };
            let minmax = if count == "-" {
                None
            } else {
                match count.parse::<u32>() {
                    Ok(value) => Some(value),
                    Err(_) => {
                        feedback(host, "XNet: the stock level is a whole number.");
                        return Flow::Cancel;
                    }
                }
            };
            let kind = kind_at(host, level, pos, index);
            if kind != Some(ChannelType::Fluid) && kind != Some(ChannelType::Energy) {
                feedback(
                    host,
                    "XNet: that channel is neither a fluid nor an energy channel.",
                );
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Energy {
                    let settings = channel.energy_entry(connector, side)?.clone();
                    let settings = match minmax {
                        Some(value) => settings.with_minmax(value),
                        None => settings.without_minmax(),
                    };
                    Some(channel.with_energy_entry(EnergyEntry {
                        connector,
                        side,
                        settings,
                    }))
                } else {
                    let settings = channel.fluid_entry(connector, side)?.clone();
                    let settings = match minmax {
                        Some(value) => settings.with_minmax(value),
                        None => settings.without_minmax(),
                    };
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings,
                    }))
                }
            });
            match edited {
                Ok(channel) => {
                    let level = match kind {
                        Some(ChannelType::Energy) => channel
                            .energy_entry(connector, side)
                            .and_then(EnergySettings::minmax),
                        _ => channel
                            .fluid_entry(connector, side)
                            .and_then(FluidSettings::minmax),
                    };
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} minmax {}",
                            connector[0],
                            connector[1],
                            connector[2],
                            FACE_NAMES[side],
                            level.map_or_else(|| "-".to_string(), |n| n.to_string())
                        ),
                    )
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "rate"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet rate <x> <y> <z> <channel> <cx> <cy> <cz> <side> <amount>",
                );
                return Flow::Cancel;
            };
            let Some(amount) =
                arg_int(command, "amount").and_then(|amount| u32::try_from(amount).ok())
            else {
                feedback(host, "XNet: the rate is a whole number.");
                return Flow::Cancel;
            };
            let kind = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).map(|channel| channel.kind()));
            if kind != Some(ChannelType::Energy) && kind != Some(ChannelType::Fluid) {
                feedback(
                    host,
                    "XNet: that channel is neither an energy nor a fluid channel.",
                );
                return Flow::Cancel;
            }
            // The screen's rate range is the connector kind's ceiling
            // (`Config.getMaxRfRate(isAdvanced)` / `getMaxFluidRate`); the
            // command stands in for the screen, so it clamps to it.
            let advanced = connector_is_advanced(host, level, connector);
            let amount = kind.map_or(amount, |kind| clamp_rate(kind, advanced, amount));
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Fluid {
                    let settings = channel
                        .fluid_entry(connector, side)?
                        .clone()
                        .with_rate(amount);
                    Some(channel.with_fluid_entry(FluidEntry {
                        connector,
                        side,
                        settings,
                    }))
                } else {
                    let settings = channel
                        .energy_entry(connector, side)?
                        .clone()
                        .with_rate(amount);
                    Some(channel.with_energy_entry(EnergyEntry {
                        connector,
                        side,
                        settings,
                    }))
                }
            });
            match edited {
                Ok(channel) => {
                    let (shown, unit) = if kind == Some(ChannelType::Fluid) {
                        (
                            channel
                                .fluid_entry(connector, side)
                                .map_or(0, FluidSettings::rate),
                            "mB per operation",
                        )
                    } else {
                        (
                            channel
                                .energy_entry(connector, side)
                                .map_or(0, EnergySettings::rate),
                            "FE/tick",
                        )
                    };
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} moves {shown} {unit}",
                            connector[0], connector[1], connector[2], FACE_NAMES[side]
                        ),
                    );
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "threshold"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet threshold <x> <y> <z> <channel> <cx> <cy> <cz> <side> <amount>",
                );
                return Flow::Cancel;
            };
            let Some(amount) = arg_int(command, "amount") else {
                feedback(host, "XNet: the threshold is a whole number.");
                return Flow::Cancel;
            };
            let role = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).cloned())
                .and_then(|channel| channel.logic_entry(connector, side).cloned())
                .map(|settings| settings.role());
            if role != Some(LogicRole::Sensor) {
                feedback(host, "XNet: that connector side is not a logic sensor.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .logic_entry(connector, side)?
                    .clone()
                    .with_amount(amount);
                Some(channel.with_logic_entry(LogicEntry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} sensor threshold {amount}",
                        connector[0], connector[1], connector[2], FACE_NAMES[side]
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "operator"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet operator <x> <y> <z> <channel> <cx> <cy> <cz> <side> <eq|ne|lt|gt|le|ge>",
                );
                return Flow::Cancel;
            };
            let Some(operator) = arg_word(command, "op").and_then(SensorOperator::named) else {
                feedback(host, "XNet: the operator is eq, ne, lt, gt, le or ge.");
                return Flow::Cancel;
            };
            let role = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).cloned())
                .and_then(|channel| channel.logic_entry(connector, side).cloned())
                .map(|settings| settings.role());
            if role != Some(LogicRole::Sensor) {
                feedback(host, "XNet: that connector side is not a logic sensor.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .logic_entry(connector, side)?
                    .clone()
                    .with_operator(operator);
                Some(channel.with_logic_entry(LogicEntry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} sensor operator {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        operator.name()
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "sensormode"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet sensormode <x> <y> <z> <channel> <cx> <cy> <cz> <side> <off|rs|energy|item|fluid>",
                );
                return Flow::Cancel;
            };
            let Some(mode) = arg_word(command, "mode").and_then(SensorMode::named) else {
                feedback(
                    host,
                    "XNet: the sensor mode is off, rs, energy, item or fluid.",
                );
                return Flow::Cancel;
            };
            let role = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).cloned())
                .and_then(|channel| channel.logic_entry(connector, side).cloned())
                .map(|settings| settings.role());
            if role != Some(LogicRole::Sensor) {
                feedback(host, "XNet: that connector side is not a logic sensor.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .logic_entry(connector, side)?
                    .clone()
                    .with_sensor_mode(mode);
                Some(channel.with_logic_entry(LogicEntry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} sensor mode {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        mode.name()
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "redstoneout"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet redstoneout <x> <y> <z> <channel> <cx> <cy> <cz> <side> <level>",
                );
                return Flow::Cancel;
            };
            let Some(level_value) = arg_int(command, "level") else {
                feedback(host, "XNet: the output level is a whole number.");
                return Flow::Cancel;
            };
            let role = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).cloned())
                .and_then(|channel| channel.logic_entry(connector, side).cloned())
                .map(|settings| settings.role());
            if role != Some(LogicRole::Output) {
                feedback(host, "XNet: that connector side is not a logic output.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .logic_entry(connector, side)?
                    .clone()
                    .with_redstone_out(level_value);
                Some(channel.with_logic_entry(LogicEntry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(channel) => {
                    let shown = channel
                        .logic_entry(connector, side)
                        .map_or(0, |settings| settings.redstone_out());
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} output level {shown}",
                            connector[0], connector[1], connector[2], FACE_NAMES[side]
                        ),
                    );
                }
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "color"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet color <x> <y> <z> <channel> <cx> <cy> <cz> <side> <colour>",
                );
                return Flow::Cancel;
            };
            let Some(colour) = arg_word(command, "colour").and_then(LogicColour::named) else {
                feedback(
                    host,
                    "XNet: the colour is off, white, red, green, blue, yellow, cyan, purple, orange, gray, dark_red, dark_green, dark_blue, dark_yellow, dark_cyan or dark_purple.",
                );
                return Flow::Cancel;
            };
            let role = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).cloned())
                .and_then(|channel| channel.logic_entry(connector, side).cloned())
                .map(|settings| settings.role());
            if role != Some(LogicRole::Sensor) {
                feedback(host, "XNet: that connector side is not a logic sensor.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .logic_entry(connector, side)?
                    .clone()
                    .with_output_colour(colour);
                Some(channel.with_logic_entry(LogicEntry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} sensor colour {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        colour.name()
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "logicfilter"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet logicfilter <x> <y> <z> <channel> <cx> <cy> <cz> <side> <filter>",
                );
                return Flow::Cancel;
            };
            let Some(filter) = arg_word(command, "filter").and_then(LogicFilter::named) else {
                feedback(
                    host,
                    "XNet: the filter is direct, inverted, or, and, nor, nand, xor, xnor, latch, counter, timer or static.",
                );
                return Flow::Cancel;
            };
            let role = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).cloned())
                .and_then(|channel| channel.logic_entry(connector, side).cloned())
                .map(|settings| settings.role());
            if role != Some(LogicRole::Output) {
                feedback(host, "XNet: that connector side is not a logic output.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .logic_entry(connector, side)?
                    .clone()
                    .with_logic_filter(filter);
                Some(channel.with_logic_entry(LogicEntry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} output filter {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        filter.name()
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "input"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet input <x> <y> <z> <channel> <cx> <cy> <cz> <side> <1|2> <colour>",
                );
                return Flow::Cancel;
            };
            let Some(input) = arg_int(command, "input") else {
                feedback(host, "XNet: the input channel is 1 or 2.");
                return Flow::Cancel;
            };
            if input != 1 && input != 2 {
                feedback(host, "XNet: the input channel is 1 or 2.");
                return Flow::Cancel;
            }
            let Some(colour) = arg_word(command, "colour").and_then(LogicColour::named) else {
                feedback(
                    host,
                    "XNet: the colour is off, white, red, green, blue, yellow, cyan, purple, orange, gray, dark_red, dark_green, dark_blue, dark_yellow, dark_cyan or dark_purple.",
                );
                return Flow::Cancel;
            };
            let role = keys(host)
                .and_then(|keys| controller_at(host, &keys, level, pos))
                .and_then(|controller| controller.channel(index).cloned())
                .and_then(|channel| channel.logic_entry(connector, side).cloned())
                .map(|settings| settings.role());
            if role != Some(LogicRole::Output) {
                feedback(host, "XNet: that connector side is not a logic output.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel.logic_entry(connector, side)?.clone();
                let settings = if input == 1 {
                    settings.with_input1(colour)
                } else {
                    settings.with_input2(colour)
                };
                Some(channel.with_logic_entry(LogicEntry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} input {input} {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        colour.name()
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "counter"] => {
            let Some(holder) = arg_int(command, "holder") else {
                feedback(
                    host,
                    "Usage: /xnet counter <x> <y> <z> <channel> <cx> <cy> <cz> <side> <holder>",
                );
                return Flow::Cancel;
            };
            edit_logic_output(
                host,
                level,
                command,
                "Usage: /xnet counter <x> <y> <z> <channel> <cx> <cy> <cz> <side> <holder>",
                |settings| settings.with_counting_holder(holder.max(0)),
                |settings| format!("counter holder {}", settings.counting_holder()),
            )
        }
        ["xnet", "timer"] => {
            let Some(ticks) = arg_int(command, "ticks") else {
                feedback(
                    host,
                    "Usage: /xnet timer <x> <y> <z> <channel> <cx> <cy> <cz> <side> <ticks>",
                );
                return Flow::Cancel;
            };
            edit_logic_output(
                host,
                level,
                command,
                "Usage: /xnet timer <x> <y> <z> <channel> <cx> <cy> <cz> <side> <ticks>",
                |settings| settings.with_ticks_holder(ticks.max(0)),
                |settings| format!("timer holder {}", settings.ticks_holder()),
            )
        }
        ["xnet", "impulse"] => {
            let Some(on) = arg_word(command, "on") else {
                feedback(
                    host,
                    "Usage: /xnet impulse <x> <y> <z> <channel> <cx> <cy> <cz> <side> <on|off>",
                );
                return Flow::Cancel;
            };
            let on = match on {
                "on" | "true" => true,
                "off" | "false" => false,
                _ => {
                    feedback(host, "XNet: the impulse is on or off.");
                    return Flow::Cancel;
                }
            };
            edit_logic_output(
                host,
                level,
                command,
                "Usage: /xnet impulse <x> <y> <z> <channel> <cx> <cy> <cz> <side> <on|off>",
                |settings| settings.with_impulse(on),
                |settings| format!("impulse {}", if settings.impulse() { "on" } else { "off" }),
            )
        }
        ["xnet", "impulseduration"] => {
            let Some(ticks) = arg_int(command, "ticks") else {
                feedback(
                    host,
                    "Usage: /xnet impulseduration <x> <y> <z> <channel> <cx> <cy> <cz> <side> <ticks>",
                );
                return Flow::Cancel;
            };
            edit_logic_output(
                host,
                level,
                command,
                "Usage: /xnet impulseduration <x> <y> <z> <channel> <cx> <cy> <cz> <side> <ticks>",
                |settings| settings.with_impulse_duration(ticks.max(1)),
                |settings| format!("impulse duration {}", settings.impulse_duration()),
            )
        }
        ["xnet", "charge"] => {
            let (Some(pos), Some(amount)) = (arg_pos(command, "pos"), arg_int(command, "amount"))
            else {
                feedback(host, "Usage: /xnet charge <x> <y> <z> <fe>");
                return Flow::Cancel;
            };
            let Some(amount) = u32::try_from(amount).ok() else {
                feedback(host, "XNet: the charge is a whole number of FE.");
                return Flow::Cancel;
            };
            let Some(keys) = keys(host) else {
                feedback(host, "XNet: the blocks are not registered.");
                return Flow::Cancel;
            };
            let is_controller = level.block(host, pos) == Some(keys.controller);
            // Any block answering `ENERGY` may be charged the same way (the
            // harness surface a generator would use); a block with neither a
            // controller nor an energy handler is refused.
            let handler = level.capability(host, &ENERGY, pos, Some(Direction::Up));
            if !is_controller && handler.is_none() {
                feedback(host, "XNet: no controller or energy buffer there.");
                return Flow::Cancel;
            }
            let moved = charge_at(host, level, pos, amount);
            let stored = if is_controller {
                energy_at(host, &keys, level, pos, CONTROLLER_CAPACITY_FE)
            } else {
                handler.as_ref().map_or(0, |handler| handler.amount(host))
            };
            feedback(
                host,
                &format!(
                    "XNet: charged {},{},{} with {moved} FE ({stored} FE stored)",
                    pos[0], pos[1], pos[2]
                ),
            );
            Flow::Cancel
        }
        ["xnet", "publish"] => {
            let (Some(pos), Some(colour)) = (arg_pos(command, "pos"), arg_word(command, "colour"))
            else {
                feedback(host, "Usage: /xnet publish <x> <y> <z> <colour|none>");
                return Flow::Cancel;
            };
            let Some(keys) = keys(host) else {
                feedback(host, "XNet: the blocks are not registered.");
                return Flow::Cancel;
            };
            if level.block(host, pos) != Some(keys.router)
                && level.block(host, pos) != Some(keys.wireless_router)
            {
                feedback(host, "XNet: no router there.");
                return Flow::Cancel;
            }
            let published = parse_published(colour);
            if colour != "none" && published.is_none() {
                feedback(host, &format!("XNet: {colour} is not a cable colour."));
                return Flow::Cancel;
            }
            let Some(entity) = host.block_entity(level, pos) else {
                feedback(host, "XNet: no router there.");
                return Flow::Cancel;
            };
            let word = published.map_or("none", CableColor::name);
            let mut data = Compound::new();
            data.insert(PUBLISHED_KEY.into(), Tag::String(word.into()));
            let _ = entity.merge_data(host, data);
            let what = published.map_or("nothing".to_string(), |c| c.name().to_string());
            feedback(
                host,
                &format!(
                    "XNet: router at {},{},{} publishes {what}",
                    pos[0], pos[1], pos[2]
                ),
            );
            Flow::Cancel
        }
        // The wireless router's owner (`owner`) and public/private access
        // (`access`): upstream keeps both on the block entity
        // (`getOwnerUUID`, `WirelessRouterData.publicAccess`) and the
        // wireless channel key carries them; the GUI that would edit them
        // is a gap, so these commands stand in, as `/xnet publish` does.
        ["xnet", "owner"] => edit_wireless_router(host, level, command, WirelessField::Owner),
        ["xnet", "access"] => edit_wireless_router(host, level, command, WirelessField::Access),
        ["xnet", "facade"] => {
            let (Some(pos), Some(colour), Some(mimic)) = (
                arg_pos(command, "pos"),
                arg_word(command, "colour"),
                arg_word(command, "mimic"),
            ) else {
                feedback(
                    host,
                    "Usage: /xnet facade <x> <y> <z> <colour> <mimicBlock>",
                );
                return Flow::Cancel;
            };
            let Some(keys) = keys(host) else {
                feedback(host, "XNet: the blocks are not registered.");
                return Flow::Cancel;
            };
            let Some(colour) = CableColor::named(colour) else {
                feedback(host, &format!("XNet: {colour} is not a cable colour."));
                return Flow::Cancel;
            };
            if !is_wire(host, &keys, level, pos) {
                feedback(host, "XNet: no cable to facade there.");
                return Flow::Cancel;
            }
            if level.block(host, pos) != Some(keys.facade) {
                let states = host.block_states();
                let Ok(state) = BlockState::of(&states, keys.facade, &[]) else {
                    feedback(host, "XNet: the facade block is not registered.");
                    return Flow::Cancel;
                };
                let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                if !matches!(level.set_block(host, pos, state, flags), Ok(true)) {
                    feedback(host, "XNet: the facade would not fit there.");
                    return Flow::Cancel;
                }
            }
            let Some(entity) = host.block_entity(level, pos) else {
                feedback(host, "XNet: the facade would not fit there.");
                return Flow::Cancel;
            };
            let mut data = Compound::new();
            data.insert(FACADE_COLOUR_KEY.into(), Tag::String(colour.name().into()));
            data.insert(FACADE_MIMIC_KEY.into(), Tag::String(mimic.into()));
            let _ = entity.merge_data(host, data);
            feedback(
                host,
                &format!(
                    "XNet: facade at {},{},{} fitted for colour {} mimicking {mimic}",
                    pos[0],
                    pos[1],
                    pos[2],
                    colour.name()
                ),
            );
            Flow::Cancel
        }
        ["xnet", "proxy"] => {
            let (Some(pos), Some(amount)) = (arg_pos(command, "pos"), arg_int(command, "level"))
            else {
                feedback(host, "Usage: /xnet proxy <x> <y> <z> <level>");
                return Flow::Cancel;
            };
            let Some(keys) = keys(host) else {
                feedback(host, "XNet: the blocks are not registered.");
                return Flow::Cancel;
            };
            let block = level.block(host, pos);
            if block != Some(keys.redstone_proxy) && block != Some(keys.redstone_proxy_upd) {
                feedback(host, "XNet: no redstone proxy there.");
                return Flow::Cancel;
            }
            let value = clamp_proxy_level(amount);
            let Some(entity) = host.block_entity(level, pos) else {
                feedback(host, "XNet: no redstone proxy there.");
                return Flow::Cancel;
            };
            let mut data = Compound::new();
            data.insert(PROXY_LEVEL_KEY.into(), Tag::Int(i32::from(value)));
            let _ = entity.merge_data(host, data);
            let dimension = host.dimension();
            {
                let mut guard = controllers
                    .lock()
                    .expect("the signal lock is held for one proxy write");
                for face in 0..FACE_COUNT {
                    guard.set_power(dimension, pos, face, value);
                }
            }
            if let Some(state) = level.block_state(host, pos) {
                let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::Neighbours);
            }
            feedback(
                host,
                &format!(
                    "XNet: proxy at {},{},{} set to level {value}",
                    pos[0], pos[1], pos[2]
                ),
            );
            Flow::Cancel
        }
        ["xnet", "name"] => {
            // Upstream writes this from the connector GUI's text field
            // (`GuiConnector` name -> `ConnectorData.name`); the pin's
            // server-built menu carries clicks only, so the command is the
            // port's standing GUI stand-in and the name lives on the
            // connector's block entity.
            let (Some(pos), Some(argument)) = (arg_pos(command, "pos"), arg_text(command, "name"))
            else {
                feedback(host, "Usage: /xnet name <x> <y> <z> <name|->");
                return Flow::Cancel;
            };
            let Some(keys) = keys(host) else {
                feedback(host, "XNet: the blocks are not registered.");
                return Flow::Cancel;
            };
            if !is_connector_at(host, &keys, level, pos) {
                feedback(host, "XNet: no connector there.");
                return Flow::Cancel;
            }
            let Some(edit) = parse_name(argument) else {
                feedback(host, "XNet: the name is empty (use - to clear it).");
                return Flow::Cancel;
            };
            let Some(entity) = host.block_entity(level, pos) else {
                feedback(host, "XNet: no connector there.");
                return Flow::Cancel;
            };
            let word = match &edit {
                NameEdit::Clear => "",
                NameEdit::Set(name) => name.as_str(),
            };
            let mut data = Compound::new();
            data.insert(CONNECTOR_NAME_KEY.into(), Tag::String(word.into()));
            let _ = entity.merge_data(host, data);
            let what = match &edit {
                NameEdit::Clear => "cleared its name".to_string(),
                NameEdit::Set(name) => format!("is named {name}"),
            };
            feedback(
                host,
                &format!("XNet: connector at {},{},{} {what}", pos[0], pos[1], pos[2]),
            );
            Flow::Cancel
        }
        ["xnet", "side"] => {
            // Upstream toggles the six sides in the connector GUI
            // (`ConnectorTileEntity.CMD_ENABLE`, `ConnectorData.enabled`); the
            // server-built menu carries clicks only, so the command is the
            // port's stand-in and the mask lives on the connector's block
            // entity (the same place the name does).
            let Some(pos) = arg_pos(command, "pos") else {
                feedback(host, "Usage: /xnet side <x> <y> <z> <side> <on|off>");
                return Flow::Cancel;
            };
            let Some(face) = arg_word(command, "side").and_then(face_named) else {
                feedback(
                    host,
                    "XNet: the side is down, up, north, south, west or east.",
                );
                return Flow::Cancel;
            };
            let Some(on) = arg_word(command, "on").and_then(toggle_state) else {
                feedback(host, "XNet: the side is on or off.");
                return Flow::Cancel;
            };
            let Some(keys) = keys(host) else {
                feedback(host, "XNet: the blocks are not registered.");
                return Flow::Cancel;
            };
            if !is_connector_at(host, &keys, level, pos) {
                feedback(host, "XNet: no connector there.");
                return Flow::Cancel;
            }
            match set_connector_side(host, level, pos, face, on) {
                Some(now) => feedback(
                    host,
                    &format!(
                        "XNet: connector at {},{},{} side {} is {}",
                        pos[0],
                        pos[1],
                        pos[2],
                        FACE_NAMES[face],
                        if now { "on" } else { "off" }
                    ),
                ),
                None => feedback(host, "XNet: the connector refused the side setting."),
            }
            Flow::Cancel
        }
        ["xnet", "blacklist"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet blacklist <x> <y> <z> <channel> <cx> <cy> <cz> <side> <on|off>",
                );
                return Flow::Cancel;
            };
            let Some(on) = arg_word(command, "on").and_then(|word| match word {
                "on" => Some(true),
                "off" => Some(false),
                _ => None,
            }) else {
                feedback(host, "XNet: the filter is on or off.");
                return Flow::Cancel;
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel.entry(connector, side)?.clone().with_blacklist(on);
                Some(channel.with_entry(Entry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} filter is now a {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        if on { "blacklist" } else { "whitelist" }
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "filtermode"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet filtermode <x> <y> <z> <channel> <cx> <cy> <cz> <side> <tags|meta|nbt> <on|off>",
                );
                return Flow::Cancel;
            };
            let Some(mode) = arg_word(command, "mode") else {
                feedback(host, "XNet: the matching mode is tags, meta or nbt.");
                return Flow::Cancel;
            };
            if !matches!(mode, "tags" | "meta" | "nbt") {
                feedback(host, "XNet: the matching mode is tags, meta or nbt.");
                return Flow::Cancel;
            }
            let Some(on) = arg_word(command, "on").and_then(|word| match word {
                "on" => Some(true),
                "off" => Some(false),
                _ => None,
            }) else {
                feedback(host, "XNet: matching is on or off.");
                return Flow::Cancel;
            };
            let set = |settings: ItemSettings| match mode {
                "tags" => settings.with_tags_mode(on),
                "meta" => settings.with_meta_mode(on),
                _ => settings.with_component_mode(on),
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = set(channel.entry(connector, side)?.clone());
                Some(channel.with_entry(Entry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} {mode} matching is {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        if on { "on" } else { "off" }
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "filterindex"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet filterindex <x> <y> <z> <channel> <cx> <cy> <cz> <side> <off|1|2|3|4>",
                );
                return Flow::Cancel;
            };
            let named = match arg_word(command, "index") {
                Some("-") | Some("off") => -1,
                Some("1") => 1,
                Some("2") => 2,
                Some("3") => 3,
                Some("4") => 4,
                _ => {
                    feedback(host, "XNet: the index is off, 1, 2, 3 or 4.");
                    return Flow::Cancel;
                }
            };
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .entry(connector, side)?
                    .clone()
                    .with_filter_index(named);
                Some(channel.with_entry(Entry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} filter index is {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        if named == -1 {
                            "off".to_string()
                        } else {
                            named.to_string()
                        }
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "indexfilter"] => {
            let (Some(pos), Some(index)) = (arg_pos(command, "pos"), arg_int(command, "index"))
            else {
                feedback(
                    host,
                    "Usage: /xnet indexfilter <x> <y> <z> <index 1..4> <item|->",
                );
                return Flow::Cancel;
            };
            let Some(slot) = index
                .checked_sub(1)
                .and_then(|value| usize::try_from(value).ok())
                .filter(|slot| *slot < INDEXED_FILTER_SLOTS)
            else {
                feedback(host, "XNet: the indexed filter is 1 to 4.");
                return Flow::Cancel;
            };
            let Some(item) = arg_text(command, "item") else {
                feedback(
                    host,
                    "XNet: name an item, or - to clear the indexed filter.",
                );
                return Flow::Cancel;
            };
            let edited = edit_indexed_filter(host, level, pos, slot, |mut entries| {
                if item == "-" {
                    entries.clear();
                } else if !entries.iter().any(|known| known == item) {
                    entries.push(item.to_string());
                }
                entries
            });
            match edited {
                Ok(entries) => feedback(
                    host,
                    &format!(
                        "XNet: indexed filter {} is {}",
                        slot + 1,
                        if entries.is_empty() {
                            "empty".to_string()
                        } else {
                            entries.join(" ")
                        }
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

/// A connector side's filter as the readout words it: `all` when nothing is
/// filtered, the whitelist, or `not …` for a blacklist.
fn filter_line(settings: Option<&ItemSettings>) -> String {
    match settings {
        Some(settings) if !settings.filters().is_empty() => settings.filters().join(" "),
        _ => "all".to_string(),
    }
}

/// A fluid connector side's filter as the readout words it: `all` or the one
/// fluid id.
fn fluid_filter_line(settings: Option<&FluidSettings>) -> String {
    match settings.and_then(FluidSettings::filter) {
        Some(fluid) => fluid.to_string(),
        None => "all".to_string(),
    }
}
