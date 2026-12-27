use std::sync::LazyLock;

use iced::{Alignment, Border, Element, Length, Pixels};
use iced_core::{
    image::Handle,
    text::{IntoFragment, LineHeight},
};
use iced_m3::{
    theme::ColorScheme,
    widget::{
        badge, button,
        button_group::{self, standard::GroupItem},
        card,
        hybrid_icon::Icon,
        standard_button_group,
    },
};
use iced_widget::{column, container, image, row, space, text};

use crate::{
    COMMIT, VERSION,
    gui::{
        Chilen, ROUNDING_LARGE, SPACING_LARGE, SPACING_REGULAR, SPACING_SMALL, SPACING_SMALLER,
        event_loop::Message,
        font::{self, bold_text},
        icons::{self},
        settings::{CLOSE_BUTTON_SIZE, Entry, table},
        widget::icon_shape::IconShape,
    },
};

const PFP_IMAGE: &[u8] = include_bytes!("../../../resources/images/pfp.png");
static PFP_HANDLE: LazyLock<Handle> = LazyLock::new(|| Handle::from_bytes(PFP_IMAGE));
const BIO_TEXT: &str = "Hi, I'm tpaau - the dev behind Chilen!";
const REPOSITORY_URL: &str = "https://github.com/tpaau/chilen";
const WEBSITE_URL: &str = "https://chilen.dev";
const CONTACT_URL: &str = "https://tpaau.dev";
const DISCORD_URL: &str = "https://discord.gg/G5evAaezC";
const SIGNAL_URL: &str = "https://signal.group/#CjQKIGNE5j-AGqvWi3wqyVtV4yCoJr6aypDxqDbQVHer1bPWEhDW2iTElU_l4T70YyzQfeEn";
const EXPERIMENTAL_NOTE: &str = "Chilen is an experimental piece of software. You may encounter issues during normal usage, and if you do - please report them. I work really hard trying to make Chilen work for everyone!";
static DEBUG_ENTRIES: LazyLock<Vec<Entry<'static>>> = LazyLock::new(|| {
    let mut entries = Vec::new();

    // Absent when built without git metadata
    if let Some(commit) = COMMIT {
        entries.push(Entry::new(*icons::COMMIT, "Commit hash", commit));
    }

    entries.push(Entry::new(*icons::CODE, "Version", VERSION));
    entries
});

/// The source code and website buttons.
pub fn source_buttons<'a>(state: &'a Chilen) -> Element<'a, Message> {
    let accent = state.settings_state.random_accent;

    standard_button_group(vec![
        GroupItem::new(
            button(
                button::Style::filled(&state.theme, accent),
                button::Content::Full {
                    icon: Icon::Text {
                        text: icons::CODE.into_fragment(),
                        font: Some(icons::filled()),
                    },
                    label: "Source Code".into(),
                },
            )
            .size(button::Size::medium())
            .on_press(Message::OpenURL(REPOSITORY_URL.to_owned())),
            true,
        ),
        GroupItem::new(
            button(
                button::Style::filled(&state.theme, accent),
                button::Content::Full {
                    icon: Icon::Text {
                        text: icons::LANGUAGE.into_fragment(),
                        font: Some(icons::filled()),
                    },
                    label: "Website".into(),
                },
            )
            .size(button::Size::medium())
            .on_press(Message::OpenURL(WEBSITE_URL.to_owned())),
            true,
        ),
    ])
    .spacing(button_group::standard::SPACING_MEDIUM)
    .into()
}

/// A section heading.
pub fn section_title<'a>(state: &'a Chilen, label: impl IntoFragment<'a>) -> Element<'a, Message> {
    bold_text(label)
        .color(state.theme.on_surface())
        .size(font::SIZE_LARGER)
        .into()
}

/// The community chat links.
pub fn social_links<'a>(state: &'a Chilen) -> Element<'a, Message> {
    standard_button_group(vec![
        GroupItem::new(link_button(state, "Discord", DISCORD_URL), true),
        GroupItem::new(link_button(state, "Signal", SIGNAL_URL), true),
    ])
    .spacing(button_group::standard::SPACING_MEDIUM)
    .into()
}

fn link_button<'a>(state: &'a Chilen, label: &str, url: &str) -> Element<'a, Message> {
    button(
        button::Style::outlined(&state.theme),
        button::Content::Label(label.to_owned().into()),
    )
    .size(button::Size::medium())
    .on_press(Message::OpenURL(url.to_owned()))
    .into()
}

/// The experimental software notice that sits above the profile card.
pub fn experimental_note<'a>(state: &'a Chilen) -> Element<'a, Message> {
    container(
        text(EXPERIMENTAL_NOTE)
            .size(font::SIZE_REGULAR)
            .color(state.theme.on_surface_variant()),
    )
    .width(Length::Fill)
    .max_width(600.0)
    .into()
}

/// Card displaying my PFP, a short introduction, and a button to my website.
pub fn profile_card<'a>(state: &'a Chilen) -> Element<'a, Message> {
    card(
        card::Style {
            border: Border::default()
                .rounded(ROUNDING_LARGE)
                .color(state.theme.outline_variant())
                .width(1),
            ..card::Style::outlined(&state.theme)
        },
        row![
            image(PFP_HANDLE.clone()).border_radius(f32::MAX),
            column![
                bold_text("tpaau")
                    .size(font::SIZE_LARGE)
                    .color(state.theme.on_surface()),
                text(BIO_TEXT).color(state.theme.on_surface_variant())
            ]
            .spacing(SPACING_SMALLER)
            .width(Length::Fill),
            button(
                button::Style::outlined(&state.theme),
                button::Content::Full {
                    icon: Icon::Text {
                        text: icons::LANGUAGE.into_fragment(),
                        font: Some(icons::filled())
                    },
                    label: "Website".into()
                }
            )
            .size(button::Size::medium())
            .on_press(Message::OpenURL(CONTACT_URL.to_owned()))
        ]
        .spacing(SPACING_SMALL)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .into()
}

pub fn view<'a>(state: &'a Chilen) -> Element<'a, Message> {
    let accent = state.settings_state.random_accent;

    let logo_stuff = column![
        IconShape::new(
            state.settings_state.random_shape.clone(),
            accent.color(&state.theme),
            icons::SNOWFLAKE.into_fragment(),
            accent.on_color(&state.theme),
        )
        .size(260.0)
        .icon_size(180.0),
        column![
            badge(
                badge::Style {
                    container_color: accent.color_container(&state.theme),
                    label_color: accent.on_color_container(&state.theme),
                    container_border: Border::default().rounded(f32::MAX)
                },
                bold_text("Chilen")
                    .color(state.theme.on_surface())
                    .size(50)
                    .line_height(LineHeight::Absolute(Pixels(50.0)))
            )
            .label(format!("v{VERSION}")),
            text("Fully offline music player for your library").color(state.theme.on_surface())
        ]
        .align_x(Alignment::Center)
        .spacing(SPACING_SMALLER),
    ]
    .align_x(Alignment::Center)
    .spacing(SPACING_REGULAR);

    let debug_info = table("Info", DEBUG_ENTRIES.to_vec(), &state.theme);

    let community = column![
        section_title(state, "Join the community"),
        social_links(state),
    ]
    .spacing(SPACING_SMALL)
    .width(Length::Fill)
    .align_x(Alignment::Center);

    let content = container(
        column![
            logo_stuff,
            source_buttons(state),
            community,
            experimental_note(state),
            profile_card(state),
            debug_info
        ]
        .spacing(2.0 * SPACING_LARGE)
        .align_x(Alignment::Center),
    )
    .center_x(Length::Fill);

    crate::gui::widget::temporary::scrollable(column![
        content,
        space().height(CLOSE_BUTTON_SIZE.height)
    ])
    .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
    .id("settings-about")
    .into()
}
