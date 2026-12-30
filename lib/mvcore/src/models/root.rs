// lib/mvcore/src/models/root.rs

use serde::{Deserialize, Serialize};

use crate::models::Project;

#[derive(Deserialize, Serialize, Clone)]
pub struct Root {
    pub projects: Vec<Project>,
}
