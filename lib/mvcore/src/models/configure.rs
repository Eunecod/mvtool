// lib/mvcore/src/models/configure.rs

use serde::{Deserialize, Serialize};

use crate::models::Component;
use crate::models::Script;

#[derive(Deserialize, Serialize, Clone)]
pub struct Configure {
    pub name: String,
    pub source_path: String,
    pub extension_mask: Vec<String>,
    pub components: Vec<Component>,
    pub scripts: Vec<Script>,
    pub clean_destination: bool,
    pub selected: bool,
}
