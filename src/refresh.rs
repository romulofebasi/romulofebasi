//! Refreshes `data/stats.json` from the GitHub API.
//!
//! The scheduled workflow runs with the Actions token, which can read public
//! releases and the contribution calendar but cannot list a user's private
//! repositories. With a `PROFILE_TOKEN` (fine-grained, metadata read on all
//! repositories) the language mix is refreshed too; without one it is kept.

use std::collections::HashMap;

use serde_json::{Value, json};
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};

use crate::model::{Contributions, Profile, Release, Stats};

const USER: &str = "romulofebasi";
const API: &str = "https://api.github.com";

fn token() -> Option<String> {
    std::env::var("GH_TOKEN").or_else(|_| std::env::var("GITHUB_TOKEN")).ok().filter(|t| !t.is_empty())
}

fn get(path: &str) -> Result<Value, String> {
    let mut req = ureq::get(&format!("{API}/{path}"))
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "profile-builder");
    if let Some(t) = token() {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    req.call().map_err(|e| format!("{path}: {e}"))?.body_mut().read_json::<Value>().map_err(|e| e.to_string())
}

fn graphql(query: &str) -> Result<Value, String> {
    let mut req = ureq::post(&format!("{API}/graphql")).header("User-Agent", "profile-builder");
    if let Some(t) = token() {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    req.send_json(json!({ "query": query }))
        .map_err(|e| format!("graphql: {e}"))?
        .body_mut()
        .read_json::<Value>()
        .map_err(|e| e.to_string())
}

pub fn refresh(profile: &Profile, stats: &mut Stats) {
    let now = OffsetDateTime::now_utc();
    match languages(profile, now) {
        Ok(Some(l)) => {
            stats.languages = l;
            stats.refreshed = format!("{}-{:02}", now.year(), now.month() as u8);
        }
        Ok(None) => eprintln!("languages: token cannot see private repositories, keeping cache"),
        Err(e) => eprintln!("languages: keeping cache ({e})"),
    }
    match contributions(now.year()) {
        Ok(c) => stats.contributions = Some(c),
        Err(e) => eprintln!("contributions: keeping cache ({e})"),
    }
    match releases(profile) {
        Ok(r) if !r.is_empty() => stats.releases = r,
        Ok(_) => {}
        Err(e) => eprintln!("releases: keeping cache ({e})"),
    }
}

fn languages(profile: &Profile, now: OffsetDateTime) -> Result<Option<Vec<(String, u64)>>, String> {
    let cutoff = now - Duration::days(365);
    let mut repos = Vec::new();
    for page in 1.. {
        let batch = get(&format!("user/repos?affiliation=owner&per_page=100&page={page}"))?;
        let items = batch.as_array().cloned().unwrap_or_default();
        if items.is_empty() {
            break;
        }
        repos.extend(items);
    }
    if !repos.iter().any(|r| r["private"].as_bool() == Some(true)) {
        return Ok(None);
    }
    let mut counts: HashMap<String, u64> = HashMap::new();
    for r in &repos {
        let name = r["name"].as_str().unwrap_or_default();
        let pushed = r["pushed_at"].as_str().and_then(|p| OffsetDateTime::parse(p, &Rfc3339).ok());
        if r["fork"].as_bool() == Some(true)
            || pushed.is_none_or(|p| p < cutoff)
            || profile.exclude_from_languages.iter().any(|x| x == name)
        {
            continue;
        }
        let langs = get(&format!("repos/{}/languages", r["full_name"].as_str().unwrap_or_default()))?;
        for (k, v) in langs.as_object().into_iter().flatten() {
            *counts.entry(k.clone()).or_default() += v.as_u64().unwrap_or(0);
        }
    }
    let mut out: Vec<_> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(Some(out))
}

fn contributions(year: i32) -> Result<Contributions, String> {
    let q = format!(
        "{{user(login:\"{USER}\"){{contributionsCollection(from:\"{year}-01-01T00:00:00Z\"){{\
         restrictedContributionsCount contributionCalendar{{totalContributions}}}}}}}}"
    );
    let v = graphql(&q)?;
    let c = &v["data"]["user"]["contributionsCollection"];
    Ok(Contributions {
        year,
        total: c["contributionCalendar"]["totalContributions"].as_u64().ok_or("no total")?,
        private: c["restrictedContributionsCount"].as_u64().ok_or("no restricted count")?,
    })
}

fn releases(profile: &Profile) -> Result<Vec<Release>, String> {
    let mut out = Vec::new();
    for rr in &profile.release_repos {
        let list = get(&format!("repos/{USER}/{}/releases?per_page=10", rr.repo))?;
        let picked = list
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r["draft"].as_bool() != Some(true) && r["prerelease"].as_bool() != Some(true))
            .take(2);
        for r in picked {
            out.push(Release {
                repo: rr.repo.clone(),
                name: rr.name.clone(),
                tag: r["tag_name"].as_str().unwrap_or_default().to_string(),
                url: r["html_url"].as_str().unwrap_or_default().to_string(),
                date: r["published_at"].as_str().unwrap_or_default().chars().take(10).collect(),
            });
        }
    }
    out.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(out)
}
