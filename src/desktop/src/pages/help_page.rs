use beachstone_core::materials::coloring::MaterialColor;
use beachstone_core::materials::material::{Depth, Material};
use beachstone_iced::components::options::{ButtonShape, Orientation};
use beachstone_iced::components::sizing::{Padding, Spacing, TextSize, Width};
use beachstone_iced::widgets::compound::{BasicPageHeader};
use beachstone_iced::widgets::standard::{Button, Panel, Spacer, Text, Widget};
use iced::Alignment::Center;
use iced::Fill;
use iced::Element;
use iced::widget::{Stack, container, stack, row};
use iced::widget::column;
use crate::application::app::{App, Pages};
use crate::application::signal::GeneralSignal;
use crate::application::signal::Signal;
use iced_font_awesome::fa_icon_solid as icon;

/// The page used to inform users of what each page is for and how to use it.
#[must_use]
pub fn help_page<'a>(
    app: &'a App,
) -> Stack<'a, Signal> {
    stack![
        container(help_panel(app)).center(Fill),
        BasicPageHeader::new()
            .additional_content(Vec::new())
            .build(app),
    ]
}

/// Displays help information for the current page.
#[must_use]
fn help_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Panel::new()
        .material(Material::Plastic)
        .color(MaterialColor::Card)
        .depth(Depth::Proud)
        .width(Width::MediumCard)
        .internal_padding(Padding::Small)
        .content(
            column![
                Text::new("Help")
                    .size(TextSize::LargeHeading)
                    .build(app),
                
                Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
                Text::new(&get_page_info(app))
                    .size(TextSize::SmallHeading)
                    .build(app),
                
                Spacer::new(Orientation::Vertical, Spacing::Medium).build(app),
                column(get_page_keybinds(app)).spacing(0),
                
                Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
                dismiss_help_button(app)
            ]
            .width(Fill)
            .align_x(Center)
            .spacing(Spacing::None.size())
            .into()
        )
        .build(app)
}

/// Returns information about the current page.
#[must_use]
fn get_page_info(app: &App) -> String {
    match app.get_app_state().page() {
        Pages::Transactions => "This page lists all your transactions.\n\nThese transactions can be filtered by date, tag, and search term, either requiring a full filter match or a partial match.\nThe ring chart and cash flow display then show how money is spent and earned.".to_string(),
        
        Pages::AddingTransaction => "This page allows you to add a new transaction.".to_string(),
        
        Pages::EditingTransaction => "This page allows you to edit an existing transaction.".to_string(),

        Pages::Trends => "This page displays your spending and earning trends over time.".to_string(),
        
        Pages::TagRegistry => "This page allows you to select the color for each tag.".to_string(),

        //Pages::BitWallets => "This page lists all your bit wallets.".to_string(),
        
        //Pages::AddingBitWallet => "This page allows you to add a new bit wallet.".to_string(),
        
        //Pages::EditingBitWallet => "This page allows you to edit an existing bit wallet.".to_string(),
        
        Pages::Settings => "This page allows you to configure your application settings.".to_string(),
        
        Pages::ConfirmImport => "This page is used to import data from a backup file.\n\nPlease note that importing from a backup file will overwrite any existing data\nincluding transactions, tag coloring, and any other data.".to_string(),
        
        Pages::ConfirmLegacyImport => "This page is used to import legacy data from a legacy backup file.\n\nPlease note that importing from a legacy backup file will overwrite all existing transactions.".to_string(),
        
        Pages::SyncSettings => "This page allows you to configure sync settings.".to_string(),

        Pages::WarningsPage => "This page displays recent warning found.".to_string(),

        Pages::MinorErrorsPage => "This page displays recent minor errors found.".to_string(),
        
        Pages::MergeConflictPage => "This page allows users to select which data to keep in the case of mismatching client and server data.".to_string(),
    }
}

/// Returns the keybinds for the current page.
#[must_use]
fn get_page_keybinds<'a>(app: &'a App) -> Vec<Element<'a, Signal>> {
    #[allow(clippy::match_same_arms)] // I want to keep these empty match arms for future use
    match app.get_app_state().page() {
        Pages::Transactions => vec![
            Keybind::new("Add Transaction", KeybindKeys::StandardKey('a'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Advance Filter Year", KeybindKeys::StandardKey('.'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Recede Filter Year", KeybindKeys::StandardKey(','), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Advance Filter Month", KeybindKeys::StandardKey('\''), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Recede Filter Month", KeybindKeys::StandardKey(';'), vec![KeybindModifiers::Command]).widget(app),
        ],
        
        Pages::AddingTransaction => vec![
            Keybind::new("Add Transaction", KeybindKeys::StandardKey('a'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Advance Year", KeybindKeys::StandardKey('.'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Recede Year", KeybindKeys::StandardKey(','), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Advance Month", KeybindKeys::StandardKey('\''), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Recede Month", KeybindKeys::StandardKey(';'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Advance Day", KeybindKeys::StandardKey(']'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Recede Day", KeybindKeys::StandardKey('['), vec![KeybindModifiers::Command]).widget(app),
        ],
        
        Pages::EditingTransaction => vec![
            Keybind::new("Edit Transaction", KeybindKeys::StandardKey('a'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Advance Year", KeybindKeys::StandardKey('.'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Recede Year", KeybindKeys::StandardKey(','), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Advance Month", KeybindKeys::StandardKey('\''), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Recede Month", KeybindKeys::StandardKey(';'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Advance Day", KeybindKeys::StandardKey(']'), vec![KeybindModifiers::Command]).widget(app),
            Keybind::new("Recede Day", KeybindKeys::StandardKey('['), vec![KeybindModifiers::Command]).widget(app),
        ],

        //Pages::BitWallets => vec![],

        //Pages::AddingBitWallet => vec![],
        
        //Pages::EditingBitWallet => vec![],

        Pages::Trends => vec![],
        
        Pages::TagRegistry => vec![],
        
        Pages::Settings => vec![],
        
        Pages::ConfirmImport => vec![],
        
        Pages::ConfirmLegacyImport => vec![],
        
        Pages::SyncSettings => vec![],
        
        Pages::WarningsPage => vec![],
        
        Pages::MinorErrorsPage => vec![],
        
        Pages::MergeConflictPage => vec![],
    }
}

/// Represents a keybind, including the action description, key, and key modifiers.
#[derive(Debug, Clone, PartialEq)]
struct Keybind {
    /// The description of the action performed by this keybind.
    action: String,
    /// The key that triggers this keybind.
    key: KeybindKeys,
    /// The modifiers that must be held down with the key to trigger this keybind.
    modifiers: Vec<KeybindModifiers>,
}
impl Keybind {
    /// Creates a new `Keybind` with the given action, key, and modifiers.
    #[must_use]
    fn new(action: &str, key: KeybindKeys, modifiers: Vec<KeybindModifiers>) -> Keybind {
        Keybind { action: action.to_string(), key, modifiers }
    }
    
    /// Turns the `Keybind` into a widget.
    #[must_use]
    fn widget<'a>(self, app: &'a App) -> Element<'a, Signal> {
        if self.modifiers.is_empty() {
            row![
                self.key.paneled(app),
                
                Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                Text::new(&self.action)
                    .size(TextSize::SmallHeading)
                    .build(app),
            ]
            .align_y(Center)
            .spacing(0)
            .into()
        }
        
        else {
            row![
                row(self.modifiers.into_iter().map(|m| m.paneled(app)))
                    .align_y(Center)
                    .spacing(Spacing::Micro.size()),
                self.key.paneled(app),
                
                Spacer::new(Orientation::Horizontal, Spacing::Medium).build(app),
                Text::new(&self.action)
                    .size(TextSize::SmallHeading)
                    .build(app),
            ]
            .align_y(Center)
            .spacing(0)
            .into()
        }
    }
}

/// Defines the modifiers that can be used in `Keybind`s.
#[allow(dead_code)] // I want to keep the unused variants for future use
#[derive(Debug, Clone, PartialEq)]
enum KeybindModifiers {
    Command,
    Control,
    Shift,
}
impl KeybindModifiers {
    /// Returns the name of the modifier as a `String`.
    #[must_use]
    fn named(&self) -> String {
        match self {
            KeybindModifiers::Command => {
                #[cfg(target_os = "macos")]
                { "Cmd".to_string() }
                #[cfg(not(target_os = "macos"))]
                { "Ctrl".to_string() }
            },
            KeybindModifiers::Control => "Ctrl".to_string(),
            KeybindModifiers::Shift => "Shift".to_string(),
        }
    }
    
    /// Turns the modifier into a paneled element.
    #[must_use]
    fn paneled<'a>(self, app: &'a App) -> Element<'a, Signal> {
        Panel::new()
            .material(Material::Plastic)
            .color(MaterialColor::CardContent)
            .depth(Depth::Proud)
            .internal_padding(Padding::Micro)
            .content(
                Text::new(&self.named())
                    .size(TextSize::SmallHeading)
                    .build(app)
            )
            .build(app)
    }
}

/// Defines the keys for `Keybind`s.
#[allow(dead_code)] // I want to keep the unused variants for future use
#[derive(Debug, Clone, PartialEq)]
enum KeybindKeys {
    StandardKey(char),
    ArrowKey(ArrowKeys),
    Tab,
    Return,
    Backspace,
    Space,
    Escape,
}
impl KeybindKeys {
    /// Returns the name of the key as a `String`.
    #[must_use]
    fn named(&self) -> String {
        match self {
            KeybindKeys::StandardKey(c) => format!("  {}  ",c.to_string().to_uppercase()),
            KeybindKeys::ArrowKey(_) => "icon".to_string(),
            KeybindKeys::Tab => "Tab".to_string(),
            KeybindKeys::Return => "Return".to_string(),
            KeybindKeys::Backspace => "Backspace".to_string(),
            KeybindKeys::Space => "Space".to_string(),
            KeybindKeys::Escape => "Escape".to_string(),
        }
    }
    
    /// Turns the key into a paneled element.
    #[must_use]
    fn paneled<'a>(self, app: &'a App) -> Element<'a, Signal> {
        if let KeybindKeys::ArrowKey(arrow_key) = self {
            let icon = match arrow_key {
                ArrowKeys::Up => icon("caret-up"),
                ArrowKeys::Down => icon("caret-down"),
                ArrowKeys::Left => icon("caret-left"),
                ArrowKeys::Right => icon("caret-right"),
            };
            
            Panel::new()
                .material(Material::Plastic)
                .color(MaterialColor::CardContent)
                .depth(Depth::Proud)
                .internal_padding(Padding::Micro)
                .content(icon.into())
                .build(app)
        }
        
        else {
            Panel::new()
                .material(Material::Plastic)
                .color(MaterialColor::CardContent)
                .depth(Depth::Proud)
                .internal_padding(Padding::Micro)
                .content(
                    Text::new(&self.named())
                        .size(TextSize::SmallHeading)
                        .build(app)
                )
                .build(app)
        }
    }
}

/// Defines the arrow keys for `Keybind`s.
#[allow(dead_code)] // I want to keep this around for potential future use
#[derive(Debug, Clone, PartialEq)]
enum ArrowKeys {
    Up,
    Down,
    Left,
    Right,
}

/// A button that dismisses the help page.
#[must_use]
fn dismiss_help_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::success())
        .depth(Depth::Proud)
        .shape(ButtonShape::Wide)
        .signal(Signal::GeneralSignal(GeneralSignal::DontHelpMe))
        .content(
            Text::new("Dismiss")
                .size(TextSize::Interactable)
                .build(app)
        )
        .build(app)
}

/// A button that displays the help page.
#[must_use]
pub fn help_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::CardHollowContent)
        .depth(Depth::Proud)
        .shape(ButtonShape::Wide)
        .signal(Signal::GeneralSignal(GeneralSignal::HelpMe))
        .content(
            row![
                icon("question"),
                Text::new("Help")
                    .size(TextSize::Interactable)
                    .build(app),
            ]
            .spacing(Spacing::Large.size())
            .into()
        )
        .build(app)
}