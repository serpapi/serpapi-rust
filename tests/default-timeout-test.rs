// Offline: the default client must give up on a server that never answers.
//
// Compiled as its own test binary, so the proxy environment does not leak into other tests.
#![cfg(not(target_arch = "wasm32"))]

use serpapi::serpapi::{Client, Error};
use std::collections::HashMap;
use std::time::Duration;

// the clock is paused: tokio jumps to the next timer instead of waiting for it
#[tokio::test(start_paused = true)]
async fn new_client_times_out() {
    // accepts connections and never answers them
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", silent.local_addr().unwrap());
    std::env::set_var("HTTPS_PROXY", &address);
    std::env::remove_var("NO_PROXY");
    std::env::remove_var("no_proxy");

    let client = Client::new(HashMap::new()).unwrap();
    // searches get 100 seconds, the Extract engine needs longer
    for (engine, seconds) in [("google", 100), ("extract", 125)] {
        let parameter = HashMap::from([
            ("engine".to_string(), engine.to_string()),
            ("api_key".to_string(), "fake0secret".to_string()),
        ]);
        let start = tokio::time::Instant::now();
        let error = tokio::time::timeout(Duration::from_secs(600), client.search(parameter))
            .await
            .expect("still waiting after 10 minutes")
            .expect_err("the server never answers");

        assert_eq!(start.elapsed().as_secs(), seconds, "{engine}");
        assert!(
            matches!(&error, Error::Http(e) if e.is_timeout()),
            "{error:?}"
        );
        assert!(!format!("{error} {error:?}").contains("fake0secret"));
    }
}
