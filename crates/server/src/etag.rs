//! A game view's `ETag` (`"v<n>"`, the game's version) and the conditional headers that refer
//! to it (DESIGN.md §6.4).

use axum::http::header::{IF_MATCH, IF_NONE_MATCH};
use axum::http::{HeaderMap, HeaderValue};

/// `"v<version>"`.
pub(crate) fn etag(version: u32) -> HeaderValue {
    HeaderValue::from_str(&format!("\"v{version}\"")).expect("digits and quotes are a valid header")
}

/// Whether `If-None-Match` matches `version`: `*`, or a comma-separated list holding
/// `"v<version>"`, weak or not (RFC 9110 §13.1.2 compares weakly).
pub(crate) fn none_match(headers: &HeaderMap, version: u32) -> bool {
    let tag = format!("\"v{version}\"");
    headers
        .get_all(IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .any(|item| item == "*" || item.strip_prefix("W/").unwrap_or(item) == tag)
}

/// `If-Match` as sent: every item of every `If-Match` header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IfMatch(Vec<String>);

/// `If-Match`, or `None` if the request has none.
pub(crate) fn if_match(headers: &HeaderMap) -> Option<IfMatch> {
    if !headers.contains_key(IF_MATCH) {
        return None;
    }
    let items = headers
        .get_all(IF_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(|item| item.trim().to_owned())
        .collect();
    Some(IfMatch(items))
}

impl IfMatch {
    /// Whether an item is exactly `"v<version>"`. The comparison is strong (RFC 9110 §13.1.1), so
    /// a weak tag never matches, and neither does `*`: an action must name the version it acts on.
    pub(crate) fn matches(&self, version: u32) -> bool {
        let tag = format!("\"v{version}\"");
        self.0.contains(&tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(values: &[&str]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for value in values {
            headers.append(IF_NONE_MATCH, HeaderValue::from_str(value).unwrap());
        }
        headers
    }

    fn if_match_headers(values: &[&str]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for value in values {
            headers.append(IF_MATCH, HeaderValue::from_str(value).unwrap());
        }
        headers
    }

    fn matches(values: &[&str], version: u32) -> bool {
        if_match(&if_match_headers(values))
            .unwrap()
            .matches(version)
    }

    #[test]
    fn no_if_match_header_is_none() {
        assert_eq!(if_match(&headers(&["\"v1\""])), None);
    }

    #[test]
    fn if_match_matches_only_the_strong_tag_of_the_version() {
        assert!(matches(&["\"v3\""], 3));
        assert!(!matches(&["\"v3\""], 2));
        assert!(!matches(&["W/\"v3\""], 3));
        assert!(!matches(&["*"], 3));
        assert!(!matches(&["v3"], 3));
        assert!(!matches(&[""], 0));
    }

    #[test]
    fn if_match_matches_an_item_of_any_list_in_any_header() {
        assert!(matches(&["\"v1\" , \"v4\""], 4));
        assert!(matches(&["\"v1\"", "\"v2\",\"v4\""], 4));
        assert!(!matches(&["\"v1\"", "\"v2\""], 4));
    }

    #[test]
    fn the_etag_is_the_quoted_version() {
        assert_eq!(etag(0), "\"v0\"");
        assert_eq!(etag(12), "\"v12\"");
    }

    #[test]
    fn no_header_never_matches() {
        assert!(!none_match(&HeaderMap::new(), 0));
    }

    #[test]
    fn a_tag_in_any_of_several_headers_matches() {
        assert!(none_match(&headers(&["\"v1\"", "\"v4\""]), 4));
        assert!(!none_match(&headers(&["\"v1\"", "\"v2\""]), 4));
    }
}
