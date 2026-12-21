//! The palette, light/dark mode, and automatic theme controls.

use chilen_widget::theme_preview::ThemePreview;
use iced::{Element, Length};
use iced_m3::{
    theme::{ColorScheme, Mode},
    widget::{Action, card::Interaction, switch},
};
use iced_widget::{column, mouse_area, row, text};

use crate::gui::{
    Chilen, SPACING_REGULAR, event_loop,
    font::{self, bold_text},
    settings::{self, look_and_feel},
    themes::THEMES,
    widget::{
        temporary::{Direction, Scrollbar, scrollable},
        theme_mode_preview::ThemeModePreview,
    },
};

/// The palette card plus the Dark/Light mode cards.
pub fn view<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let appearance = &state.settings.appearance;

    let swatches = THEMES.iter().enumerate().map(|(i, t)| {
        let selected = appearance.theme_name == t.name;
        let preview = match state.theme.mode {
            Mode::Dark => {
                ThemePreview::new(t.dark.primary, t.dark.primary_container, t.dark.surface)
                    .selected(selected)
            }
            Mode::Light => {
                ThemePreview::new(t.light.primary, t.light.primary_container, t.light.surface)
                    .selected(selected)
            }
        };

        let on_press: event_loop::Message =
            settings::Message::LookAndFeel(look_and_feel::Message::SetTheme(i)).into();
        mouse_area(preview)
            .on_release(on_press)
            .interaction(iced::mouse::Interaction::Pointer)
            .into()
    });

    let palette = iced_m3::widget::card(
        settings::card_style(&state.theme),
        column![
            column![
                bold_text("Palette")
                    .size(font::SIZE_LARGER)
                    .color(state.theme.on_surface()),
                text("Make Chilen yours!")
                    .size(font::SIZE_REGULAR)
                    .color(state.theme.on_surface_variant()),
            ],
            scrollable(row(swatches).spacing(SPACING_REGULAR))
                .direction(Direction::Horizontal(Scrollbar::default()))
                .style(|_, status| iced_m3::style::scrollable(status, &state.theme)),
        ]
        .spacing(SPACING_REGULAR),
    )
    .width(Length::Fill);

    let mode_message = |mode: Mode| -> event_loop::Message {
        settings::Message::LookAndFeel(look_and_feel::Message::SetModeExplicit(mode)).into()
    };
    let modes = row![
        ThemeModePreview {
            theme: &state.theme.dark,
            label: "Dark",
            selected: appearance.theme_mode == Mode::Dark,
            on_press: Some(Action::Direct(mode_message(Mode::Dark))),
        },
        ThemeModePreview {
            theme: &state.theme.light,
            label: "Light",
            selected: appearance.theme_mode == Mode::Light,
            on_press: Some(Action::Direct(mode_message(Mode::Light))),
        },
    ]
    .spacing(settings::CARD_SPACING);

    column![palette, modes]
        .spacing(settings::CARD_SPACING)
        .width(Length::Fill)
        .into()
}

/// The automatic theme switch as a [`settings::card_column`] item.
pub fn auto_theme_card<'a>(
    state: &'a Chilen,
) -> (
    Interaction<'a, event_loop::Message>,
    Element<'a, event_loop::Message>,
) {
    let message: event_loop::Message = look_and_feel::Message::ToggleAutoTheme.into();

    (
        Interaction::Press(Some(Action::Direct(message.clone()))),
        settings::centered_control(
            "Automatic theme",
            "Follow your system's light or dark mode preference.",
            &state.theme,
            switch(
                switch::Style::new(&state.theme),
                state.settings.appearance.theme_auto_mode,
            )
            .on_toggle(message),
            true,
        ),
    )
}
