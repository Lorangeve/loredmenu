//! iced UI: query field, filtered list, keyboard + mouse selection.

use crate::config::Config;
use crate::filtering;
use crate::i18n::Catalog;
use crate::launcher;
use crate::model::Entry;

use std::sync::Arc;
use std::time::Duration;

use iced::alignment;
use iced::border::Radius;
use iced::event::Status;
use iced::widget::{
    column, container, mouse_area, row, scrollable, text, text_input, Column, Image, Space, Svg,
};
use iced::widget::{operation, Id};
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::text::LineHeight;
use iced::window;
use iced::ContentFit;
use iced::Length;
use iced::{Background, Border, Color, Element, Pixels, Subscription, Task, Theme};

/// [`scrollable`] for the footer detail pane (Ctrl+Y / Ctrl+E, drun only).
const DETAIL_SCROLL_ID: Id = Id::new("loredmenu-detail-scroll");

/// How entries were sourced (for window title only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    Drun,
    Stdin,
}

pub struct LoredMenu {
    query: String,
    entries: Vec<Entry>,
    /// Indices into `entries`.
    filtered: Vec<usize>,
    /// Index into `filtered`.
    selected: usize,
    catalog: Arc<Catalog>,
    config: Config,
    mode: RunMode,
    /// Shown in-window when `.desktop` launch / activation fails (graphical sessions often have no stderr).
    activation_error: Option<String>,
    /// Brief hint after Enter with an empty list (cleared by timer).
    empty_activate_flash: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    QueryChanged(String),
    /// Confirm current selection (Enter).
    Activate,
    /// Select row `i` in the full `filtered` list.
    Pick(usize),
    /// Move selection by delta in filtered list.
    Move(isize),
    /// Scroll the detail footer (`Ctrl+Y` / `Ctrl+E`, drun only).
    ScrollDetail(isize),
    /// Move by one page in the filtered list (`PageUp` / `PageDown`).
    MovePage(isize),
    /// Jump to first / last filtered row (`Home` / `End`).
    MoveToEdge(bool),
    /// Clear the empty-list Enter flash (from timer).
    ClearEmptyToast,
    /// Window lost keyboard focus (handled only if `config.exit_on_unfocus`).
    Unfocused,
    Quit,
}

impl LoredMenu {
    pub fn new(
        entries: Vec<Entry>,
        config: Config,
        mode: RunMode,
        catalog: Arc<Catalog>,
    ) -> (Self, Task<Message>) {
        let mut s = Self {
            query: String::new(),
            entries,
            filtered: Vec::new(),
            selected: 0,
            catalog,
            config,
            mode,
            activation_error: None,
            empty_activate_flash: false,
        };
        s.rebuild_filter_keep(None);
        (s, iced::widget::operation::focus_next::<Message>())
    }

    fn rebuild_filter_keep(&mut self, prev_entry_idx: Option<usize>) {
        self.filtered = filtering::filter_entries(&self.query, &self.entries);
        self.selected = if self.filtered.is_empty() {
            0
        } else if let Some(ei) = prev_entry_idx {
            self.filtered
                .iter()
                .position(|&i| i == ei)
                .unwrap_or(0)
                .min(self.filtered.len() - 1)
        } else {
            self.selected.min(self.filtered.len() - 1)
        };
    }

    fn visible_range(&self) -> (usize, usize) {
        let n = self.filtered.len();
        if n == 0 {
            return (0, 0);
        }
        let max = self.config.max_visible.min(n);
        let sel = self.selected.min(n - 1);
        let mut start = sel.saturating_sub(max / 2);
        if start + max > n {
            start = n.saturating_sub(max);
        }
        (start, start + max)
    }

    fn title(&self) -> String {
        match self.mode {
            RunMode::Drun => self.catalog.title_drun.clone(),
            RunMode::Stdin => self.catalog.title_stdin.clone(),
        }
    }
}

/// Reset the drun detail [`scrollable`] to the top (new selection / filter).
fn detail_scroll_to_top() -> Task<Message> {
    operation::scroll_to(
        DETAIL_SCROLL_ID,
        operation::AbsoluteOffset {
            x: None,
            y: Some(0.0),
        },
    )
}

pub fn update(state: &mut LoredMenu, message: Message) -> Task<Message> {
    match message {
        Message::QueryChanged(q) => {
            let prev_entry = if !state.filtered.is_empty() && state.selected < state.filtered.len() {
                Some(state.filtered[state.selected])
            } else {
                None
            };
            state.query = q;
            state.activation_error = None;
            state.empty_activate_flash = false;
            state.rebuild_filter_keep(prev_entry);
            if state.mode == RunMode::Drun {
                detail_scroll_to_top()
            } else {
                Task::none()
            }
        }
        Message::Pick(i) => {
            if i < state.filtered.len() {
                state.selected = i;
            }
            state.activation_error = None;
            if state.mode == RunMode::Drun {
                detail_scroll_to_top()
            } else {
                Task::none()
            }
        }
        Message::Move(delta) => {
            if state.filtered.is_empty() {
                return Task::none();
            }
            let n = state.filtered.len();
            let cur = state.selected as isize + delta;
            state.selected = cur.clamp(0, (n - 1) as isize) as usize;
            if state.mode == RunMode::Drun {
                detail_scroll_to_top()
            } else {
                Task::none()
            }
        }
        Message::MovePage(dir) => {
            if state.filtered.is_empty() {
                return Task::none();
            }
            let page = state.config.max_visible.max(1) as isize;
            let n = state.filtered.len();
            let cur = state.selected as isize + dir * page;
            state.selected = cur.clamp(0, (n - 1) as isize) as usize;
            if state.mode == RunMode::Drun {
                detail_scroll_to_top()
            } else {
                Task::none()
            }
        }
        Message::MoveToEdge(first) => {
            if state.filtered.is_empty() {
                return Task::none();
            }
            let n = state.filtered.len();
            state.selected = if first { 0 } else { n - 1 };
            if state.mode == RunMode::Drun {
                detail_scroll_to_top()
            } else {
                Task::none()
            }
        }
        Message::Activate => {
            if state.filtered.is_empty() {
                state.empty_activate_flash = true;
                return Task::none();
            }
            let entry_idx = state.filtered[state.selected];
            let entry = &state.entries[entry_idx];
            match launcher::activate(entry) {
                Ok(()) => iced::exit(),
                Err(e) => {
                    eprintln!("loredmenu: {e}");
                    state.activation_error = Some(e);
                    Task::none()
                }
            }
        }
        Message::ScrollDetail(dir) => {
            if state.mode != RunMode::Drun {
                return Task::none();
            }
            let step = detail_scroll_step(&state.config, state.mode);
            let dy = step * (dir.signum() as f32);
            operation::scroll_by(
                DETAIL_SCROLL_ID,
                operation::AbsoluteOffset { x: 0.0, y: dy },
            )
        }
        Message::ClearEmptyToast => {
            state.empty_activate_flash = false;
            Task::none()
        }
        Message::Unfocused => {
            if state.config.exit_on_unfocus {
                iced::exit()
            } else {
                Task::none()
            }
        }
        Message::Quit => iced::exit(),
    }
}

pub fn view(state: &LoredMenu) -> Element<'_, Message> {
    let err_banner: Element<'_, Message> = if let Some(ref err) = state.activation_error {
        container(
            text(err)
                .size((state.config.font_size * 0.82).max(12.0))
                .width(Length::Fill)
                .style(|_theme: &Theme| iced::widget::text::Style {
                    color: Some(Color::from_rgb8(255, 140, 140)),
                }),
        )
        .width(Length::Fill)
        .padding([8, 10])
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(Color::from_rgb8(55, 28, 28))),
            border: Border {
                radius: Radius::from(6.0),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
    } else {
        Space::new().height(Length::Fixed(0.0)).into()
    };

    let input = text_input(&state.catalog.search_placeholder, &state.query)
        .on_input(Message::QueryChanged)
        .on_submit(Message::Activate)
        .size(state.config.font_size)
        .width(Length::Fill)
        .padding(10);

    let (start, end) = state.visible_range();
    let mut list_col = Column::new().spacing(2);

    if state.entries.is_empty() && matches!(state.mode, RunMode::Stdin) {
        list_col = list_col.push(
            text(&state.catalog.empty_stdin_help)
                .size(state.config.font_size * 0.85)
                .width(Length::Fill)
                .style(|_theme: &Theme| iced::widget::text::Style {
                    color: Some(Color::from_rgb8(170, 170, 185)),
                }),
        );
    } else if state.filtered.is_empty() {
        let mut empty_col = Column::new().spacing(6).push(
            text(&state.catalog.no_matches)
                .size(state.config.font_size * 0.9)
                .style(|_theme: &Theme| iced::widget::text::Style {
                    color: Some(Color::from_rgb8(160, 160, 170)),
                }),
        );
        if state.empty_activate_flash {
            empty_col = empty_col.push(
                text(&state.catalog.enter_no_selection)
                    .size(state.config.font_size * 0.82)
                    .style(|_theme: &Theme| iced::widget::text::Style {
                        color: Some(Color::from_rgb8(230, 190, 120)),
                    }),
            );
        }
        list_col = list_col.push(empty_col);
    } else {
        let icon_px = list_icon_px(&state.config);
        for fi in start..end {
            let entry_idx = state.filtered[fi];
            let label = &state.entries[entry_idx].display;
            let selected = fi == state.selected;
            let row_inner: Element<'_, Message> = match state.mode {
                RunMode::Drun => {
                    let icon_cell: Element<'_, Message> =
                        match state.entries[entry_idx].list_icon_path(icon_px as u32) {
                            Some(path) => container(list_icon_widget(path, icon_px))
                                .width(Length::Fixed(icon_px))
                                .height(Length::Fixed(icon_px))
                                .center_x(Length::Fixed(icon_px))
                                .center_y(Length::Fixed(icon_px))
                                .into(),
                            None => Space::new()
                                .width(Length::Fixed(icon_px))
                                .height(Length::Fixed(icon_px))
                                .into(),
                        };
                    row![
                        icon_cell,
                        text(label)
                            .size(state.config.font_size)
                            .width(Length::Fill),
                    ]
                    .spacing(10)
                    .align_y(alignment::Vertical::Center)
                    .into()
                }
                RunMode::Stdin => text(label)
                    .size(state.config.font_size)
                    .width(Length::Fill)
                    .into(),
            };

            let row = container(row_inner)
                .width(Length::Fill)
                .padding([6, 10])
                .style(move |_theme: &Theme| row_style(selected));

            list_col = list_col.push(
                mouse_area(row)
                    .on_press(Message::Pick(fi))
                    .on_double_click(Message::Activate),
            );
        }
    }

    let list_block_h = list_visible_block_height(&state.config, state.mode);
    // Main list is windowed by `visible_range()`; no scrollable so content never exceeds this height.
    let list = container(list_col)
        .height(Length::Fixed(list_block_h))
        .width(Length::Fill)
        .clip(true);

    let footer_h = footer_scroll_height(&state.config, state.mode);
    let footer: Element<'_, Message> = match state.mode {
        RunMode::Drun => {
            let footer_text = if state.filtered.is_empty() {
                String::new()
            } else {
                let i = state.filtered[state.selected];
                state.entries[i].detail_footer.clone()
            };
            container(
                scrollable(
                    text(footer_text)
                        .size(state.config.font_size * 0.9)
                        .width(Length::Fill)
                        .style(|_theme: &Theme| iced::widget::text::Style {
                            color: Some(Color::from_rgb8(175, 175, 188)),
                        }),
                )
                .id(DETAIL_SCROLL_ID)
                .direction(Direction::Vertical(Scrollbar::default()))
                .height(Length::Fixed(footer_h))
                .width(Length::Fill),
            )
            .padding([8, 10])
            .width(Length::Fill)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::from_rgb8(32, 32, 40))),
                border: Border {
                    radius: Radius::from(6.0),
                    ..Default::default()
                },
                ..Default::default()
            })
            .into()
        }
        RunMode::Stdin => container(
            text(&state.catalog.stdin_footer)
                .size(state.config.font_size * 0.82)
                .width(Length::Fill)
                .style(|_theme: &Theme| iced::widget::text::Style {
                    color: Some(Color::from_rgb8(150, 155, 175)),
                }),
        )
        .padding([6, 10])
        .width(Length::Fill)
        .height(Length::Fixed(footer_h))
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(Color::from_rgb8(32, 32, 40))),
            border: Border {
                radius: Radius::from(6.0),
                ..Default::default()
            },
            ..Default::default()
        })
        .into(),
    };

    let hints: Element<'_, Message> = if state.config.show_shortcut_hints {
        let hint_line = match state.mode {
            RunMode::Drun => state.catalog.hint_drun.as_str(),
            RunMode::Stdin => state.catalog.hint_stdin.as_str(),
        };
        container(
            text(hint_line)
                .size((state.config.font_size * 0.72).max(11.0))
                .width(Length::Fill)
                .style(|_theme: &Theme| iced::widget::text::Style {
                    color: Some(Color::from_rgb8(120, 125, 145)),
                }),
        )
        .padding([4, 2])
        .into()
    } else {
        Space::new().height(Length::Fixed(0.0)).into()
    };

    let body = column![
        err_banner,
        input,
        Space::new().height(Length::Fixed(4.0)),
        list,
        Space::new().height(Length::Fixed(6.0)),
        footer,
        hints,
    ]
    .spacing(0)
    .width(Length::Fill)
    .height(Length::Fill);

    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(12)
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(Color::from_rgb8(28, 28, 34))),
            border: Border {
                color: Color::from_rgb8(60, 60, 72),
                width: 1.0,
                radius: Radius::from(8.0),
            },
            ..Default::default()
        })
        .into()
}

fn footer_scroll_height(config: &Config, mode: RunMode) -> f32 {
    match mode {
        RunMode::Drun => (config.font_size * 3.25).max(56.0),
        RunMode::Stdin => (config.font_size * 1.05 + 22.0).max(36.0),
    }
}

fn detail_scroll_step(config: &Config, mode: RunMode) -> f32 {
    (footer_scroll_height(config, mode) * 0.5).max(config.font_size * 1.6)
}

fn hints_row_height(config: &Config) -> f32 {
    if !config.show_shortcut_hints {
        return 0.0;
    }
    let fs = (config.font_size * 0.72).max(11.0);
    // Match footer hints: `text(...).size(fs)` + container `padding([4, 2])`.
    LineHeight::default()
        .to_absolute(Pixels(fs))
        .0
        + 8.0
}

fn search_field_height(font_size: f32) -> f32 {
    let text_size = Pixels(font_size);
    LineHeight::default().to_absolute(text_size).0 + 20.0
}

/// Inner client height: root `container` padding 12×2 plus the main column (no error banner).
///
/// Activation errors use the same slot as a zero-height spacer; if a banner appears it may
/// slightly compress the layout until the next launch—avoiding a permanent empty band.
fn window_client_height(config: &Config, mode: RunMode) -> f32 {
    const OUTER_PAD_V: f32 = 24.0;
    const GAP_AFTER_SEARCH: f32 = 4.0;
    const GAP_BEFORE_FOOTER: f32 = 6.0;

    let list_block = list_visible_block_height(config, mode);
    let footer_inner = footer_scroll_height(config, mode);
    let footer_outer = match mode {
        // `view`: outer `container(...).padding([8, 10])` around the detail `scrollable`.
        RunMode::Drun => footer_inner + 16.0,
        RunMode::Stdin => footer_inner,
    };

    OUTER_PAD_V
        + search_field_height(config.font_size)
        + GAP_AFTER_SEARCH
        + list_block
        + GAP_BEFORE_FOOTER
        + footer_outer
        + hints_row_height(config)
}

fn list_icon_px(config: &Config) -> f32 {
    (config.font_size * 1.2).clamp(22.0, 40.0)
}

fn list_row_height(config: &Config, mode: RunMode) -> f32 {
    // Match list rows: `container(...).padding([6, 10])` => 12px vertical; text uses default line height.
    let text_h = LineHeight::default()
        .to_absolute(Pixels(config.font_size))
        .0;
    let vertical_pad = 12.0;
    match mode {
        RunMode::Drun => text_h.max(list_icon_px(config)) + vertical_pad,
        RunMode::Stdin => text_h + vertical_pad,
    }
}

/// Total height of `max_visible` list rows including [`Column::spacing`].
fn list_visible_block_height(config: &Config, mode: RunMode) -> f32 {
    let m = config.max_visible as f32;
    let rh = list_row_height(config, mode);
    let gaps = config.max_visible.saturating_sub(1) as f32 * 2.0;
    m * rh + gaps
}

fn list_icon_widget(path: std::path::PathBuf, px: f32) -> Element<'static, Message> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase());
    match ext.as_deref() {
        Some("svg") | Some("svgz") => Svg::new(path.clone())
            .width(Length::Fixed(px))
            .height(Length::Fixed(px))
            .content_fit(ContentFit::Contain)
            .into(),
        _ => Image::new(path)
            .width(Length::Fixed(px))
            .height(Length::Fixed(px))
            .content_fit(ContentFit::Contain)
            .into(),
    }
}

fn row_style(selected: bool) -> container::Style {
    if selected {
        container::Style {
            background: Some(Background::Color(Color::from_rgb8(55, 75, 120))),
            border: Border {
                radius: Radius::from(6.0),
                width: 1.0,
                color: Color::from_rgb8(120, 170, 255),
            },
            ..Default::default()
        }
    } else {
        container::Style {
            background: Some(Background::Color(Color::from_rgb8(36, 36, 44))),
            border: Border {
                radius: Radius::from(6.0),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

fn theme_dark(_: &LoredMenu) -> Theme {
    Theme::Dark
}

fn window_title(s: &LoredMenu) -> String {
    s.title()
}

fn filter_global_events(
    event: iced::Event,
    status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    let list_nav_ok = status == Status::Ignored;
    match &event {
        iced::Event::Window(iced::window::Event::Unfocused) => Some(Message::Unfocused),
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key,
            modified_key,
            physical_key,
            modifiers,
            ..
        }) => {
            use iced::keyboard::key::{Code, Named};

            if modifiers.control() {
                let letter = |k: &iced::keyboard::Key| match k.as_ref() {
                    iced::keyboard::Key::Character(s) => s.chars().next(),
                    _ => None,
                };
                if matches!(
                    letter(modified_key).or_else(|| letter(key)),
                    Some('p' | 'P')
                ) {
                    return Some(Message::Move(-1));
                }
                if matches!(
                    letter(modified_key).or_else(|| letter(key)),
                    Some('n' | 'N')
                ) {
                    return Some(Message::Move(1));
                }
                if *physical_key == Code::KeyP {
                    return Some(Message::Move(-1));
                }
                if *physical_key == Code::KeyN {
                    return Some(Message::Move(1));
                }

                let ch = letter(modified_key).or_else(|| letter(key));
                let is_y = matches!(ch, Some('y' | 'Y')) || *physical_key == Code::KeyY;
                let is_e = matches!(ch, Some('e' | 'E')) || *physical_key == Code::KeyE;
                if is_y {
                    return Some(Message::ScrollDetail(-1));
                }
                if is_e {
                    return Some(Message::ScrollDetail(1));
                }
            }

            match key.as_ref() {
                iced::keyboard::Key::Named(Named::Escape) => Some(Message::Quit),
                iced::keyboard::Key::Named(Named::ArrowUp) if list_nav_ok => Some(Message::Move(-1)),
                iced::keyboard::Key::Named(Named::ArrowDown) if list_nav_ok => Some(Message::Move(1)),
                iced::keyboard::Key::Named(Named::PageUp) if list_nav_ok => Some(Message::MovePage(-1)),
                iced::keyboard::Key::Named(Named::PageDown) if list_nav_ok => {
                    Some(Message::MovePage(1))
                }
                iced::keyboard::Key::Named(Named::Home) if list_nav_ok => {
                    Some(Message::MoveToEdge(true))
                }
                iced::keyboard::Key::Named(Named::End) if list_nav_ok => {
                    Some(Message::MoveToEdge(false))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn subscription(state: &LoredMenu) -> Subscription<Message> {
    let events = iced::event::listen_with(filter_global_events);
    if state.empty_activate_flash {
        iced::Subscription::batch([
            events,
            iced::time::every(Duration::from_millis(1600)).map(|_| Message::ClearEmptyToast),
        ])
    } else {
        events
    }
}

pub fn run(
    entries: Vec<Entry>,
    config: Config,
    mode: RunMode,
    catalog: Arc<Catalog>,
) -> iced::Result {
    let default_font = config.iced_font();
    let win_h = window_client_height(&config, mode);

    let window = window::Settings {
        size: iced::Size::new(config.window_width, win_h),
        position: window::Position::Centered,
        decorations: false,
        level: window::Level::AlwaysOnTop,
        resizable: false,
        transparent: false,
        ..Default::default()
    };

    let settings = iced::Settings {
        default_font,
        ..iced::Settings::default()
    };

    let catalog_app = catalog.clone();
    iced::application(
        move || LoredMenu::new(entries.clone(), config.clone(), mode, catalog_app.clone()),
        update,
        view,
    )
    .settings(settings)
    .window(window)
    .title(window_title)
    .subscription(subscription)
    .theme(theme_dark)
    .run()
}
