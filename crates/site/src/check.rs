//! Fails the build if a page points at something that isn't there.

use crate::Result;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

/// Values of every ` name="..."` attribute.
fn attributes<'a>(html: &'a str, name: &str) -> Vec<&'a str> {
    let needle = format!(" {name}=\"");
    html.split(&needle).skip(1).filter_map(|rest| rest.split('"').next()).collect()
}

fn css_urls(css: &str) -> Vec<&str> {
    css.split("url(").skip(1).filter_map(|r| r.split(')').next()).map(|u| u.trim_matches(['"', '\''])).collect()
}

pub fn run(dist: &Path) -> Result<Vec<String>> {
    let mut pages = HashMap::new();
    for entry in fs::read_dir(dist)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "html") {
            pages.insert(path.file_name().unwrap().to_string_lossy().into_owned(), fs::read_to_string(&path)?);
        }
    }

    let mut problems = Vec::new();
    for (page, html) in &pages {
        let mut seen = HashSet::new();
        for id in attributes(html, "id") {
            if !seen.insert(id) {
                problems.push(format!("{page}: id {id:?} is used twice"));
            }
        }
        for link in attributes(html, "href").into_iter().chain(attributes(html, "src")) {
            if let Some(problem) = check_link(dist, &pages, page, link) {
                problems.push(format!("{page}: {problem}"));
            }
        }
    }
    let css = fs::read_to_string(dist.join("assets/style.css"))?;
    for url in css_urls(&css).into_iter().filter(|u| !u.starts_with("data:")) {
        if !dist.join("assets").join(url).exists() {
            problems.push(format!("style.css: {url} does not exist"));
        }
    }
    problems.sort();
    Ok(problems)
}

fn check_link(dist: &Path, pages: &HashMap<String, String>, page: &str, link: &str) -> Option<String> {
    if ["https://", "mailto:", "tel:", "data:"].iter().any(|s| link.starts_with(s)) {
        return None;
    }
    if link.starts_with('/') {
        // The site lives below /portfolio/. Only the 404 page's <base> may say so.
        return (page != "404.html" || link != "/portfolio/").then(|| format!("{link} would leave /portfolio/"));
    }
    let (path, fragment) = link.split_once('#').unwrap_or((link, ""));
    let path = path.split('?').next().unwrap_or("").trim_start_matches("./");
    let file = match path {
        "" if link.starts_with('#') => page,
        "" => "index.html",
        p => p,
    };
    if !dist.join(file).exists() {
        return Some(format!("{link} does not exist"));
    }
    if !fragment.is_empty() && !pages.get(file).is_some_and(|h| attributes(h, "id").contains(&fragment)) {
        return Some(format!("{link} has no matching section"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_broken_links() {
        let dist = std::env::temp_dir().join(format!("site-check-{}", std::process::id()));
        fs::create_dir_all(dist.join("assets")).unwrap();
        fs::write(dist.join("assets/style.css"), "a{background:url(gone.png)}").unwrap();
        fs::write(
            dist.join("index.html"),
            r##"<p id="a"><p id="a"><a href="#a"><a href="#b"><a href="/x"><a href="./"><a href="no.html">"##,
        )
        .unwrap();
        let problems = run(&dist).unwrap();
        fs::remove_dir_all(&dist).unwrap();
        assert_eq!(problems.len(), 5, "{problems:?}");
    }
}
