use super::account::account_group;
use super::appearance::appearance_group;
use super::bound_rows::{choice_row, switch_row};
use super::discord_access::ask_for_discord_access_when_turned_on;
use super::privacy::privacy_group;
use super::rosemary_options::{graphics_group, input_group};
use super::rosemary_runtime::rosemary_runtime_group;
use super::session::session_group;
use super::support::support_group;
use super::updates::launcher_version_row;
use crate::state::{AppState, GameBackend, LaunchMode};
use adw::prelude::*;
use gtk::glib;

pub fn general_section(state: &AppState) -> gtk::Box {
    let group = adw::PreferencesGroup::builder().title("Soberium").build();

    let launch_mode_row = choice_row::<LaunchMode>(state, "launch-mode", "Startup action");
    launch_mode_row.set_subtitle("What Soberium does when it opens.");

    let run_in_background_row =
        switch_row(state, "run-in-background", "Keep running in the system tray");
    run_in_background_row.set_subtitle("Soberium stays available after its window closes.");

    group.add(&launcher_version_row(state));
    group.add(&launch_mode_row);
    group.add(&run_in_background_row);

    let discord_rich_presence_row =
        switch_row(state, "discord-rich-presence", "Discord Rich Presence");
    discord_rich_presence_row
        .set_subtitle("Shows the Roblox game you're playing on your Discord profile.");
    ask_for_discord_access_when_turned_on(&discord_rich_presence_row);

    let discord_group = adw::PreferencesGroup::builder().title("Discord").build();
    discord_group.add(&discord_rich_presence_row);

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);
    section.append(&discord_group);
    section.append(&account_group(state));
    section.append(&support_group(state));

    section
}

pub fn appearance_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&appearance_group(state));
    section
}

pub fn game_section(state: &AppState) -> gtk::Box {
    let backend_group = adw::PreferencesGroup::builder()
        .title("Roblox backend")
        .build();
    let backend_row = choice_row::<GameBackend>(state, "game-backend", "Backend");
    backend_row
        .set_subtitle("Cordial runs Roblox builds directly. Quadra uses the Rosemary runner.");
    backend_group.add(&backend_row);

    let rosemary_runtime = rosemary_runtime_group(state);
    let graphics = graphics_group(state);
    let input = input_group(state);

    state.follow_properties(
        &["game-backend"],
        glib::clone!(
            #[strong]
            rosemary_runtime,
            #[strong]
            graphics,
            #[strong]
            input,
            move |state| {
                let uses_quadra = state.game_backend() == GameBackend::Quadra;
                rosemary_runtime.set_visible(uses_quadra);
                graphics.set_visible(uses_quadra);
                input.set_visible(uses_quadra);
            }
        ),
    );

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&backend_group);
    section.append(&rosemary_runtime);
    section.append(&graphics);
    section.append(&input);
    section.append(&session_group(state));
    section.append(&privacy_group(state));

    section
}
