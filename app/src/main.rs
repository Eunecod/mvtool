// app/src/main.rs

//                           |
//            _           _  | [esud] mvtool
//  _____ _ _| |_ ___ ___| | | 30/01/2026
// |     | | |  _| . | . | | |
// |_|_|_|\_/|_| |___|___|_| | Лицензия: MIT / Apache 2.0
//                           |

#[cfg(target_os = "linux")]
use std::sync::Arc;

use std::borrow::Cow;

use gpui_kit::assets::{Assets, IconName};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::global_state::GlobalState;
use gpui_kit::component::menu::AppMenuBar;
use gpui_kit::component::set_locale;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::component::{Sizable, TitleBar};
use gpui_kit::*;

use mvcore::Log;
use mvcore::events::init_broadcast;
use mvcore::models::Root;
use mvcore::persistence::JsonStore;

use updater::Updater;

mod dialogs;
mod globals;
mod workspace;

use globals::*;
use workspace::*;

use crate::dialogs::AboutDialog;
use crate::dialogs::SettingsDialog;
use crate::dialogs::UpdateDialog;

actions!(
    mvtool,
    [
        PluginManagerAction,
        SettingsAction,
        QuitAction,
        CheckUpdateAction,
        AboutAction
    ]
);

struct BootstrapView {
    workspace: Entity<Workspace>,
    menu: Entity<AppMenuBar>,
}

impl BootstrapView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        window.set_window_title("mvtool");
        GlobalState::update_global(cx, |this, _| {
            this.set_app_menus(
                vec![
                    Menu {
                        name: "Файл".into(),
                        items: vec![
                            MenuItem::action("Менеджер плагинов", PluginManagerAction),
                            MenuItem::action("Настройки", SettingsAction),
                            MenuItem::separator(),
                            MenuItem::action("Выход", QuitAction),
                        ],
                        disabled: false,
                    },
                    Menu {
                        name: "Справка".into(),
                        items: vec![
                            MenuItem::action("Проверить обновления", CheckUpdateAction),
                            MenuItem::separator(),
                            MenuItem::action("Что это?!", AboutAction),
                        ],
                        disabled: false,
                    },
                ]
                .into_iter()
                .map(Menu::owned)
                .collect(),
            )
        });

        let menu = AppMenuBar::new(cx);
        let workspace = cx.new(|cx| Workspace::new(window, cx));

        Self { workspace, menu }
    }

    fn on_settings(&mut self, _: &SettingsAction, window: &mut Window, cx: &mut Context<Self>) {
        SettingsDialog::open(window, cx);
    }

    fn on_about(&mut self, _: &AboutAction, window: &mut Window, cx: &mut Context<Self>) {
        AboutDialog::open(window, cx);
    }

    fn on_exit(&mut self, _: &QuitAction, _: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }
}

impl Render for BootstrapView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .on_action(cx.listener(Self::on_settings))
            .on_action(cx.listener(Self::on_about))
            .on_action(cx.listener(Self::on_exit))
            .child(
                TitleBar::new()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(self.menu.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .child(
                                Button::new("github")
                                    .small()
                                    .ghost()
                                    .icon(IconName::Github)
                                    .on_click(move |_, _, cx| {
                                        cx.open_url("https://github.com/Eunecod/mvtool-tui");
                                    }),
                            ),
                    ),
            )
            .child(div().flex_1().w_full().child(self.workspace.clone()))
    }
}

fn main() {
    set_locale("ru");

    init_broadcast();

    application().with_assets(Assets).run(|cx| {
        init(cx);

        match cx.text_system().add_fonts(vec![Cow::Borrowed(
            include_bytes!("../assets/font/mvtool-bold.ttf").as_slice(),
        )]) {
            Ok(()) => (),
            Err(error) => panic!("Failed load font: {error}"),
        }

        match JsonStore::new("mvtool.json".into()).load() {
            Ok(setting) => {
                let entity = cx.new(|_| setting);
                cx.set_global(AppSettings(entity));
            }
            Err(error) => {
                Log::error(error.to_string());
            }
        }

        let settings = AppSettings::read(cx).clone();
        {
            match settings.theme.as_str() {
                "Dark" => Theme::change(ThemeMode::Dark, None, cx),
                "Light" => Theme::change(ThemeMode::Light, None, cx),
                _ => (),
            }

            Theme::update(cx, |theme| {
                // theme.font_size = px(18.0);
                theme.font_family = "Cascadia Mono".into();
            });

            if settings.try_update {
                cx.spawn(async move |cx| {
                    let updater = match Updater::new(settings.url_repository).await {
                        Ok(updater) => updater,
                        Err(error) => {
                            Log::warning(error.to_string());
                            return;
                        }
                    };

                    cx.update(|cx| {
                        if let Some(window) = cx.active_window() {
                            let _ = window.update(cx, |_, window, cx| {
                                UpdateDialog::open(
                                    updater.tag_name().into(),
                                    updater.body().into(),
                                    window,
                                    cx,
                                );
                            });
                        }
                    });
                })
                .detach();
            }
        }

        let window_options = {
            #[allow(unused_mut)]
            let mut options = WindowOptions {
                titlebar: Some(TitleBar::title_bar_options()),
                app_owns_titlebar_drag: true,
                ..Default::default()
            };

            #[cfg(target_os = "linux")]
            {
                let icon = match image::load_from_memory(include_bytes!("../assets/icon.ico")) {
                    Ok(img) => img.to_rgba8(),
                    Err(error) => panic!("Failed decoded icon: {error}"),
                };
                options.icon = Some(Arc::new(icon));
            }

            options
        };

        let repository = JsonStore::new("setting.json".into());
        let root = match repository.load() {
            Ok(root) => root,
            Err(error) => {
                Log::error(error.to_string());
                Root { projects: vec![] }
            }
        };

        let entity = cx.new(|_| root);
        cx.set_global(AppState(entity));

        open_window(window_options, cx, |window, cx| {
            cx.new(|cx| BootstrapView::new(window, cx))
        })
        .detach_and_log_err(cx);

        cx.on_app_quit(move |cx| {
            let _ = repository.save(AppState::read(cx));
            async {}
        })
        .detach();
    });
}
