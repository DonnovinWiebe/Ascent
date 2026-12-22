use iced_font_awesome::fa_icon_solid as icon;
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, scrollable, stack};
use iced::widget::column;
use iced::widget::row;
use iced::widget::scrollable::{Direction, Scrollbar};
use crate::application::app::{App, Pages};
use crate::application::signal::{GeneralSignal, SaveDataSignal, SettingsSignal, Signal};
use crate::ui::sync_ui::server_notification;
use materialui::components::{ButtonShapes, Heights, Orientations, PaddingSizes, PanelSize, Spacing, TextSizes, ThemeProvider, Widths, header, navigation_panel, panel, panel_button, panel_text_input, spacer, ui_string};
use materialui::materials::{MaterialThemes, Depths, MaterialColors, MaterialStyle, Materials};
use nexus::standard::bank::{CurrencyExchange, ExchangeRate, ExchangeRateStatus};
use nexus::standard::parse::FlowTypes;
use nexus::standard::transaction::Transaction;

/// The page used to display settings for the `App`.
#[must_use]
pub fn settings_page<'a>(
    app: &'a App
) -> Stack<'a, Signal> {
    stack![
        row![
            navigation_panel(app, Pages::page_pointers(app)),
            container(settings_list(app)).center_x(Fill),
        ],
    ]
}

/// The list of settings.
#[must_use]
fn settings_list<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    scrollable(
        column![
            spacer(Orientations::Vertical, Spacing::HeaderSpace),
            
            // appearance
            setting_heading(app, "Appearance".to_string()),
            theme_setting(app),
            
            // save data
            spacer(Orientations::Vertical, Spacing::Large),
            setting_heading(app, "Save Data".to_string()),
            backup_button(app),
            save_data_import_button(app),
            legacy_save_data_import_button(app),
            open_data_location_button(app),

            // currency exchange
            spacer(Orientations::Vertical, Spacing::Large),
            setting_heading(app, "Currency Exchange".to_string()),
            main_currency_overlay(app),
            time_price_overlay(app),
            flow_type_setting(app),
            exchange_rate_panel_overlay(app),
            
            // sync settings
            spacer(Orientations::Vertical, Spacing::Large),
            setting_heading(app, "Sync Settings".to_string()),
            open_sync_settings_button(app),

            // developer mode
            spacer(Orientations::Vertical, Spacing::Large),
            setting_heading(app, "Developer Mode".to_string()),
            toggle_developer_mode_button(app),

            // trailing space
            spacer(Orientations::Vertical, Spacing::Large),
        ]
        .spacing(Spacing::Medium.size())
    )
    .direction(Direction::Vertical(Scrollbar::hidden()))
    .width(Widths::LargeCard.size())
    .height(Fill)
    .into()
}

/// Provides a label to group related settings.
#[must_use]
pub fn setting_heading<'a>(
    app: &'a App,
    label: String,
) -> Element<'a, Signal> {
    row![
        ui_string(app, label, TextSizes::LargeHeading, MaterialColors::StrongText),
        spacer(Orientations::Horizontal, Spacing::Fill),
    ]
    .into()
}

/// The theme selection setting.
#[must_use]
fn theme_setting<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Theme", TextSizes::SmallHeading, MaterialColors::StrongText),
        // peach
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: if app.material_theme() == MaterialThemes::Peach {
                    MaterialColors::accent(MaterialThemes::Peach)
                }
                else { MaterialColors::Card },
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            ui_string(app, MaterialThemes::Peach.name(), TextSizes::Interactable, MaterialColors::StrongText),
            Signal::SettingsSignal(SettingsSignal::ChangeTheme(MaterialThemes::Peach)),
            true,
        ),
        
        // sunrise
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: if app.material_theme() == MaterialThemes::Sunrise {
                    MaterialColors::accent(MaterialThemes::Sunrise)
                }
                else { MaterialColors::Card },
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            ui_string(app, MaterialThemes::Sunrise.name(), TextSizes::Interactable, MaterialColors::StrongText),
            Signal::SettingsSignal(SettingsSignal::ChangeTheme(MaterialThemes::Sunrise)),
            true,
        ),

        // midnight
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: if app.material_theme() == MaterialThemes::Midnight {
                    MaterialColors::accent(MaterialThemes::Midnight)
                }
                else { MaterialColors::Card },
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            ui_string(app, MaterialThemes::Midnight.name(), TextSizes::Interactable, MaterialColors::StrongText),
            Signal::SettingsSignal(SettingsSignal::ChangeTheme(MaterialThemes::Midnight)),
            true,
        ),
        
        // dark forest
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: if app.material_theme() == MaterialThemes::DarkForest {
                    MaterialColors::accent(MaterialThemes::DarkForest)
                }
                else { MaterialColors::Card },
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            ui_string(app, MaterialThemes::DarkForest.name(), TextSizes::Interactable, MaterialColors::StrongText),
            Signal::SettingsSignal(SettingsSignal::ChangeTheme(MaterialThemes::DarkForest)),
            true,
        ),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}

/// The developer mode toggle button.
#[must_use]
fn toggle_developer_mode_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    let icon = if app.get_app_state().developer_mode() { icon("toggle-on") } else { icon("toggle-off") };
    let color = if app.get_app_state().developer_mode() { MaterialColors::accent(app.material_theme()) } else { MaterialColors::Card };
    
    row![
        ui_string(app, "Developer Mode", TextSizes::SmallHeading, MaterialColors::StrongText),
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color,
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            icon,
            Signal::SettingsSignal(SettingsSignal::ToggleDeveloperMode),
            true,
        ),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}

/// The save data backup button.
#[must_use]
fn backup_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Create Backup", TextSizes::SmallHeading, MaterialColors::StrongText),
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: MaterialColors::Card,
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            icon("floppy-disk"),
            Signal::SaveDataSignal(SaveDataSignal::Backup),
            true,
        ),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}

/// The save data import button.
#[must_use]
fn save_data_import_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Import Save Data", TextSizes::SmallHeading, MaterialColors::StrongText),
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: MaterialColors::Card,
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            icon("file-import"),
            Signal::SaveDataSignal(SaveDataSignal::OpenImportFilePicker),
            true,
        ),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}

/// The legacy save data import button.
#[must_use]
fn legacy_save_data_import_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Import Legacy Save Data", TextSizes::SmallHeading, MaterialColors::StrongText),
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: MaterialColors::Card,
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            icon("file-import"),
            Signal::SaveDataSignal(SaveDataSignal::OpenLegacyImportFilePicker),
            true,
        ),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}

/// A button that opens a system file explorer window at the `App`'s data directory.
#[must_use]
fn open_data_location_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Open Data Folder", TextSizes::SmallHeading, MaterialColors::StrongText),
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: MaterialColors::Card,
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            icon("folder-open"),
            Signal::SaveDataSignal(SaveDataSignal::OpenDataLocation),
            true,
        ),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}

/// Position the main `Currency` panel and input.
#[must_use]
fn main_currency_overlay<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        main_currency_panel(app),
        main_currency_input(app),
    ]
    .spacing(Spacing::Medium.size())
    .align_y(Center)
    .into()
}

/// Displays the current main `Currency`.
#[must_use]
fn main_currency_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Main Currency", TextSizes::SmallHeading, MaterialColors::StrongText),
        spacer(Orientations::Horizontal, Spacing::Medium),
        panel(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: MaterialColors::Card,
                depth: Depths::Proud,
            },
            PanelSize { width: Widths::Shrink, height: Heights::Shrink },
            PaddingSizes::Small, {
                let main_currency = app.get_bank().currency_exchange.get_main_currency();
                ui_string(app, format!("{} {}", main_currency.symbol, main_currency), TextSizes::Interactable, MaterialColors::StrongText)
            }
        )
    ]
    .align_y(Center)
    .spacing(0)
    .into()
}

/// Allows the input of a new main `Currency`.
#[must_use]
fn main_currency_input<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    let error = !app.get_settings_state().new_main_currency_string().trim().is_empty() && !Transaction::can_parse_to_currency(&app.get_settings_state().new_main_currency_string());
    
    panel_text_input(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: if error { MaterialColors::danger() } else { MaterialColors::Card },
            depth: Depths::Proud,
        },
        Widths::MicroField,
        "New Currency",
        &app.get_settings_state().new_main_currency_string(),
        move |str| Signal::SettingsSignal(SettingsSignal::UpdateNewMainCurrencyString(str)),
        Some(Signal::SettingsSignal(SettingsSignal::SetMainCurrency)),
        true,
    )
}

/// Position the main `Currency` panel and input.
#[must_use]
fn time_price_overlay<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        time_price_panel(app),
        time_price_input(app),
    ]
    .spacing(Spacing::Medium.size())
    .align_y(Center)
    .into()
}

/// Displays the current time price.
#[must_use]
fn time_price_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Time Price", TextSizes::SmallHeading, MaterialColors::StrongText),
        spacer(Orientations::Horizontal, Spacing::Medium),
        panel(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: MaterialColors::Card,
                depth: Depths::Proud,
            },
            PanelSize { width: Widths::Shrink, height: Heights::Shrink },
            PaddingSizes::Small, {
                let main_currency = app.get_bank().currency_exchange.get_main_currency();
                ui_string(app, format!("{}{} {}", main_currency.symbol, app.get_bank().currency_exchange.get_time_price(), main_currency), TextSizes::Interactable, MaterialColors::StrongText)
            }
        )
    ]
    .align_y(Center)
    .spacing(0)
    .into()
}

/// Allows the time price to be edited.
#[must_use]
fn time_price_input<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    let on_change = |new_rate_string: String| Signal::SettingsSignal(SettingsSignal::UpdateNewTimePriceString(new_rate_string));
    let on_submit_option = Some(Signal::SettingsSignal(SettingsSignal::SetTimePrice));
    let error = !app.get_settings_state().new_time_price_string().trim().is_empty() && !CurrencyExchange::is_time_price_string_valid(&app.get_settings_state().new_time_price_string());
    
    panel_text_input(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: if error { MaterialColors::danger() } else { MaterialColors::Card },
            depth: Depths::Proud,
        },
        Widths::MicroField,
        "New Time Price",
        &app.get_settings_state().new_time_price_string(),
        on_change,
        on_submit_option,
        true,
    )
}

/// Holds the flow type options.
#[must_use]
fn flow_type_setting<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Flow Type", TextSizes::SmallHeading, MaterialColors::StrongText),
        flow_typelet(app, FlowTypes::Collected),
        flow_typelet(app, FlowTypes::Unified),
        flow_typelet(app, FlowTypes::Time),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}

/// Selects a new flow type.
#[must_use]
fn flow_typelet<'a>(
    app: &'a App,
    flow_type: FlowTypes,
) -> Element<'a, Signal> {
    let color = if app.get_bank().currency_exchange.get_flow_type() == flow_type { MaterialColors::accent(app.material_theme()) } else { MaterialColors::Card };
    let label = match flow_type {
        FlowTypes::Collected => "Collected",
        FlowTypes::Unified => "Unified",
        FlowTypes::Time => "Time",
    };
    
    panel_button(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color,
            depth: Depths::Proud,
        },
        ButtonShapes::Minimal,
        label,
        Signal::SettingsSignal(SettingsSignal::SetFlowType(flow_type)),
        true,
    )
}

/// Positions the exchange rate panel.
#[must_use]
fn exchange_rate_panel_overlay<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        exchange_rate_panel(app),
        spacer(Orientations::Horizontal, Spacing::Fill),
    ]
    .spacing(0)
    .into()
}

/// Holds the `ExchangeRate`s from the `Bank`'s `CurrencyExchange` and allows them to be edited.
#[must_use]
fn exchange_rate_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    panel(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: MaterialColors::Card,
            depth: Depths::Proud,
        },
        PanelSize { width: Widths::MediumCard, height: Heights::MediumCard },
        PaddingSizes::Small, {
            column![
                ui_string(app, "Exchange Rates", TextSizes::Interactable, MaterialColors::StrongText),
                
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
                                let mut exchange_rate_slips: Vec<_> = app.get_bank().currency_exchange.get_rates().iter().map(|r| { exchange_rate_slip(app, r) }).collect();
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
            .spacing(0)
            .into()
        }
    )
}

/// Holds an individual `ExchangeRate` and allows it to be edited.
#[must_use]
fn exchange_rate_slip<'a>(
    app: &'a App,
    rate: &'a ExchangeRate,
) -> Element<'a, Signal> {
    row![
        exchange_rate_status_panel(app, rate),
        spacer(Orientations::Horizontal, Spacing::Large),
        ui_string(app, format!("1 {} → {} {}", rate.get_from(), rate.get_rate(), rate.get_to()), TextSizes::Interactable, MaterialColors::StrongText),
        spacer(Orientations::Horizontal, Spacing::Fill),
        new_rate_field(app, rate),
    ]
    .align_y(Center)
    .spacing(0)
    .into()
}

/// Displays the status of an `ExchangeRate`.
#[must_use]
pub fn exchange_rate_status_panel<'a>(
    app: &'a App,
    rate: &'a ExchangeRate,
) -> Element<'a, Signal> {
    match rate.get_status() {
        ExchangeRateStatus::Invalid => {
            panel(
                app,
                MaterialStyle {
                    material: Materials::Acrylic,
                    color: MaterialColors::danger(),
                    depth: Depths::Flat,
                },
                PanelSize { width: Widths::Shrink, height: Heights::Shrink },
                PaddingSizes::Small,
                icon("ban").into(),
            )
        }
        ExchangeRateStatus::Warning => {
            panel(
                app,
                MaterialStyle {
                    material: Materials::Acrylic,
                    color: MaterialColors::warning(),
                    depth: Depths::Flat,
                },
                PanelSize { width: Widths::Shrink, height: Heights::Shrink },
                PaddingSizes::Small,
                row![icon("triangle-exclamation"), ui_string(app, format!("{} days old", rate.get_age()), TextSizes::Interactable, MaterialColors::StrongText)].align_y(Center).spacing(0).into(),
            )
        }
        ExchangeRateStatus::Valid => {
            panel(
                app,
                MaterialStyle {
                    material: Materials::Acrylic,
                    color: MaterialColors::success(),
                    depth: Depths::Flat,
                },
                PanelSize { width: Widths::Shrink, height: Heights::Shrink },
                PaddingSizes::Small,
                icon("circle-check").into(),
            )
        }
    }
}

/// Allows an `ExchangeRate` to be edited.
#[must_use]
fn new_rate_field<'a>(
    app: &'a App,
    rate: &'a ExchangeRate,
) -> Element<'a, Signal> {
    let on_change = |new_rate_string: String| Signal::SettingsSignal(SettingsSignal::UpdateNewExchangeRateString(rate.get_from().to_string(), rate.get_to().to_string(), new_rate_string));
    let on_submit_option = Some(Signal::SettingsSignal(SettingsSignal::TrySetNewExchangeRate(
        rate.get_from().to_string(),
        rate.get_to().to_string(),
        rate.new_rate_string.clone(),
    )));
    let error = !rate.new_rate_string.trim().is_empty() && !rate.is_new_rate_string_valid();
    
    panel_text_input(
        app,
        MaterialStyle {
            material: Materials::Plastic,
            color: if error { MaterialColors::danger() } else { MaterialColors::CardHollowContent },
            depth: Depths::Proud,
        },
        Widths::MicroField,
        "New Rate",
        &rate.new_rate_string,
        on_change,
        on_submit_option,
        true,
    )
}

/// A button that opens the sync settings page.
#[must_use]
fn open_sync_settings_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        ui_string(app, "Sync Settings", TextSizes::SmallHeading, MaterialColors::StrongText),
        panel_button(
            app,
            MaterialStyle {
                material: Materials::Plastic,
                color: MaterialColors::Card,
                depth: Depths::Proud,
            },
            ButtonShapes::Standard,
            row![
                icon("arrows-rotate"),
                ui_string(app, "Configure".to_string(), TextSizes::Interactable, MaterialColors::StrongText),
            ]
            .align_y(Center)
            .spacing(Spacing::Small.size()),
            Signal::GeneralSignal(GeneralSignal::ChangePageTo(Pages::SyncSettings)),
            true,
        ),
        server_notification(app),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}
