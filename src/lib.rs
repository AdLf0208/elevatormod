//! ElevatorMod for Horizon — jump to ride an elevator column up, sneak to ride it down.
//!
//! Ported from ElevatorMod 1.21.1-1.11.4 (VsnGamer/ElevatorMod, MIT) for Minecraft 26.3, from the
//! upstream source read for behaviour only: this is a clean-room Rust rewrite.
//!
//! [`runtime`] is the pure planner with its tests. [`arrival`] is the view and motion a ride
//! lands with (the target's `directional`/`facing` states, horizontal motion kept) and its tests.
//! [`support`] is the glue: the travel
//! queue, the column reads through the level handle and the player teleport. This file is the one
//! `impl mod_api::Hooks`, which the macro requires at the crate root.
//!
//! # Where the retired `.hnmod` container's hooks went
//!
//! Horizon's mod-API merge (#16941, launcher ≥ 0.2.70) retired `.hnmod`: the plan, its injection
//! points and the per-hook helper files are gone. Each old `[[injection]]` is now a typed method:
//!
//! | `.hnmod` hook (API) | here |
//! |---|---|
//! | `player_jump` (344) → `jump.rs` | [`Mod::player_jump`] → [`support::on_jump`] |
//! | `player_toggle_sneak` (351) → `sneak.rs` | [`Mod::player_toggle_sneak`] → [`support::on_sneak`] |
//! | `server_tick` (4) → `server.rs` | [`Mod::server_tick`] → [`support::on_server_tick`] |
//! | `content_root` HEAD → `embedded_content.rs` | gone: the flat `.hmod` carries `assets/` and `data/` itself |
//! | `player_tick` (31) → `player.rs` | dropped: it was the body-predicate fallback for the jump edge, which `player_jump` now reports exactly |
//! | `tick` (4) → `tick.rs` | dropped: it was the window's raw Space edge, the same fallback on the client side |
pub mod arrival;
pub mod camo;
pub mod runtime;
pub mod support;
pub mod widgets;

use std::sync::Mutex;

use mod_api::{
    self, BlockEntityOnLoadEvent, BlockEntityPart, BlockPart, Command, CommandSource, Config,
    ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, ContainerClickEvent, Flow, Hooks, Host,
    HostSide, InteractionResult, MenuButtonClickEvent, MenuButtonEvent, MenuButtonValidEvent,
    MenuContainer, MenuPart, MenuSlotPickupEvent, MenuSlotRulesEvent, PlayerContainerCloseEvent,
    PlayerContainerOpenEvent, PlayerJumpEvent, PlayerToggleSneakEvent, RegisterCommandsEvent,
    RegisterConfigsEvent, Registrar, RegistrationContext, RightClickBlockEvent, RunModCommandEvent,
    ScreenClickEvent, ScreenDrawEvent, ScreenEvent, ServerHost, ServerTickEvent, Text,
    UseItemOnEvent, UseWithoutItemEvent,
};

use crate::support::Travel;

/// The session's state: one travel queue for every player, alive as long as the mod is loaded,
/// plus the global use-XP gate (upstream's server config, toggled from the options GUI here).
#[derive(Default)]
struct Mod {
    travel: Mutex<Travel>,
    switches: support::SwitchLocks,
}

impl Mod {
    fn apply_config(&self, mod_id: &str, text: &str) {
        if mod_id != "elevatorid" {
            return;
        }
        self.switches.restore(arrival::parse_config(text));
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// The click part on every elevator block (a right click adopts a held block
    /// as camouflage, clears it while sneaking, or opens the options menu;
    /// upstream's `useItemOn`), the 18-slot options container the block entity
    /// opens as the mod menu `elevatorid:options`, the screen part that lays it
    /// out and routes its widget presses, and the block entity that owns the
    /// sixteen blocks and publishes the camouflage's outline and collision.
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        for dye in support::ELEVATOR_BLOCKS {
            let block = registrar.block_key(dye);
            registrar.block_part(
                block,
                ElevatorClick {
                    switches: self.switches.clone(),
                },
            );
            registrar.block_entity_part_on_block(block, ElevatorScreen);
            registrar.block_container(&block, support::options_container());
            registrar.block_container_keeps_contents(&block);
        }
        // The elevator block entity: it owns all sixteen blocks (their content
        // declares shapes_from_block_entity) and publishes a camouflage state's
        // outline and collision from its saved data.
        let kind = registrar
            .block_entity_type(support::ELEVATOR_ENTITY)
            .blocks(&support::ELEVATOR_BLOCKS)
            .build();
        let _ = registrar.block_entity_part(&kind, ElevatorCamo);
        // The options menu's own Part: a widget press arrives here as
        // `menu_button_click`, after the block entity's valid and button hooks.
        registrar.menu_part(
            support::MENU_ID,
            ElevatorMenu {
                switches: self.switches.clone(),
            },
        );
    }

    /// The mod's one server config (upstream's persisted `useXP` /
    /// `XPPointsAmount`): the game writes the default text when the file is
    /// missing and hands the text back on every world open.
    fn register_configs(&self, _host: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            "elevatorid",
            ConfigKind::Server,
            &arrival::config_text(&arrival::Switches::default()),
        ));
    }

    /// A registered config was read: restore the global switches from its
    /// text (ours only).
    fn config_loading(&self, _host: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
        self.apply_config(event.config.mod_id.as_str(), &event.config.text);
    }

    /// The config file changed on disk: re-apply its new text (ours only).
    fn config_reloading(&self, _host: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
        self.apply_config(event.config.mod_id.as_str(), &event.config.text);
    }

    /// `/elevatorid xp`: the caller's parsed XP balance (ctl state carries none).
    /// `/elevatorid shape <pos>`: the outline and collision the game answers at a
    /// position, for the harness.
    /// `/elevatorid widget <pos>`: the menu widget counters saved on the block
    /// entity, for the harness.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("elevatorid xp"));
        event
            .commands
            .push(Command::new("elevatorid shape <pos:block_pos>"));
        event
            .commands
            .push(Command::new("elevatorid widget <pos:block_pos>"));
    }

    /// Answers the elevatorid commands for a player caller.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.cancelled {
            return Flow::Continue;
        }
        if support::is_shape_command(&event.command.literals) {
            return support::describe_shape(host, event);
        }
        if support::is_widget_command(&event.command.literals) {
            return support::describe_widget(host, event);
        }
        if !support::is_xp_command(&event.command.literals) {
            return Flow::Continue;
        }
        let line = match event.source {
            CommandSource::Player { player, .. } => {
                let amount = *self
                    .switches
                    .xp_amount
                    .lock()
                    .expect("the xp-amount lock is held for one read");
                support::describe_xp(&*host, *player, amount)
            }
            _ => "elevatorid xp = player only".to_owned(),
        };
        let _ = host.commands().feedback(Text::literal(line));
        Flow::Cancel
    }

    /// A sneaking click must still reach an elevator's part, or the game's
    /// sneak skip eats the options click before it is asked.
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Server(server) = host {
            support::elevator_use_while_sneaking(server, event);
        }
        Flow::Continue
    }

    /// A click in the block entity's options menu: flip the bound elevator's
    /// toggle and take the click so the indicator item is never picked up.
    fn container_click(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ContainerClickEvent<'_>,
    ) -> Flow {
        support::on_container_click(host, event, &self.switches)
    }

    /// The options menu opened: bind it to its player and seed its items.
    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        support::on_player_container_open(host, event, &self.switches);
    }

    /// The options menu closed: forget its binding.
    fn player_container_close(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PlayerContainerCloseEvent<'_>,
    ) {
        support::on_player_container_close(event);
    }

    /// A guest's accepted movement made the server jump them from the ground: the exact up edge.
    fn player_jump(&self, host: &mut dyn ServerHost, event: &mut PlayerJumpEvent<'_>) {
        support::on_jump(&self.travel, host, event.player);
    }

    /// A guest's sneaking flag changed after the hub applied it: only the press rides down.
    fn player_toggle_sneak(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerToggleSneakEvent<'_>,
    ) {
        support::on_sneak(&self.travel, host, event.player, event.sneaking);
    }

    /// The end of a running server tick: read each queued player's column and ride it.
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        support::on_server_tick(&self.travel, &self.switches, host, event);
    }
}

/// The elevators' click part: a click with a block adopts camouflage, anything
/// else opens the options menu through the block entity, then fills its slots.
struct ElevatorClick {
    switches: support::SwitchLocks,
}

#[mod_api::horizon_part]
impl BlockPart for ElevatorClick {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        support::elevator_click(host, event.click, &self.switches)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        support::elevator_click(host, event.click, &self.switches)
    }
}

/// The options menu's Part: a widget button press, after the block entity's
/// `menu_button_valid` and `menu_button` hooks.
struct ElevatorMenu {
    switches: support::SwitchLocks,
}

#[mod_api::horizon_part]
impl MenuPart for ElevatorMenu {
    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        support::on_menu_button_click(host, event, &self.switches);
    }

    /// The eighteen slots show the options as real items, so nothing may be put there: a
    /// shift-click or a drag would leave a stack the next redraw overwrites. `container_click`
    /// hears neither a click on the player's own slots nor a drag.
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = false;
        }
    }

    /// Nor may they be taken: a double-click on a stack of the same item collects from every
    /// slot of the menu, and the redraw puts the collected one back.
    fn menu_slot_pickup(&self, _host: &dyn Host, event: &mut MenuSlotPickupEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_pickup = false;
        }
    }
}

/// The elevator block entity's part: on load it re-publishes the saved
/// camouflage state's outline and collision over the block's declared cube,
/// and it gates and hears the options menu's button presses.
struct ElevatorCamo;

#[mod_api::horizon_part]
impl BlockPart for ElevatorCamo {}

#[mod_api::horizon_part]
impl BlockEntityPart for ElevatorCamo {
    fn block_entity_on_load(&self, host: HostSide<'_>, event: &mut BlockEntityOnLoadEvent) {
        support::on_elevator_load(host, event);
    }

    fn menu_button_valid(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuButtonValidEvent<'_>,
    ) -> Flow {
        support::on_menu_button_valid(host, event)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        support::on_menu_button(host, event);
    }
}

/// The options screen's part, attached to every elevator block: it lays the
/// menu out, draws its widget buttons and routes a press to a button id.
struct ElevatorScreen;

#[mod_api::horizon_part]
impl BlockPart for ElevatorScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for ElevatorScreen {
    fn screen(
        &self,
        host: &dyn mod_api::Host,
        event: &mut ScreenEvent<'_>,
    ) -> Option<mod_api::Screen> {
        support::elevator_screen(host, event)
    }

    fn screen_draw(&self, host: &dyn mod_api::ClientHost, event: &mut ScreenDrawEvent<'_>) {
        support::draw_options_screen(host, event);
    }

    fn screen_click(
        &self,
        host: &dyn mod_api::ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        support::click_options_screen(host, event)
    }
}
