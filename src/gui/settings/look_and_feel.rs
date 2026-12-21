use iced::{Element, Task};
use iced_m3::{
    theme::Mode,
    widget::{Action, card::Interaction, switch},
};
use iced_widget::{column, space};

use crate::gui::{
    self, Chilen, event_loop,
    settings::{
        self, CLOSE_BUTTON_SIZE, Screen, TITLE_CONTENT_SPACE, card_column, centered_control, title,
    },
    themes::THEMES,
    widget::appearance_picker,
};

#[derive(Debug, Clone)]
pub enum Message {
    SetTheme(usize),
    /// Sets the light or dark mode directly and turns the automatic theme off.
    SetModeExplicit(Mode),
    ToggleAutoTheme,
    ToggleVibrantWidgets,
}

pub fn view<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let switch_style = switch::Style::new(&state.theme);

    let toggle_message: event_loop::Message = Message::ToggleVibrantWidgets.into();
    let vibrant_widgets_switch = (
        Interaction::Press(Some(Action::Direct(toggle_message.clone()))),
        centered_control(
            "Vibrant widgets",
            "Give the widgets a new fresh look!",
            &state.theme,
            switch(switch_style, state.settings.appearance.vibrant_widgets)
                .on_toggle(toggle_message),
            true,
        ),
    );

    let switches = card_column(
        vec![
            appearance_picker::auto_theme_card(state).into(),
            vibrant_widgets_switch.into(),
        ],
        &state.theme,
    );

    let content = column![
        title(Screen::LookAndFeel.label(), &state.theme),
        column![
            appearance_picker::view(state),
            column![space().height(gui::settings::ITEM_SPACING / 2.0), switches]
                .spacing(gui::settings::ITEM_SPACING),
        ]
        .spacing(gui::settings::CARD_SPACING),
    ]
    .spacing(TITLE_CONTENT_SPACE);

    crate::gui::widget::temporary::scrollable(column![
        content,
        space().height(CLOSE_BUTTON_SIZE.height)
    ])
    .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
    .id("settings-look-and-feel")
    .into()
}

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::SetTheme(i) => {
            let theme = &THEMES[i];
            state.settings.appearance.theme_name = theme.name.to_string();
            state.theme = theme.clone().into_theme(state.theme.mode);
        }
        Message::SetModeExplicit(mode) => {
            state.settings.appearance.theme_mode = mode;
            state.settings.appearance.theme_auto_mode = false;
            state.theme.mode = mode;
        }
        Message::ToggleAutoTheme => {
            state.settings.appearance.theme_auto_mode = !state.settings.appearance.theme_auto_mode;
            if state.settings.appearance.theme_auto_mode {
                state.theme.mode = state.host_theme_preference;
            } else {
                state.theme.mode = state.settings.appearance.theme_mode;
            }
        }
        Message::ToggleVibrantWidgets => {
            state.settings.appearance.vibrant_widgets = !state.settings.appearance.vibrant_widgets;
        }
    }
    Task::done(settings::Message::Apply.into())
}
