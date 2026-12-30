// lib/mvcore/src/models/release.rs

use serde::Deserialize;

use crate::models::Asset;

#[derive(Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub assets: Vec<Asset>,
    pub html_url: String,
    pub body: String,
}
