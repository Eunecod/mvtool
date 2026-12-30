// lib/mvcore/src/models/project.rs

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::models::Configure;

#[derive(Deserialize, Serialize, Clone)]
pub struct Project {
    pub destination_path: PathBuf,
    pub name: String,
    pub configures: Vec<Configure>,
    pub selected: bool,
}
