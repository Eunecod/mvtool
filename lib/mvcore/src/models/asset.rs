// lib/mvcore/src/models/asset.rs

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}
