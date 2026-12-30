// app/src/workspace.rs

use std::sync::Arc;

use gpui_kit::component::dock::{
    DockArea, DockAreaState, DockEvent, DockLayout, DockSkin, PanelHandle, panel_handle,
    register_panel,
};
use gpui_kit::*;

use mvcore::log::*;
use mvcore::persistence::JsonStore;

mod panels;
use panels::*;

const VERSION_DOCK: usize = 1;

pub struct Workspace {
    dock_area: Entity<DockArea>,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        Workspace::register_panels(cx);

        let (dock_area, dock_skin) =
            DockSkin::dock_area("main-dock", Some(VERSION_DOCK), window, cx);
        dock_skin.set_toggle_button_visible(false, cx);

        let repository: JsonStore<DockAreaState> = JsonStore::new("config.json".into());

        let mut loaded = false;
        match repository.load() {
            Ok(state) if state.version == Some(VERSION_DOCK) => {
                if let Err(error) = dock_area.update(cx, |area, cx| area.load(state, window, cx)) {
                    Log::error(error.to_string());
                } else {
                    loaded = true;
                }
            }
            Ok(_) => {}
            Err(error) => {
                Log::error(error.to_string());
            }
        }

        if !loaded {
            let layout = Workspace::default_layout(window, cx);
            dock_area.update(cx, |area, cx| {
                area.set_center(layout, window, cx);
            });
        }

        cx.subscribe(&dock_area, move |dock, event: &DockEvent, cx| {
            if matches!(event, DockEvent::LayoutChanged) {
                let state = dock.read(cx).dump(cx);
                let _ = repository.save(&state);
            }
        })
        .detach();

        Self { dock_area }
    }

    fn register_panels(cx: &mut App) {
        register_panel(cx, "Projects", |_state, window, cx| {
            panel_handle(cx.new(|cx| ProjectPanel::new(cx, window)))
        });
        register_panel(cx, "Configures", |_state, window, cx| {
            panel_handle(cx.new(|cx| ConfiguresPanel::new(cx, window)))
        });
        register_panel(cx, "Components", |_state, window, cx| {
            panel_handle(cx.new(|cx| ComponentsPanel::new(cx, window)))
        });
        register_panel(cx, "Scripts", |_state, window, cx| {
            panel_handle(cx.new(|cx| ScriptsPanel::new(cx, window)))
        });
        register_panel(cx, "Console", |_state, _window, cx| {
            panel_handle(cx.new(ConsolePanel::new))
        });
    }

    fn default_layout(window: &mut Window, cx: &mut App) -> DockLayout {
        DockLayout::v_split()
            .child(
                DockLayout::h_split()
                    .child(
                        DockLayout::v_split()
                            .child(
                                DockLayout::tabs().panel_view(
                                    Arc::new(PanelHandle::new(
                                        cx.new(|cx| ProjectPanel::new(cx, window)),
                                    )),
                                    cx,
                                ),
                                None,
                            )
                            .child(
                                DockLayout::tabs().panel_view(
                                    Arc::new(PanelHandle::new(
                                        cx.new(|cx| ConfiguresPanel::new(cx, window)),
                                    )),
                                    cx,
                                ),
                                None,
                            ),
                        None,
                    )
                    .child(
                        DockLayout::tabs().panel_view(
                            Arc::new(PanelHandle::new(
                                cx.new(|cx| ComponentsPanel::new(cx, window)),
                            )),
                            cx,
                        ),
                        None,
                    )
                    .child(
                        DockLayout::tabs().panel_view(
                            Arc::new(PanelHandle::new(cx.new(|cx| ScriptsPanel::new(cx, window)))),
                            cx,
                        ),
                        None,
                    ),
                None,
            )
            .child(
                DockLayout::tabs()
                    .panel_view(Arc::new(PanelHandle::new(cx.new(ConsolePanel::new))), cx),
                Some(px(200.0)),
            )
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.dock_area.clone()
    }
}
