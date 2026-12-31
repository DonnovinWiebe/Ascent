use beachstone_core::materials::coloring::MaterialColor;
use beachstone_core::materials::material::{Depth, Material};
use beachstone_iced::components::options::{ButtonShape, Orientation};
use beachstone_iced::components::sizing::{Padding, Spacing, TextSize, Width};
use beachstone_iced::widgets::compound::{BasicPageHeader};
use beachstone_iced::widgets::standard::{Button, Panel, Spacer, Text, Widget};
use iced::Length::FillPortion;
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, image, mouse_area, responsive, scrollable, stack};
use iced::widget::column;
use iced::widget::row;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced_font_awesome::fa_icon_solid as icon;
use crate::application::app::{App, Pages};
use crate::application::signal::{Signal, TransactionsPageSignal};
use crate::ui::filter::{advance_filter_month_panel, advance_filter_year_panel, filter_mode_toggle_button, filter_tags, recede_filter_month_panel, recede_filter_year_panel, search_bar, search_terms, toggle_filter_month_panel, toggle_filter_year_panel};
use materialui::components::{ButtonShapes, Heights, Orientations, PaddingSizes, PanelSize, Spacing, TextSizes, Widths, navigation_panel, pad, panel, panel_button, spacer, ui_string};
use materialui::materials::{Depths, MaterialColors, MaterialStyle, Materials};
use nexus::standard::bank::{CurrencyExchange, Filters};
use nexus::standard::parse::CashFlow;
use crate::ui::ring_parse::RingParse;
use nexus::standard::transaction::{Tag, TagStyles, Transaction};
use schrod::Schrod::{Fail, Pass};

/// The page used to display `Transaction`s.
#[must_use]
pub fn transactions_page<'a>(
    app: &'a App
) -> Stack<'a, Signal> {
    let bank = &app.get_bank();
    let filtered_ids = bank.get_filtered_ids(Filters::Primary);
    let transactions: Vec<&Transaction> = filtered_ids.iter()
        .filter(|id| { bank.get(**id).is_pass() })
        .map(|id| { bank.get(*id).wont_fail("These ids are guaranteed to have transactions attached.", "transactions_page::transactions_page()")})
        .collect();
    
    stack![
        row![
            navigation_panel(app, Pages::page_pointers(app)),
            stack![
                container(transaction_list(app, &transactions)).center_x(Fill),
                management_panel_overlay(app),
            ].width(FillPortion(3)),
            parse_panel(app)
        ],
        if app.get_ring_chart_state().hovered_segment().is_some() { segment_popup(app) } else { spacer(Orientations::Horizontal, Spacing::Small) },
    ]
}



// components
/// A displayed list of `Transaction`s.
#[must_use]
fn transaction_list<'a>(
    app: &'a App,
    transactions: &[&Transaction],
    //value_display_format: ValueDisplayFormats,
)  -> Element<'a, Signal> {
    let mut first_half = Vec::new();
    let mut second_half = Vec::new();
    for (i, existing_transaction) in transactions.iter().enumerate() {
        if i % 2 == 0 { first_half.push(existing_transaction); }
        else { second_half.push(existing_transaction); }
    }
    scrollable(
        column![
            spacer(Orientations::Vertical, Spacing::HeaderSpace),

            row![
                column(first_half.into_iter().map(|transaction| { transaction_panel(app, transaction) }))
                .spacing(Spacing::Micro.size()),

                column(second_half.into_iter().map(|transaction| { transaction_panel(app, transaction) }))
                .spacing(Spacing::Micro.size()),
            ]
            .spacing(Spacing::Small.size()),
            
            spacer(Orientations::Vertical, Spacing::ManagementPanelSpace),
        ]
        .spacing(Spacing::None.size())
    )
    .direction(Direction::Vertical(Scrollbar::hidden()))
    .width(Widths::SmallCard.size() * 2.0 + Spacing::Small.size() * 3.0)
    .height(Fill)
    .into()
}

/// A panel that displays an individual `Transaction`.
#[must_use]
fn transaction_panel<'a>(
    app: &'a App,
    transaction: &Transaction,
) -> Element<'a, Signal> {
    let value_string = transaction.value.to_string();
    let symbol_string = transaction.value.currency().to_string();
    let time_string = CurrencyExchange::as_time_price_string(transaction.get_time_price(&app.get_bank().currency_exchange));
    
    panel(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: if transaction.is_ignored() { MaterialColors::CardHollowContent } else { MaterialColors::Card },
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
                edit_transaction_button(app, transaction),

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

/// A button that allows the user to edit a `Transaction`.
#[must_use]
fn edit_transaction_button<'a>(
    app: &'a App,
    transaction: &Transaction,
) -> Element<'a, Signal> {
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::CardContent,
            depth: Depths::Proud,
        },
        ButtonShapes::Bloated,
        icon("pencil"),
        Signal::TransactionsPageSignal(TransactionsPageSignal::StartEditingTransaction(transaction.get_id())),
        true,
    )
}

/// A panel that displays a `Tag`.
#[must_use]
pub fn tag_panel<'a>(
    app: &'a App,
    tag: &Tag,
) -> Element<'a, Signal> {
    panel(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: app.get_bank().tag_registry.get(tag),
            depth: Depths::Proud,
        },
        PanelSize { width: Widths::Shrink, height: Heights::Shrink },
        PaddingSizes::Small, {
            ui_string(app, tag.display(TagStyles::Lowercase), TextSizes::Interactable, MaterialColors::StrongText)
        }
    )
}

/// Holds and aligns the management panel.
#[must_use]
fn management_panel_overlay<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    container(
        column![
            spacer(Orientations::Vertical, Spacing::Fill),
            management_panel(app),
        ]
        .spacing(Spacing::None.size())
    )
    .center_x(Fill)
    .into()
}

/// A panel that manages the `Transaction` `Filter`s and search terms for the main transactions page.
#[must_use]
fn management_panel<'a>(
    app: &'a App
) -> Element<'a, Signal> {
    pad(PaddingSizes::Small,
        panel(
            app,
            MaterialStyle {
                material: Materials::Acrylic,
                color: MaterialColors::Card,
                depth: Depths::Proud,
            },
            PanelSize { width: Widths::GinormousCard, height: Heights::ManagementPanel },
            PaddingSizes::Small, {
                row![
                    spacer(Orientations::Vertical, Spacing::Fill),
                    
                    // general controls
                    column![
                        add_transaction_button(app),
                        filter_mode_toggle_button(app, Filters::Primary),
                    ]
                    .align_x(Center),
                    
                    // date
                    column![
                        ui_string(app, "Date", TextSizes::Body, MaterialColors::WeakText),
                        // month
                        row![
                            recede_filter_month_panel(app, Filters::Primary),
                            toggle_filter_month_panel(app, Filters::Primary),
                            advance_filter_month_panel(app, Filters::Primary),
                        ],
                        // year
                        row![
                            recede_filter_year_panel(app, Filters::Primary),
                            toggle_filter_year_panel(app, Filters::Primary),
                            advance_filter_year_panel(app, Filters::Primary),
                        ],
                    ]
                    .align_x(Center),
                    
                    // tags
                    column![
                        ui_string(app, "Tags", TextSizes::Body, MaterialColors::WeakText),
                        filter_tags(app, Filters::Primary),
                    ]
                    .align_x(Center),
                    
                    // search terms
                    column![
                        ui_string(app, "Search Terms", TextSizes::Body, MaterialColors::WeakText),
                        search_terms(app, Filters::Primary),
                        search_bar(app, Filters::Primary),
                    ]
                    .align_x(Center),
                    
                    spacer(Orientations::Vertical, Spacing::Fill),
                ]
                .align_y(Center)
                .spacing(Spacing::Small.size())
                .into()
            }
        )
    )
}

/// Allows a user to start ading a `Transaction`.
#[must_use]
fn add_transaction_button<'a>(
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
        icon("plus"),
        Signal::TransactionsPageSignal(TransactionsPageSignal::StartAddingTransaction),
        true,
    )
}

/// A panel that visualizes information about the `Transaction`s on the screen.
#[must_use]
fn parse_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    pad(PaddingSizes::Small,
        column![
            spacer(Orientations::Vertical, Spacing::HeaderSpace),
            
            panel(
                app,
                MaterialStyle {
                    material: Materials::Plastic,
                    color: MaterialColors::Card,
                    depth: Depths::Proud,
                },
                PanelSize { width: Widths::SmallCard, height: Heights::Fill },
                PaddingSizes::None, {
                    scrollable(
                        column![
                            spacer(Orientations::Vertical, Spacing::Small),
                            
                            // cash flow
                            spacer(Orientations::Vertical, Spacing::Small),
                            row![
                                spacer(Orientations::Horizontal, Spacing::Small),
                                cash_flow_panel(app),
                                spacer(Orientations::Horizontal, Spacing::Small),
                            ]
                            .spacing(Spacing::None.size()),
                            
                            // ring charts
                            ring_charts(app),
                            
                            spacer(Orientations::Vertical, Spacing::Small),
                        ]
                        .align_x(Center)
                        .spacing(Spacing::None.size())
                    )
                    .direction(Direction::Vertical(Scrollbar::hidden()))
                    .into()
                }
            )
        ]
        .spacing(0)
        .into()
    )
}

/// A panel that displays the `CashFlow` for the primary `Filter` in the `Bank`.
#[must_use]
fn cash_flow_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    let cash_flow_result = CashFlow::new(app.get_bank(), &app.get_bank().primary_filter.get_filtered_ids());
    
    match cash_flow_result {
        Pass(cash_flow) => {
            panel(
                app,
                MaterialStyle {
                    material: Materials::Acrylic,
                    color: MaterialColors::CardContent,
                    depth: Depths::Proud,
                },
                PanelSize { width: Widths::Fill, height: Heights::Shrink },
                PaddingSizes::Medium, {
                    let ui_strings: Vec<_> = cash_flow.display(app.get_bank().currency_exchange.get_flow_type()).into_iter().map(|f| ui_string(app, f, TextSizes::SmallHeading, MaterialColors::StrongText)).collect();
                    
                    column(ui_strings)
                        .align_x(Center)
                        .spacing(Spacing::Small.size())
                        .into()
                }
            )
        }
        
        Fail(_) => {
            panel(
                app,
                MaterialStyle {
                    material: Materials::Acrylic,
                    color: MaterialColors::Card,
                    depth: Depths::Proud,
                },
                PanelSize { width: Widths::Fill, height: Heights::Shrink },
                PaddingSizes::Medium, {
                    ui_string(app, "Failed to create Cash Flow.".to_string(), TextSizes::SmallHeading, MaterialColors::StrongText)
                }
            )
        }
    }
}

/// A visual representation of how much earning and spending there is associated with each `Tag`.
#[must_use]
fn ring_charts<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    if app.get_ring_chart_state().is_ready() {
        column![
            ui_string(app, "Earning", TextSizes::SmallHeading, MaterialColors::StrongText),
            spacer(Orientations::Vertical, Spacing::Micro),
            match &app.get_ring_chart_state().earning_result() {
                Pass(earning_ring_parse) => {
                    responsive(|layout_size| {
                        mouse_area(image(earning_ring_parse.get_current_handle()))
                            .on_move(move |point| Signal::TransactionsPageSignal(TransactionsPageSignal::MouseMovedInEarningRingChart(point, layout_size)))
                            .on_exit(Signal::TransactionsPageSignal(TransactionsPageSignal::MouseExitedEarningRingChart))
                            .into()
                    })
                    .width(RingParse::max_size())
                    .height(RingParse::max_size())
                    .into()
                },
                Fail(_) => ui_string(app, "Could not create earning ring chart.", TextSizes::SmallHeading, MaterialColors::StrongText),
            },
            
            spacer(Orientations::Vertical, Spacing::Medium),
            ui_string(app, "Spending", TextSizes::SmallHeading, MaterialColors::StrongText),
            spacer(Orientations::Vertical, Spacing::Micro),
            match &app.get_ring_chart_state().spending_result() {
                Pass(spending_ring_parse) => {
                    responsive(|layout_size| {
                        mouse_area(image(spending_ring_parse.get_current_handle()))
                            .on_move(move |point| Signal::TransactionsPageSignal(TransactionsPageSignal::MouseMovedInSpendingRingChart(point, layout_size)))
                            .on_exit(Signal::TransactionsPageSignal(TransactionsPageSignal::MouseExitedSpendingRingChart))
                            .into()
                    })
                    .width(RingParse::max_size())
                    .height(RingParse::max_size())
                    .into()
                },
                Fail(_) => ui_string(app, "Could not create spending ring chart.", TextSizes::SmallHeading, MaterialColors::StrongText),
            },
        ]
        //.height(Length::Fill)
        .spacing(Spacing::None.size())
        .padding(PaddingSizes::Small.size())
        .into()
    }
    else {
        ui_string(app, "Loading ring charts...", TextSizes::SmallHeading, MaterialColors::WeakText)
    }
}

/// A popup for displaying the `Tag` and percentage when a `RingChart` `Segment` is hovered over.
#[must_use]
fn segment_popup<'a>(
    app: &'a App
) -> Element<'a, Signal> {
    container(
        panel(
            app,
            MaterialStyle {
                material: Materials::Acrylic,
                color: {
                    match &app.get_ring_chart_state().hovered_segment() {
                        Some(segment) => segment.get_color(),
                        None => MaterialColors::Card,
                    }
                },
                depth: Depths::Proud,
            },
            PanelSize { width: Widths::Shrink, height: Heights::Shrink },
            PaddingSizes::Ginormous, {
                match &app.get_ring_chart_state().hovered_segment() {
                    Some(segment) => {
                        column![
                            ui_string(app, segment.get_tag().get_label(), TextSizes::LargeHeading, MaterialColors::StrongText),
                            spacer(Orientations::Vertical, Spacing::Small),
                            ui_string(app, format!("{:.1}%", segment.get_percentage() * 100.0), TextSizes::SmallHeading, MaterialColors::StrongText),
                        ]
                        .width(Fill)
                        .spacing(Spacing::None.size())
                        .into()
                    }
                    None => {
                        ui_string(app, "No Segment hovered...", TextSizes::SmallHeading, MaterialColors::StrongText)
                    }
                }
            }
        )
    )
    .center_x(Fill)
    .center_y(Fill)
    .into()
}