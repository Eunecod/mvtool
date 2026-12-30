// app/src/globals.rs

use gpui_kit::*;

use mvcore::models::Root;
use mvcore::models::Settings;

#[derive(Clone)]
pub struct AppState(pub Entity<Root>);

impl Global for AppState {}

impl AppState {
    pub fn entity(cx: &App) -> Entity<Root> {
        cx.global::<Self>().0.clone()
    }

    pub fn read(cx: &App) -> &Root {
        cx.global::<Self>().0.read(cx)
    }

    pub fn update<R>(
        cx: &mut App,
        func_update: impl FnOnce(&mut Root, &mut Context<Root>) -> R,
    ) -> R {
        Self::entity(cx).update(cx, |this, cx| {
            let result = func_update(this, cx);
            cx.notify();

            result
        })
    }
}

#[derive(Clone)]
pub struct AppSettings(pub Entity<Settings>);

impl Global for AppSettings {}

impl AppSettings {
    pub fn entity(cx: &App) -> Entity<Settings> {
        cx.global::<Self>().0.clone()
    }

    pub fn read(cx: &App) -> &Settings {
        cx.global::<Self>().0.read(cx)
    }

    pub fn update<R>(
        cx: &mut App,
        func_update: impl FnOnce(&mut Settings, &mut Context<Settings>) -> R,
    ) -> R {
        Self::entity(cx).update(cx, |this, cx| {
            let result = func_update(this, cx);
            cx.notify();

            result
        })
    }
}
