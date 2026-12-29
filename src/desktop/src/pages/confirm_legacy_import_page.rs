use beachstone_core::materials::coloring::MaterialColor;
use beachstone_core::materials::material::{Depth, Material};
use beachstone_iced::components::options::{ButtonShape, Orientation};
use beachstone_iced::components::sizing::{Padding, Spacing, TextSize, Width};
use beachstone_iced::widgets::standard::{Button, Panel, Spacer, Text, Widget};
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, stack};
use iced::widget::column;
use iced::widget::row;
use crate::application::app::App;
use crate::application::signal::{SaveDataSignal, Signal};

/// The page used to confirm if the user wants to replace the current `Transaction`s with those from an external save file (legacy).
#[must_use]
pub fn confirm_legacy_import_page<'a>(
    app: &'a App,
) -> Stack<'a, Signal> {
    stack![
        container(confirm_legacy_import_panel(app)).center(Fill),
    ]
}

/// The panel that allows a user to confirm or cancel an import.
#[must_use]
fn confirm_legacy_import_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    match &app.get_save_state().legacy_import_data() {
        // assuming the app contains legacy import data
        Some(import_data) => {
            Panel::new()
                .material(Material::Plastic)
                .color(MaterialColor::Card)
                .depth(Depth::Proud)
                .width(Width::MediumCard)
                .internal_padding(Padding::Medium)
                .content(
                    column![
                        Text::new("Would you like to load legacy Transactions?")
                            .size(TextSize::LargeHeading)
                            .build(app),
                        Spacer::new(Orientation::Vertical, Spacing::Small).build(app),
                        Text::new(&format!("{} Transactions found.", import_data.len()))
                            .size(TextSize::SmallHeading)
                            .build(app),
                        Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
                        Text::new("Please note that importing these Transactions will erase all previous save data.")
                            .size(TextSize::SmallHeading)
                            .build(app),
                        Spacer::new(Orientation::Vertical, Spacing::Ginormous).build(app),
                        
                        row![
                            Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
                            confirm_legacy_import_button(app),
                            Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                            cancel_legacy_import_button(app),
                            Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
                        ]
                    ]
                    .align_x(Center)
                    .into()
                )
                .build(app)
        }
        
        // fallback if it does not
        None => {
            Panel::new()
                .material(Material::Plastic)
                .color(MaterialColor::Card)
                .depth(Depth::Proud)
                .width(Width::SmallCard)
                .internal_padding(Padding::Medium)
                .content(
                    column![
                        Text::new("Woops! No data has been loaded.")
                            .size(TextSize::LargeHeading)
                            .build(app),
                        Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
                        cancel_legacy_import_button(app)
                    ]
                    .align_x(Center)
                    .into()
                )
                .build(app)
        }
    }
}

/// Confirms a legacy data import.
#[must_use]
fn confirm_legacy_import_button<'a>(
    app: &'a App
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::success())
        .depth(Depth::Proud)
        .shape(ButtonShape::Wide)
        .signal(Signal::SaveDataSignal(SaveDataSignal::ConfirmLegacyImport))
        .content(
            Text::new("Confirm.")
                .size(TextSize::Interactable)
                .build(app),
        )
        .build(app)
}

/// Cancels a legacy data import.
#[must_use]
fn cancel_legacy_import_button<'a>(
    app: &'a App
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::danger())
        .depth(Depth::Proud)
        .shape(ButtonShape::Wide)
        .signal(Signal::SaveDataSignal(SaveDataSignal::CancelLegacyImport))
        .content(
            Text::new("Cancel.")
                .size(TextSize::Interactable)
                .build(app),
        )
        .build(app)
}