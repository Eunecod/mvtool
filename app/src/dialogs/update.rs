// app/src/dialogs/update.rs

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme, Sizable, TitleBar, h_flex, v_flex};
use gpui_kit::*;

const WINDOW_WIDTH_PX: f32 = 720.0;
const WINDOW_HEIGHT_PX: f32 = 480.0;

pub struct UpdateDialog {
    version: SharedString,
    notes: SharedString,
}

impl UpdateDialog {
    pub fn open(version: SharedString, notes: SharedString, window: &mut Window, cx: &mut App) {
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
            window.set_window_title("Доступно обновление");
            cx.new(|_| UpdateDialog { version, notes })
        })
        .detach_and_log_err(cx);
    }
}

impl Render for UpdateDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(
                TitleBar::new()
                    .window_controls(false)
                    .child(div().text_sm().child("Обновление"))
                    .child(
                        div()
                            .pr_2()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new("close")
                                    .small()
                                    .ghost()
                                    .icon(IconName::Close)
                                    .on_click(|_, window, _| window.remove_window()),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .p_4()
                    .child(
                        v_flex()
                            .child(format!(
                                "Доступна новая версия {}. Хотите скачать?",
                                self.version
                            ))
                            .child("Информация о релизе:"),
                    )
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .p_3()
                            .rounded_md()
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().secondary)
                            .child(
                                TextView::markdown("update-notes", self.notes.clone())
                                    .scrollable(true),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .flex_none()
                    .justify_end()
                    .gap_2()
                    .px_4()
                    .py_3()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(
                        Button::new("cancel")
                            .label("Отмена")
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(Button::new("update").primary().label("Обновить").on_click(
                        cx.listener(|_, _, _, cx| {
                            cx.notify();
                        }),
                    )),
            )
    }
}
