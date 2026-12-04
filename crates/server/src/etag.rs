//! A game view's `ETag` (`"v<n>"`, the game's version) and the conditional headers that refer
//! to it (DESIGN.md §6.4).

use axum::http::header::IF_NONE_MATCH;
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
