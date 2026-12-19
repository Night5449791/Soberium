mod about;
mod account;
mod advanced;
mod appearance;
mod bound_rows;
mod butter_access;
mod controller_access;
mod custom_flags;
mod discord_access;
mod environment_variables;
mod fast_flag_allowlist;
mod fast_flags;
mod general;
mod integration;
mod launch_wrapper;
mod mangohud;
mod mods;
mod privacy;
mod roblox_settings;
mod rosemary_options;
mod rosemary_runtime;
mod search;
mod session;
mod studio;
mod support;
mod theme_gallery;
mod updates;

use crate::state::AppState;
use crate::utils::{is_running_in_flatpak, scrollable, unfocus_on_outside_click};
use advanced::advanced_section;
use adw::prelude::*;
use general::{appearance_section, game_section, general_section};
use integration::integration_section;
use mods::mods_section;
use roblox_settings::roblox_settings_section;
use search::search_entry;
use studio::studio_section;

pub fn settings_page(state: &AppState) -> gtk::Widget {
    let stack = adw::ViewStack::new();
    stack.set_vexpand(true);

    stack.add_titled_with_icon(
        &scrollable(&general_section(state)),
        Some("general"),
        "Launcher",
        "preferences-system-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&appearance_section(state)),
        Some("appearance"),
        "Appearance",
        "applications-graphics-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&game_section(state)),
        Some("game"),
        "Game",
        "applications-games-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&roblox_settings_section(state)),
        Some("roblox"),
        "In-game",
        "video-display-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&mods_section(state)),
        Some("mods"),
        "Mods",
        "application-x-addon-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&studio_section(state)),
        Some("studio"),
        "Studio",
        "applications-engineering-symbolic",
    );
    if !is_running_in_flatpak() {
        stack.add_titled_with_icon(
            &scrollable(&integration_section(state)),
            Some("desktop"),
            "Desktop",
            "view-app-grid-symbolic",
        );
    }
    stack.add_titled_with_icon(
        &scrollable(&advanced_section(state)),
        Some("advanced"),
        "Advanced",
        "preferences-other-symbolic",
    );

    stack.set_hexpand(true);

    let sidebar = adw::ViewSwitcherSidebar::builder()
        .stack(&stack)
        .width_request(200)
        .build();

    let page = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    page.append(&sidebar);
    page.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.set_hexpand(true);
    content.append(&search_entry(&stack));
    content.append(&stack);
    page.append(&content);
    unfocus_on_outside_click(&page);

    page.upcast()
}
