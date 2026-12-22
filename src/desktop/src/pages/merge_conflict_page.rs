use iced::Length::FillPortion;
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, image, mouse_area, responsive, scrollable, stack};
use iced::widget::column;
use iced::widget::row;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced_font_awesome::fa_icon_solid as icon;
use materialui::components::Widths::Shrink;
use nexus::standard::version_control::{ConflictChoice, MergeResolutionBuilder, QuantumTransaction, TransactionComparisonResult};
use crate::application::app::{App, Pages};
use crate::application::signal::{MergeConflictSignal, Signal, TransactionsPageSignal};
use crate::pages::settings_page::{exchange_rate_status_panel};
use crate::pages::transactions_page::tag_panel;
use crate::ui::filter::{advance_filter_month_panel, advance_filter_year_panel, filter_mode_toggle_button, filter_tags, recede_filter_month_panel, recede_filter_year_panel, search_bar, search_terms, toggle_filter_month_panel, toggle_filter_year_panel};
use crate::pages::warnings_page::warning_flag_button;
use materialui::components::{ButtonShapes, Heights, Orientations, PaddingSizes, PanelSize, Spacing, TextSizes, Widths, header, navigation_panel, pad, panel, panel_button, spacer, ui_string};
use materialui::materials::{Depths, MaterialColors, MaterialStyle, Materials};
use nexus::standard::bank::{CurrencyExchange, ExchangeRate, Filters, TagRegistry};
use nexus::standard::parse::CashFlow;
use crate::ui::ring_parse::RingParse;
use nexus::standard::transaction::{Tag, TagStyles, Transaction};
use schrod::Schrod::{Fail, Pass};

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
            container(ui_string(app, "Failed to load merge conflict resolution builder!", TextSizes::LargeHeading, MaterialColors::StrongText))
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
    let mut elements: Vec<Element<'a, Signal>> = builder.list()
        .into_iter()
        .map(|quantum_transaction| { quantum_transaction_group(app, quantum_transaction) })
        .collect();
    
    elements.insert(0, spacer(Orientations::Vertical, Spacing::HeaderSpace));
    elements.insert(1, tag_registry_group(app, builder.get_tag_registry(ConflictChoice::Client), builder.get_tag_registry(ConflictChoice::Server)));
    elements.insert(2, spacer(Orientations::Vertical, Spacing::Micro));
    elements.insert(3, currency_exchange_group(app, builder.get_currency_exchange(ConflictChoice::Client), builder.get_currency_exchange(ConflictChoice::Server)));
    elements.insert(4, spacer(Orientations::Vertical, Spacing::Small));
    
    scrollable(
        column(elements).spacing(Spacing::Micro.size())//.align_x(Center)
    )
    .direction(Direction::Vertical(Scrollbar::hidden()))
    .width(Widths::SmallCard.size() * 2.0 + Spacing::Small.size() * 3.0)
    .height(Fill)
    .into()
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
    let mut tag_list_1 = Vec::new();
    let mut tag_list_2 = Vec::new();
    let mut tag_list_3 = Vec::new();
    for (i, existing_tag) in tag_registry.get_all_tags().into_iter().enumerate() {
        if i % 3 == 0 { tag_list_1.push(existing_tag); }
        else if i % 3 == 1 { tag_list_2.push(existing_tag); }
        else { tag_list_3.push(existing_tag); }
    }
    
    panel(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: if let Some(builder) = app.get_app_state().merge_resolution_builder() {
                if builder.get_tag_registry_selection() == variant { MaterialColors::success() }
                else { MaterialColors::danger() }
            }
            else { MaterialColors::Unavailable },
            depth: Depths::Proud,
        },
        PanelSize { width: Widths::SmallCard, height: Heights::Shrink },
        PaddingSizes::Small, {
            column![
                row![
                    ui_string(app, label, TextSizes::SmallHeading, MaterialColors::StrongText),
                    spacer(Orientations::Horizontal, Spacing::Fill),
                    select_tag_registry_variant_button(app, variant),
                ]
                .spacing(Spacing::Small.size())
                .align_y(Center),

                
                panel(
                    app,
                    MaterialStyle {
                        material: Materials::Plastic,
                        color: MaterialColors::CardHollow,
                        depth: Depths::Recessed,
                    },
                    PanelSize { width: Widths::Fill, height: Heights::Fill },
                    PaddingSizes::None, {
                        scrollable(
                            row![
                                spacer(Orientations::Horizontal, Spacing::Medium),
                                
                                column![
                                    spacer(Orientations::Vertical, Spacing::Small),
                                    
                                    row(tag_list_1.into_iter().map(|tag| { tag_panel(app, &tag) }))
                                    .spacing(Spacing::Micro.size()),
                    
                                    row(tag_list_2.into_iter().map(|tag| { tag_panel(app, &tag) }))
                                    .spacing(Spacing::Micro.size()),
                                    
                                    row(tag_list_3.into_iter().map(|tag| { tag_panel(app, &tag) }))
                                    .spacing(Spacing::Micro.size()),
                                    
                                    spacer(Orientations::Vertical, Spacing::Small),
                                ]
                                .spacing(Spacing::Small.size()),
                                
                                spacer(Orientations::Horizontal, Spacing::Medium),
                            ]
                            .spacing(Spacing::None.size())
                        )
                        .direction(Direction::Horizontal(Scrollbar::hidden()))
                        .width(Fill)
                        .into()
                    }
                )
            ]
            .spacing(Spacing::Small.size())
            .into()
        }
    )
}

/// A button that allows the user to select a variant of the `TagRegistry`.
#[must_use]
fn select_tag_registry_variant_button<'a>(
    app: &'a App,
    variant: ConflictChoice,
) -> Element<'a, Signal> {
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::CardContent,
            depth: Depths::Proud,
        },
        ButtonShapes::Bloated,
        icon("hand-pointer"),
        Signal::MergeConflictSignal(MergeConflictSignal::SelectTagRegistryVariant(variant)),
        true,
    )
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
    
    panel(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: if let Some(builder) = app.get_app_state().merge_resolution_builder() {
                if builder.get_currency_exchange_selection() == variant { MaterialColors::success() }
                else { MaterialColors::danger() }
            }
            else { MaterialColors::Unavailable },
            depth: Depths::Proud,
        },
        PanelSize { width: Widths::SmallCard, height: Heights::Shrink },
        PaddingSizes::Small, {
            column![
                row![
                    ui_string(app, label, TextSizes::SmallHeading, MaterialColors::StrongText),
                    spacer(Orientations::Horizontal, Spacing::Fill),
                    select_currency_exchange_variant_button(app, variant),
                ]
                .spacing(Spacing::Small.size())
                .align_y(Center),
                
                
                spacer(Orientations::Vertical, Spacing::Medium),
                panel(
                    app,
                    MaterialStyle {
                        material: Materials::Plastic,
                        color: MaterialColors::CardHollow,
                        depth: Depths::Recessed,
                    },
                    PanelSize { width: Widths::Fill, height: Heights::Fill },
                    PaddingSizes::None, {
                        row![
                            spacer(Orientations::Horizontal, Spacing::Medium),
                            
                            scrollable({
                                let mut exchange_rate_slips: Vec<_> = currency_exchange.get_rates().iter().map(|r| { conflict_exchange_rate_slip(app, r) }).collect();
                                exchange_rate_slips.insert(0, spacer(Orientations::Vertical, Spacing::Small));
                                exchange_rate_slips.push(spacer(Orientations::Vertical, Spacing::Small));
                                
                                column(exchange_rate_slips)
                                    .width(Fill)
                                    .spacing(Spacing::Micro.size())
                            })
                            .direction(Direction::Vertical(Scrollbar::hidden())),
                            //.spacing(Spacing::Medium.size()),
                            
                            spacer(Orientations::Horizontal, Spacing::Medium),
                        ]
                        .into()
                    }
                )
            ]
            .spacing(Spacing::Small.size())
            .into()
        }
    )
}

/// Holds an individual `ExchangeRate` and allows it to be edited.
#[must_use]
fn conflict_exchange_rate_slip<'a>(
    app: &'a App,
    rate: &'a ExchangeRate,
) -> Element<'a, Signal> {
    row![
        exchange_rate_status_panel(app, rate),
        spacer(Orientations::Horizontal, Spacing::Large),
        ui_string(app, format!("1 {} → {} {}", rate.get_from(), rate.get_rate(), rate.get_to()), TextSizes::Interactable, MaterialColors::StrongText),
        spacer(Orientations::Horizontal, Spacing::Fill),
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
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::CardContent,
            depth: Depths::Proud,
        },
        ButtonShapes::Bloated,
        icon("hand-pointer"),
        Signal::MergeConflictSignal(MergeConflictSignal::SelectCurrencyExchangeVariant(variant)),
        true,
    )
}

/// Displays a full `QuantumTransaction`.
#[must_use]
fn quantum_transaction_group<'a>(
    app: &'a App,
    quantum_transaction: &QuantumTransaction,
)  -> Element<'a, Signal> {
    let mut elements: Vec<Element<'a, Signal>> = quantum_transaction.list()
        .into_iter()
        .enumerate()
        .map(|(i, transaction)| { quantum_varient_panel(app, quantum_transaction, i) })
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
    
    panel(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: if quantum_transaction.is_kept() {
                if quantum_transaction.selection() == index { MaterialColors::success() }
                else { MaterialColors::Card }
            }
            else { MaterialColors::Unavailable },
            depth: Depths::Proud,
        },
        PanelSize { width: Widths::SmallCard, height: Heights::Shrink },
        PaddingSizes::None, {
        column![
            spacer(Orientations::Vertical, Spacing::Medium),

            // value, currency, date, and edit button
            row![
                spacer(Orientations::Horizontal, Spacing::Medium),

                // value stack
                column![
                    row![
                        ui_string(app, value_string, TextSizes::SmallHeading, MaterialColors::StrongText),
                        spacer(Orientations::Horizontal, Spacing::Micro),
                        ui_string(app, symbol_string, TextSizes::Body, MaterialColors::WeakText),
                    ]
                    .spacing(0)
                    .align_y(Center),
                    
                    spacer(Orientations::Vertical, Spacing::Micro),
                    ui_string(app, time_string, TextSizes::Body, MaterialColors::WeakText),
                ]
                .spacing(0),

                // date and edit button
                spacer(Orientations::Horizontal, Spacing::Medium),
                ui_string(app, transaction.date.display(), TextSizes::Interactable, MaterialColors::MediumText),
                spacer(Orientations::Horizontal, Spacing::Fill),
                select_quantum_transaction_variant_button(app, quantum_transaction, index),

                spacer(Orientations::Horizontal, Spacing::Medium),
            ]
            .spacing(0),

            // description
            spacer(Orientations::Vertical, Spacing::Medium),
            row![
                spacer(Orientations::Horizontal, Spacing::Medium),

                ui_string(app, &transaction.description, TextSizes::Interactable, MaterialColors::StrongText),
                spacer(Orientations::Horizontal, Spacing::Fill),

                spacer(Orientations::Horizontal, Spacing::Medium),
            ]
            .spacing(0)
            .align_y(Center),

            // tags
            spacer(Orientations::Vertical, Spacing::Small),
            scrollable(
                row({
                    let mut tags: Vec<_> = transaction.tags.iter().filter(|t| **t != Transaction::ignore_tag()).map(|tag| {
                        tag_panel(app, tag)
                    }).collect();
                    tags.insert(0, spacer(Orientations::Horizontal, Spacing::Small));
                    tags.push(spacer(Orientations::Horizontal, Spacing::Small));
                    tags
                })
                .spacing(PaddingSizes::Nano.size()),
            )
            .direction(Direction::Horizontal(Scrollbar::hidden())),

            spacer(Orientations::Vertical, Spacing::Medium),
        ]
        .spacing(0)
        .into()
    })
}

/// A button that allows the user to select a variant of a `QuantumTransaction`.
#[must_use]
fn select_quantum_transaction_variant_button<'a>(
    app: &'a App,
    quantum_transaction: &QuantumTransaction,
    index: usize,
) -> Element<'a, Signal> {
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::CardContent,
            depth: Depths::Proud,
        },
        ButtonShapes::Bloated,
        icon("hand-pointer"),
        Signal::MergeConflictSignal(MergeConflictSignal::SelectQuantumTransactionVariant(quantum_transaction.id(), index)),
        true,
    )
}

/// A button that builds a finished `MergeResolution`.
#[must_use]
pub fn build_resolution_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::success(),
            depth: Depths::Proud,
        },
        ButtonShapes::Wide,
        icon("rocket"),
        Signal::MergeConflictSignal(MergeConflictSignal::Build),
        true,
    )
}