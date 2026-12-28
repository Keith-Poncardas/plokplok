//! Compact `700 × 470 px` pure-Rust `iced` management application shell for PlokPlok.

use std::fmt;
use std::time::{Duration, Instant};

use iced::keyboard::{self, Key, key::Named};
use iced::widget::{
    Space, button, column, container, horizontal_rule, horizontal_space, image, row, slider, text,
    toggler,
};
use iced::{
    Alignment, ContentFit, Element, Length, Padding, Size, Subscription, Task, Theme, time, window,
};
use plokplok_core::{
    ALL_SKIN_IDS, BRIGHTNESS_MAX, BRIGHTNESS_MIN, MonitorMode, SCALE_MAX, SCALE_MIN, SkinId,
    TimeFormat, TransitionMode,
};
use plokplok_render::brand::render_app_icon_rgba8;

use crate::launcher::run_fullscreen_preview_blocking;
use crate::os_bridge::{
    NativeSystemBridge, OpenOsSettingsOutcome, SaveAndApplyOutcome, SystemBridge,
    execute_save_and_apply, feedback,
};
use crate::preview::{EmbeddedPreview, build_skin_swatches, local_clock_datetime};
use crate::state::{
    AppState, InlineNotice, Message, OsScreensaverBadge, StateEffect, WINDOW_DEFAULT_HEIGHT,
    WINDOW_DEFAULT_WIDTH, WINDOW_MAX_HEIGHT, WINDOW_MAX_WIDTH, WINDOW_MIN_HEIGHT, WINDOW_MIN_WIDTH,
    WINDOW_TITLE, copy, map_keyboard_shortcut, skin_card_label, skin_full_name,
};
use crate::theme::{
    self, BUTTON_HEIGHT, UiPalette, card_container, chrome_bar_container, custom_slider,
    custom_toggler, ghost_button, hairline_rule, notice_container, notice_dismiss_button,
    preview_stage_container, primary_button, secondary_button, segmented_option_button,
    segmented_track_container, skin_card_button, status_dot_container, status_pill_container,
};

/// Official PlokPlok window/taskbar icon dimension in pixels.
pub const WINDOW_ICON_SIZE_PX: u32 = 64;

/// Brand mark rendered in the compact top header (48px buffer displayed at 22px for HiDPI clarity).
const HEADER_MARK_RENDER_PX: u32 = 48;

/// Active animation / live-seconds tick cadence (~60 FPS) avoiding timer teardown jitter.
pub const ANIMATION_POLL_MS: u64 = 16;

/// Calm idle clock-check cadence when seconds are hidden and static (zero pixel redraw when idle).
pub const IDLE_POLL_MS: u64 = 50;

/// Returns the deterministic embedded-preview polling interval in milliseconds.
///
/// Stays constant at `16ms` whenever `show_seconds` is enabled or a transition is animating so
/// `iced::time::every` never tears down and recreates its timer stream on every second tick.
pub const fn preview_poll_interval_ms(show_seconds: bool, is_animating: bool) -> u64 {
    if show_seconds || is_animating {
        ANIMATION_POLL_MS
    } else {
        IDLE_POLL_MS
    }
}

/// Errors returned while starting the `iced` desktop management window.
#[derive(Debug)]
pub enum GuiError {
    /// `iced` application runner returned an OS windowing or renderer error.
    Iced(iced::Error),
}

impl fmt::Display for GuiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Iced(err) => write!(f, "PlokPlok window could not start: {err}"),
        }
    }
}

impl std::error::Error for GuiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Iced(err) => Some(err),
        }
    }
}

/// Builds the official `64 × 64` PlokPlok window/taskbar icon for `iced::window::Settings`.
pub fn build_window_icon() -> Option<window::Icon> {
    let rgba = render_app_icon_rgba8(WINDOW_ICON_SIZE_PX);
    window::icon::from_rgba(rgba, WINDOW_ICON_SIZE_PX, WINDOW_ICON_SIZE_PX).ok()
}

/// Builds the fixed compact `700 × 470 px` non-maximizable window configuration.
///
/// Setting `resizable: false` caps the window at its compact dimensions and disables the OS
/// maximize button (`CLOSE | MINIMIZE` only) in `iced_winit`.
pub fn build_window_settings() -> window::Settings {
    window::Settings {
        size: Size::new(WINDOW_DEFAULT_WIDTH, WINDOW_DEFAULT_HEIGHT),
        min_size: Some(Size::new(WINDOW_MIN_WIDTH, WINDOW_MIN_HEIGHT)),
        max_size: Some(Size::new(WINDOW_MAX_WIDTH, WINDOW_MAX_HEIGHT)),
        resizable: false,
        icon: build_window_icon(),
        ..window::Settings::default()
    }
}

/// Launches the compact pure-Rust PlokPlok management window.
pub fn run_gui() -> Result<(), GuiError> {
    iced::application(PlokPlokGui::title, PlokPlokGui::update, PlokPlokGui::view)
        .theme(PlokPlokGui::theme)
        .subscription(PlokPlokGui::subscription)
        .window(build_window_settings())
        .run_with(PlokPlokGui::new)
        .map_err(GuiError::Iced)
}

struct PlokPlokGui {
    state: AppState,
    started_at: Instant,
    preview: EmbeddedPreview,
    preview_handle: image::Handle,
    brand_icon_handle: image::Handle,
    skin_swatches: Vec<(SkinId, image::Handle)>,
}

impl PlokPlokGui {
    fn new() -> (Self, Task<Message>) {
        let state = AppState::load_initial();
        let started_at = Instant::now();
        let now = local_clock_datetime();

        let preview = EmbeddedPreview::new(state.draft_config.clone(), now, 0)
            .expect("embedded preview dimensions are valid");
        let preview_handle =
            image::Handle::from_rgba(preview.width(), preview.height(), preview.rgba().to_vec());

        let brand_rgba = render_app_icon_rgba8(HEADER_MARK_RENDER_PX);
        let brand_icon_handle =
            image::Handle::from_rgba(HEADER_MARK_RENDER_PX, HEADER_MARK_RENDER_PX, brand_rgba);

        let skin_swatches = build_skin_swatches()
            .unwrap_or_default()
            .into_iter()
            .map(|(id, buf)| {
                (
                    id,
                    image::Handle::from_rgba(buf.width, buf.height, buf.rgba),
                )
            })
            .collect();

        (
            Self {
                state,
                started_at,
                preview,
                preview_handle,
                brand_icon_handle,
                skin_swatches,
            },
            Task::none(),
        )
    }

    fn title(&self) -> String {
        WINDOW_TITLE.to_owned()
    }

    fn theme(&self) -> Theme {
        let palette = UiPalette::for_mode(self.state.theme_mode);
        palette.to_iced_theme(self.state.theme_mode)
    }

    fn elapsed_ms(&self) -> u64 {
        self.started_at.elapsed().as_millis() as u64
    }

    fn refresh_preview_now(&mut self) {
        let now = local_clock_datetime();
        let now_ms = self.elapsed_ms();
        if self
            .preview
            .update_config(self.state.draft_config.clone(), now, now_ms)
            .is_ok()
        {
            self.preview_handle = image::Handle::from_rgba(
                self.preview.width(),
                self.preview.height(),
                self.preview.rgba().to_vec(),
            );
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        if matches!(message, Message::TickPreview) {
            let now = local_clock_datetime();
            let now_ms = self.elapsed_ms();
            if let Ok(tick) = self.preview.poll(now, now_ms)
                && tick.redrew
            {
                self.preview_handle = image::Handle::from_rgba(
                    self.preview.width(),
                    self.preview.height(),
                    self.preview.rgba().to_vec(),
                );
            }
            return Task::none();
        }

        match self.state.apply(message) {
            StateEffect::None => Task::none(),
            StateEffect::RefreshPreview => {
                self.refresh_preview_now();
                Task::none()
            }
            StateEffect::LaunchFullscreenPreview(config) => {
                let (tx, rx) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let result =
                        run_fullscreen_preview_blocking(&config).map_err(|err| err.user_message());
                    let _ = tx.send(result);
                });
                Task::perform(
                    async move {
                        rx.await.unwrap_or_else(|_| {
                            Err("Fullscreen preview closed unexpectedly. Please try again."
                                .to_owned())
                        })
                    },
                    Message::FullscreenPreviewFinished,
                )
            }
            StateEffect::SaveAndApplyRequested(config) => {
                let (tx, rx) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let outcome = execute_save_and_apply(&NativeSystemBridge, &config);
                    let _ = tx.send(outcome);
                });
                Task::perform(
                    async move {
                        rx.await
                            .unwrap_or_else(|_| SaveAndApplyOutcome::SaveFailed {
                                message: feedback::SAVE_ERR_IO.to_owned(),
                            })
                    },
                    Message::SaveAndApplyFinished,
                )
            }
            StateEffect::OpenOsSettingsRequested => {
                let (tx, rx) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let outcome = NativeSystemBridge.open_os_settings();
                    let _ = tx.send(outcome);
                });
                Task::perform(
                    async move {
                        rx.await.unwrap_or_else(|_| OpenOsSettingsOutcome {
                            result: Err(feedback::UNSUPPORTED_OPEN_SETTINGS.to_owned()),
                            refreshed_status: OsScreensaverBadge::NotSet,
                        })
                    },
                    Message::OpenOsSettingsFinished,
                )
            }
            StateEffect::RefreshOsStatus => {
                let (tx, rx) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let badge = NativeSystemBridge.query_os_status();
                    let _ = tx.send(badge);
                });
                Task::perform(
                    async move { rx.await.unwrap_or(OsScreensaverBadge::NotSet) },
                    Message::OsStatusRefreshed,
                )
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let interval = Duration::from_millis(preview_poll_interval_ms(
            self.state.draft_config.show_seconds,
            self.preview.is_animating(),
        ));

        let ticker = time::every(interval).map(|_| Message::TickPreview);

        let keys = keyboard::on_key_press(|key, modifiers| {
            let key_name = match &key {
                Key::Character(ch) => ch.as_str(),
                Key::Named(Named::Space) => "Space",
                Key::Named(Named::Escape) => "Escape",
                Key::Named(Named::F11) => "F11",
                Key::Named(Named::ArrowLeft) => "ArrowLeft",
                Key::Named(Named::ArrowRight) => "ArrowRight",
                Key::Named(Named::ArrowUp) => "ArrowUp",
                Key::Named(Named::ArrowDown) => "ArrowDown",
                _ => return None,
            };
            map_keyboard_shortcut(key_name, modifiers.command(), modifiers.alt())
        });

        let focus = iced::event::listen_with(|event, _status, _id| match event {
            iced::Event::Window(window::Event::Focused) => Some(Message::RefreshOsStatus),
            _ => None,
        });

        Subscription::batch([ticker, keys, focus])
    }

    fn view(&self) -> Element<'_, Message> {
        let palette = UiPalette::for_mode(self.state.theme_mode);

        let mut content = column![
            self.view_header(palette),
            horizontal_rule(1).style(move |_| hairline_rule(palette)),
            self.view_workspace(palette),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        if let Some(notice) = &self.state.notice {
            content = content.push(self.view_notice_banner(notice, palette));
        }

        content = content
            .push(horizontal_rule(1).style(move |_| hairline_rule(palette)))
            .push(self.view_footer(palette));

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| theme::canvas_container(palette))
            .into()
    }

    fn view_notice_banner<'a>(
        &self,
        notice: &'a InlineNotice,
        palette: UiPalette,
    ) -> Element<'a, Message> {
        let kind = notice.kind;
        let dismiss_btn = button(text(copy::DISMISS).size(11.0))
            .padding(Padding::from([2, 8]))
            .style(move |_, status| notice_dismiss_button(palette, kind, status))
            .on_press(Message::DismissNotice);

        let banner = container(
            row![
                text(&notice.text).size(11.5),
                horizontal_space(),
                dismiss_btn
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding(Padding::from([5, 10]))
        .style(move |_| notice_container(palette, kind));

        container(banner)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 16.0,
                bottom: 8.0,
                left: 16.0,
            })
            .into()
    }

    fn view_header(&self, palette: UiPalette) -> Element<'_, Message> {
        let brand = row![
            image(self.brand_icon_handle.clone())
                .width(Length::Fixed(22.0))
                .height(Length::Fixed(22.0))
                .content_fit(ContentFit::Contain),
            text(copy::APP_TITLE)
                .size(14.5)
                .color(palette.text_primary.to_color()),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let is_active = self.state.os_status == OsScreensaverBadge::Active;
        let dot_color = if is_active {
            palette.status_success.to_color()
        } else {
            palette.text_muted.to_color()
        };

        let status_pill = container(
            row![
                container(Space::new(6.0, 6.0)).style(move |_| status_dot_container(dot_color)),
                text(self.state.os_status.label()).size(11.5),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding(Padding::from([4, 10]))
        .style(move |_| status_pill_container(palette, is_active));

        let theme_toggle = button(
            text(self.state.theme_mode.toggle_label())
                .size(11.5)
                .align_x(Alignment::Center),
        )
        .padding(Padding::from([5, 10]))
        .style(move |_, status| ghost_button(palette, status))
        .on_press(Message::ToggleUiTheme);

        let bar = row![brand, horizontal_space(), status_pill, theme_toggle,]
            .spacing(8)
            .align_y(Alignment::Center);

        container(bar)
            .width(Length::Fill)
            .height(Length::Fixed(44.0))
            .padding(Padding::from([0, 16]))
            .align_y(Alignment::Center)
            .style(move |_| chrome_bar_container(palette))
            .into()
    }

    fn view_workspace(&self, palette: UiPalette) -> Element<'_, Message> {
        let workspace = row![
            self.view_left_stage(palette),
            self.view_controls_rail(palette),
        ]
        .spacing(16)
        .width(Length::Fill)
        .height(Length::Fill);

        container(workspace)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 10.0,
                right: 16.0,
                bottom: 10.0,
                left: 16.0,
            })
            .into()
    }

    fn view_left_stage(&self, palette: UiPalette) -> Element<'_, Message> {
        let preview_stage = container(
            image(self.preview_handle.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Contain),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(move |_| preview_stage_container(palette));

        let preview_label = text(skin_full_name(self.state.draft_config.skin_id))
            .size(12.5)
            .color(palette.text_secondary.to_color());

        let preview_btn_text = if self.state.preview_running {
            copy::PREVIEWING
        } else {
            copy::FULLSCREEN_PREVIEW
        };

        let mut preview_btn = button(
            container(text(preview_btn_text).size(12.5))
                .height(Length::Fill)
                .align_y(Alignment::Center),
        )
        .height(Length::Fixed(BUTTON_HEIGHT))
        .padding(Padding::from([0, 14]))
        .style(move |_, status| secondary_button(palette, status));

        if !self.state.preview_running {
            preview_btn = preview_btn.on_press(Message::LaunchFullscreenPreview);
        }

        let preview_footer = row![preview_label, horizontal_space(), preview_btn]
            .spacing(8)
            .align_y(Alignment::Center);

        let preview_card = container(
            column![preview_stage, preview_footer]
                .spacing(8)
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding::from(8))
        .style(move |_| card_container(palette));

        let picker_header = text(copy::CLOCK_STYLE_SECTION)
            .size(11.5)
            .color(palette.text_secondary.to_color());

        let row1 = row![
            self.view_skin_card(ALL_SKIN_IDS[0], palette),
            self.view_skin_card(ALL_SKIN_IDS[1], palette),
            self.view_skin_card(ALL_SKIN_IDS[2], palette),
        ]
        .spacing(6)
        .width(Length::Fill);

        let row2 = row![
            self.view_skin_card(ALL_SKIN_IDS[3], palette),
            self.view_skin_card(ALL_SKIN_IDS[4], palette),
            self.view_skin_card(ALL_SKIN_IDS[5], palette),
        ]
        .spacing(6)
        .width(Length::Fill);

        let skin_picker = column![picker_header, row1, row2]
            .spacing(6)
            .width(Length::Fill);

        column![preview_card, skin_picker]
            .spacing(10)
            .width(Length::FillPortion(58))
            .height(Length::Fill)
            .into()
    }

    fn view_skin_card(&self, skin_id: SkinId, palette: UiPalette) -> Element<'_, Message> {
        let selected = self.state.draft_config.skin_id == skin_id;
        let swatch_handle = self
            .skin_swatches
            .iter()
            .find(|(id, _)| *id == skin_id)
            .map(|(_, h)| h.clone());

        let swatch_widget: Element<'_, Message> = if let Some(handle) = swatch_handle {
            image(handle)
                .width(Length::Fill)
                .height(Length::Fixed(34.0))
                .content_fit(ContentFit::Contain)
                .into()
        } else {
            Space::new(Length::Fill, Length::Fixed(34.0)).into()
        };

        let label_color = if selected {
            palette.text_primary.to_color()
        } else {
            palette.text_secondary.to_color()
        };

        let content = column![
            swatch_widget,
            text(skin_card_label(skin_id))
                .size(11.0)
                .color(label_color)
                .align_x(Alignment::Center),
        ]
        .spacing(3)
        .align_x(Alignment::Center)
        .width(Length::Fill);

        button(content)
            .width(Length::Fill)
            .padding(Padding::from([4, 4]))
            .style(move |_, status| skin_card_button(palette, selected, status))
            .on_press(Message::SelectSkin(skin_id))
            .into()
    }

    fn view_controls_rail(&self, palette: UiPalette) -> Element<'_, Message> {
        let cfg = &self.state.draft_config;

        let time_section = column![
            section_heading(copy::TIME_DISPLAY_SECTION, palette),
            segmented_two(
                copy::HOUR_12,
                cfg.time_format == TimeFormat::Hour12,
                Message::SetTimeFormat(TimeFormat::Hour12),
                copy::HOUR_24,
                cfg.time_format == TimeFormat::Hour24,
                Message::SetTimeFormat(TimeFormat::Hour24),
                palette,
            ),
            toggle_row(
                copy::SHOW_SECONDS,
                cfg.show_seconds,
                Message::ToggleSeconds,
                palette,
            ),
            toggle_row(copy::SHOW_DATE, cfg.show_date, Message::ToggleDate, palette,),
        ]
        .spacing(6);

        let appearance_section = column![
            section_heading(copy::APPEARANCE_SECTION, palette),
            slider_row(
                copy::CLOCK_SIZE,
                cfg.scale,
                SCALE_MIN..=SCALE_MAX,
                Message::SetScale,
                palette,
            ),
            slider_row(
                copy::BRIGHTNESS,
                cfg.brightness,
                BRIGHTNESS_MIN..=BRIGHTNESS_MAX,
                Message::SetBrightness,
                palette,
            ),
            segmented_three(
                copy::TRANSITION_FLIP,
                cfg.transition_mode == TransitionMode::Flip,
                Message::SetTransitionMode(TransitionMode::Flip),
                copy::TRANSITION_FADE,
                cfg.transition_mode == TransitionMode::Fade,
                Message::SetTransitionMode(TransitionMode::Fade),
                copy::TRANSITION_INSTANT,
                cfg.transition_mode == TransitionMode::Instant,
                Message::SetTransitionMode(TransitionMode::Instant),
                palette,
            ),
        ]
        .spacing(6);

        let displays_section = column![
            section_heading(copy::DISPLAYS_SECTION, palette),
            segmented_two(
                copy::MONITORS_ALL,
                cfg.monitor_mode == MonitorMode::AllDisplays,
                Message::SetMonitorMode(MonitorMode::AllDisplays),
                copy::MONITORS_PRIMARY,
                cfg.monitor_mode == MonitorMode::PrimaryOnly,
                Message::SetMonitorMode(MonitorMode::PrimaryOnly),
                palette,
            ),
            toggle_row(
                copy::OLED_PIXEL_SHIFT,
                cfg.oled_pixel_shift,
                Message::ToggleOledPixelShift,
                palette,
            ),
        ]
        .spacing(6);

        let rail = column![
            time_section,
            horizontal_rule(1).style(move |_| hairline_rule(palette)),
            appearance_section,
            horizontal_rule(1).style(move |_| hairline_rule(palette)),
            displays_section,
        ]
        .spacing(7)
        .width(Length::Fill);

        container(rail)
            .width(Length::FillPortion(42))
            .height(Length::Fill)
            .padding(Padding::from([10, 12]))
            .style(move |_| card_container(palette))
            .into()
    }

    fn view_footer(&self, palette: UiPalette) -> Element<'_, Message> {
        let dirty = self.state.is_dirty();
        let can_reset = self.state.can_reset();
        let can_save = self.state.can_save();
        let is_saving = self.state.is_saving;

        let mut reset_btn = button(
            container(text(copy::RESET).size(12.5))
                .height(Length::Fill)
                .align_y(Alignment::Center),
        )
        .height(Length::Fixed(BUTTON_HEIGHT))
        .padding(Padding::from([0, 12]))
        .style(move |_, status| secondary_button(palette, status));

        if can_reset {
            reset_btn = reset_btn.on_press(Message::ResetChanges);
        }

        let left_indicator: Element<'_, Message> = if dirty && !is_saving {
            let dot_color = palette.status_warning.to_color();
            row![
                reset_btn,
                container(Space::new(7.0, 7.0)).style(move |_| status_dot_container(dot_color)),
                text(copy::UNSAVED_CHANGES)
                    .size(11.5)
                    .color(palette.text_secondary.to_color()),
            ]
            .spacing(7)
            .align_y(Alignment::Center)
            .into()
        } else {
            row![reset_btn].align_y(Alignment::Center).into()
        };

        let os_settings_btn = button(
            container(text(copy::OPEN_OS_SETTINGS).size(12.5))
                .height(Length::Fill)
                .align_y(Alignment::Center),
        )
        .height(Length::Fixed(BUTTON_HEIGHT))
        .padding(Padding::from([0, 12]))
        .style(move |_, status| secondary_button(palette, status))
        .on_press(Message::OpenOsSettings);

        let save_label = if is_saving {
            copy::SAVING
        } else {
            copy::SAVE_AND_APPLY
        };

        let mut save_btn = button(
            container(text(save_label).size(12.5))
                .height(Length::Fill)
                .align_y(Alignment::Center),
        )
        .height(Length::Fixed(BUTTON_HEIGHT))
        .padding(Padding::from([0, 14]))
        .style(move |_, status| primary_button(palette, status));

        if can_save {
            save_btn = save_btn.on_press(Message::SaveAndApply);
        }

        let bar = row![
            left_indicator,
            horizontal_space(),
            os_settings_btn,
            save_btn,
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        container(bar)
            .width(Length::Fill)
            .height(Length::Fixed(52.0))
            .padding(Padding::from([0, 16]))
            .align_y(Alignment::Center)
            .style(move |_| chrome_bar_container(palette))
            .into()
    }
}

fn section_heading<'a>(label: &'a str, palette: UiPalette) -> Element<'a, Message> {
    text(label)
        .size(11.0)
        .color(palette.text_muted.to_color())
        .into()
}

fn toggle_row<'a, F>(
    label: &'a str,
    checked: bool,
    on_toggle: F,
    palette: UiPalette,
) -> Element<'a, Message>
where
    F: Fn(bool) -> Message + 'a,
{
    row![
        text(label)
            .size(12.5)
            .color(palette.text_primary.to_color()),
        horizontal_space(),
        toggler(checked)
            .on_toggle(on_toggle)
            .size(18.0)
            .style(move |_, status| custom_toggler(palette, status)),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn slider_row<'a, F>(
    label: &'a str,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    on_change: F,
    palette: UiPalette,
) -> Element<'a, Message>
where
    F: Fn(u8) -> Message + 'a,
{
    let header = row![
        text(label)
            .size(12.0)
            .color(palette.text_primary.to_color()),
        horizontal_space(),
        text(format!("{value}%"))
            .size(12.0)
            .color(palette.text_secondary.to_color()),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let track = slider(range, value, on_change)
        .step(5u8)
        .height(14.0)
        .style(move |_, status| custom_slider(palette, status));

    column![header, track].spacing(2).width(Length::Fill).into()
}

fn segmented_two<'a>(
    left_label: &'a str,
    left_selected: bool,
    left_msg: Message,
    right_label: &'a str,
    right_selected: bool,
    right_msg: Message,
    palette: UiPalette,
) -> Element<'a, Message> {
    let left_btn = button(
        text(left_label)
            .size(11.5)
            .align_x(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding::from([4, 6]))
    .style(move |_, status| segmented_option_button(palette, left_selected, status))
    .on_press(left_msg);

    let right_btn = button(
        text(right_label)
            .size(11.5)
            .align_x(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding::from([4, 6]))
    .style(move |_, status| segmented_option_button(palette, right_selected, status))
    .on_press(right_msg);

    container(row![left_btn, right_btn].spacing(3).width(Length::Fill))
        .padding(Padding::from(3))
        .width(Length::Fill)
        .style(move |_| segmented_track_container(palette))
        .into()
}

#[allow(clippy::too_many_arguments)]
fn segmented_three<'a>(
    first_label: &'a str,
    first_selected: bool,
    first_msg: Message,
    second_label: &'a str,
    second_selected: bool,
    second_msg: Message,
    third_label: &'a str,
    third_selected: bool,
    third_msg: Message,
    palette: UiPalette,
) -> Element<'a, Message> {
    let first_btn = button(
        text(first_label)
            .size(11.5)
            .align_x(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding::from([4, 4]))
    .style(move |_, status| segmented_option_button(palette, first_selected, status))
    .on_press(first_msg);

    let second_btn = button(
        text(second_label)
            .size(11.5)
            .align_x(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding::from([4, 4]))
    .style(move |_, status| segmented_option_button(palette, second_selected, status))
    .on_press(second_msg);

    let third_btn = button(
        text(third_label)
            .size(11.5)
            .align_x(Alignment::Center)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(Padding::from([4, 4]))
    .style(move |_, status| segmented_option_button(palette, third_selected, status))
    .on_press(third_msg);

    container(
        row![first_btn, second_btn, third_btn]
            .spacing(3)
            .width(Length::Fill),
    )
    .padding(Padding::from(3))
    .width(Length::Fill)
    .style(move |_| segmented_track_container(palette))
    .into()
}
