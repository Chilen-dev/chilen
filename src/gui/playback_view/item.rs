//! The collapsed playback item: art, queue and lyrics in one slot behind a
//! floating navigation bar (hover-only over the art).

use iced::{Alignment, Border, Color, Element, Length, Padding};
use iced_core::text::IntoFragment;
use iced_m3::{
    style::{Elevation, shadow},
    theme::ColorScheme,
    widget::{hybrid_icon::Icon, navbar},
};
use iced_widget::{container, mouse_area, responsive, stack};

use crate::gui::{Chilen, SPACING_SMALLER, event_loop::Message, icons, playback_view};

use super::{ItemTab, bottom_panel::PANEL_ROUNDING, cover};

/// Gap between the hover bar's pill and the item's edges, so it floats.
const BAR_MARGIN: f32 = 8.0;
/// Padding between the pill's edge and the navbar inside it.
const BAR_PADDING: f32 = 4.0;
/// Width of one compact cell.
const BAR_CELL_WIDTH: f32 = 90.0;
/// Pill width: three cells plus the pill's own padding. The navbar reports
/// `Length::Fill`, so this is what actually sizes the bar horizontally.
const BAR_WIDTH: f32 = BAR_CELL_WIDTH * 3.0 + BAR_PADDING * 2.0;
/// Height of the pill itself: the navbar plus padding on both sides.
const PILL_HEIGHT: f32 = navbar::CONTAINER_HEIGHT + BAR_PADDING * 2.0;
/// Vertical space the bar reserves: the pill plus the margin above and below.
const BAR_HEIGHT: f32 = PILL_HEIGHT + BAR_MARGIN * 2.0;

pub(super) fn view<'a>(state: &'a Chilen) -> Element<'a, Message> {
    let bar_shown = state.playback_view.item_hovered || state.persistent.item_tab != ItemTab::Art;
    let clearance = match state.persistent.item_tab {
        ItemTab::Art => 0.0,
        _ => BAR_HEIGHT,
    };

    let content = container(match state.persistent.item_tab {
        ItemTab::Art => art(state),
        ItemTab::Queue => super::bottom_panel::queue::view(state, SPACING_SMALLER),
        ItemTab::Lyrics => super::bottom_panel::lyrics::view(state, SPACING_SMALLER),
    })
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        top: clearance,
        ..Padding::ZERO
    })
    .style(|_| {
        let mut style = container::Style::default();
        if state.persistent.item_tab != ItemTab::Art {
            style = style
                .background(state.theme.surface())
                .border(Border::default().rounded(PANEL_ROUNDING));
        }
        style
    });

    let bar_item = |tab: ItemTab, icon: char, label: &'static str| navbar::Item {
        icon_active: Icon::Text {
            text: icon.into_fragment(),
            font: Some(icons::filled()),
        },
        icon_inactive: Icon::Text {
            text: icon.into_fragment(),
            font: Some(icons::outlined()),
        },
        label: label.into(),
        badge: None,
        on_press: playback_view::Message::ShowItemTab(tab).into(),
    };

    let bar = container(
        container(
            iced_m3::widget::navbar(
                navbar::Style {
                    container_color: Color::TRANSPARENT,
                    ..navbar::Style::new(&state.theme)
                },
                vec![
                    bar_item(ItemTab::Art, *icons::IMAGE, "Art"),
                    bar_item(ItemTab::Queue, *icons::QUEUE_MUSIC, "Queue"),
                    bar_item(ItemTab::Lyrics, *icons::LYRICS, "Lyrics"),
                ],
            )
            .active_index(match state.persistent.item_tab {
                ItemTab::Art => 0,
                ItemTab::Queue => 1,
                ItemTab::Lyrics => 2,
            })
            .mode(navbar::Mode::Compact),
        )
        .padding(BAR_PADDING)
        .width(BAR_WIDTH)
        .style(|_| {
            container::Style::default()
                .background(state.theme.surface_container())
                .border(Border::default().rounded(PILL_HEIGHT / 2.0))
                .shadow(shadow(state.theme.shadow(), Elevation::Level2))
        }),
    )
    .padding(Padding {
        top: BAR_MARGIN,
        right: BAR_MARGIN,
        bottom: BAR_MARGIN,
        left: BAR_MARGIN,
    })
    .width(Length::Fill)
    .align_x(Alignment::Center);

    container(
        mouse_area(stack![content, bar_shown.then_some(bar)])
            .on_enter(playback_view::Message::ItemHovered(true).into())
            .on_exit(playback_view::Message::ItemHovered(false).into()),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// The art page: one square fitted to whatever room the item has left, centered.
fn art<'a>(state: &'a Chilen) -> Element<'a, Message> {
    responsive(|size| {
        container(cover::square(state, size.width.min(size.height)))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .into()
    })
    .into()
}
