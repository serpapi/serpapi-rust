// Offline tests against a local server, no network access nor SERPAPI_KEY is required.
#![cfg(not(target_arch = "wasm32"))]

use serpapi::serpapi::{Client, Error};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

const FAKE_KEY: &str = "fake0secret0api0key0do0not0leak";

/// answer one request with `response`, then keep the connection open until the client leaves.
fn serve(response: String) -> String {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", server.local_addr().unwrap());
    std::thread::spawn(move || {
        let (mut socket, _) = server.accept().unwrap();
        let mut buffer = [0u8; 4096];
        let _ = socket.read(&mut buffer).unwrap();
        socket.write_all(response.as_bytes()).unwrap();
        while matches!(socket.read(&mut buffer), Ok(n) if n > 0) {}
    });
    url
}

fn http_response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn client(url: String) -> Client {
    let default = HashMap::from([("api_key".to_string(), FAKE_KEY.to_string())]);
    Client::builder(default)
        .base_url(url)
        .timeout(Duration::from_millis(500))
        .build()
        .unwrap()
}

#[tokio::test]
async fn json_error_is_mapped() {
    let response = http_response("401 Unauthorized", r#"{"error":"Invalid API key"}"#);
    let error = client(serve(response))
        .search(HashMap::new())
        .await
        .expect_err("401");
    assert!(
        matches!(&error, Error::SerpApi { status: 401, message } if message == "Invalid API key"),
        "{error:?}"
    );
}

#[tokio::test]
async fn proxy_error_page_redacts_api_key() {
    let page = format!("bad gateway: /search?api_key={FAKE_KEY}");
    let response = http_response("502 Bad Gateway", &page);
    let error = client(serve(response))
        .search(HashMap::new())
        .await
        .expect_err("502");
    assert!(
        matches!(&error, Error::SerpApi { status: 502, message } if message == "bad gateway: /search?api_key=[REDACTED]"),
        "{error:?}"
    );
}

#[tokio::test]
async fn upload_uses_the_base_url() {
    let response = http_response("429 Too Many Requests", r#"{"error":"out of searches"}"#);
    let error = client(serve(response))
        .upload_image_bytes(b"\x89PNG\r\n\x1a\n".to_vec(), "image.png", HashMap::new())
        .await
        .expect_err("429");
    assert!(
        matches!(&error, Error::SerpApi { status: 429, .. }),
        "{error:?}"
    );
}

// the server answers nothing, or stops in the middle of the body
#[tokio::test]
async fn stalled_server_times_out() {
    let partial_body = "HTTP/1.1 200 OK\r\nContent-Length: 20\r\n\r\n{";
    for (engine, partial) in [("google", ""), ("google", partial_body), ("extract", "")] {
        let client = client(serve(partial.to_string()));
        let search = client.search(HashMap::from([("engine".to_string(), engine.to_string())]));
        let error = tokio::time::timeout(Duration::from_secs(10), search)
            .await
            .expect("still waiting after 10 seconds")
            .expect_err("stalled");
        assert!(
            matches!(&error, Error::Http(e) if e.is_timeout()),
            "{error:?}"
        );
        assert!(!format!("{error} {error:?}").contains(FAKE_KEY));
    }
}
