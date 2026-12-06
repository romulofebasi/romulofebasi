//! Refreshes `data/stats.json` from the GitHub API.
//!
//! Everything here is readable with the workflow's own GITHUB_TOKEN: public
//! releases and the contribution calendar for the last twelve months. A field
//! that fails to refresh keeps its cached value, so a bad API day never
//! breaks the page.

use std::time::Duration;

use serde_json::{Value, json};
use time::OffsetDateTime;
use ureq::Agent;

use crate::model::{Contributions, Profile, Release, Stats};

const USER: &str = "romulofebasi";
const API: &str = "https://api.github.com";

struct Client {
    agent: Agent,
    token: Option<String>,
}

impl Client {
    fn new() -> Self {
        let agent: Agent = Agent::config_builder().timeout_global(Some(Duration::from_secs(20))).build().into();
        let token = std::env::var("GH_TOKEN").or_else(|_| std::env::var("GITHUB_TOKEN")).ok().filter(|t| !t.is_empty());
        Client { agent, token }
    }

    fn get(&self, path: &str) -> Result<Value, String> {
        let mut req = self
            .agent
            .get(&format!("{API}/{path}"))
            .header("Accept", "application/vnd.github+json")
            .header("User-Agent", "profile-builder");
        if let Some(t) = &self.token {
            req = req.header("Authorization", &format!("Bearer {t}"));
        }
        req.call().map_err(|e| format!("{path}: {e}"))?.body_mut().read_json().map_err(|e| e.to_string())
    }

    fn graphql(&self, query: &str) -> Result<Value, String> {
        let mut req = self.agent.post(&format!("{API}/graphql")).header("User-Agent", "profile-builder");
        if let Some(t) = &self.token {
            req = req.header("Authorization", &format!("Bearer {t}"));
        }
        req.send_json(json!({ "query": query }))
            .map_err(|e| format!("graphql: {e}"))?
            .body_mut()
            .read_json()
            .map_err(|e| e.to_string())
    }
}

pub fn refresh(profile: &Profile, stats: &mut Stats) {
    let client = Client::new();
    match contributions(&client) {
        Ok(c) => stats.contributions = Some(c),
        Err(e) => eprintln!("contributions: keeping cache ({e})"),
    }
    match releases(&client, profile) {
        Ok(r) if !r.is_empty() => stats.releases = r,
        Ok(_) => {}
        Err(e) => eprintln!("releases: keeping cache ({e})"),
    }
    let now = OffsetDateTime::now_utc();
    stats.batch = format!("{}-W{:02}", now.year(), now.iso_week());
}

/// Rolling last twelve months, so the numbers never reset on 1 January.
fn contributions(client: &Client) -> Result<Contributions, String> {
    let q = format!(
        "{{user(login:\"{USER}\"){{contributionsCollection{{\
         restrictedContributionsCount contributionCalendar{{totalContributions}}}}}}}}"
    );
    let v = client.graphql(&q)?;
    let c = &v["data"]["user"]["contributionsCollection"];
    Ok(Contributions {
        total: c["contributionCalendar"]["totalContributions"].as_u64().ok_or("no total")?,
        private: c["restrictedContributionsCount"].as_u64().ok_or("no restricted count")?,
    })
}

/// The latest stable release of each public repository.
fn releases(client: &Client, profile: &Profile) -> Result<Vec<Release>, String> {
    let mut out = Vec::new();
    for rr in &profile.release_repos {
        let list = client.get(&format!("repos/{USER}/{}/releases?per_page=10", rr.repo))?;
        let latest = list
            .as_array()
            .into_iter()
            .flatten()
            .find(|r| r["draft"].as_bool() != Some(true) && r["prerelease"].as_bool() != Some(true));
        if let Some(r) = latest {
            out.push(Release {
                repo: rr.repo.clone(),
                name: rr.name.clone(),
                tag: r["tag_name"].as_str().unwrap_or_default().to_string(),
                url: r["html_url"].as_str().unwrap_or_default().to_string(),
                date: r["published_at"].as_str().unwrap_or_default().chars().take(10).collect(),
            });
        }
    }
    out.sort_by(|a, b| b.date.cmp(&a.date).then(a.repo.cmp(&b.repo)));
    Ok(out)
}
