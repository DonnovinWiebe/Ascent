use beachstone_core::materials::coloring::MaterialColor;
use beachstone_core::materials::material::{Depth, Material};
use beachstone_iced::components::options::{ButtonShape, Orientation};
use beachstone_iced::components::sizing::{Height, Padding, Spacing, TextSize, Width};
use beachstone_iced::widgets::compound::{BasicPageHeader, PanelScroll};
use beachstone_iced::widgets::standard::{Button, Panel, Spacer, Text, Widget};
use iced::{Center, Fill};
use iced::Element;
use iced::widget::{Stack, container, stack};
use iced::widget::column;
use crate::application::app::App;
use crate::application::signal::{GeneralSignal, Signal};

/// The page used to display critical errors as they happen.
#[must_use]
pub fn critical_errors_page<'a>(
    app: &'a App,
) -> Stack<'a, Signal> {
    stack![
        container(critical_errors_panel(app)).center(Fill),
        BasicPageHeader::new()
            .additional_content(Vec::new())
            .build(app),
    ]
}

/// Displays the critical errors collected by the `App`.
fn critical_errors_panel<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    let errors = app
        .get_app_state()
        .critical_errors()
        .iter()
        .map(|e| Text::new(e).size(TextSize::SmallHeading).build(app))
        .collect::<Vec<_>>();
    
    Panel::new()
        .material(Material::Plastic)
        .color(MaterialColor::Card)
        .depth(Depth::Proud)
        .width(Width::MediumCard)
        .internal_padding(Padding::Small)
        .content(
            column![
                Text::new("Ascent has encountered an error!")
                    .size(TextSize::LargeHeading)
                    .build(app),
                Spacer::new(Orientation::Vertical, Spacing::Micro).build(app),
                Text::new("Here is the call stack...")
                    .size(TextSize::SmallHeading)
                    .color(MaterialColor::MediumText)
                    .build(app),
                
                Spacer::new(Orientation::Vertical, Spacing::Large).build(app),

                PanelScroll::new()
                    .panel_material(Material::Plastic)
                    .panel_color(MaterialColor::CardHollow)
                    .panel_depth(Depth::Recessed)
                    .panel_width(Width::Fill)
                    .panel_height(Height::MediumCard)
                    .leading_trailing_space(Spacing::Nano)
                    .cross_leading_trailing_space(Spacing::Small)
                    .orientation(Orientation::Vertical)
                    .hide_scrollbar(true)
                    .content(errors)
                    .build(app),
                
                Spacer::new(Orientation::Vertical, Spacing::Large).build(app),
                dismiss_critical_errors_button(app)
            ]
            .align_x(Center)
            .spacing(Spacing::None.size())
            .into()
        )
        .build(app)
}

/// A button that dismisses every critical error.
#[must_use]
fn dismiss_critical_errors_button<'a>(
    app: &'a App,
) -> Element<'a, Signal> {
    Button::new()
        .material(Material::Plastic)
        .color(MaterialColor::success())
        .depth(Depth::Proud)
        .shape(ButtonShape::Wide)
        .signal(Signal::GeneralSignal(GeneralSignal::DismissCriticalErrors))
        .content(
            Text::new("Dismiss.")
                .size(TextSize::Interactable)
                .build(app),
        )
        .build(app)
}