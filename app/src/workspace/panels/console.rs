// app/src/workspace/panels/console.rs

use std::rc::Rc;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

use gpui_kit::base::VirtualListScrollHandle;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::dock::{BasePanel, Panel, PanelEvent};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, v_virtual_list};
use gpui_kit::*;

use mvcore::events::*;
use mvcore::log::*;

const CONSOLE_CAPACITY: usize = 100;
const ROW_WIDTH: f32 = 200.0;
const ROW_HEIGHT: f32 = 30.0;

const COLOR_MESSAGE: u32 = 0x80B2FF;
const COLOR_SUCCESS: u32 = 0x00ff00;
const COLOR_WARNING: u32 = 0xffcc00;
const COLOR_ERROR: u32 = 0xff3333;

// TODO: вынести в другой файл?
struct LogView {
    pub logs: Vec<Log>,
    item_sizes: Rc<Vec<Size<Pixels>>>,
    scroll_handle: VirtualListScrollHandle,
}

impl LogView {
    fn new() -> Self {
        let logs = Vec::with_capacity(CONSOLE_CAPACITY);
        let item_sizes = Rc::new(Vec::with_capacity(CONSOLE_CAPACITY));

        Self {
            logs,
            item_sizes,
            scroll_handle: VirtualListScrollHandle::new(),
        }
    }

    fn sync(&mut self) {
        self.item_sizes = Rc::new(vec![size(px(ROW_WIDTH), px(ROW_HEIGHT)); self.logs.len()]);
    }
}

impl Render for LogView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_virtual_list(
            cx.entity().clone(),
            "logs",
            self.item_sizes.clone(),
            |this, visible_range, _, _| {
                visible_range
                    .into_iter()
                    .map(|ix| {
                        let log = &this.logs[ix];
                        let (color, prefix) = match log.level {
                            Level::Message => (rgb(COLOR_MESSAGE), "[message]: "),
                            Level::Success => (rgb(COLOR_SUCCESS), "[success]: "),
                            Level::Warning => (rgb(COLOR_WARNING), "[warning]: "),
                            Level::Error => (rgb(COLOR_ERROR), "[ error ]: "),
                        };

                        div()
                            .h(px(ROW_HEIGHT))
                            .w_full()
                            .flex()
                            .items_center()
                            .overflow_y_scrollbar()
                            .child(div().text_color(color).child(prefix))
                            .child(div().flex_1().child(log.message.clone()))
                    })
                    .collect()
            },
        )
        .track_scroll(&self.scroll_handle)
    }
}

pub struct ConsolePanel {
    log_view: Entity<LogView>,
    auto_scroll: bool,
    focus_handle: FocusHandle,
}

impl ConsolePanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let this = Self {
            log_view: cx.new(|_| LogView::new()),
            auto_scroll: true,
            focus_handle: cx.focus_handle(),
        };

        let rx = take_receiver().expect("Failed take receiver for console");
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;

                let mut batch: Vec<Log> = Vec::new();
                loop {
                    match rx.try_recv() {
                        Ok(Event::Devent(log)) => batch.push(log),
                        Ok(_) => (),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => return,
                    }
                }

                if batch.is_empty() {
                    continue;
                }

                let _ = this.update(cx, |this, cx| {
                    for log in batch {
                        this.push_log(cx, log);
                    }
                    cx.notify();
                });
            }
        })
        .detach();

        this
    }

    pub fn push_log(&mut self, cx: &mut Context<Self>, log: Log) {
        let auto_scroll = self.auto_scroll;

        self.log_view.update(cx, |view, cx| {
            if view.logs.len() >= CONSOLE_CAPACITY {
                view.logs.remove(0);
            }

            view.logs.push(log);

            view.sync();

            if auto_scroll {
                view.scroll_handle.scroll_to_bottom();
            }

            cx.notify();
        });
    }

    pub fn clear_log(&mut self, cx: &mut Context<Self>) {
        self.log_view.update(cx, |view, cx| {
            view.logs.clear();
            view.sync();

            cx.notify();
        });
    }
}

impl EventEmitter<PanelEvent> for ConsolePanel {}

impl Focusable for ConsolePanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl BasePanel for ConsolePanel {
    fn panel_name(&self) -> &'static str {
        "Console"
    }
}

impl Panel for ConsolePanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Консоль"
    }
}

impl Render for ConsolePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_3()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_3()
                    .child(
                        Button::new("clear")
                            .primary()
                            .label("Очистить")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.clear_log(cx);
                            })),
                    ),
            )
            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
            .child(div().flex_1().w_full().child(self.log_view.clone()))
    }
}
