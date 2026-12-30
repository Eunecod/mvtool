// lib/mvcore/src/events.rs

use std::sync::{Mutex, OnceLock, mpsc};

use crate::log::*;

pub enum Event {
    Devent(Log),
    Update,
}

static TX: OnceLock<mpsc::Sender<Event>> = OnceLock::new();
static RX: OnceLock<Mutex<Option<mpsc::Receiver<Event>>>> = OnceLock::new();

pub fn init_broadcast() {
    let (tx, rx) = mpsc::channel();

    TX.set(tx).ok();
    RX.set(Mutex::new(Some(rx))).ok();
}

pub fn take_receiver() -> Option<mpsc::Receiver<Event>> {
    RX.get()?.lock().unwrap().take()
}

#[inline]
pub(crate) fn devent(log: Log) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(Event::Devent(log));
    }
}

// TODO: Ready and start update mvtool
// #[inline]
// #[warn(dead_code)]
// pub(crate) fn update() {
//     if let Some(tx) = TX.get() {
//         let _ = tx.send(Event::Update);
//     }
// }
