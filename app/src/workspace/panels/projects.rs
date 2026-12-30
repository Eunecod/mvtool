// app/src/workspace/panels/projects.rs

use gpui_kit::base::IndexPath;
use gpui_kit::component::dock::{BasePanel, Panel, PanelEvent};
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::{ActiveTheme, IconName};
use gpui_kit::*;

use crate::AppState;

pub struct ProjectPanel {
    state: Entity<SelectState<SearchableVec<String>>>,
    focus_handle: FocusHandle,
}

impl ProjectPanel {
    pub fn new(cx: &mut Context<Self>, window: &mut Window) -> Self {
        let (project, index) = ProjectPanel::init_project(cx);

        let state = cx.new(|cx| SelectState::new(project, index, window, cx).searchable(true));

        cx.subscribe_in(&state, window, |_, _, event, _, cx| {
            if let SelectEvent::Confirm(Some(value)) = event {
                AppState::update(cx, |root, _| {
                    for project in root.projects.iter_mut() {
                        project.selected = project.name == *value;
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

    fn init_project(cx: &mut Context<Self>) -> (SearchableVec<String>, Option<IndexPath>) {
        let root = AppState::read(cx);

        let projects = root
            .projects
            .iter()
            .map(|project| project.name.clone())
            .collect::<Vec<_>>();

        let index = root.projects.iter().position(|project| project.selected);

        (
            SearchableVec::new(projects),
            Some(index.map(IndexPath::new).unwrap_or_default()),
        )
    }
}

impl EventEmitter<PanelEvent> for ProjectPanel {}

impl Focusable for ProjectPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl BasePanel for ProjectPanel {
    fn panel_name(&self) -> &'static str {
        "Projects"
    }
}

impl Panel for ProjectPanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Проекты"
    }
}

impl Render for ProjectPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_3()
            .child(div().w_full().h(px(1.0)).bg(cx.theme().border))
            .child(
                Select::new(&self.state)
                    .placeholder("")
                    .icon(IconName::Search),
            )
    }
}
