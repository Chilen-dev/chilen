//! First-time setup screen.
//!
//! Replaces the whole view until the `last_version` marker file exists.

use std::path::PathBuf;

use chilen_backend::Backend;
use iced::{Alignment, Element, Length, Pixels, Task};
use iced_m3::{
    animation::motion::{self, fast_spatial},
    theme::{Accent, ColorScheme, Theme},
    widget::{
        button,
        button_group::standard::GroupItem,
        card,
        shapes::polymorpher::{
            RoundedPolygon,
            shapes::{clover4, cookie7, cookie12, sunny},
        },
        standard_button_group,
    },
};
use iced_widget::{column, container, row, space, text};
use log::error;

use crate::gui::{
    Chilen, SPACING_REGULAR, SPACING_SMALL, SPACING_SMALLER,
    dialog::Dialog,
    event_loop,
    font::{self, bold_text},
    icons, settings,
    widget::{appearance_picker, icon_shape::IconShape},
};

/// Number of setup steps: intro, theme, music directory, links.
const STEPS: usize = 4;

const DISCORD_URL: &str = "https://discord.gg/G5evAaezC";
const SIGNAL_URL: &str = "https://signal.group/#CjQKIGNE5j-AGqvWi3wqyVtV4yCoJr6aypDxqDbQVHer1bPWEhDW2iTElU_l4T70YyzQfeEn";

/// The features shown as cards on the welcome step.
#[derive(Clone, Copy)]
enum Feature {
    Offline,
    Beautiful,
    Fast,
    Private,
}

impl Feature {
    const ALL: [Self; 4] = [Self::Offline, Self::Beautiful, Self::Fast, Self::Private];

    fn title(self) -> &'static str {
        match self {
            Self::Offline => "Offline",
            Self::Beautiful => "Beautiful",
            Self::Fast => "Fast",
            Self::Private => "Private",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Offline => {
                "Audio files are played directly off of your device. No connections to external services are made."
            }
            Self::Beautiful => {
                "Following the Material Design 3 guidelines, Chilen has a beautiful user interface that feels responsive and is exceptionally easy to use."
            }
            Self::Fast => {
                "Built with Rust and Iced for maximum performance. Virtually no CPU usage, 200 MiB RAM utilization on idle with 1000 tracks loaded."
            }
            Self::Private => {
                "No data ever leaves your device. Playlists, settings, listening statistics are never shared."
            }
        }
    }

    fn icon(self) -> char {
        match self {
            Self::Offline => *icons::CLOUD_OFF,
            Self::Beautiful => *icons::STAR,
            Self::Fast => *icons::ROCKET_LAUNCH,
            Self::Private => *icons::VERIFIED_USER,
        }
    }

    fn shape(self) -> RoundedPolygon {
        match self {
            Self::Offline => cookie7(),
            Self::Beautiful => clover4(),
            Self::Fast => sunny(),
            Self::Private => cookie12(),
        }
    }

    fn accent(self) -> Accent {
        match self {
            Self::Offline | Self::Private => Accent::Primary,
            Self::Beautiful => Accent::Tertiary,
            Self::Fast => Accent::Secondary,
        }
    }
}

/// The setup screen state.
pub struct State {
    /// The current step, `0..`[`STEPS`].
    step: usize,
    /// The music directory at startup; [`Message::Finish`] rescans only when the user
    /// picked a different one.
    initial_music_dir: PathBuf,
    /// The current step's error, shown inline because dialogs don't render during setup.
    pub(super) inline_error: Option<String>,
}

impl State {
    pub fn new(backend: &Backend) -> Self {
        Self {
            step: 0,
            initial_music_dir: backend.library.config.music_dir(),
            inline_error: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Next,
    Back,
    Finish,
    PickMusicDirectory,
}

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    match message {
        Message::Next => {
            if let Some(setup) = state.onboarding.as_mut() {
                setup.step = (setup.step + 1).min(STEPS - 1);
                setup.inline_error = None;
            }
        }
        Message::Back => {
            if let Some(setup) = state.onboarding.as_mut() {
                setup.step = setup.step.saturating_sub(1);
                setup.inline_error = None;
            }
        }
        Message::PickMusicDirectory => {
            if let Some(setup) = state.onboarding.as_mut() {
                setup.inline_error = None;
            }
            return Task::done(
                settings::Message::Library(settings::library::Message::PickSourceDirectory).into(),
            );
        }
        Message::Finish => return finish(state),
    }
    Task::none()
}

fn finish(state: &mut Chilen) -> Task<event_loop::Message> {
    state.dialog = Dialog::None;

    let needs_rescan = match &state.onboarding {
        Some(setup) => state.backend.library.config.music_dir() != setup.initial_music_dir,
        None => false,
    };

    if let Err(e) = crate::last_version::mark_current() {
        error!("Couldn't record the setup completion: {e}");
    }

    state.onboarding = None;

    if needs_rescan {
        Task::done(event_loop::library::Message::Reload.into())
    } else {
        Task::none()
    }
}

pub fn view<'a>(state: &'a Chilen, setup: &'a State) -> Element<'a, event_loop::Message> {
    let theme = &state.theme;
    let (title, subtitle, icon, body) = match setup.step {
        0 => (
            "Welcome to Chilen",
            "A music player for the music you already own - let's get you set up.",
            *icons::MUSIC_NOTE,
            intro(state),
        ),
        1 => (
            "Make it yours",
            "Pick a palette and a light or dark mode. You can change this later in Settings.",
            *icons::PALETTE,
            theme_picker(state),
        ),
        2 => (
            "Your music folder",
            "Point Chilen at the folder that holds your music.",
            *icons::FOLDER,
            directory(state, setup),
        ),
        _ => (
            "Stay in the loop",
            "Chilen is built in the open - bugs, ideas, and hangouts welcome.",
            *icons::MAIL,
            links(state),
        ),
    };

    let badge = IconShape::new(
        settings::AVAILABLE_SHAPES[setup.step].clone(),
        theme.secondary_container(),
        icon,
        theme.on_secondary_container(),
    )
    .size(80.0)
    .icon_size(48.0)
    .transition_spring(fast_spatial(motion::Scheme::default()));

    let header = column![
        badge,
        bold_text(format!("Step {} of {STEPS}", setup.step + 1))
            .size(font::SIZE_SMALL)
            .color(theme.secondary()),
        settings::title(title, theme),
        text(subtitle)
            .size(font::SIZE_REGULAR)
            .color(theme.on_surface_variant()),
    ]
    .spacing(SPACING_SMALLER)
    .align_x(Alignment::Center);

    let body = container(body)
        .center_x(Length::Fill)
        .align_top(Length::Fill);

    let (next_label, next_message) = if setup.step == STEPS - 1 {
        ("Start listening", Message::Finish)
    } else {
        ("Next", Message::Next)
    };
    let next = button(
        button::Style::filled(theme, Accent::Primary),
        button::Content::Label(next_label.into()),
    )
    .size(button::Size::medium())
    .on_press(event_loop::Message::from(next_message));

    let back = button(
        button::Style::outlined(theme),
        button::Content::Label("Back".into()),
    )
    .size(button::Size::medium())
    .on_press_maybe((setup.step > 0).then_some(event_loop::Message::from(Message::Back)));

    let nav = row![back, space().width(Length::Fill), next]
        .spacing(SPACING_SMALL)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    let content = container(
        column![header, body, nav]
            .spacing(24)
            .width(Length::Fill)
            .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .max_width(720.0);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(48.0)
        .center_x(Length::Fill)
        .style(|_| container::background(theme.surface()))
        .into()
}

fn intro<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    const FEATURE_CARD_HEIGHT: f32 = 224.0;

    let rows = Feature::ALL
        .chunks(2)
        .map(|pair| {
            let cards: Vec<Element<'a, event_loop::Message>> = pair
                .iter()
                .copied()
                .map(|feature| {
                    let accent = feature.accent();
                    let content = column![
                        row![
                            IconShape::new(
                                feature.shape(),
                                accent.color_container(&state.theme),
                                feature.icon(),
                                accent.on_color_container(&state.theme),
                            )
                            .size(72.0)
                            .icon_size(36.0),
                            bold_text(feature.title())
                                .size(font::SIZE_LARGE)
                                .color(state.theme.on_surface()),
                        ]
                        .spacing(SPACING_REGULAR)
                        .align_y(Alignment::Center),
                        text(feature.description())
                            .size(font::SIZE_REGULAR)
                            .color(state.theme.on_surface_variant()),
                    ]
                    .spacing(SPACING_REGULAR)
                    .width(Length::Fill);

                    card(settings::card_style(&state.theme), content)
                        .width(Length::Fill)
                        .height(Length::Fixed(FEATURE_CARD_HEIGHT))
                        .into()
                })
                .collect();

            row(cards)
                .spacing(SPACING_REGULAR)
                .width(Length::Fill)
                .into()
        })
        .collect::<Vec<Element<'a, event_loop::Message>>>();

    column(rows)
        .spacing(SPACING_REGULAR)
        .width(Length::Fill)
        .into()
}

fn theme_picker<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let auto = settings::card_column(
        vec![appearance_picker::auto_theme_card(state)],
        &state.theme,
    );

    column![appearance_picker::view(state), auto]
        .spacing(settings::CARD_SPACING)
        .width(Length::Fill)
        .into()
}

fn directory<'a>(state: &'a Chilen, setup: &'a State) -> Element<'a, event_loop::Message> {
    let source = state.settings.library.library_source.display().to_string();
    let mut content = column![settings::card_column(
        vec![settings::library::source_picker(
            state,
            "Music folder",
            source,
            Message::PickMusicDirectory.into(),
        )],
        &state.theme,
    ),]
    .spacing(SPACING_REGULAR)
    .width(Length::Fill);

    if let Some(error) = &setup.inline_error {
        content = content.push(
            text(error.as_str())
                .size(font::SIZE_REGULAR)
                .color(state.theme.error()),
        );
    }

    content.into()
}

fn links<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    standard_button_group(vec![
        GroupItem::new(link_button(&state.theme, "Discord", DISCORD_URL), true),
        GroupItem::new(link_button(&state.theme, "Signal", SIGNAL_URL), true),
    ])
    .spacing(Pixels(SPACING_SMALL))
    .into()
}

fn link_button<'a>(theme: &'a Theme, label: &str, url: &str) -> Element<'a, event_loop::Message> {
    button(
        button::Style::outlined(theme),
        button::Content::Label(label.to_owned().into()),
    )
    .size(button::Size::medium())
    .on_press(event_loop::Message::OpenURL(url.to_owned()))
    .into()
}
