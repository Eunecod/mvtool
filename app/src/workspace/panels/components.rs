// app/src/workspace/panels/components.rs

use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::dock::{BasePanel, Panel, PanelEvent};
use gpui_kit::*;

use mvcore::models::Component;

use crate::AppState;

pub struct ComponentsPanel {
    state: Vec<Component>,
    focus_handle: FocusHandle,
}

impl ComponentsPanel {
    pub fn new(cx: &mut Context<Self>, window: &mut Window) -> Self {
        let state = Self::init_component(cx);

        cx.observe_in(&AppState::entity(cx), window, |this, _, _, cx| {
            this.state = ComponentsPanel::init_component(cx);
            cx.notify();
        })
        .detach();

        Self {
            state,
            focus_handle: cx.focus_handle(),
        }
    }

    fn init_component(cx: &mut Context<Self>) -> Vec<Component> {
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
            .map(|configure| configure.components.clone())
            .unwrap_or(vec![])
    }
}

impl EventEmitter<PanelEvent> for ComponentsPanel {}

impl Focusable for ComponentsPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl BasePanel for ComponentsPanel {
    fn panel_name(&self) -> &'static str {
        "Components"
    }
}

impl Panel for ComponentsPanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Компоненты"
    }
}

impl Render for ComponentsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_3()
            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
            .child(v_flex().gap_2().children(self.state.iter().enumerate().map(
                |(index, component)| {
                    Checkbox::new(("component-checkbox", index))
                        .label(component.name.to_string())
                        .checked(component.selected)
                        .on_click(cx.listener(move |_, checked, _, cx| {
                            AppState::update(cx, |root, _| {
                                if let Some(component) = root
                                    .projects
                                    .iter_mut()
                                    .find(|project| project.selected)
                                    .and_then(|project| {
                                        project
                                            .configures
                                            .iter_mut()
                                            .find(|configure| configure.selected)
                                    })
                                    .and_then(|configure| configure.components.get_mut(index))
                                {
                                    component.selected = *checked;
                                }
                            });
                        }))
                },
            )))
    }
}
