use beachstone_core::materials::coloring::{MaterialColor, MaterialTheme};
use beachstone_core::materials::material::{Depth, Material};
use beachstone_core::materials::traits::AppFunctions;
use beachstone_iced::components::options::{ButtonShape, Orientation};
use beachstone_iced::components::sizing::{Height, Padding, Spacing, TextSize, Width};
use beachstone_iced::preset::button::CARD_BUTTON_PRESET;
use beachstone_iced::preset::panel::CARD_PANEL_PRESET;
use beachstone_iced::preset::panel_scroll::RECESSED_PANEL_SCROLL_PRESET;
use beachstone_iced::preset::panel_text_input::CARD_PANEL_TEXT_INPUT_PRESET;
use beachstone_iced::widgets::compound::{BasicNavigationPanel, PanelScroll, Scroll};
use beachstone_iced::widgets::standard::{Button, Panel, PanelTextInput, Spacer, Text, Widget};
use iced_font_awesome::fa_icon_solid as icon;
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, stack};
use iced::widget::column;
use iced::widget::row;
use crate::application::app::{App, Pages};
use crate::application::signal::{GeneralSignal, SaveDataSignal, SettingsSignal, Signal};
use crate::ui::sync_ui::server_notification;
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
            BasicNavigationPanel::new()
                .include_header_space(true)
                .build(app),
            container(settings_list(app)).center_x(Fill),
        ],
    ]
}

/// The list of settings.
#[must_use]
fn settings_list<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Scroll::new()
        .width(Width::LargeCard)
        .height(Height::Fill)
        .hide_scrollbar(true)
        .leading_space(Spacing::Ginormous)
        .trailing_space(Spacing::Large)
        .content_spacing(Spacing::Medium)
        .content(vec![
            // appearance
            setting_heading(app, "Appearance".to_string()),
            theme_setting(app),
            
            // save data
            Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
            setting_heading(app, "Save Data".to_string()),
            backup_button(app),
            save_data_import_button(app),
            legacy_save_data_import_button(app),
            open_data_location_button(app),

            // currency exchange
            Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
            setting_heading(app, "Currency Exchange".to_string()),
            main_currency_overlay(app),
            time_price_overlay(app),
            flow_type_setting(app),
            exchange_rate_panel_overlay(app),
            
            // sync settings
            Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
            setting_heading(app, "Sync Settings".to_string()),
            open_sync_settings_button(app),

            // developer mode
            Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
            setting_heading(app, "Developer Mode".to_string()),
            toggle_developer_mode_button(app),
        ])
        .build(app)
}

/// Provides a label to group related settings.
#[must_use]
pub fn setting_heading<'a>(
    app: &'a App,
    label: String,
) -> Element<'a, Signal> {
    row![
        Text::new(&label).size(TextSize::LargeHeading).build(app),
        Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
    ]
    .into()
}

/// The theme selection setting.
#[must_use]
fn theme_setting<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        Text::new("Theme")
            .size(TextSize::SmallHeading)
            .build(app),
        
        // peach
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .color(
                if app.material_theme() == MaterialTheme::Peach {
                    MaterialColor::accent(MaterialTheme::Peach)
                }
                else { MaterialColor::Card }
            )
            .content(
                Text::new(&MaterialTheme::Peach.name())
                    .size(TextSize::Interactable)
                    .build(app)
            )
            .signal(Signal::SettingsSignal(SettingsSignal::ChangeTheme(MaterialTheme::Peach)))
            .build(app),
        
        // sunrise
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .color(
                if app.material_theme() == MaterialTheme::Sunrise {
                    MaterialColor::accent(MaterialTheme::Sunrise)
                }
                else { MaterialColor::Card }
            )
            .content(
                Text::new(&MaterialTheme::Sunrise.name())
                    .size(TextSize::Interactable)
                    .build(app)
            )
            .signal(Signal::SettingsSignal(SettingsSignal::ChangeTheme(MaterialTheme::Sunrise)))
            .build(app),

        // midnight
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .color(
                if app.material_theme() == MaterialTheme::Midnight {
                    MaterialColor::accent(MaterialTheme::Midnight)
                }
                else { MaterialColor::Card }
            )
            .content(
                Text::new(&MaterialTheme::Midnight.name())
                    .size(TextSize::Interactable)
                    .build(app)
            )
            .signal(Signal::SettingsSignal(SettingsSignal::ChangeTheme(MaterialTheme::Midnight)))
            .build(app),
        
        // dark forest
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .color(
                if app.material_theme() == MaterialTheme::DarkForest {
                    MaterialColor::accent(MaterialTheme::DarkForest)
                }
                else { MaterialColor::Card }
            )
            .signal(Signal::SettingsSignal(SettingsSignal::ChangeTheme(MaterialTheme::DarkForest)))
            .content(
                Text::new(&MaterialTheme::DarkForest.name())
                    .size(TextSize::Interactable)
                    .build(app)
            )
            .build(app),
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
    let color = if app.get_app_state().developer_mode() { MaterialColor::accent(app.material_theme()) } else { MaterialColor::Card };
    
    row![
        Text::new("Devoloper Mode")
            .size(TextSize::SmallHeading)
            .build(app),
        
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .color(color)
            .signal(Signal::SettingsSignal(SettingsSignal::ToggleDeveloperMode))
            .content(icon.into())
            .build(app),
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
        Text::new("Create Backup")
            .size(TextSize::SmallHeading)
            .build(app),
        
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .signal(Signal::SaveDataSignal(SaveDataSignal::Backup))
            .content(icon("floppy-disk").into())
            .build(app),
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
        Text::new("Import Save Data")
            .size(TextSize::SmallHeading)
            .build(app),
        
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .signal(Signal::SaveDataSignal(SaveDataSignal::OpenImportFilePicker))
            .content(icon("file-import").into())
            .build(app),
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
        Text::new("Import Legacy Save Data")
            .size(TextSize::SmallHeading)
            .build(app),
        
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .signal(Signal::SaveDataSignal(SaveDataSignal::OpenLegacyImportFilePicker))
            .content(icon("file-import").into())
            .build(app),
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
        Text::new("Open Data Folder")
            .size(TextSize::SmallHeading)
            .build(app),
        
        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .signal(Signal::SaveDataSignal(SaveDataSignal::OpenDataLocation))
            .content(icon("folder-open").into())
            .build(app),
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
        Text::new("Main Currency")
            .size(TextSize::SmallHeading)
            .build(app),
        
        Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
        Panel::new()
            .preset(CARD_PANEL_PRESET)
            .internal_padding(Padding::Small)
            .content({
                let main_currency = app.get_bank().currency_exchange.get_main_currency();
                Text::new(&format!("{} {}", main_currency.symbol, main_currency))
                    .size(TextSize::Interactable)
                    .build(app)
            })
            .build(app),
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

    PanelTextInput::new()
        .preset(CARD_PANEL_TEXT_INPUT_PRESET)
        .color(if error { MaterialColor::danger() } else { MaterialColor::Card })
        .width(Width::MicroField)
        .placeholder("New Currency")
        .vale(&app.get_settings_state().new_main_currency_string())
        .on_change(Box::new(move |str| Signal::SettingsSignal(SettingsSignal::UpdateNewMainCurrencyString(str))))
        .on_submit(Signal::SettingsSignal(SettingsSignal::SetMainCurrency))
        .can_submit(true)
        .build(app)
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
        Text::new("Time Price")
            .size(TextSize::SmallHeading)
            .build(app),
        
        Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
        Panel::new()
            .preset(CARD_PANEL_PRESET)
            .internal_padding(Padding::Small)
            .content({
                let main_currency = app.get_bank().currency_exchange.get_main_currency();
                Text::new(&format!("{}{} {}", main_currency.symbol, app.get_bank().currency_exchange.get_time_price(), main_currency))
                    .size(TextSize::Interactable)
                    .build(app)
            })
            .build(app),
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
    let on_submit = Signal::SettingsSignal(SettingsSignal::SetTimePrice);
    let error = !app.get_settings_state().new_time_price_string().trim().is_empty() && !CurrencyExchange::is_time_price_string_valid(&app.get_settings_state().new_time_price_string());

    PanelTextInput::new()
        .preset(CARD_PANEL_TEXT_INPUT_PRESET)
        .color(if error { MaterialColor::danger() } else { MaterialColor::Card })
        .width(Width::MicroField)
        .placeholder("New Time Price")
        .vale(&app.get_settings_state().new_time_price_string())
        .on_change(Box::new(on_change))
        .on_submit(on_submit)
        .can_submit(true)
        .build(app)
}

/// Holds the flow type options.
#[must_use]
fn flow_type_setting<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        Text::new("Flow Type")
            .size(TextSize::SmallHeading)
            .build(app),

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
    let color = if app.get_bank().currency_exchange.get_flow_type() == flow_type { MaterialColor::accent(app.material_theme()) } else { MaterialColor::Card };
    let label = match flow_type {
        FlowTypes::Collected => "Collected",
        FlowTypes::Unified => "Unified",
        FlowTypes::Time => "Time",
    };

    Button::new()
        .preset(CARD_BUTTON_PRESET)
        .color(color)
        .shape(ButtonShape::Minimal)
        .signal(Signal::SettingsSignal(SettingsSignal::SetFlowType(flow_type)))
        .content(
            Text::new(label)
                .size(TextSize::Interactable)
                .build(app)
        )
        .build(app)
}

/// Positions the exchange rate panel.
#[must_use]
fn exchange_rate_panel_overlay<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        exchange_rate_panel(app),
        Spacer::new(Orientation::Horizontal, Spacing::Fill).build(app),
    ]
    .spacing(0)
    .into()
}

/// Holds the `ExchangeRate`s from the `Bank`'s `CurrencyExchange` and allows them to be edited.
#[must_use]
fn exchange_rate_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Panel::new()
        .preset(CARD_PANEL_PRESET)
        .width(Width::MediumCard)
        .height(Height::MediumCard)
        .internal_padding(Padding::Small)
        .content(
            column![
                Text::new("Exchange Rates")
                    .size(TextSize::Interactable)
                    .build(app),
                
                Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
                PanelScroll::new()
                    .preset(RECESSED_PANEL_SCROLL_PRESET)
                    .leading_trailing_space(Spacing::Small)
                    .cross_leading_trailing_space(Spacing::Medium)
                    .content_spacing(Spacing::Micro)
                    .panel_width(Width::Fill)
                    .panel_height(Height::Fill)
                    .hide_scrollbar(true)
                    .content(app.get_bank().currency_exchange.get_rates().iter().map(|r| { exchange_rate_slip(app, r) }).collect())
                    .build(app),
            ]
            .spacing(0)
            .into()
        )
        .build(app)
}

/// Holds an individual `ExchangeRate` and allows it to be edited.
#[must_use]
fn exchange_rate_slip<'a>(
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
            Panel::new()
                .material(Material::Acrylic)
                .depth(Depth::Flat)
                .color(MaterialColor::danger())
                .internal_padding(Padding::Small)
                .content(icon("ban").into())
                .build(app)
        }
        
        ExchangeRateStatus::Warning => {
            Panel::new()
                .material(Material::Acrylic)
                .depth(Depth::Flat)
                .color(MaterialColor::warning())
                .internal_padding(Padding::Small)
                .content(
                    row![
                        icon("triangle-exclamation"),
                        Text::new(&format!("{} days old", rate.get_age()))
                            .size(TextSize::Interactable)
                            .build(app),
                    ]
                    .align_y(Center)
                    .spacing(0)
                    .into()
                )
                .build(app)
        }
        
        ExchangeRateStatus::Valid => {
            Panel::new()
                .material(Material::Acrylic)
                .depth(Depth::Flat)
                .color(MaterialColor::success())
                .internal_padding(Padding::Small)
                .content(icon("circle-check").into())
                .build(app)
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
    let on_submit = Signal::SettingsSignal(SettingsSignal::TrySetNewExchangeRate(
        rate.get_from().to_string(),
        rate.get_to().to_string(),
        rate.new_rate_string.clone(),
    ));
    let error = !rate.new_rate_string.trim().is_empty() && !rate.is_new_rate_string_valid();

    PanelTextInput::new()
        .preset(CARD_PANEL_TEXT_INPUT_PRESET)
        .color(if error { MaterialColor::danger() } else { MaterialColor::CardHollowContent })
        .width(Width::MicroField)
        .placeholder("New Rate")
        .on_change(Box::new(on_change))
        .on_submit(on_submit)
        .can_submit(true)
        .build(app)
}

/// A button that opens the sync settings page.
#[must_use]
fn open_sync_settings_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    row![
        Text::new("Sync Settings")
            .size(TextSize::SmallHeading)
            .build(app),

        Button::new()
            .preset(CARD_BUTTON_PRESET)
            .shape(ButtonShape::Standard)
            .signal(Signal::GeneralSignal(GeneralSignal::ChangePageTo(Pages::SyncSettings)))
            .content(
                row![
                    icon("arrows-rotate"),
                    Text::new("Configure")
                        .size(TextSize::Interactable)
                        .build(app),
                ]
                .align_y(Center)
                .spacing(Spacing::Small.size())
                .into(),
            )
            .build(app),
        
        server_notification(app),
    ]
    .spacing(Spacing::Small.size())
    .align_y(Center)
    .into()
}
