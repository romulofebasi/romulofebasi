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
    pub groups: Vec<Group>,
    pub flagships: Vec<Element>,
    pub trace: Vec<Trace>,
    pub forging: String,
    pub platforms: Vec<Platform>,
    pub structure_note: String,
    pub release_repos: Vec<ReleaseRepo>,
    #[serde(default)]
    pub exclude_from_languages: Vec<String>,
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
pub struct ReleaseRepo {
    pub repo: String,
    pub name: String,
    pub group: String,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Stats {
    #[serde(default)]
    pub languages: Vec<(String, u64)>,
    #[serde(default)]
    pub releases: Vec<Release>,
    #[serde(default)]
    pub contributions: Option<Contributions>,
    /// Month of the last language refresh, shown on the spectrum.
    #[serde(default)]
    pub refreshed: String,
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
    pub year: i32,
    pub total: u64,
    pub private: u64,
}

#[derive(Deserialize)]
pub struct Platform {
    pub name: String,
    pub stack: String,
    pub group: String,
    #[serde(default)]
    pub star: bool,
}
