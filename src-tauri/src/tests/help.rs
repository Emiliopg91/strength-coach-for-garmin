use std::{collections::HashSet, fs, path::Path};

use crate::{
    dto::app::HelpPage,
    utils::{constants::WIKI_URL, ui::in_wiki},
};

/// Names of the published pages, from their titles as `resources/scripts/build_wiki.py` does.
fn published_pages() -> HashSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../wiki");
    fs::read_dir(folder)
        .unwrap()
        .map(|file| fs::read_to_string(file.unwrap().path()).unwrap())
        .map(|text| {
            let title = text.lines().next().unwrap().trim_start_matches("# ");
            title
                .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '-')
                .filter(|word| !word.is_empty())
                .collect::<Vec<_>>()
                .join("-")
        })
        .collect()
}

#[test]
fn every_help_page_is_in_the_wiki() {
    let pages = published_pages();
    for page in HelpPage::ALL {
        assert!(pages.contains(page.name()), "{page:?} is not in the wiki");
    }
}

#[test]
fn only_the_wiki_stays_in_the_help_window() {
    let stays = |url: &str| in_wiki(&url.parse().unwrap());
    assert!(stays(WIKI_URL));
    assert!(stays(&format!("{WIKI_URL}/Health#sleep")));
    assert!(stays("about:blank"));
    for url in [
        "https://claude.com/claude-code",
        "https://github.com/Emiliopg91/strength-coach-for-garmin",
        &format!("{WIKI_URL}-other/Health"),
        "https://example.com/?u=https://github.com/Emiliopg91/strength-coach-for-garmin/wiki",
    ] {
        assert!(!stays(url), "{url} stays");
    }
}
