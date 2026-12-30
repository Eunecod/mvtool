// app/src/dialogs/about.rs

use gpui::{div, px, size};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable, TitleBar};
use gpui_kit::*;

const BANNER_LINES: [&str; 8] = [
    "                                    888                     888             ",
    "                                    888                     888             ",
    "                                    888                     888             ",
    "             88888b.d88b.  888  888 888888 .d88b.   .d88b.  888             ",
    "             888 '888 '88b 888  888 888   d88''88b d88''88b 888             ",
    "             888  888  888 Y88  88P 888   888  888 888  888 888             ",
    "             888  888  888  Y8bd8P  Y88b. Y88..88P Y88..88P 888             ",
    "             888  888  888   Y88P    'Y888 'Y88P'   'Y88P'  888             ",
];

const MONO_FONT: &str = "Consolas";

const WINDOW_WIDTH_PX: f32 = 720.0;
const WINDOW_HEIGHT_PX: f32 = 620.0;

pub struct AboutDialog {}

impl AboutDialog {}

impl AboutDialog {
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
            window.set_window_title("О программе");
            cx.new(|_| AboutDialog {})
        })
        .detach_and_log_err(cx);
    }
}

impl Render for AboutDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .text_color(cx.theme().foreground)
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
                                    .on_click(|_, window, _| {
                                        window.remove_window();
                                    }),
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
                            .font_family(MONO_FONT)
                            .font_weight(FontWeight::BOLD)
                            .flex()
                            .flex_col()
                            .items_center()
                            .whitespace_nowrap()
                            .children(BANNER_LINES.iter().map(|line| div().child(*line))),
                    )
                    .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .justify_center()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_lg()
                                            .child(format!("mvtool v{}", "3.0.0")),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("[esud] 30.01.2026 | MIT / Apache 2.0"),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child("Инструмент на базе Rust для автоматизации рабочего процесса")
                                    .child("и выполнения вспомогательных сценариев."),
                            ),
                    )
                    .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
                    .child(
                        div().w_full().flex().justify_end().child(
                            Button::new("done")
                                .primary()
                                .label("Закрыть")
                                .on_click(|_, window, _| {
                                    window.remove_window();
                                }),
                        ),
                    ),
            )
    }
}
