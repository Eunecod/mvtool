// lib/mvcore/src/models/settings.rs

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct Settings {
    pub url_repository: String,
    pub try_update: bool,
    pub theme: String,
}
