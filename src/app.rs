//! iced UI: query field, filtered list, keyboard + mouse selection.

use crate::config::Config;
use crate::filtering;
use crate::launcher;
use crate::model::Entry;

use iced::border::Radius;
use iced::widget::{column, container, mouse_area, scrollable, text, text_input, Column, Space};
use iced::window;
use iced::Length;
use iced::{Background, Border, Color, Element, Subscription, Task, Theme};

/// How entries were sourced (for window title only).
#[derive(Debug, Clone, Copy)]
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
    config: Config,
    mode: RunMode,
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
    Quit,
}

impl LoredMenu {
    pub fn new(entries: Vec<Entry>, config: Config, mode: RunMode) -> (Self, Task<Message>) {
        let mut s = Self {
            query: String::new(),
            entries,
            filtered: Vec::new(),
            selected: 0,
            config,
            mode,
        };
        s.rebuild_filter();
        (s, iced::widget::operation::focus_next::<Message>())
    }

    fn rebuild_filter(&mut self) {
        self.filtered = filtering::filter_entries(&self.query, &self.entries);
        if self.filtered.is_empty() {
            self.selected = 0;
        } else {
            self.selected = self.selected.min(self.filtered.len() - 1);
        }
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
            RunMode::Drun => "loredmenu — drun".to_string(),
            RunMode::Stdin => "loredmenu".to_string(),
        }
    }
}

pub fn update(state: &mut LoredMenu, message: Message) -> Task<Message> {
    match message {
        Message::QueryChanged(q) => {
            state.query = q;
            state.selected = 0;
            state.rebuild_filter();
            Task::none()
        }
        Message::Pick(i) => {
            if i < state.filtered.len() {
                state.selected = i;
            }
            Task::none()
        }
        Message::Move(delta) => {
            if state.filtered.is_empty() {
                return Task::none();
            }
            let n = state.filtered.len();
            let cur = state.selected as isize + delta;
            state.selected = cur.clamp(0, (n - 1) as isize) as usize;
            Task::none()
        }
        Message::Activate => {
            if state.filtered.is_empty() {
                return Task::none();
            }
            let entry_idx = state.filtered[state.selected];
            let entry = &state.entries[entry_idx];
            match launcher::activate(entry) {
                Ok(()) => iced::exit(),
                Err(e) => {
                    eprintln!("loredmenu: {e}");
                    iced::exit()
                }
            }
        }
        Message::Quit => iced::exit(),
    }
}

pub fn view(state: &LoredMenu) -> Element<'_, Message> {
    let input = text_input("搜索…", &state.query)
        .on_input(Message::QueryChanged)
        .on_submit(Message::Activate)
        .size(state.config.font_size)
        .width(Length::Fill)
        .padding(10);

    let (start, end) = state.visible_range();
    let mut list_col = Column::new().spacing(2);

    if state.filtered.is_empty() {
        list_col = list_col.push(
            text("（无匹配项）")
                .size(state.config.font_size * 0.9)
                .style(|_theme: &Theme| iced::widget::text::Style {
                    color: Some(Color::from_rgb8(160, 160, 170)),
                }),
        );
    } else {
        for fi in start..end {
            let entry_idx = state.filtered[fi];
            let label = &state.entries[entry_idx].display;
            let selected = fi == state.selected;
            let row = container(
                text(label)
                    .size(state.config.font_size)
                    .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([6, 10])
            .style(move |_theme: &Theme| row_style(selected));

            list_col = list_col.push(mouse_area(row).on_press(Message::Pick(fi)));
        }
    }

    let line_h = state.config.font_size + 10.0;
    let list_h = line_h * state.config.max_visible as f32 + 12.0;

    let list = scrollable(list_col)
        .height(Length::Fixed(list_h))
        .width(Length::Fill);

    let body = column![
        input,
        Space::new().height(Length::Fixed(4.0)),
        list,
    ]
    .spacing(0)
    .width(Length::Fill);

    container(body)
        .width(Length::Fill)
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

fn row_style(selected: bool) -> container::Style {
    if selected {
        container::Style {
            background: Some(Background::Color(Color::from_rgb8(55, 75, 120))),
            border: Border {
                radius: Radius::from(6.0),
                ..Default::default()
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

pub fn subscription(_state: &LoredMenu) -> Subscription<Message> {
    iced::event::listen_with(|event, _status, _window| match event {
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, .. }) => {
            use iced::keyboard::key::Named;
            match key.as_ref() {
                iced::keyboard::Key::Named(Named::Escape) => Some(Message::Quit),
                iced::keyboard::Key::Named(Named::ArrowUp) => Some(Message::Move(-1)),
                iced::keyboard::Key::Named(Named::ArrowDown) => Some(Message::Move(1)),
                _ => None,
            }
        }
        _ => None,
    })
}

pub fn run(entries: Vec<Entry>, config: Config, mode: RunMode) -> iced::Result {
    let default_font = config.iced_font();
    let line_h = config.font_size + 10.0;
    let list_h = line_h * config.max_visible as f32 + 12.0;
    let input_h = config.font_size + 28.0;
    let win_h = list_h + input_h + 48.0;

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

    iced::application(
        move || LoredMenu::new(entries.clone(), config.clone(), mode),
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
