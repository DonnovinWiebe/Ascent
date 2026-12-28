use beachstone_core::materials::{coloring::MaterialColor, material::{Depth, Material}};
use iced::{Element, widget::row, Center};
use materialui::{components::{ButtonShapes, Heights, Orientations, PaddingSizes, PanelSize, Spacing, TextSizes, Widths, panel, panel_button, spacer, ui_string}, materials::{Depths, MaterialColors, MaterialStyle, Materials}};
use crate::application::{app::{App, Pages}, signal::{GeneralSignal, Signal}, state::ConnectionState};
use iced_font_awesome::fa_icon_solid as icon;
use beachstone_iced::{components::sizing::{CornerRadius, Height, Padding, TextSize, Width}, widgets::standard::{Panel, Text, Widget}};

/// Holds the notifications for the `App`'s `connection_state`.
#[must_use]
pub fn server_notification<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    match app.get_app_state().connection_state() {
        ConnectionState::Error => { server_connection_error_notification(app) },
        
        ConnectionState::Unauthorized => { server_unauthorized_notification(app) },
        
        ConnectionState::Incompatible => { server_incompatible_notification(app) },
        
        ConnectionState::OutOfSync => { server_out_of_sync_notification(app) },
        
        _ => {
            row!()
                .align_y(Center)
                .spacing(Spacing::Small.size())
                .into()
        },
    }
}

/// A clickable notification that there is a server connection issue.
#[must_use]
fn server_connection_error_notification<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::warning(),
            depth: Depths::Proud,
        },
        ButtonShapes::Minimal,
        icon("link-slash"),
        Signal::GeneralSignal(GeneralSignal::ChangePageTo(Pages::SyncSettings)),
        true,
    )
}

/// A clickable notification that the client is not authorized to communicate with the server.
#[must_use]
fn server_unauthorized_notification<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::danger(),
            depth: Depths::Proud,
        },
        ButtonShapes::Minimal,
        icon("ban"),
        Signal::GeneralSignal(GeneralSignal::ChangePageTo(Pages::SyncSettings)),
        true,
    )
}

/// A clickable notification that the client and server do not have matching sync protocol versions.
#[must_use]
fn server_incompatible_notification<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::danger(),
            depth: Depths::Proud,
        },
        ButtonShapes::Minimal,
        icon("not-equal"),
        Signal::GeneralSignal(GeneralSignal::ChangePageTo(Pages::SyncSettings)),
        true,
    )
}

/// A clickable notification that the client and server are out of sync.
#[must_use]
fn server_out_of_sync_notification<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::warning(),
            depth: Depths::Proud,
        },
        ButtonShapes::Minimal,
        icon("code-branch"),
        Signal::GeneralSignal(GeneralSignal::ChangePageTo(Pages::SyncSettings)),
        true,
    )
}

/// A long format notification on the status of the server.
#[must_use]
pub fn long_server_notification<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    #[allow(clippy::match_same_arms)]
    let color = match app.get_app_state().connection_state() {
        ConnectionState::None => { MaterialColor::Card }
        ConnectionState::Good => { MaterialColor::success() }
        ConnectionState::Error => { MaterialColor::danger() }
        ConnectionState::Unauthorized => { MaterialColor::danger() }
        ConnectionState::Incompatible => { MaterialColor::danger() }
        ConnectionState::OutOfSync => { MaterialColor::warning() }
    };

    let message = match app.get_app_state().connection_state() {
        ConnectionState::None => { "Not connected" }
        ConnectionState::Good => { "Connected" }
        ConnectionState::Error => { "Connection Error!" }
        ConnectionState::Unauthorized => { "Unauthorized Access! Please update the token..." }
        ConnectionState::Incompatible => { "Client/Server Sync Protocol Version Mismatch! Please update one of them..." }
        ConnectionState::OutOfSync => { "Out of Sync!" }
    };

    Panel::new()
        .material(Material::Acrylic)
        .depth(Depth::Proud)
        .color(color)
        .width(Width::MediumCard)
        .height(Height::Shrink)
        .internal_padding(Padding::Small)
        .content(
            row![
                spacer(Orientations::Horizontal, Spacing::Fill),
                Text::new(message).build(app),
                spacer(Orientations::Horizontal, Spacing::Fill),
            ].into()
        )
        .build(app)
}