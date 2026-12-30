// app/src/workspace/panels/scripts.rs

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::dock::{BasePanel, Panel, PanelEvent};
use gpui_kit::component::{ActiveTheme, IconName};
use gpui_kit::*;

use mvcore::models::Script;

use crate::AppState;

pub struct ScriptsPanel {
    state: Vec<Script>,
    focus_handle: FocusHandle,
}

impl ScriptsPanel {
    pub fn new(cx: &mut Context<Self>, window: &mut Window) -> Self {
        let state = Self::init_script(cx);

        cx.observe_in(&AppState::entity(cx), window, |this, _, _, cx| {
            this.state = ScriptsPanel::init_script(cx);
            cx.notify();
        })
        .detach();

        Self {
            state,
            focus_handle: cx.focus_handle(),
        }
    }

    fn init_script(cx: &mut Context<Self>) -> Vec<Script> {
        let root = AppState::read(cx);

        root.projects
            .iter()
            .find(|project| project.selected)
            .and_then(|project| {
                project
                    .configures
                    .iter()
                    .find(|configure| configure.selected)
            })
            .map(|configure| configure.scripts.clone())
            .unwrap_or(vec![])
    }
}

impl EventEmitter<PanelEvent> for ScriptsPanel {}

impl Focusable for ScriptsPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl BasePanel for ScriptsPanel {
    fn panel_name(&self) -> &'static str {
        "Scripts"
    }
}

impl Panel for ScriptsPanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Скрипты"
    }
}

impl Render for ScriptsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_3()
            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
            .child(
                v_flex()
                    .gap_2()
                    .w_full()
                    .children(self.state.iter().enumerate().map(|(index, script)| {
                        let command = script.command.clone();
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .child(div().flex_1().truncate().child(script.name.to_string()))
                            .child(
                                Button::new(("script-button", index))
                                    .primary()
                                    .icon(IconName::Play)
                                    .flex_shrink_0()
                                    .on_click(move |_, _, _| {
                                        println!("Call: {}", command);
                                    }),
                            )
                    })),
            )
    }
}
