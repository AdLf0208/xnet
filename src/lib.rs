//! XNet for Horizon: a controller, its cables and connectors, and the item
//! channels that move items between the inventories they reach.
//!
//! XNet (see `FINDINGS.md`) gives a controller eight channels. A channel of type
//! `item` holds connector/side entries whose settings say whether they insert
//! into or extract from the inventory on that side, how fast, at what priority
//! and through which filter; the channel hands one item per operation from an
//! extractor's inventory to an inserter's, highest priority first.
//!
//! [`network`] is the game side: the controller's block entity and its tick, the
//! network walk, the per-tick channel pass and the `/xnet` commands. The rules
//! this glue calls are [`runtime`], carried over unchanged from the retired
//! `.hnmod` and still unit-tested on its own.

pub mod runtime;

mod network;

use std::sync::{Arc, Mutex};

use mod_api::{
    self, Flow, Hooks, HostSide, LevelTickPostEvent, MenuClickedEvent, MenuClosedEvent,
    ModEnergyBuffer, RegisterCommandsEvent, Registrar, RegistrationContext, RightClickBlockEvent,
    RunModCommandEvent, ServerHost, TriState,
};

use crate::network::{
    AdvancedConnectorEntity, ConnectorClick, ConnectorEntity, ConnectorSignal, ControllerClick,
    ControllerEntity, ControllerPlacement, Controllers, FacadeEntity, ProxyEntity, RouterEntity,
    WirelessRouterEntity, WirelessRouterPlacement,
};
use crate::runtime::{
    ADVANCED_CONNECTOR_CAPACITY_FE, CONTROLLER_CAPACITY_FE, CONTROLLER_MAX_RECEIVE_FE,
    WIRELESS_ROUTER_CAPACITY_FE, WIRELESS_ROUTER_MAX_RECEIVE_FE,
};

/// The mod's session state: the controllers its block entities ticked.
#[derive(Default)]
struct Mod {
    controllers: Arc<Mutex<Controllers>>,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the controller's block entity type and attach the one part that
    /// makes it tick (it saves its eight channels there). A refusal here can only
    /// mean the same part attached twice, which is a broken build rather than a
    /// player's world.
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        // The controller's FE buffer (`Config.controllerMaxRF` /
        // `controllerRfPerTick`): receive-only, as upstream registers it.
        // The amount lives in the block entity's saved compound under
        // `energy` (the pin's default buffer store), so the tick pass reads
        // and deducts there and an insert through the `ENERGY` capability
        // lands in the same place.
        let controller = registrar.block_key("xnet:controller");
        registrar.block_energy(
            &controller,
            ModEnergyBuffer {
                capacity: i32::try_from(CONTROLLER_CAPACITY_FE).unwrap_or(i32::MAX),
                max_insert: i32::try_from(CONTROLLER_MAX_RECEIVE_FE).unwrap_or(i32::MAX),
                max_extract: 0,
                insert_faces: [true; 6],
                extract_faces: [false; 6],
            },
        );
        // The controller blockstate carries a full direction `facing`
        // property, so the declared faces turn with the placed block
        // (the pin's `block_energy_facing`, separate from the buffer at
        // ee172b7).
        registrar.block_energy_facing(&controller, "facing");
        let kind = registrar
            .block_entity_type("controller")
            .blocks(&["controller"])
            .build();
        let attached = registrar
            .block_entity_part(&kind, ControllerEntity::new(Arc::clone(&self.controllers)));
        debug_assert!(
            attached.is_ok(),
            "the controller part attaches once: {attached:?}"
        );
        // The connector's signal part: a logic channel's output answers
        // `block_signal` with the power the level-tick pass mirrors in the
        // controllers state (upstream's `ConnectorBlock`).
        let connector = registrar.block_key("xnet:connector");
        registrar.attach_block_part(
            connector,
            "connector_signal",
            Arc::new(ConnectorSignal::new(Arc::clone(&self.controllers))),
        );
        // The advanced connector (`AdvancedConnectorBlock` extends
        // `ConnectorBlock` upstream): same signal part, its own block
        // entity type, and the FE buffer only its tile entity overrides
        // (`getMaxEnergy`, `Config.maxRfAdvancedConnector` = 500,000 FE).
        // Receive-only like the controller's: upstream's connector energy
        // handler accepts allowance-gated inserts and extracts nothing.
        // Upstream has ONE advanced block and ONE block-entity type under
        // per-colour items (`CableModule.java:65,72`); this port's
        // per-colour blocks therefore share the one type, with the
        // buffer and signal part declared per block.
        for block_id in [
            "xnet:advanced_connector",
            "xnet:advanced_connector_red",
            "xnet:advanced_connector_yellow",
            "xnet:advanced_connector_green",
            "xnet:advanced_connector_routing",
        ] {
            let advanced = registrar.block_key(block_id);
            registrar.block_energy(
                &advanced,
                ModEnergyBuffer {
                    capacity: i32::try_from(ADVANCED_CONNECTOR_CAPACITY_FE).unwrap_or(i32::MAX),
                    max_insert: i32::try_from(CONTROLLER_MAX_RECEIVE_FE).unwrap_or(i32::MAX),
                    max_extract: 0,
                    insert_faces: [true; 6],
                    extract_faces: [false; 6],
                    // A connector block has no `facing` property (its six
                    // arms are the state), so its faces stay world-fixed.
                },
            );
            registrar.attach_block_part(
                advanced,
                "connector_signal",
                Arc::new(ConnectorSignal::new(Arc::clone(&self.controllers))),
            );
        }
        let advanced_kind = registrar
            .block_entity_type("advanced_connector")
            .blocks(&[
                "advanced_connector",
                "advanced_connector_red",
                "advanced_connector_yellow",
                "advanced_connector_green",
                "advanced_connector_routing",
            ])
            .build();
        let _ = registrar.block_entity_part(&advanced_kind, AdvancedConnectorEntity);
        // The connector's name (`ConnectorData.name`, upstream's connector GUI
        // text field, here `/xnet name`): every connector block saves it in a
        // block entity. The five normal connectors get their own type; the
        // advanced ones share the part on theirs.
        let connector_kind = registrar
            .block_entity_type("connector")
            .blocks(&[
                "connector",
                "connector_red",
                "connector_yellow",
                "connector_green",
                "connector_routing",
            ])
            .build();
        let _ = registrar.block_entity_part(&connector_kind, ConnectorEntity);
        let _ = registrar.block_entity_part(&advanced_kind, ConnectorEntity);
        // The router (`TileEntityRouter` upstream): its own block-entity
        // type with a passive part; the published colour it saves is
        // written by `/xnet publish` from the level tick's command path,
        // never inside a tick.
        let router_kind = registrar
            .block_entity_type("router")
            .blocks(&["router"])
            .build();
        let _ = registrar.block_entity_part(&router_kind, RouterEntity);
        // The wireless router (`TileEntityWirelessRouter` upstream):
        // its own block-entity type with a passive part; the antenna
        // stack above it (base, antenna/dish blocks) has no entity.
        let wireless = registrar.block_key("xnet:wireless_router");
        // Its own FE buffer (`Config.wirelessRouterMaxRF` /
        // `wirelessRouterRfPerTick`): receive-only like the controller's,
        // 100,000 FE at up to 5,000 a tick. The publish cost of every
        // 10-tick cycle is paid out of this buffer by the channel pass.
        registrar.block_energy(
            &wireless,
            ModEnergyBuffer {
                capacity: i32::try_from(WIRELESS_ROUTER_CAPACITY_FE).unwrap_or(i32::MAX),
                max_insert: i32::try_from(WIRELESS_ROUTER_MAX_RECEIVE_FE).unwrap_or(i32::MAX),
                max_extract: 0,
                insert_faces: [true; 6],
                extract_faces: [false; 6],
                // A wireless router has no direction property: the faces
                // stay world-fixed.
            },
        );
        let wireless_kind = registrar
            .block_entity_type("wireless_router")
            .blocks(&["wireless_router"])
            .build();
        let _ = registrar.block_entity_part(&wireless_kind, WirelessRouterEntity);
        // Its placement saves the placing player as the owner the
        // wireless channel key carries (upstream `getOwnerUUID`).
        registrar.block_part(wireless, WirelessRouterPlacement);
        // The facade (one block under every colour, its fitted colour
        // saved in its entity) and the redstone proxies (one shared
        // block-entity type for both variants; the signal part answers
        // from the same session power map logic outputs use).
        let facade_kind = registrar
            .block_entity_type("facade")
            .blocks(&["facade"])
            .build();
        let _ = registrar.block_entity_part(&facade_kind, FacadeEntity);
        for proxy_id in ["xnet:redstone_proxy", "xnet:redstone_proxy_upd"] {
            let proxy = registrar.block_key(proxy_id);
            registrar.attach_block_part(
                proxy,
                "connector_signal",
                Arc::new(ConnectorSignal::new(Arc::clone(&self.controllers))),
            );
        }
        let proxy_kind = registrar
            .block_entity_type("redstone_proxy")
            .blocks(&["redstone_proxy", "redstone_proxy_upd"])
            .build();
        let _ = registrar
            .block_entity_part(&proxy_kind, ProxyEntity::new(Arc::clone(&self.controllers)));
        // The controller screen: a click part on the controller block
        // opens its channel menu (upstream's controller GUI open).
        registrar.block_part(
            controller,
            ControllerClick::new(Arc::clone(&self.controllers)),
        );
        // The controller's placement: the block state's `facing` follows the
        // player's direction (`BaseBlock.getStateForPlacement`).
        registrar.block_part(controller, ControllerPlacement);
        // The connector screen: the same click part shape on every
        // connector block, normal and advanced, all colours.
        for connector_id in [
            "xnet:connector",
            "xnet:connector_red",
            "xnet:connector_yellow",
            "xnet:connector_green",
            "xnet:connector_routing",
            "xnet:advanced_connector",
            "xnet:advanced_connector_red",
            "xnet:advanced_connector_yellow",
            "xnet:advanced_connector_green",
            "xnet:advanced_connector_routing",
        ] {
            let connector = registrar.block_key(connector_id);
            registrar.block_part(
                connector,
                ConnectorClick::new(Arc::clone(&self.controllers)),
            );
        }
    }

    /// A sneaking click must still reach the controller's screen part,
    /// or the game's sneak skip eats the click before it is asked
    /// (upstream's GUI opens on a sneaking click too).
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Server(server) = host {
            let click = event.click;
            if let Some(level) = server.level(click.dimension.key().id())
                && network::is_screen_block_at(&*server, level, click.pos)
            {
                *event.use_block = TriState::True;
            }
        }
        Flow::Continue
    }

    /// A screen click: cycle the bound channel (controller screen) or
    /// toggle the bound side (connector screen), then redraw.
    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        network::on_menu_clicked(host, &self.controllers, event);
        network::on_connector_menu_clicked(host, &self.controllers, event);
    }

    /// A screen close: forget its binding.
    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        network::on_menu_closed(&self.controllers, event);
        network::on_connector_menu_closed(&self.controllers, event);
    }

    /// After the level's tick: run every item channel of the controllers that
    /// ticked. A client's tick runs nothing.
    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        // The pass reaches containers through this level's `ITEMS` capability, and
        // `LevelRef::capability` answers only for the level the server ticks now.
        // Outside that window the queue is left for the next tick rather than
        // draining work the pass could not do.
        if !event.level.in_place(host) {
            return;
        }
        let queued = {
            // Only this expression runs under the lock: one drain on the port's
            // own state, which cannot panic and so cannot poison it.
            self.controllers
                .lock()
                .expect("the controller queue lock is held for one drain")
                .take(event.level)
        };
        network::run_controllers(host, event.level, queued, &self.controllers);
        network::mirror_proxies(host, event.level, &self.controllers);
    }

    /// `/xnet info <pos>` for every player, and the operator commands that edit a
    /// channel (the controller screen is a gap).
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        network::register_commands(event);
    }

    /// Run the usages [`Hooks::register_commands`] declares, after the game has
    /// parsed and permission-checked them.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        network::run_command(host, &self.controllers, event.command)
    }
}
