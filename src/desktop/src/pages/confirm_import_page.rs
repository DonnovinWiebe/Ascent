use beachstone_core::materials::coloring::MaterialColor;
use beachstone_core::materials::material::{Depth, Material};
use beachstone_iced::components::options::{ButtonShape, Orientation};
use beachstone_iced::components::sizing::{Height, Padding, Spacing, TextSize, Width};
use beachstone_iced::widgets::standard::{Button, Panel, Spacer, Text, Widget};
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, stack};
use iced::widget::column;
use iced::widget::row;
use nexus::data::save_data::{SaveData};
use crate::application::app::App;
use crate::application::signal::{SaveDataSignal, Signal};

/// The page used to confirm if the user wants to replace the current `Transaction`s with those from an external save file.
#[must_use]
pub fn confirm_import_page<'a>(
    app: &'a App,
) -> Stack<'a, Signal> {
    stack![
        container(confirm_import_panel(app)).center(Fill),
    ]
}

/// The panel that allows a user to confirm or cancel an import.
#[must_use]
fn confirm_import_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    match &app.get_save_state().import_data() {
        // assuming the app contains import data
        Some(import_data) => {
            match import_data {
                SaveData::BankData { transactions, .. } => {
                    Panel::new()
                        .material(Material::Plastic)
                        .color(MaterialColor::Card)
                        .depth(Depth::Proud)
                        .width(Width::MediumCard)
                        .height(Height::Shrink)
                        .internal_padding(Padding::Medium)
                        .content(
                            column![
                                Text::new("Would you like to load Transactions?")
                                    .size(TextSize::LargeHeading)
                                    .build(app),
                                Spacer::new(Orientation::Vertical, Spacing::Small).build(app),
                                Text::new(&format!("{} Transactions found.", transactions.len()))
                                    .size(TextSize::SmallHeading)
                                    .build(app),
                                Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
                                Text::new("Please note that importing these Transactions will erase all previous save data.")
                                    .size(TextSize::SmallHeading)
                                    .build(app),
                                Spacer::new(Orientation::Vertical, Spacing::Ginormous).build(app),
                                
                                row![
                                    Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
                                    confirm_import_button(app),
                                    Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                                    cancel_import_button(app),
                                    Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
                                ]
                            ]
                            .align_x(Center)
                            .into()
                        )
                        .build(app)
                }
                // fallback if it does not
                _ => {
                    Panel::new()
                        .material(Material::Plastic)
                        .color(MaterialColor::Card)
                        .depth(Depth::Proud)
                        .width(Width::SmallCard)
                        .height(Height::Shrink)
                        .internal_padding(Padding::Medium)
                        .content(
                            column![
                                Text::new("Woops! This is the wrong data file.")
                                    .size(TextSize::LargeHeading)
                                    .build(app),
                                Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
                                cancel_import_button(app)
                            ]
                            .align_x(Center)
                            .into()
                        )
                        .build(app)
                }
            }
        }
        
        // fallback if it does not
        None => {
            Panel::new()
                .material(Material::Plastic)
                .color(MaterialColor::Card)
                .depth(Depth::Proud)
                .width(Width::SmallCard)
                .height(Height::Shrink)
                .internal_padding(Padding::Medium)
                .content(
                    column![
                        Text::new("Woops! No data has been loaded.")
                            .size(TextSize::LargeHeading)
                            .build(app),
                        Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
                        cancel_import_button(app)
                    ]
                    .align_x(Center)
                    .into()
                )
                .build(app)
        }
    }
}

/// Confirms a data import.
#[must_use]
fn confirm_import_button<'a>(
    app: &'a App
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::success())
        .depth(Depth::Proud)
        .shape(ButtonShape::Wide)
        .signal(Signal::SaveDataSignal(SaveDataSignal::ConfirmImport))
        .content(
            Text::new("Confirm")
                .size(TextSize::Interactable)
                .build(app)
        )
        .build(app)
}

/// Cancels a data import.
#[must_use]
fn cancel_import_button<'a>(
    app: &'a App
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::danger())
        .depth(Depth::Proud)
        .shape(ButtonShape::Wide)
        .signal(Signal::SaveDataSignal(SaveDataSignal::CancelImport))
        .content(
            Text::new("Cancel")
                .size(TextSize::Interactable)
                .build(app)
        )
        .build(app)
}