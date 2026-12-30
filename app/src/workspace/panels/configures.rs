// app/src/workspace/panels/configures.rs

use gpui_kit::base::IndexPath;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::dock::{BasePanel, Panel, PanelEvent};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::{ActiveTheme, IconName};
use gpui_kit::*;

use crate::AppState;

pub struct ConfiguresPanel {
    state: Entity<SelectState<SearchableVec<String>>>,
    focus_handle: FocusHandle,
}

impl ConfiguresPanel {
    pub fn new(cx: &mut Context<Self>, window: &mut Window) -> Self {
        let (configure, index) = ConfiguresPanel::init_configure(cx);

        let state = cx.new(|cx| SelectState::new(configure, index, window, cx).searchable(true));

        cx.observe_in(&AppState::entity(cx), window, |this, _, window, cx| {
            let (configures, index) = ConfiguresPanel::init_configure(cx);

            this.state.update(cx, |state, cx| {
                state.set_items(configures, window, cx);
                state.set_selected_index(index, window, cx);

                cx.notify();
            });
        })
        .detach();

        cx.subscribe_in(&state, window, |_, _, event, _, cx| {
            if let SelectEvent::Confirm(Some(value)) = event {
                AppState::update(cx, |root, _| {
                    for project in root.projects.iter_mut() {
                        if project.selected {
                            for configure in project.configures.iter_mut() {
                                configure.selected = configure.name == *value;
                            }
                        }
                    }
                });

                cx.notify();
            }
        })
        .detach();

        Self {
            state,
            focus_handle: cx.focus_handle(),
        }
    }

    fn init_configure(cx: &mut Context<Self>) -> (SearchableVec<String>, Option<IndexPath>) {
        let root = AppState::read(cx);

        let (project_index, configure) = root
            .projects
            .iter()
            .enumerate()
            .find(|(_, project)| project.selected)
            .map(|(index, project)| {
                (
                    index,
                    project
                        .configures
                        .iter()
                        .map(|configure| configure.name.to_string())
                        .collect::<Vec<_>>(),
                )
            })
            .unwrap_or((0, Vec::new()));

        let index = root.projects.get(project_index).and_then(|project| {
            project
                .configures
                .iter()
                .position(|configure| configure.selected)
        });

        (
            SearchableVec::new(configure),
            Some(index.map(IndexPath::new).unwrap_or_default()),
        )
    }
}

impl EventEmitter<PanelEvent> for ConfiguresPanel {}

impl Focusable for ConfiguresPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl BasePanel for ConfiguresPanel {
    fn panel_name(&self) -> &'static str {
        "Configures"
    }
}

impl Panel for ConfiguresPanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Конфигурации"
    }
}

impl Render for ConfiguresPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_3()
            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        Select::new(&self.state)
                            .placeholder("")
                            .icon(IconName::Search)
                            .w_full(),
                    )
                    .child(
                        Checkbox::new("clean_destination")
                            .label("Очистить директорию")
                            .checked({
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
                                    .map(|configure| configure.clean_destination)
                                    .unwrap_or(false)
                            })
                            .on_change(cx.listener(|_, checked, _, cx| {
                                AppState::update(cx, |root, _| {
                                    if let Some(configure) = root
                                        .projects
                                        .iter_mut()
                                        .find(|project| project.selected)
                                        .and_then(|project| {
                                            project
                                                .configures
                                                .iter_mut()
                                                .find(|configure| configure.selected)
                                        })
                                    {
                                        configure.clean_destination = *checked;
                                    }
                                });
                            })),
                    ),
            )
    }
}
