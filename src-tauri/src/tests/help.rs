use std::{collections::HashSet, fs, path::Path};

use crate::dto::app::HelpPage;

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
