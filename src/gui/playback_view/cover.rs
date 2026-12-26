//! The square album art of the expanded playback column.

use iced::{Alignment, Element, Length};
use iced_m3::theme::ColorScheme;
use iced_widget::container;

use crate::gui::{
    Chilen, ROUNDING_LARGE, event_loop::Message, icons, widget::cover_image::CoverImage,
};

pub(super) fn view<'a>(state: &'a Chilen, size: f32) -> Element<'a, Message> {
    container(square(state, size))
        .width(Length::Fill)
        .height(Length::Shrink)
        .align_x(Alignment::Center)
        .into()
}

/// One square of album art at `size`, shared with the collapsed item.
pub(super) fn square(state: &Chilen, size: f32) -> CoverImage {
    CoverImage {
        image_path: state
            .backend
            .player
            .current_track()
            .and_then(|t| state.backend.covers.fetch_high_res(t)),
        icon: *icons::MUSIC_NOTE,
        icon_size: size / 4.0,
        icon_color: state.theme.on_surface_variant(),
        container_color: state.theme.surface_container_high(),
        radius: ROUNDING_LARGE.into(),
        opacity: 1.0,
        width: size.into(),
        height: size.into(),
    }
}
