// lib/mvcore/src/log.rs

use std::borrow::Cow;

use crate::events::devent;

pub enum Level {
    Message,
    Success,
    Warning,
    Error,
}

pub struct Log {
    pub message: Cow<'static, str>,
    pub level: Level,
}

impl Log {
    pub fn message(message: impl Into<Cow<'static, str>>) {
        devent(Self {
            message: message.into(),
            level: Level::Message,
        });
    }

    pub fn success(message: impl Into<Cow<'static, str>>) {
        devent(Self {
            message: message.into(),
            level: Level::Success,
        });
    }

    pub fn warning(message: impl Into<Cow<'static, str>>) {
        devent(Self {
            message: message.into(),
            level: Level::Warning,
        });
    }

    pub fn error(message: impl Into<Cow<'static, str>>) {
        devent(Self {
            message: message.into(),
            level: Level::Error,
        });
    }
}
