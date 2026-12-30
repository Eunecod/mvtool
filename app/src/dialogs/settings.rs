// app/src/dialogs/settings.rs

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::setting::{
    SelectIndex, SettingField, SettingGroup, SettingItem, SettingPage, Settings as SettingsView,
    SettingsState,
};
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Sizable, TitleBar};
use gpui_kit::*;

use mvcore::log::Log;
use mvcore::models::Settings;
use mvcore::persistence::JsonStore;

use crate::globals::AppSettings;

const WINDOW_WIDTH_PX: f32 = 1024.0;
const WINDOW_HEIGHT_PX: f32 = 720.0;

pub struct SettingsDialog {
    settings_state: Entity<SettingsState>,
    snapshot: Option<Settings>,
}

impl SettingsDialog {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        let settings_state = cx.new(|cx| SettingsState::new(window, cx));
        let snapshot = Some(AppSettings::read(cx).clone());

        Self {
            settings_state,
            snapshot,
        }
    }

    pub fn open(window: &mut Window, cx: &mut App) {
        let bounds = Bounds::centered_at(
            window.bounds().center(),
            size(px(WINDOW_WIDTH_PX), px(WINDOW_HEIGHT_PX)),
        );

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitleBar::title_bar_options()),
            kind: WindowKind::Dialog,
            app_owns_titlebar_drag: true,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        };

        open_window(options, cx, |window, cx| {
            window.set_window_title("Настройки");
            cx.new(|cx| {
                let settings = SettingsDialog::new(window, cx);
                settings.select_page(0, cx);

                settings
            })
        })
        .detach_and_log_err(cx);
    }

    pub fn select_page(&self, page_ix: usize, cx: &mut Context<Self>) {
        self.settings_state.update(cx, |state, cx| {
            state.set_selected_index(
                SelectIndex {
                    page_ix,
                    group_ix: None,
                },
                cx,
            )
        });
    }

    fn build(&self, _: &App) -> SettingsView {
        SettingsView::new("app-settings")
            .state(&self.settings_state)
            .sidebar_width(px(300.0))
            .sidebar_size_range(px(300.0)..px(300.0))
            .pages(vec![Self::page_update(), Self::page_appearance()])
    }

    fn page_update() -> SettingPage {
        SettingPage::new("Параметры обновления")
            .default_open(true)
            .resettable(true)
            .group(SettingGroup::new().items(vec![
                SettingItem::new(
                    "Адрес репозитория:",
                    SettingField::input(
                        |cx: &App| AppSettings::read(cx).url_repository.clone().into(),
                        |val: SharedString, cx: &mut App| {
                            AppSettings::update(cx, |settings, _| {
                                settings.url_repository = val.to_string();
                            });
                        },
                    )
                    .default_value(
                        "https://api.github.com/repos/Eunecod/mvtool-tui/releases/latest",
                    ),
                )
                .layout(Axis::Vertical)
                .keywords(["url", "repository", "репозиторий", "адрес"]),
                SettingItem::new(
                    "Проверять обновления при запуске",
                    SettingField::checkbox(
                        |cx: &App| AppSettings::read(cx).try_update,
                        |val: bool, cx: &mut App| {
                            AppSettings::update(cx, |settings, _| {
                                settings.try_update = val;
                            });
                        },
                    )
                    .default_value(true),
                )
                .keywords(["try", "update", "обновления", "запуск"]),
            ]))
    }

    fn page_appearance() -> SettingPage {
        SettingPage::new("Внешний вид").resettable(false).group(
            SettingGroup::new().item(
                SettingItem::new(
                    "Цветовая тема",
                    SettingField::dropdown(
                        vec![
                            ("Dark".into(), "Темная".into()),
                            ("Light".into(), "Светлая".into()),
                        ],
                        |cx: &App| AppSettings::read(cx).theme.clone().into(),
                        |val: SharedString, cx: &mut App| {
                            AppSettings::update(cx, |settings, cx| {
                                settings.theme = val.to_string();
                                Self::apply_theme(&settings.theme.to_string(), cx);
                            });
                        },
                    )
                    .default_value(SharedString::from("Темная")),
                )
                .keywords(["theme", "color", "цветовая", "тема"]),
            ),
        )
    }

    fn apply_theme(theme: &str, cx: &mut App) {
        match theme {
            "Dark" => Theme::change(ThemeMode::Dark, None, cx),
            "Light" => Theme::change(ThemeMode::Light, None, cx),
            _ => (),
        }
    }

    fn save(cx: &App) {
        let settings = JsonStore::new("mvtool.json".into());
        if let Err(error) = settings.save(AppSettings::read(cx)) {
            Log::error(format!(
                "При применении настроек произошла ошибка: {}",
                error
            ));
        }
    }
}

impl Render for SettingsDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                TitleBar::new()
                    .window_controls(false)
                    .child(div().text_sm().child("О программе"))
                    .child(
                        div()
                            .pr_2()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(
                                Button::new("close")
                                    .small()
                                    .ghost()
                                    .icon(IconName::Close)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        if let Some(origins) = this.snapshot.take() {
                                            Self::apply_theme(&origins.theme, cx);
                                            AppSettings::update(cx, |settings, _| {
                                                *settings = origins
                                            });
                                        }
                                        window.remove_window();
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .p_4()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap_4()
                    .child(
                        div()
                            .id("settings-scroll-zone")
                            .flex_1()
                            .w_full()
                            .child(self.build(cx)),
                    )
                    .child(div().w_full().flex().justify_end().child(
                        Button::new("apply").primary().label("Применить").on_click(
                            |_, window, cx| {
                                Self::save(cx);
                                window.remove_window();
                            },
                        ),
                    )),
            )
    }
}
