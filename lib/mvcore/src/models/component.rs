// lib/mvcore/src/models/component.rs

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct Component {
    pub name: String,
    pub selected: bool,
}
