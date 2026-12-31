//#[cfg(test)]
#![cfg(not(target_arch = "wasm32"))]

use serpapi::serpapi::{Client, Error};
use std::collections::HashMap;

fn api_key() -> String {
    let api_key = match std::env::var_os("SERPAPI_API_KEY") {
        Some(v) => v.into_string().unwrap(),
        None => panic!("$SERPAPI_API_KEY is not set"),
    };
    api_key
}

#[tokio::test]
async fn search() {
    let mut default = std::collections::HashMap::<String, String>::new();
    default.insert("engine".to_string(), "google".to_string());
    default.insert("api_key".to_string(), api_key());

    // initialize the search engine
    let client = Client::new(default).unwrap();

    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("q".to_string(), "coffee".to_string());
    parameter.insert(
        "location".to_string(),
        "Austin, TX, Texas, United States".to_string(),
    );

    // search returns a JSON as serde_json::Value which can be accessed like a HashMap.
    let results = client.search(parameter).await.expect("request");
    assert_eq!(results["search_metadata"]["status"], "Success");
    assert_eq!(results["search_parameters"]["q"], "coffee");
    let organic_results = results["organic_results"].as_array().unwrap();
    assert!(organic_results.len() > 1);

    let places = results["local_results"]["places"].as_array().unwrap();
    assert!(!places.is_empty());
}

#[tokio::test]
async fn html() {
    let mut default = HashMap::<String, String>::new();
    default.insert("engine".to_string(), "google".to_string());
    default.insert("api_key".to_string(), api_key());

    // initialize the search engine
    let client = Client::new(default).unwrap();

    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("q".to_string(), "coffee".to_string());
    parameter.insert(
        "location".to_string(),
        "Austin, TX, Texas, United States".to_string(),
    );
    let html = client.html(parameter).await.expect("request");
    assert!(html.contains("<html"));
    assert!(html.contains("</html>"));
    assert!(html.contains("coffee"));
}

#[tokio::test]
async fn markdown() {
    let mut default = HashMap::<String, String>::new();
    default.insert("engine".to_string(), "google".to_string());
    default.insert("api_key".to_string(), api_key());

    // initialize the search engine
    let client = Client::new(default).unwrap();

    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("q".to_string(), "coffee".to_string());
    parameter.insert(
        "location".to_string(),
        "Austin, TX, Texas, United States".to_string(),
    );
    // md returns the search results as a Markdown String.
    let markdown = client.md(parameter).await.expect("request");
    // the Markdown output starts with a YAML frontmatter
    assert!(markdown.starts_with("---\nsearch_metadata:"));
    assert!(markdown.contains("status: Success"));
    assert!(markdown.contains("q: coffee"));
}

#[tokio::test]
async fn markdown_ignores_the_output_parameter() {
    let mut default = HashMap::<String, String>::new();
    default.insert("engine".to_string(), "google".to_string());
    default.insert("api_key".to_string(), api_key());
    let client = Client::new(default).unwrap();

    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("q".to_string(), "coffee".to_string());
    parameter.insert("output".to_string(), "json".to_string());
    let markdown = client.md(parameter).await.expect("request");
    assert!(markdown.starts_with("---\nsearch_metadata:"));
}

// the default engine is google, extract must override it
fn extract_client() -> Client {
    let mut default = HashMap::<String, String>::new();
    default.insert("engine".to_string(), "google".to_string());
    default.insert("api_key".to_string(), api_key());
    Client::new(default).unwrap()
}

fn extract_parameter(url: &str) -> HashMap<String, String> {
    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("url".to_string(), url.to_string());
    parameter
}

#[tokio::test]
async fn extract() {
    let results = extract_client()
        .extract(extract_parameter("https://example.com/"))
        .await
        .expect("request");
    assert_eq!(results["search_metadata"]["status"], "Success");
    assert_eq!(results["search_parameters"]["engine"], "extract");
    assert!(results["page_information"].is_object());
    assert!(!results["markdown"].as_str().expect("markdown").is_empty());
}

#[tokio::test]
async fn extract_markdown_only() {
    let mut parameter = extract_parameter("https://example.com/");
    parameter.insert("engine".to_string(), "extract".to_string());
    let markdown = extract_client().md(parameter).await.expect("request");
    assert!(markdown.contains("Example Domain"));
}

#[tokio::test]
async fn extract_map() {
    let mut parameter = extract_parameter("https://books.toscrape.com/");
    parameter.insert("mode".to_string(), "map".to_string());
    let results = extract_client().extract(parameter).await.expect("request");
    let urls = results["urls"].as_array().expect("urls");
    assert!(!urls.is_empty());
    assert!(urls[0]["url"].is_string());
}

#[tokio::test]
async fn extract_crawl() {
    let mut parameter = extract_parameter("https://books.toscrape.com/");
    parameter.insert("mode".to_string(), "crawl".to_string());
    parameter.insert("max_pages".to_string(), "2".to_string());
    parameter.insert("max_depth".to_string(), "1".to_string());
    let results = extract_client().extract(parameter).await.expect("request");
    let pages = results["pages"].as_array().expect("pages");
    assert!((1..=2).contains(&pages.len()));
    assert!(pages[0]["url"].is_string());
    assert!(!pages[0]["markdown"].as_str().expect("markdown").is_empty());
}

// an empty page is a successful search: the reason is in the results
#[tokio::test]
async fn extract_empty_page() {
    let results = extract_client()
        .extract(extract_parameter("https://www.google.com/generate_204"))
        .await
        .expect("request");
    assert!(!results["error"].as_str().expect("error").is_empty());
    assert!(results["markdown"].is_null());
}

#[tokio::test]
async fn extract_rejects_a_page_that_is_not_html() {
    let error = extract_client()
        .extract(extract_parameter("https://serpapi.com/favicon.ico"))
        .await
        .expect_err("not html");
    assert!(
        matches!(error, Error::SerpApi { status: 503, .. }),
        "{:?}",
        error
    );
}

#[tokio::test]
async fn extract_rejects_an_invalid_mode() {
    let mut parameter = extract_parameter("https://example.com/");
    parameter.insert("mode".to_string(), "invalid".to_string());
    let error = extract_client()
        .extract(parameter)
        .await
        .expect_err("invalid mode");
    assert!(
        matches!(error, Error::SerpApi { status: 400, .. }),
        "{:?}",
        error
    );
}

#[tokio::test]
async fn location() {
    let default = HashMap::<String, String>::new();
    let client = Client::new(default).unwrap();
    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("q".to_string(), "Austin".to_string());
    let data = client.location(parameter).await.expect("request");
    let locations = data.as_array().unwrap();
    assert!(locations.len() > 3);
    assert!(locations[0]["name"].as_str().unwrap().contains("Austin"));
}

// smallest valid 1x1 transparent PNG
const PNG_1X1: [u8; 67] = [
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

#[tokio::test]
async fn upload_image_from_file() {
    let mut default = HashMap::<String, String>::new();
    default.insert("api_key".to_string(), api_key());
    let client = Client::new(default).unwrap();

    let path = std::env::temp_dir().join(format!("serpapi-rust-upload-{}.png", std::process::id()));
    std::fs::write(&path, PNG_1X1).expect("write image");

    let result = client.upload_image(&path, HashMap::new()).await;
    std::fs::remove_file(&path).ok();
    let upload = result.expect("upload");

    assert_eq!(upload["message"], "Image uploaded successfully.");
    assert!(!upload["image_id"].as_str().expect("image id").is_empty());
}

#[tokio::test]
async fn upload_image_from_bytes() {
    let client = Client::new(HashMap::<String, String>::new()).unwrap();
    // the api_key is provided as a request parameter instead of a client default
    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("api_key".to_string(), api_key());

    let upload = client
        .upload_image_bytes(PNG_1X1.to_vec(), "image.png", parameter)
        .await
        .expect("upload");
    assert!(!upload["image_id"].as_str().expect("image id").is_empty());
}

#[tokio::test]
async fn upload_image_rejects_invalid_image() {
    let mut default = HashMap::<String, String>::new();
    default.insert("api_key".to_string(), api_key());
    let client = Client::new(default).unwrap();

    let error = client
        .upload_image_bytes(
            b"invalid image data".to_vec(),
            "invalid.txt",
            HashMap::new(),
        )
        .await
        .expect_err("invalid image");
    assert!(matches!(error, Error::SerpApi { status: 400, .. }));
    assert!(error.to_string().contains("HTTP 400"));
    assert!(error.to_string().contains("Invalid image format"));
}

#[tokio::test]
async fn upload_image_rejects_invalid_api_key() {
    let mut default = HashMap::<String, String>::new();
    default.insert("api_key".to_string(), "invalid_api_key".to_string());
    let client = Client::new(default).unwrap();

    let error = client
        .upload_image_bytes(PNG_1X1.to_vec(), "image.png", HashMap::new())
        .await
        .expect_err("invalid api key");
    assert!(matches!(error, Error::SerpApi { status: 401, .. }));
    assert!(error.to_string().contains("HTTP 401"));
    assert!(error.to_string().contains("Invalid API key"));
}

#[tokio::test]
async fn upload_image_without_extension() {
    let mut default = HashMap::<String, String>::new();
    default.insert("api_key".to_string(), api_key());
    let client = Client::new(default).unwrap();

    // the MIME type is guessed from the PNG signature
    let upload = client
        .upload_image_bytes(PNG_1X1.to_vec(), "image", HashMap::new())
        .await
        .expect("upload");
    assert!(!upload["image_id"].as_str().expect("image id").is_empty());
}

#[tokio::test]
async fn upload_image_ignores_search_default() {
    let mut default = HashMap::<String, String>::new();
    default.insert("api_key".to_string(), api_key());
    default.insert("engine".to_string(), "google_lens".to_string());
    default.insert("output".to_string(), "html".to_string());
    let client = Client::new(default).unwrap();

    let upload = client
        .upload_image_bytes(PNG_1X1.to_vec(), "image.png", HashMap::new())
        .await
        .expect("upload");
    assert!(!upload["image_id"].as_str().expect("image id").is_empty());
}

#[tokio::test]
async fn upload_image_rejects_large_image() {
    let client = Client::new(HashMap::<String, String>::new()).unwrap();
    let error = client
        .upload_image_bytes(vec![0; 501 * 1024], "image.png", HashMap::new())
        .await
        .expect_err("large image");
    assert!(matches!(error, Error::ImageTooLarge { .. }));
    assert!(error.to_string().contains("image is too large"));
}

#[tokio::test]
async fn upload_image_rejects_large_file() {
    let client = Client::new(HashMap::<String, String>::new()).unwrap();
    let path = std::env::temp_dir().join(format!("serpapi-rust-large-{}.png", std::process::id()));
    std::fs::write(&path, vec![0; 501 * 1024]).expect("write image");

    let result = client.upload_image(&path, HashMap::new()).await;
    std::fs::remove_file(&path).ok();
    let error = result.expect_err("large file");
    assert!(matches!(error, Error::ImageTooLarge { .. }));
    assert!(error.to_string().contains("image is too large"));
}

#[tokio::test]
async fn upload_image_missing_file() {
    let client = Client::new(HashMap::<String, String>::new()).unwrap();
    let result = client
        .upload_image("/does/not/exist.png", HashMap::new())
        .await;
    assert!(matches!(result, Err(Error::Io(_))));
}

// the HTTP status error must not expose the api_key (spec F13)
//  an invalid api_key is rejected with HTTP 401 without using any search credit.
#[tokio::test]
async fn http_error_redacts_api_key() {
    let fake_key = "fake0secret0api0key0do0not0leak";
    let mut default = HashMap::<String, String>::new();
    default.insert("engine".to_string(), "google".to_string());
    default.insert("api_key".to_string(), fake_key.to_string());
    let client = Client::new(default).unwrap();

    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("q".to_string(), "coffee".to_string());
    let errors = vec![
        client.search(parameter.clone()).await.expect_err("search"),
        client.html(parameter.clone()).await.expect_err("html"),
        client.md(parameter).await.expect_err("md"),
        client
            .upload_image_bytes(PNG_1X1.to_vec(), "image.png", HashMap::new())
            .await
            .expect_err("upload"),
    ];
    for error in errors {
        assert!(matches!(error, Error::SerpApi { status: 401, .. }));
        let message = error.to_string();
        assert!(message.contains("HTTP 401"), "{}", message);
        assert!(message.contains("Invalid API key"), "{}", message);
        assert!(!message.contains(fake_key), "api_key leaked: {}", message);
        assert!(!format!("{:?}", error).contains(fake_key));
    }
}

#[tokio::test]
async fn account() {
    let client = Client::new(HashMap::<String, String>::new()).unwrap();
    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("api_key".to_string(), api_key());
    let account = client.account(parameter).await.expect("request");
    // never use assert_eq on the api_key: a failure would print the secret
    assert!(account["api_key"] == api_key(), "account api_key mismatch");
    assert_ne!(account["account_email"], "");
}

#[tokio::test]
async fn search_archive() {
    let mut default = HashMap::<String, String>::new();
    default.insert("engine".to_string(), "google".to_string());
    default.insert("api_key".to_string(), api_key());
    let client = Client::new(default).unwrap();

    // initialize the search engine
    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("q".to_string(), "coffee".to_string());
    parameter.insert(
        "location".to_string(),
        "Austin, TX, Texas, United States".to_string(),
    );
    let initial_results = client.search(parameter).await.expect("request");
    let id = initial_results["search_metadata"]["id"]
        .as_str()
        .expect("search id");

    // search in archive
    let archived_results = client.search_archive(id).await.expect("request");
    assert_eq!(archived_results["search_metadata"]["id"].as_str(), Some(id));
}

#[tokio::test]
async fn search_archive_md() {
    let mut default = HashMap::<String, String>::new();
    default.insert("engine".to_string(), "google".to_string());
    default.insert("api_key".to_string(), api_key());
    let client = Client::new(default).unwrap();

    let mut parameter = HashMap::<String, String>::new();
    parameter.insert("q".to_string(), "coffee".to_string());
    let initial_results = client.search(parameter).await.expect("request");
    let id = initial_results["search_metadata"]["id"]
        .as_str()
        .expect("search id");

    // search in archive as Markdown
    let markdown = client.search_archive_md(id).await.expect("request");
    assert!(markdown.starts_with("---\nsearch_metadata:"));
    assert!(markdown.contains(id));
}
