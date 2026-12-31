use beachstone_core::materials::coloring::MaterialColor;
use beachstone_iced::components::options::{ButtonShape, Orientation};
use beachstone_iced::components::sizing::{Height, Padding, Spacing, TextSize, Width};
use beachstone_iced::preset::button::CARD_BUTTON_PRESET;
use beachstone_iced::preset::panel::CARD_PANEL_PRESET;
use beachstone_iced::preset::panel_scroll::RECESSED_PANEL_SCROLL_PRESET;
use beachstone_iced::widgets::compound::{PanelScroll};
use beachstone_iced::widgets::standard::{Button, Panel, Spacer, Text, Widget};
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, stack};
use iced::widget::column;
use crate::application::app::App;
use crate::application::signal::{GeneralSignal, Signal};

/// The page used to display minor errors.
#[must_use]
pub fn minor_errors_page<'a>(
    app: &'a App,
) -> Stack<'a, Signal> {
    stack![
        container(minor_errors_panel(app)).center(Fill),
    ]
}

/// Displays the minor errors collected by the `App`.
fn minor_errors_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Panel::new()
        .preset(CARD_PANEL_PRESET)
        .width(Width::MediumCard)
        .internal_padding(Padding::Small)
        .content(
            column![
                Text::new("Ascent has encountered some slight difficulties...")
                    .size(TextSize::LargeHeading)
                    .build(app),
                Spacer::new(Orientation::Vertical, Spacing::Micro).build(app),
                Text::new("Here is the call stack...")
                    .size(TextSize::SmallHeading)
                    .color(MaterialColor::MediumText)
                    .build(app),
                
                Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
                PanelScroll::new()
                    .preset(RECESSED_PANEL_SCROLL_PRESET)
                    .panel_width(Width::Fill)
                    .panel_height(Height::MediumCard)
                    .leading_trailing_space(Spacing::Nano)
                    .cross_leading_trailing_space(Spacing::Small)
                    .hide_scrollbar(true)
                    .content(
                        app
                            .get_app_state()
                            .minor_errors()
                            .iter()
                            .map(|e| Text::new(e).size(TextSize::SmallHeading).build(app))
                            .collect()
                    )
                    .build(app),
                
                Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
                dismiss_minor_errors_button(app)
            ]
            .align_x(Center)
            .spacing(Spacing::None.size())
            .into()
        )
        .build(app)
}

/// A button that dismisses every minor error.
#[must_use]
fn dismiss_minor_errors_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Button::new()
        .preset(CARD_BUTTON_PRESET)
        .shape(ButtonShape::Wide)
        .signal(Signal::GeneralSignal(GeneralSignal::DismissMinorErrors))
        .content(
            Text::new("Dismiss")
                .size(TextSize::Interactable)
                .build(app)
        )
        .build(app)
}