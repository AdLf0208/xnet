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

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockKey, BlockPart,
    BlockSignalEvent, BlockState, BlockUpdateFlags, Capability, Command, CommandArgumentValue,
    CommandInvocation, Compound, Direction, ENERGY, FLUIDS, Flow, Host, HostTransaction,
    Identifier, InteractionResult, ItemStack, ITEMS, HostBlockStates, IsSignalSourceEvent,
    ItemResource, LevelHost, LevelRef, MenuClickedEvent, MenuClosedEvent, MenuReplace,
    MenuSlotBacking, NeighbourUpdate, RegisterCommandsEvent, ResourceHandler, ServerHost, Tag,
    Text, UseItemOnEvent, UseWithoutItemEvent, move_energy, move_resources,
};

use crate::runtime::{
    ADVANCED_CONNECTOR_CAPACITY_FE, CHANNEL_COST_FE_PER_TICK, CONTROLLER_CAPACITY_FE,
    CONTROLLER_MAX_RECEIVE_FE, CableColor, Channel, ChannelMode, ChannelType, Controller,
    EnergyEntry, EnergySettings, Entry, FACE_COUNT, FACE_NAMES, FluidEntry, FluidSettings,
    ItemSettings, LogicEntry, LogicRole, LogicSettings, MAX_CHANNELS, MAX_KNOWN_CONTROLLERS,
    MAX_NETWORK_VISITS, OPERATION_CAPACITY, OPERATION_COST_FE, Pos, SINGLE_AMOUNT, SensorOperator,
    StackMode, TransferMode, channel_logic_bit, clamp_speed, consume, destination_plan,
    diagnostics_permitted, enabled_channels, energy_extractors, energy_inserters, energy_offer,
    face_named, face_normal, fluid_extractors, fluid_inserters, fluid_interval, fluid_offer,
    antenna_range, channel_slot_item, clamp_proxy_level, cycle_channel_kind, is_operation_tick,
    next_offset, on_network, opposite, parse_published,
    phase_of, prune_known, routes_through, same_network_colour, screen_channel, step,
    walk_network, wireless_in_range,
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
    /// Redstone proxies queued by their block-entity tick for the
    /// level-tick mirror pass (their saved level re-enters the power
    /// map after a relaunch, when the session mirror is empty).
    pending_proxies: HashMap<LevelRef, BTreeSet<Pos>>,
    /// Open controller screens by player: window id, controller
    /// position and dimension id (the elevatorid options-menu pattern).
    menus: HashMap<u128, (i32, Pos, String)>,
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
        self.operations.retain(|(ops_level, pos), _| {
            *ops_level != level || live.is_some_and(|live| live.contains(pos))
        });
        self.logic_outputs.retain(|(out_level, pos, _), _| {
            *out_level != level || live.is_some_and(|live| live.contains(pos))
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
/// registry every 10 ticks paid per channel; the reduced model reads
/// the saved published colour directly), it only makes the entity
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

/// The screen items for a controller: one slot per channel (0..8 of a
/// 1-row menu), the item encoding its kind; an unused channel is empty.
fn screen_items(host: &dyn ServerHost, controller: &Controller) -> Vec<Option<ItemStack>> {
    let mut items: Vec<Option<ItemStack>> = vec![None; 9];
    for (index, channel) in controller.channels() {
        let Some(id) = channel_slot_item(channel.kind()) else {
            continue;
        };
        if let Ok(parsed) = Identifier::parse(id)
            && let Some(key) = host.item_key(&parsed)
        {
            items[index] = Some(ItemStack::of(key));
        }
    }
    items
}

/// Open the clicked controller's screen on the server: a 1-row menu
/// whose slots are its channels (upstream's `GuiController`, reduced).
/// The click is consumed only when the menu actually opened.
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
        1,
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

/// A screen click: cycle the bound channel's kind through the same
/// save path `/xnet channel` uses, then redraw the menu. Clicks that
/// are not channel slots (the player's inventory below the menu)
/// change nothing.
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
    let Some(index) = screen_channel(i32::try_from(index).unwrap_or(-1)) else {
        return;
    };
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let Some(keys) = keys(host) else {
        return;
    };
    let Some(controller) = controller_at(host, &keys, level, pos) else {
        return;
    };
    let Some((_, channel)) = controller.channels().find(|(i, _)| *i == index) else {
        return;
    };
    let next = cycle_channel_kind(channel.kind());
    let was_logic = channel.kind() == ChannelType::Logic;
    let edited = edit_channel(host, level, pos, index, |_| Some(Channel::new(next)));
    if edited.is_err() {
        return;
    }
    reset_offset(controllers, level, pos, index);
    if was_logic {
        silence_logic_outputs(host, level, controllers, pos, index);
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

/// The three keys one channel saves under: its kind, its connector sides and its
/// distribution mode.
fn channel_keys(index: usize) -> (String, String, String) {
    (
        format!("ch{index}.type"),
        format!("ch{index}"),
        format!("ch{index}.mode"),
    )
}

/// The string a compound holds under `name`, if it holds one.
fn text(nbt: &Compound, name: &str) -> Option<String> {
    match nbt.get(&name.into()) {
        Some(Tag::String(value)) => Some(value.to_string_lossy()),
        _ => None,
    }
}

/// The channels a controller's block entity holds; a fresh controller has eight
/// unused ones.
fn read_controller(nbt: &Compound) -> Controller {
    let mut controller = Controller::new();
    for index in 0..MAX_CHANNELS {
        let (type_key, entries_key, mode_key) = channel_keys(index);
        let Some(kind) = text(nbt, &type_key).and_then(|name| ChannelType::named(&name)) else {
            continue;
        };
        if kind == ChannelType::None {
            continue;
        }
        let saved = text(nbt, &entries_key).unwrap_or_default();
        let mode = text(nbt, &mode_key)
            .and_then(|name| ChannelMode::named(&name))
            .unwrap_or_default();
        controller = controller.with_channel(index, Channel::load(kind, &saved).with_mode(mode));
    }
    controller
}

/// The data that sets every channel of `controller` in its block entity, in
/// merge form: an unused channel is written as `none`, which the reader skips,
/// so a merge can never leave a channel the player removed behind.
fn controller_data(controller: &Controller) -> Compound {
    let mut data = Compound::new();
    for index in 0..MAX_CHANNELS {
        let (type_key, entries_key, mode_key) = channel_keys(index);
        let (kind, saved, mode) = match controller.channel(index) {
            Some(channel) => (channel.kind(), channel.save(), channel.mode()),
            None => (ChannelType::None, String::new(), ChannelMode::Priority),
        };
        data.insert(type_key.as_str().into(), Tag::String(kind.name().into()));
        data.insert(mode_key.as_str().into(), Tag::String(mode.name().into()));
        if kind != ChannelType::None && !saved.is_empty() {
            data.insert(
                entries_key.as_str().into(),
                Tag::String(saved.as_str().into()),
            );
        }
    }
    data
}

/// A controller's channels, read out of its block entity; `None` when `pos`
/// holds no controller or its entity has no data yet.
/// Whether `pos` holds a controller block (the screen-open sneak
/// allowance in `lib.rs`).
pub(crate) fn is_controller_at(host: &dyn ServerHost, level: LevelRef, pos: Pos) -> bool {
    keys(host).is_some_and(|keys| level.block(host, pos) == Some(keys.controller))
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

/// The FE the controller at `pos` holds: the saved `energy` int of its block
/// entity, clamped to the buffer's capacity (a hand-edited save reads as
/// what it can hold, never more).
fn energy_at(host: &dyn Host, keys: &Keys, level: LevelRef, pos: Pos) -> u32 {
    if level.block(host, pos) != Some(keys.controller) {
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
    u32::try_from(held.clamp(0, i64::from(CONTROLLER_CAPACITY_FE))).unwrap_or(0)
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
        Some(block) if block == keys.cable_red || block == keys.connector_red || block == keys.advanced_red => {
            Some(CableColor::Red)
        }
        Some(block) if block == keys.cable_yellow || block == keys.connector_yellow || block == keys.advanced_yellow => {
            Some(CableColor::Yellow)
        }
        Some(block) if block == keys.cable_green || block == keys.connector_green || block == keys.advanced_green => {
            Some(CableColor::Green)
        }
        Some(block) if block == keys.cable_routing || block == keys.connector_routing || block == keys.advanced_routing => {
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

/// How many items a container holds that pass `settings`' filter (upstream's
/// `countItems`, which a stock-keeping count reads). An empty filter matches
/// everything, as `getMatcher` does, so a count with no filter limits the whole
/// container.
fn count_matching(
    host: &mut dyn ServerHost,
    container: &Capability<dyn ResourceHandler<ItemResource>>,
    settings: &ItemSettings,
) -> u32 {
    let mut total: u32 = 0;
    for slot in 0..container.size(host) {
        let Some(resource) = container.resource(host, slot) else {
            continue;
        };
        if settings.matches(&resource.item().id(host)) {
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
    let from_face = Direction::ALL[opposite(source.side)];
    let Some(source_container) = operation
        .level
        .capability(host, &ITEMS, from, Some(from_face))
    else {
        return (0, 0);
    };
    let mut attempts: u64 = 0;
    for slot in 0..source_container.size(host) {
        let Some(resource) = source_container.resource(host, slot) else {
            continue;
        };
        // The filter is by item id, as upstream's ghost slots are: the stack
        // itself (components and all) is what moves.
        let item = resource.item().id(host);
        if !source.settings.matches(&item) {
            continue;
        }
        // A stock-keeping count needs the whole source's total of this item, not
        // just the slot's; with no count it is never read.
        let matching_total = match source.settings.count() {
            Some(_) => count_matching(host, &source_container, &source.settings),
            None => 0,
        };
        let take = source
            .settings
            .take_amount(source_container.amount(host, slot), matching_total);
        if take == 0 {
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
            None => return (0, attempts),
        }
        let used = move_up_to(
            host,
            operation,
            &source_container,
            slot,
            &resource,
            &item,
            take,
        );
        if used > 0 {
            return (used, attempts);
        }
    }
    (0, attempts)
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
    item: &str,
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
        if !target.settings.matches(item)
            || !(on_network(operation.network, target.connector)
                || on_network(operation.routed_network, target.connector))
        {
            continue;
        }
        let to = step(target.connector, target.side);
        let to_face = Direction::ALL[opposite(target.side)];
        let Some(container) = operation.level.capability(host, &ITEMS, to, Some(to_face)) else {
            continue;
        };
        let stocked = match target.settings.count() {
            Some(_) => count_matching(host, &container, &target.settings),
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
fn wireless_reachable(
    host: &dyn Host,
    keys: &Keys,
    level: LevelRef,
    a: Pos,
    b: Pos,
) -> bool {
    let dist_sq = (0..3).fold(0i64, |acc, i| acc + i64::from(a[i] - b[i]).pow(2));
    wireless_in_range(
        wireless_range_at(host, keys, level, a),
        wireless_range_at(host, keys, level, b),
        i32::try_from(dist_sq).unwrap_or(i32::MAX),
    )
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
    let own_published: Vec<Option<CableColor>> = routers_on_network(
        host,
        run.keys,
        run.level,
        run.network,
    )
    .into_iter()
    .map(|pos| published_at(host, run.level, pos))
    .collect();
    for remote_pos in known_controllers(host, run.keys, run.level, run.controllers) {
        if remote_pos == run.controller {
            continue;
        }
        let Some(remote_colour) = controller_colour(host, run.keys, run.level, remote_pos)
        else {
            continue;
        };
        if !own_published
            .iter()
            .any(|&published| routes_through(true, published, remote_colour))
        {
            continue;
        }
        let Some(remote_network) = controller_network(host, run.keys, run.level, remote_pos)
        else {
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
            let own_wireless: Vec<Pos> = wireless_routers_on_network(
                host,
                run.keys,
                run.level,
                run.network,
            )
            .into_iter()
            .filter(|&pos| {
                routes_through(true, published_at(host, run.level, pos), remote_colour)
                    && wireless_range_at(host, run.keys, run.level, pos) >= 0
            })
            .collect();
            let remote_wireless: Vec<Pos> = wireless_routers_on_network(
                host,
                run.keys,
                run.level,
                &remote_network,
            )
            .into_iter()
            .filter(|&pos| {
                routes_through(true, published_at(host, run.level, pos), remote_colour)
                    && wireless_range_at(host, run.keys, run.level, pos) >= 0
            })
            .collect();
            own_wireless.iter().any(|&own| {
                remote_wireless
                    .iter()
                    .any(|&remote| wireless_reachable(host, run.keys, run.level, own, remote))
            })
        };
        if !remote_publishes && !wireless_publishes {
            continue;
        }
        let Some(remote_controller) = controller_at(host, run.keys, run.level, remote_pos)
        else {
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
/// gains. A side whose block answers no `ENERGY` handler, or a connector
/// off the live network, is skipped, as upstream's cache requires an
/// energy block entity behind the connector (`:107-109,180`).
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
        let from = step(source.connector, source.side);
        let from_face = Direction::ALL[opposite(source.side)];
        let Some(source_cap) = run.level.capability(host, &ENERGY, from, Some(from_face)) else {
            continue;
        };
        let mut offered = source.settings.rate();
        for &target_index in &energy_inserters(entries, source) {
            if offered == 0 {
                break;
            }
            let target = &entries[target_index];
            if !on_network(run.network, target.connector) {
                continue;
            }
            let want = energy_offer(offered, budgets[target_index]);
            if want == 0 {
                continue;
            }
            let to = step(target.connector, target.side);
            let to_face = Direction::ALL[opposite(target.side)];
            let Some(target_cap) = run.level.capability(host, &ENERGY, to, Some(to_face)) else {
                continue;
            };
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
/// when the source simulates empty), then move fluid to its inserters, each
/// transfer bounded by both ends' rates and atomic in one transaction
/// (`move_resources` over the `FLUIDS` capability), so a source loses
/// exactly what a sink gains. A side whose block answers no `FLUIDS`
/// handler, or a connector off the live network, moves nothing.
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
        let mut offered = source.settings.rate();
        for &target_index in &fluid_inserters(entries, source) {
            if offered == 0 {
                break;
            }
            let target = &entries[target_index];
            if !on_network(run.network, target.connector) {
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
            let moved = host
                .transaction(|host, tx| {
                    move_resources(host, &source_cap, &target_cap, |_| true, want, tx)
                        .map_err(|_| ())
                })
                .unwrap_or(0);
            offered -= moved;
            budgets[target_index] -= moved;
        }
    }
}

/// Run one tick of one logic channel: first its sensors, then its outputs,
/// every paid tick (`LogicChannelSettings.java:84-135` — no delay divisor,
/// and **no operation cost**: the logic package pays no `checkAndConsumeRF`,
/// so nothing is deducted here beyond the 1 FE per enabled channel the
/// caller already paid, and the paid-operation counter does not move).
/// A sensor thresholds the signal of the block behind its connector
/// (`RSSensor.java:177-180`, the level's `signal` read); any true sensor
/// sets the channel's one implicit colour bit. Each output then emits its
/// configured `redstoneOut` or 0 (DIRECT filter, `:129`) on its own side,
/// mirrored for the connector's `block_signal` part; sides this channel
/// drove last tick but no longer drives fall silent.
fn run_logic_channel(host: &mut dyn ServerHost, run: &mut ChannelRun<'_>, channel: &Channel) {
    let entries = channel.logic_entries();
    if entries.is_empty() {
        return;
    }
    let dimension = host.dimension();
    // The sensor read passes the entry's own side: `signal(pos, direction)`
    // takes the direction from the reader toward `pos` (the pin's
    // `best_neighbor_signal` reads `signal(rel(pos, d), d)`,
    // `level/redstone.rs:1438-1448`), so the block behind the west side is
    // asked with `West`, and the part hook is handed the flipped emitting
    // face. (Measured in game: the opposite direction read a permanent 0
    // from a writer cable whose probe read 12.)
    let bit = channel_logic_bit(
        entries
            .iter()
            .filter(|entry| on_network(run.network, entry.connector)),
        |entry| {
            let target = step(entry.connector, entry.side);
            run.level
                .signal(&*host, target, Direction::ALL[entry.side])
                .unwrap_or(0)
        },
    );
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
        let level = entry.settings.output_level(bit);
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
        // The controller's power, as upstream's `tickServer` pays it
        // (`TileEntityController.java:297-301`): per enabled channel, 1 FE
        // before that channel ticks, nothing when the buffer is short. A
        // channel that cannot pay does not tick this tick at all.
        let mut buffer = energy_at(host, &keys, level, controller_pos);
        let stored = buffer;
        let mut runnable: Vec<(usize, Channel)> = Vec::new();
        for (index, channel) in controller.channels() {
            if channel.kind() == ChannelType::None {
                continue;
            }
            if let Some(rest) = consume(buffer, CHANNEL_COST_FE_PER_TICK) {
                buffer = rest;
                if channel.kind() != ChannelType::None {
                    runnable.push((index, channel.clone()));
                }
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
                };
                match channel.kind() {
                    ChannelType::Energy => run_energy_channel(host, &mut run, &channel),
                    ChannelType::Fluid => run_fluid_channel(host, &mut run, &channel),
                    ChannelType::Logic => run_logic_channel(host, &mut run, &channel),
                    ChannelType::Item | ChannelType::None => run_channel(host, &mut run, &channel),
                }
            }
        }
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
        "{x},{y},{z} {side} {mode}, {amount} every {interval} ticks, priority {priority}, filter {filter}, {stock}",
        x = entry.connector[0],
        y = entry.connector[1],
        z = entry.connector[2],
        side = FACE_NAMES[entry.side],
        mode = mode_word(entry.settings.mode()),
        amount = amount_phrase(&entry.settings),
        interval = entry.settings.interval(),
        priority = entry.settings.priority(),
        stock = stock_phrase(entry),
    )
}

/// An energy connector side's settings as one readout line: side, mode,
/// rate in FE per tick, and priority.
fn energy_settings_line(entry: &EnergyEntry) -> String {
    format!(
        "{x},{y},{z} {side} {mode}, {rate} FE/tick, priority {priority}",
        x = entry.connector[0],
        y = entry.connector[1],
        z = entry.connector[2],
        side = FACE_NAMES[entry.side],
        mode = mode_word(entry.settings.mode()),
        rate = entry.settings.rate(),
        priority = entry.settings.priority(),
    )
}

/// A fluid connector side's settings as one readout line: side, mode,
/// rate in mB per operation, the ticks between operations, and priority.
fn fluid_settings_line(entry: &FluidEntry) -> String {
    format!(
        "{x},{y},{z} {side} {mode}, {rate} mB per operation every {interval} ticks, priority {priority}",
        x = entry.connector[0],
        y = entry.connector[1],
        z = entry.connector[2],
        side = FACE_NAMES[entry.side],
        mode = mode_word(entry.settings.mode()),
        rate = entry.settings.rate(),
        interval = fluid_interval(entry.settings.speed()),
        priority = entry.settings.priority(),
    )
}

/// A logic connector side's settings as one readout line: side, role, and
/// the sensor's operator and amount or the output's configured level.
fn logic_settings_line(entry: &LogicEntry) -> String {
    let role = match entry.settings.role() {
        LogicRole::Sensor => format!(
            "sensor {} {}",
            entry.settings.operator().name(),
            entry.settings.amount()
        ),
        LogicRole::Output => format!("output {} direct", entry.settings.redstone_out()),
    };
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
    feedback(
        host,
        &format!(
            "XNet controller at {},{},{}: network {}, colour {colour}, {enabled} channel(s) enabled",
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
    let held = energy_at(host, keys, level, pos);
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
        feedback(
            host,
            &format!(
                "XNet controller at {},{},{}: channel {index} {}, {} connector(s), {}",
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
    if level.block(host, pos).is_some_and(|block| keys.is_advanced(block)) {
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
        "xnet channel <pos:block_pos> <channel:integer> <kind:word>",
        "xnet connector <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <mode:word>",
        "xnet remove <pos:block_pos> <channel:integer> <connector:block_pos> <side:word>",
        "xnet speed <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <ticks:integer>",
        "xnet priority <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <priority:integer>",
        "xnet stack <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <stack:word>",
        "xnet amount <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <amount:integer>",
        "xnet count <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <count:word>",
        "xnet mode <pos:block_pos> <channel:integer> <mode:word>",
        "xnet rate <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <amount:integer>",
        "xnet threshold <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <amount:integer>",
        "xnet operator <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <op:word>",
        "xnet redstoneout <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <level:integer>",
        "xnet charge <pos:block_pos> <amount:integer>",
        "xnet publish <pos:block_pos> <colour:word>",
        "xnet facade <pos:block_pos> <colour:word> <mimic:text>",
        "xnet proxy <pos:block_pos> <level:integer>",
        // The item is a `text` argument: an item id contains `:`, which a `word` argument ends at.
        "xnet filter <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <item:text>",
        "xnet unfilter <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <item:text>",
        "xnet blacklist <pos:block_pos> <channel:integer> <connector:block_pos> <side:word> <on:word>",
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

/// Restart a channel's round-robin offset, as upstream's `update` does when the
/// channel's settings change.
fn reset_offset(controllers: &Mutex<Controllers>, level: LevelRef, pos: Pos, index: usize) {
    controllers
        .lock()
        .expect("the round-robin lock is held for one write")
        .remember_offset(level, pos, index, 0);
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
                Some((keys, block))
                    if block == keys.connector || keys.is_advanced(block) =>
                {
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
                    feedback(
                        host,
                        &format!(
                            "XNet wireless router at {},{},{}: published {word}, {antenna}",
                            pos[0], pos[1], pos[2]
                        ),
                    );
                }
                _ => feedback(host, "XNet: no controller or connector at that position."),
            }
            Flow::Cancel
        }
        ["xnet", "channel"] => {
            let (Some(pos), Some(index), Some(kind)) = (
                arg_pos(command, "pos"),
                arg_int(command, "channel"),
                arg_word(command, "kind"),
            ) else {
                feedback(
                    host,
                    "Usage: /xnet channel <x> <y> <z> <channel> <none|item|energy|fluid|logic>",
                );
                return Flow::Cancel;
            };
            let Ok(index) = usize::try_from(index) else {
                feedback(host, "XNet: the channel is 0 to 7.");
                return Flow::Cancel;
            };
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
            let edited = edit_channel(host, level, pos, index, |channel| {
                if channel.kind() == ChannelType::Energy {
                    Some(channel.with_energy_entry(EnergyEntry {
                        connector,
                        side,
                        settings: EnergySettings::new(mode),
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
            // actually standing at the connector position.
            let advanced = keys(host).is_some_and(|keys| {
                level
                    .block(host, connector)
                    .is_some_and(|block| keys.is_advanced(block))
            });
            let ticks = clamp_speed(ticks, advanced);
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel.entry(connector, side)?.clone().with_interval(ticks);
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
                        .map_or(0, ItemSettings::interval);
                    feedback(
                        host,
                        &format!(
                            "XNet: {},{},{} {} moves {SINGLE_AMOUNT} item every {shown} ticks",
                            connector[0], connector[1], connector[2], FACE_NAMES[side]
                        ),
                    );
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
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = channel
                    .entry(connector, side)?
                    .clone()
                    .without_filter(&item);
                Some(channel.with_entry(Entry {
                    connector,
                    side,
                    settings,
                }))
            });
            match edited {
                Ok(channel) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} filter {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        filter_line(channel.entry(connector, side))
                    ),
                ),
                Err(message) => feedback(host, message),
            }
            Flow::Cancel
        }
        ["xnet", "filter"] => {
            let Some((pos, index, connector, side)) = entry_args(command) else {
                feedback(
                    host,
                    "Usage: /xnet filter <x> <y> <z> <channel> <cx> <cy> <cz> <side> <item|->",
                );
                return Flow::Cancel;
            };
            let Some(item) = arg_word(command, "item") else {
                feedback(host, "XNet: name an item, or - to clear the filter.");
                return Flow::Cancel;
            };
            let item = item.to_string();
            let edited = edit_channel(host, level, pos, index, |channel| {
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
            });
            match edited {
                Ok(channel) => feedback(
                    host,
                    &format!(
                        "XNet: {},{},{} {} filter {}",
                        connector[0],
                        connector[1],
                        connector[2],
                        FACE_NAMES[side],
                        filter_line(channel.entry(connector, side))
                    ),
                ),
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
                .map(LogicSettings::role);
            if role != Some(LogicRole::Sensor) {
                feedback(host, "XNet: that connector side is not a logic sensor.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = (*channel.logic_entry(connector, side)?).with_amount(amount);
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
                .map(LogicSettings::role);
            if role != Some(LogicRole::Sensor) {
                feedback(host, "XNet: that connector side is not a logic sensor.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings = (*channel.logic_entry(connector, side)?).with_operator(operator);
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
                .map(LogicSettings::role);
            if role != Some(LogicRole::Output) {
                feedback(host, "XNet: that connector side is not a logic output.");
                return Flow::Cancel;
            }
            let edited = edit_channel(host, level, pos, index, |channel| {
                let settings =
                    (*channel.logic_entry(connector, side)?).with_redstone_out(level_value);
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
                        .map_or(0, LogicSettings::redstone_out);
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
                energy_at(host, &keys, level, pos)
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
        ["xnet", "facade"] => {
            let (Some(pos), Some(colour), Some(mimic)) = (
                arg_pos(command, "pos"),
                arg_word(command, "colour"),
                arg_word(command, "mimic"),
            ) else {
                feedback(host, "Usage: /xnet facade <x> <y> <z> <colour> <mimicBlock>");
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
                    pos[0], pos[1], pos[2],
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
