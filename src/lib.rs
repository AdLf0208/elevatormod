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
pub mod runtime;
pub mod support;

use std::sync::Mutex;

use mod_api::{
    self, BlockPart, Command, CommandSource, Config, ConfigKind, ConfigLoadingEvent,
    ConfigReloadingEvent, Flow, Hooks, HostSide, InteractionResult, MenuClickedEvent,
    MenuClosedEvent, PlayerJumpEvent, PlayerToggleSneakEvent, RegisterCommandsEvent,
    RegisterConfigsEvent, Registrar, RegistrationContext, RightClickBlockEvent, RunModCommandEvent,
    ServerHost, ServerTickEvent, Text, UseItemOnEvent, UseWithoutItemEvent,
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
    /// The click part on every elevator block: a right click opens its
    /// options menu (upstream's `useItemOn` else-branch).
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        for dye in support::ELEVATOR_BLOCKS {
            let block = registrar.block_key(dye);
            registrar.block_part(
                block,
                ElevatorClick {
                    switches: self.switches.clone(),
                },
            );
        }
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
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("elevatorid xp"));
    }

    /// Answers `/elevatorid xp` for a player caller.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.cancelled || !support::is_xp_command(&event.command.literals) {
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

    /// An options-menu click: flip the bound elevator's toggle.
    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        support::on_menu_clicked(host, event, &self.switches);
    }

    /// An options-menu close: forget its binding.
    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        support::on_menu_closed(event);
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

/// The elevators' click part: a right click (item in hand or empty) opens the
/// elevator's options menu.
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
        support::open_elevator_menu(host, event.click, &self.switches)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        support::open_elevator_menu(host, event.click, &self.switches)
    }
}
