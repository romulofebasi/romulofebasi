//! Profile content (hand-edited) and stats (refreshed from GitHub).

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Profile {
    pub name: String,
    pub symbol: String,
    pub since: u32,
    /// Shown only on the element tile.
    pub born: u32,
    pub place: String,
    pub headline: [String; 2],
    pub lede: String,
    pub bio: String,
    pub groups: Vec<Group>,
    pub flagships: Vec<Element>,
    pub trace: Vec<Trace>,
    pub platforms: Vec<Platform>,
    pub release_repos: Vec<ReleaseRepo>,
}

#[derive(Deserialize)]
pub struct Group {
    pub key: String,
    pub symbol: String,
    pub label: String,
}

#[derive(Deserialize)]
pub struct Element {
    pub symbol: String,
    pub name: String,
    pub group: String,
    pub pitch: String,
    pub detail: String,
    pub status: String,
    pub public: bool,
}

#[derive(Deserialize)]
pub struct Trace {
    pub symbol: String,
    pub name: String,
    pub group: String,
    pub pitch: String,
}

#[derive(Deserialize)]
pub struct Platform {
    pub name: String,
    pub stack: String,
}

/// A public repository shown as a clickable specimen card.
#[derive(Deserialize)]
pub struct ReleaseRepo {
    pub repo: String,
    pub name: String,
    pub symbol: String,
    pub group: String,
    pub pitch: String,
    pub install: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Stats {
    #[serde(default)]
    pub releases: Vec<Release>,
    #[serde(default)]
    pub contributions: Option<Contributions>,
    /// ISO week of the last refresh, stamped on the hero.
    #[serde(default)]
    pub batch: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Release {
    pub repo: String,
    #[serde(default)]
    pub name: String,
    pub tag: String,
    pub url: String,
    pub date: String,
}

#[derive(Serialize, Deserialize)]
pub struct Contributions {
    pub total: u64,
    pub private: u64,
}
