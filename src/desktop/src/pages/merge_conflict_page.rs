use beachstone_core::materials::coloring::MaterialColor;
use beachstone_core::materials::material::{Depth, Material};
use beachstone_iced::components::options::{ButtonShape, Orientation};
use beachstone_iced::components::sizing::{Height, Padding, Spacing, TextSize, Width};
use beachstone_iced::widgets::compound::{PanelScroll, Scroll};
use beachstone_iced::widgets::standard::{Button, Panel, Spacer, Text, Widget};
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, scrollable, stack};
use iced::widget::column;
use iced::widget::row;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced_font_awesome::fa_icon_solid as icon;
use nexus::standard::version_control::{ConflictChoice, MergeResolutionBuilder, QuantumTransaction};
use crate::application::app::{App};
use crate::application::signal::{MergeConflictSignal, Signal};
use crate::pages::settings_page::{exchange_rate_status_panel};
use crate::pages::transactions_page::tag_panel;
use nexus::standard::bank::{CurrencyExchange, ExchangeRate, TagRegistry};
use nexus::standard::transaction::{Transaction};

/// The page used to display a merge conflict.
#[must_use]
pub fn merge_conflict_page<'a>(
    app: &'a App
) -> Stack<'a, Signal> {
    stack![
        if let Some(builder) = app.get_app_state().merge_resolution_builder() {
            container(conflict_list(app, builder)).center_x(Fill)
        }
        else {
            container(
                Text::new("Failed to load merge conflict resolution builder!")
                    .size(TextSize::LargeHeading)
                    .build(app)
            )
            .center_x(Fill)
            .center_y(Fill)
        }
    ]
}



// components
/// A displayed list of `QuantumTransaction`s.
#[must_use]
fn conflict_list<'a>(
    app: &'a App,
    builder: &'a MergeResolutionBuilder,
)  -> Element<'a, Signal> {
    let mut elements: Vec<Element<'a, Signal>> = builder
        .list()
        .iter()
        .map(|quantum_transaction| { quantum_transaction_group(app, quantum_transaction) })
        .collect();
    elements.insert(1, tag_registry_group(app, builder.get_tag_registry(ConflictChoice::Client), builder.get_tag_registry(ConflictChoice::Server)));
    elements.insert(3, currency_exchange_group(app, builder.get_currency_exchange(ConflictChoice::Client), builder.get_currency_exchange(ConflictChoice::Server)));

    Scroll::new()
        .leading_space(Spacing::Ginormous)
        .content_spacing(Spacing::Micro)
        .content(elements)
        .hide_scrollbar(true)
        .width(Width::Other(Width::SmallCard.size() * 2.0 + Spacing::Small.size() * 3.0))
        .build(app)
}

/// Displays the conflict choice for the `TagRegistry`.
#[must_use]
fn tag_registry_group<'a>(
    app: &'a App,
    client_tag_registry: &TagRegistry,
    server_tag_registry: &TagRegistry,
)  -> Element<'a, Signal> {
    row![
        tag_registry_variant_panel(app, client_tag_registry, ConflictChoice::Client),
        tag_registry_variant_panel(app, server_tag_registry, ConflictChoice::Server),
    ]
    .into()
}

/// Displays a `TagRegistry` variant.
#[must_use]
fn tag_registry_variant_panel<'a>(
    app: &'a App,
    tag_registry: &TagRegistry,
    variant: ConflictChoice,
)  -> Element<'a, Signal> {
    let label = match variant {
        ConflictChoice::Client => "Client Tag Registry",
        ConflictChoice::Server => "Server Tag Registry",
    };
    let color = if let Some(builder) = app.get_app_state().merge_resolution_builder() {
        if builder.get_tag_registry_selection() == variant { MaterialColor::success() }
        else { MaterialColor::danger() }
    }
    else { MaterialColor::Unavailable };
        
    let mut tag_list_1 = Vec::new();
    let mut tag_list_2 = Vec::new();
    let mut tag_list_3 = Vec::new();
    for (i, existing_tag) in tag_registry.get_all_tags().into_iter().enumerate() {
        if i % 3 == 0 { tag_list_1.push(existing_tag); }
        else if i % 3 == 1 { tag_list_2.push(existing_tag); }
        else { tag_list_3.push(existing_tag); }
    }

    Panel::new()
        .material(Material::Plastic)
        .color(color)
        .depth(Depth::Proud)
        .width(Width::SmallCard)
        .internal_padding(Padding::Small)
        .content(
            column![
                row![
                    Text::new(label)
                        .size(TextSize::SmallHeading)
                        .build(app),
                    Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
                    select_tag_registry_variant_button(app, variant),
                ]
                .spacing(Spacing::Small.size())
                .align_y(Center),

                Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
                PanelScroll::new()
                    .panel_material(Material::Plastic)
                    .panel_color(MaterialColor::CardHollow)
                    .panel_depth(Depth::Recessed)
                    .panel_width(Width::Fill)
                    .panel_height(Height::Fill)
                    .orientation(Orientation::Horizontal)
                    .leading_trailing_space(Spacing::Small)
                    .cross_leading_trailing_space(Spacing::Small)
                    .content_spacing(Spacing::Micro)
                    .content(tag_registry.get_all_tags().into_iter().map(|tag| { tag_panel(app, &tag) }).collect())
                    .hide_scrollbar(true)
                    .count(3)
                    .build(app),
            ]
            .spacing(Spacing::Small.size())
            .into()
        )
        .build(app)
}

/// A button that allows the user to select a variant of the `TagRegistry`.
#[must_use]
fn select_tag_registry_variant_button<'a>(
    app: &'a App,
    variant: ConflictChoice,
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::CardContent)
        .depth(Depth::Proud)
        .shape(ButtonShape::Bloated)
        .signal(Signal::MergeConflictSignal(MergeConflictSignal::SelectTagRegistryVariant(variant)))
        .content(icon("hand-pointer").into())
        .build(app)
}

/// Displays the conflict choice for the `CurrencyExchange`.
#[must_use]
fn currency_exchange_group<'a>(
    app: &'a App,
    client_currency_exchange: &'a CurrencyExchange,
    server_currency_exchange: &'a CurrencyExchange,
)  -> Element<'a, Signal> {
    row![
        currency_exchange_variant_panel(app, client_currency_exchange, ConflictChoice::Client),
        currency_exchange_variant_panel(app, server_currency_exchange, ConflictChoice::Server),
    ]
    .into()
}

/// Displays a `CurrencyExchange` variant.
#[must_use]
fn currency_exchange_variant_panel<'a>(
    app: &'a App,
    currency_exchange: &'a CurrencyExchange,
    variant: ConflictChoice,
)  -> Element<'a, Signal> {
    let label = match variant {
        ConflictChoice::Client => "Client Currency Exchange",
        ConflictChoice::Server => "Server Currency Exchange",
    };
    let color = if let Some(builder) = app.get_app_state().merge_resolution_builder() {
        if builder.get_currency_exchange_selection() == variant { MaterialColor::success() }
        else { MaterialColor::danger() }
    }
    else { MaterialColor::Unavailable };

    Panel::new()
        .material(Material::Plastic)
        .color(color)
        .depth(Depth::Proud)
        .width(Width::SmallCard)
        .internal_padding(Padding::Small)
        .content(
            column![
                row![
                    Text::new(label)
                        .size(TextSize::SmallHeading)
                        .build(app),
                    Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
                    select_currency_exchange_variant_button(app, variant),
                ]
                .spacing(Spacing::Small.size())
                .align_y(Center),

                Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
                PanelScroll::new()
                    .panel_material(Material::Plastic)
                    .panel_color(MaterialColor::CardHollow)
                    .panel_depth(Depth::Recessed)
                    .panel_width(Width::Fill)
                    .panel_height(Height::Fill)
                    .leading_trailing_space(Spacing::Small)
                    .cross_leading_trailing_space(Spacing::Small)
                    .content_spacing(Spacing::Micro)
                    .content(currency_exchange.get_rates().iter().map(|r| { conflict_exchange_rate_slip(app, r) }).collect())
                    .hide_scrollbar(true)
                    .build(app),
            ]
            .spacing(Spacing::Small.size())
            .into()
        )
        .build(app)
}

/// Holds an individual `ExchangeRate` and allows it to be edited.
#[must_use]
fn conflict_exchange_rate_slip<'a>(
    app: &'a App,
    rate: &'a ExchangeRate,
) -> Element<'a, Signal> {
    row![
        exchange_rate_status_panel(app, rate),
        
        Spacer::new(Orientation::Horizontal, Spacing::Large).build(app),
        Text::new(&format!("1 {} → {} {}", rate.get_from(), rate.get_rate(), rate.get_to()))
            .size(TextSize::Interactable)
            .build(app),
        
        Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
    ]
    .align_y(Center)
    .spacing(0)
    .into()
}

/// A button that allows the user to select a variant of the `CurrencyExchange`.
#[must_use]
fn select_currency_exchange_variant_button<'a>(
    app: &'a App,
    variant: ConflictChoice,
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::CardContent)
        .depth(Depth::Proud)
        .shape(ButtonShape::Bloated)
        .signal(Signal::MergeConflictSignal(MergeConflictSignal::SelectCurrencyExchangeVariant(variant)))
        .content(icon("hand-pointer").into())
        .build(app)
}

/// Displays a full `QuantumTransaction`.
#[must_use]
fn quantum_transaction_group<'a>(
    app: &'a App,
    quantum_transaction: &QuantumTransaction,
)  -> Element<'a, Signal> {
    let elements: Vec<Element<'a, Signal>> = (0..quantum_transaction.list().len())
        .into_iter()
        .map(|i| quantum_varient_panel(app, quantum_transaction, i))
        .collect();

    container(
        scrollable(row(elements).spacing(Spacing::Micro.size()))
            .direction(Direction::Horizontal(Scrollbar::hidden()))
    )
    .center_x(Fill)
    .into()
}

/// A panel that displays an variant of a `QuantumTransaction`.
#[must_use]
fn quantum_varient_panel<'a>(
    app: &'a App,
    quantum_transaction: &QuantumTransaction,
    index: usize,
) -> Element<'a, Signal> {
    let transaction = &quantum_transaction.list()[index];
    let value_string = transaction.value.to_string();
    let symbol_string = transaction.value.currency().to_string();
    let time_string = CurrencyExchange::as_time_price_string(transaction.get_time_price(&app.get_bank().currency_exchange));
    let color = if quantum_transaction.is_kept() {
        if quantum_transaction.selection() == index { MaterialColor::success() }
        else { MaterialColor::Card }
    }
    else { MaterialColor::Unavailable };

    Panel::new()
        .material(Material::Plastic)
        .color(color)
        .depth(Depth::Proud)
        .width(Width::SmallCard)
        .internal_padding(Padding::None)
        .content(
            column![
                Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
    
                // value, currency, date, and edit button
                row![
                    Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
    
                    // value stack
                    column![
                        row![
                            Text::new(&value_string)
                                .size(TextSize::SmallHeading)
                                .build(app),
                            Spacer::new(Orientation::Horizontal, Spacing::Micro).build(app),
                            Text::new(&symbol_string)
                                .size(TextSize::Body)
                                .color(MaterialColor::WeakText)
                                .build(app),
                        ]
                        .spacing(0)
                        .align_y(Center),
                        
                        Spacer::new(Orientation::Vertical, Spacing::Micro).build(app),
                        Text::new(&time_string)
                            .size(TextSize::Body)
                            .color(MaterialColor::WeakText)
                            .build(app),
                    ]
                    .spacing(0),
    
                    // date and edit button
                    Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                    Text::new(&value_string)
                        .size(TextSize::Interactable)
                        .color(MaterialColor::MediumText)
                        .build(app),
                    Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
                    select_quantum_transaction_variant_button(app, quantum_transaction, index),
    
                    Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                ]
                .spacing(0),
    
                // description
                Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
                row![
                    Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
    
                    Text::new(&transaction.description)
                        .size(TextSize::Interactable)
                        .build(app),
                    Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
    
                    Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                ]
                .spacing(0)
                .align_y(Center),
    
                // tags
                Spacer::new(Orientation::Vertical, Spacing::Small).build(app),
                Scroll::new()
                    .orientation(Orientation::Horizontal)
                    .leading_trailing_space(Spacing::Small)
                    .content_spacing(Spacing::Nano)
                    .hide_scrollbar(true)
                    .content(transaction.tags.iter().filter(|t| **t != Transaction::ignore_tag()).map(|tag| tag_panel(app, tag)).collect())
                    .build(app),
    
                Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
            ]
            .spacing(0)
            .into()
        )
        .build(app)
}

/// A button that allows the user to select a variant of a `QuantumTransaction`.
#[must_use]
fn select_quantum_transaction_variant_button<'a>(
    app: &'a App,
    quantum_transaction: &QuantumTransaction,
    index: usize,
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::CardContent)
        .depth(Depth::Proud)
        .shape(ButtonShape::Bloated)
        .signal(Signal::MergeConflictSignal(MergeConflictSignal::SelectQuantumTransactionVariant(quantum_transaction.id(), index)))
        .content(icon("hand-pointer").into())
        .build(app)
}

/// A button that builds a finished `MergeResolution`.
#[must_use]
pub fn build_resolution_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::CardContent)
        .depth(Depth::Proud)
        .shape(ButtonShape::Bloated)
        .signal(Signal::MergeConflictSignal(MergeConflictSignal::Build))
        .content(icon("hand-pointer").into())
        .build(app)
}