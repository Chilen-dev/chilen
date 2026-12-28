//! First-time setup screen.
//!
//! Replaces the whole view until the `last_version` marker file exists.

use iced::{Alignment, Element, Length, Task};
use iced_m3::{
    animation::motion::{self, fast_spatial},
    theme::{Accent, ColorScheme},
    widget::{
        button, card,
        shapes::polymorpher::{
            RoundedPolygon,
            shapes::{clover4, cookie7, cookie12, sunny},
        },
    },
};
use iced_widget::{column, container, row, space, text};
use log::error;

use crate::gui::{
    Chilen, SPACING_LARGE, SPACING_REGULAR, SPACING_SMALL, SPACING_SMALLER,
    dialog::Dialog,
    event_loop,
    font::{self, bold_text},
    icons, settings,
    widget::{appearance_picker, icon_shape::IconShape, temporary::scrollable},
};

/// Number of setup steps: intro, theme, music directory, links.
const STEPS: usize = 4;
const STEP_SCROLL_IDS: [&str; STEPS] = [
    "onboarding-0",
    "onboarding-1",
    "onboarding-2",
    "onboarding-3",
];
/// Gap between the link blocks on the last step, kept just under the about page's
/// `2.0 * SPACING_LARGE`.
const LINK_SPACING: f32 = SPACING_LARGE + SPACING_REGULAR;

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
                "Built with Rust and Iced for maximum performance, even when handling enormous libraries or running on low-end devices."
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
#[derive(Default)]
pub struct State {
    /// The current step, `0..`[`STEPS`].
    step: usize,
    /// The current step's error, shown inline because dialogs don't render during setup.
    pub(super) inline_error: Option<String>,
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

    if let Err(e) = crate::last_version::mark_current() {
        error!("Couldn't record the setup completion: {e}");
    }

    state.onboarding = None;
    Task::none()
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

    let body = container(
        scrollable(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_, status| iced_m3::style::scrollable(status, theme))
            .id(STEP_SCROLL_IDS[setup.step]),
    )
    .width(Length::Fill)
    .height(Length::Fill)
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
        .center_y(Length::Fill)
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
        vec![appearance_picker::auto_theme_card(state).into()],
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
        vec![
            settings::library::source_picker(
                state,
                "Music folder",
                source,
                Message::PickMusicDirectory.into(),
            )
            .into(),
            settings::library::stats_card(state, "What Chilen found"),
        ],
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

/// The community links step.
fn links<'a>(state: &'a Chilen) -> Element<'a, event_loop::Message> {
    let project = column![
        settings::about::section_title(state, "The project"),
        settings::about::source_buttons(state),
    ]
    .spacing(SPACING_SMALL)
    .width(Length::Fill)
    .align_x(Alignment::Center);

    column![
        settings::about::social_links(state),
        project,
        settings::about::experimental_note(state),
        settings::about::profile_card(state),
    ]
    .spacing(LINK_SPACING)
    .width(Length::Fill)
    .align_x(Alignment::Center)
    .into()
}
