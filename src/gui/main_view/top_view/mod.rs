mod album;
mod artist;
mod genre;
mod playlist;

use std::sync::Arc;

use crate::gui::widget::temporary::scrollable;
use chilen_backend::music_lib::{Album, Artist, Genre, Playlist};
use iced::{Element, Length, Pixels, Task, alignment::Horizontal};
use iced_core::text::IntoFragment;
use iced_m3::{
    theme::{Accent, ColorScheme},
    widget::{
        advanced::menu_overlay,
        button::{self, Content},
        button_group::{self, standard::GroupItem},
        hybrid_icon::Icon,
        standard_button_group,
    },
};
use iced_widget::{container, responsive};

use crate::gui::{
    Chilen, SPACING_SMALLER, event_loop,
    font::bold_text,
    icons,
    main_view::{self, top_view},
    menu_close,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopView {
    Playlist(Arc<Playlist>),
    Album(Arc<Album>),
    Artist(Arc<Artist>),
    Genre(Arc<Genre>),
}

impl From<Arc<Playlist>> for TopView {
    fn from(value: Arc<Playlist>) -> Self {
        Self::Playlist(value)
    }
}

impl From<Arc<Album>> for TopView {
    fn from(value: Arc<Album>) -> Self {
        Self::Album(value)
    }
}

impl From<Arc<Artist>> for TopView {
    fn from(value: Arc<Artist>) -> Self {
        Self::Artist(value)
    }
}

impl From<Arc<Genre>> for TopView {
    fn from(value: Arc<Genre>) -> Self {
        Self::Genre(value)
    }
}

impl TopView {
    /// Number of virtualized rows on this page: the sections' item counts
    /// summed in the order the pages partition their visibility indices
    /// (which matches the index ranges their menus already use).
    pub(super) fn item_count(&self) -> usize {
        match self {
            Self::Playlist(playlist) => playlist.tracks.len(),
            Self::Album(album) => album.tracks.len(),
            Self::Artist(artist) => artist.albums.len() + artist.tracks.len(),
            Self::Genre(genre) => genre.albums.len() + genre.artists.len() + genre.tracks.len(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    Navigate(TopView),
    Unwind,
    OpenMainMenu,
    CloseMainMenu,
    ToggleMenu(usize),
    ButtonPoppedIn(usize),
    ButtonPoppedOut(usize),
}

fn title<'a>(theme: &'a impl ColorScheme, content: String) -> Element<'a, event_loop::Message> {
    bold_text(content)
        .size(32.0)
        .color(theme.on_surface())
        .into()
}

#[derive(Default)]
pub struct State {
    pub main_menu_opened: bool,
    /// Which rows of the current top-view page are rendered; reset to
    /// all-hidden on every navigation and refilled by the row sensors
    /// (see `main_view::State::visible` for the tab lists).
    pub visible: Option<Vec<bool>>,
}

impl State {
    /// The visibility flags for one section of the current page: a slice of
    /// the page-wide vec starting at `offset` (the sections' global row
    /// indices, as partitioned by `TopView::item_count`).
    pub(super) fn visibilities(&self, offset: usize) -> &[bool] {
        self.visible
            .as_deref()
            .and_then(|visible| visible.get(offset..))
            .unwrap_or(&[])
    }
}

fn horizontal_buttons<'a>(
    state: &'a Chilen,
    message_play: Option<event_loop::Message>,
    message_shuffle: Option<event_loop::Message>,
    menu_surface: impl Fn() -> Element<'a, event_loop::Message> + 'a,
) -> Element<'a, event_loop::Message> {
    let menu_surface = Arc::new(menu_surface);
    responsive(move |size| {
        let (button_size, spacing) = if size.width < 466.0 {
            (
                iced_m3::widget::button::Size::small(),
                button_group::standard::SPACING_SMALL,
            )
        } else {
            (
                iced_m3::widget::button::Size::medium(),
                button_group::standard::SPACING_MEDIUM,
            )
        };

        let buttons = vec![
            GroupItem::new(
                iced_m3::widget::button(
                    button::Style::tonal(&state.theme, Accent::Tertiary),
                    Content::Icon(Icon::Text {
                        text: icons::ARROW_BACK.into_fragment(),
                        font: Some(icons::filled()),
                    }),
                )
                .size(button_size)
                .on_press(main_view::Message::TopView(top_view::Message::Unwind).into()),
                true,
            ),
            GroupItem::new(
                iced_m3::widget::button(
                    button::Style::tonal(&state.theme, Accent::Secondary),
                    Content::Full {
                        icon: Icon::Text {
                            text: icons::PLAY_ARROW.into_fragment(),
                            font: Some(icons::filled()),
                        },
                        label: "Play".into(),
                    },
                )
                .size(button_size.width(Length::Fill))
                .on_press_maybe(message_play.clone()),
                message_play.is_some(),
            ),
            GroupItem::new(
                iced_m3::widget::button(
                    button::Style::filled(&state.theme, Accent::Primary),
                    Content::Full {
                        icon: Icon::Text {
                            text: icons::SHUFFLE.into_fragment(),
                            font: Some(icons::filled()),
                        },
                        label: "Shuffle".into(),
                    },
                )
                .size(button_size.width(Length::Fill))
                .on_press_maybe(message_shuffle.clone()),
                message_shuffle.is_some(),
            ),
            {
                GroupItem::new(
                    menu_overlay(
                        iced_m3::widget::button(
                            button::Style::outlined(&state.theme),
                            Content::Icon(Icon::Text {
                                text: icons::MORE_HORIZ.into_fragment(),
                                font: Some(icons::filled()),
                            }),
                        )
                        .size(button_size)
                        .selected(state.main_view.top_view.main_menu_opened)
                        .on_press(
                            main_view::Message::TopView(top_view::Message::OpenMainMenu).into(),
                        ),
                        {
                            let surface = Arc::clone(&menu_surface);
                            move || surface()
                        },
                        state.main_view.top_view.main_menu_opened,
                    )
                    .capture_all_scroll(true)
                    .placement(menu_overlay::Placement::Bottom {
                        alignment: Horizontal::Right,
                        padding: Pixels(SPACING_SMALLER),
                    })
                    .on_press(|p| {
                        menu_close(
                            p,
                            main_view::Message::TopView(top_view::Message::CloseMainMenu).into(),
                        )
                    }),
                    false,
                )
            },
        ];

        standard_button_group(buttons)
            .spacing(spacing)
            // The two large buttons in the center have width `Length::Fill`, which could cause them
            // to crush neighboring buttons on press for large window widths, resulting in a crash.
            // This calculation prevents that from happening.
            .expansion_ratio(100.0 / size.width)
            .into()
    })
    .into()
}

const MAX_COVER_SIZE: f32 = 512.0;
const MIN_COVER_SIZE: f32 = 192.0;

pub fn view<'a>(state: &'a Chilen, view: TopView) -> Element<'a, event_loop::Message> {
    // The id is derived from the entity: the scroll state resets when it changes
    // (iced-rs/iced#3347), so one playlist/album/artist/genre page doesn't inherit
    // another's scroll position through this shared container.
    let id = match &view {
        TopView::Playlist(playlist) => format!("top-playlist-{:?}", playlist.playlist_id()),
        TopView::Album(album) => format!("top-album-{}", album.title),
        TopView::Artist(artist) => format!("top-artist-{}", artist.name),
        TopView::Genre(genre) => format!("top-genre-{}", genre.name),
    };
    let content = match view {
        TopView::Playlist(playlist) => playlist::view(state, playlist, &id),
        TopView::Album(album) => album::view(state, album, &id),
        TopView::Artist(artist) => artist::view(state, artist, &id),
        TopView::Genre(genre) => genre::view(state, genre, &id),
    };

    container(
        scrollable(content)
            .style(|_, status| iced_m3::style::scrollable(status, &state.theme))
            .id(id),
    )
    .align_top(Length::Fill)
    .into()
}

pub fn update(state: &mut Chilen, message: Message) -> Task<event_loop::Message> {
    state.main_view.top_view.main_menu_opened = false;
    match message {
        Message::Navigate(top_view) => {
            if state.main_view.nav_stack.top() != main_view::View::Top(top_view.clone()) {
                let rows = top_view.item_count();
                state.main_view.nav_stack.navigate(top_view);
                state.main_view.top_view.visible = Some(vec![false; rows]);
            }
        }
        Message::Unwind => {
            state.main_view.nav_stack.unwind();
            if let main_view::View::Top(top) = state.main_view.nav_stack.top() {
                state.main_view.top_view.visible = Some(vec![false; top.item_count()]);
            }
        }
        Message::OpenMainMenu => state.main_view.top_view.main_menu_opened = true,
        Message::CloseMainMenu => state.main_view.top_view.main_menu_opened = false,
        Message::ToggleMenu(index) => {
            if state.main_view.button_menu == Some(index) {
                state.main_view.button_menu = None;
            } else {
                state.main_view.button_menu = Some(index);
            }
        }
        Message::ButtonPoppedIn(index) => {
            if let Some(flag) = state
                .main_view
                .top_view
                .visible
                .as_mut()
                .and_then(|visible| visible.get_mut(index))
            {
                *flag = true;
            }
        }
        Message::ButtonPoppedOut(index) => {
            if let Some(flag) = state
                .main_view
                .top_view
                .visible
                .as_mut()
                .and_then(|visible| visible.get_mut(index))
            {
                *flag = false;
            }
        }
    }
    Task::none()
}
