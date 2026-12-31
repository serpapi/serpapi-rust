// Offline tests of the Extract API: the required url and the query sent to SerpApi.
//
// Every request is routed to an unreachable proxy, so no network access
//  nor SERPAPI_API_KEY is required. This file is compiled as its own test binary,
//  so the proxy environment does not leak into the live tests.
#![cfg(not(target_arch = "wasm32"))]

use serpapi::serpapi::{Client, Error};
use std::collections::HashMap;

type Pairs<'a> = &'a [(&'a str, &'a str)];

fn map(pairs: Pairs) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

// run extract against a closed local port
async fn extract_error(default: Pairs<'_>, parameter: Pairs<'_>) -> Error {
    std::env::set_var("HTTPS_PROXY", "http://127.0.0.1:9");
    std::env::set_var("HTTP_PROXY", "http://127.0.0.1:9");
    std::env::remove_var("NO_PROXY");
    std::env::remove_var("no_proxy");
    Client::new(map(default))
        .unwrap()
        .extract(map(parameter))
        .await
        .expect_err("unreachable proxy")
}

// the network error carries the URL of the request
async fn sent_query(default: Pairs<'_>, parameter: Pairs<'_>) -> Vec<(String, String)> {
    match extract_error(default, parameter).await {
        Error::Http(error) => {
            let url = error.url().expect("request URL");
            assert_eq!(url.path(), "/search");
            url.query_pairs().into_owned().collect()
        }
        error => panic!("the request was not sent: {:?}", error),
    }
}

fn values<'a>(query: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    query
        .iter()
        .filter(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
        .collect()
}

#[tokio::test]
async fn url_is_required() {
    let url = ("url", "https://example.com/");
    let cases: [(Pairs, Pairs); 4] = [
        (&[], &[("mode", "map")]),
        (&[], &[("url", "")]),
        (&[("url", "")], &[]),
        // the call takes precedence over the client default, as in every method
        (&[url], &[("url", "")]),
    ];
    for (default, parameter) in cases {
        // a request would fail with Error::Http
        let error = extract_error(default, parameter).await;
        assert!(
            matches!(error, Error::MissingParameter { name: "url" }),
            "{:?} {:?}: {:?}",
            default,
            parameter,
            error
        );
        assert_eq!(error.to_string(), "missing required parameter: url");
    }
}

#[tokio::test]
async fn url_from_the_client_default() {
    let query = sent_query(&[("url", "https://example.com/")], &[]).await;
    assert_eq!(values(&query, "url"), ["https://example.com/"]);
}

#[tokio::test]
async fn engine_and_output_are_forced() {
    let query = sent_query(
        &[("engine", "google"), ("output", "md")],
        &[
            ("url", "https://example.com/"),
            ("engine", "bing"),
            ("output", "md"),
        ],
    )
    .await;
    assert_eq!(values(&query, "engine"), ["extract"]);
    assert_eq!(values(&query, "output"), ["json"]);

    // from the client default only
    let query = sent_query(
        &[("engine", "google"), ("output", "md")],
        &[("url", "https://example.com/")],
    )
    .await;
    assert_eq!(values(&query, "engine"), ["extract"]);
    assert_eq!(values(&query, "output"), ["json"]);
}

#[tokio::test]
async fn other_parameters_are_unchanged() {
    let parameter = [
        ("url", "https://example.com/caf\u{e9}?a=1&b=two words#top"),
        ("mode", "crawl"),
        ("max_pages", "2"),
        ("timeout", "5000"),
    ];
    let query = sent_query(&[], &parameter).await;
    for (name, value) in parameter {
        assert_eq!(values(&query, name), [value]);
    }
}
