use crate::SourceOffset;
use regex::Regex;
use std::{ops::Range, sync::OnceLock};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wikilink {
    pub source_range: Range<SourceOffset>,
    pub target: String,
    pub alias: Option<String>,
    pub embed: bool,
}

#[must_use]
pub fn scan_wikilinks(source: &str) -> Vec<Wikilink> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(!?)\[\[([^\]|\n]+)(?:\|([^\]\n]+))?\]\]").expect("wikilink regex")
    });
    re.captures_iter(source)
        .filter_map(|capture| {
            let whole = capture.get(0)?;
            let target = capture.get(2)?.as_str().trim().to_owned();
            if target.is_empty() {
                return None;
            }
            Some(Wikilink {
                source_range: SourceOffset(whole.start())..SourceOffset(whole.end()),
                target,
                alias: capture.get(3).map(|m| m.as_str().trim().to_owned()),
                embed: capture.get(1).is_some_and(|m| !m.as_str().is_empty()),
            })
        })
        .collect()
}
