// lib/mvcore/src/models/script.rs

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct Script {
    pub name: String,
    pub command: String,
}
