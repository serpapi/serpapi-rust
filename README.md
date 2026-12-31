
# SerpApi for Rust
[![serpapi-rust](https://github.com/serpapi/serpapi-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/serpapi/serpapi-rust/actions/workflows/ci.yml) [![serpapi-rust](https://img.shields.io/crates/v/serpapi.svg)](https://crates.io/crates/serpapi)

Integrate search data into your AI workflow, RAG, fine-tuning, or Rust application using this official [SerpApi Rust SDK](https://serpapi.com/integrations/rust).

[SerpApi](https://serpapi.com/) supports Google, Google Maps, Google Shopping, Baidu, Yandex, Yahoo, eBay, App Stores, and many more.

## Installation

To install in your Rust application, update Cargo.toml:

```sh
serpapi="1.4.0"
```

## Quick start

Let's start by searching for Coffee on Google:

```rust
// search example for google
//
use serpapi::serpapi::Client;
use std::collections::HashMap;
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read your private API Key from an environment variable.
    // Copy/paste from [https://serpapi.com/dashboard] to your shell:
    // ```bash
    // export SERPAPI_API_KEY="paste_your_private_api_key"
    // ```
    let api_key = match env::var_os("SERPAPI_API_KEY") {
        Some(v) => v.into_string().unwrap(),
        None => panic!("$SERPAPI_API_KEY environment variable is not set!"),
    };

    println!("let's initiliaze the client to search on google");
    let mut default = HashMap::new();
    default.insert("api_key".to_string(), api_key);
    default.insert("engine".to_string(), "google".to_string());
    // initialize the search engine
    let client = Client::new(default).unwrap();

    // let's search for coffee in Austin, TX
    let mut parameter = HashMap::new();
    parameter.insert("q".to_string(), "coffee".to_string());
    parameter.insert("engine".to_string(), "google".to_string());
    // copy search parameter for the html search
    let mut html_parameter = HashMap::new();
    html_parameter.clone_from(&parameter);

    // search returns a JSON as serde_json::Value which can be accessed like a HashMap.
    println!("waiting...");
    let results = client.search(parameter).await?;
    let organic_results = results["organic_results"].as_array().unwrap();
    println!("results received");
    println!("--- JSON ---");
    let status = &results["search_metadata"]["status"];
    if status != "Success" {
        println!("search failed with status: {}", status);
    } else {
        println!("search is successfull");

        println!(" - number of organic_results: {}", organic_results.len());
        println!(
            " - organic_results first result description: {}",
            results["organic_results"][0]
        );

        // pagination: fetch up to 2 more pages
        println!("--- Pagination ---");
        let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
        for page in 2..=3 {
            let Some(url) = next else { break };
            let page_parameter: HashMap<String, String> =
                reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
            let page_results = client.search(page_parameter).await?;
            let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
            println!(" - page {}: {} organic_results", page, count);
            next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
        }

        // search returns text
        println!("--- HTML search ---");
        let raw = client.html(html_parameter).await.expect("html content");
        println!(" - raw HTML size {} bytes\n", raw.len());
        println!(
            " - async search completed with {}\n",
            results["search_parameters"]["engine"]
        );
    }

    print!("ok");
    Ok(())
}
```

[Google search documentation](https://serpapi.com/search-api)

More examples are available below.

### Response formats

Use `search` for structured results decoded into a `serde_json::Value`:

```rust
let results = client.search(parameter).await?;
```

Use `md` for a token-efficient Markdown `String` optimized for LLMs and AI agents.
It returns clean headings, links and tables behind a YAML frontmatter while using
roughly half the tokens of the JSON output:

```rust
let markdown = client.md(parameter).await?;
```

Use `html` when you need the raw response from the search engine:

```rust
let raw_html = client.html(parameter).await?;
```

`md` and `html` always force the output format, so any `output` search parameter is ignored.
Archived results are also available as Markdown with `client.search_archive_md(&id).await?`.

Learn more about [SerpApi Markdown output](https://serpapi.com/markdown-output).

#### Documentation

 * [Full documentation on SerpApi.com](https://serpapi.com)
 * [API health status](https://serpapi.com/status)

For more information how to build a paramaters HashMap, see [serpapi.com documentation](https://serpapi.com/search-api).

### Markdown search

```rust
let mut default = HashMap::<String, String>::new();
default.insert("engine".to_string(), "google".to_string());
default.insert("api_key".to_string(), "your_secret_key".to_string());
let client = Client::new(default).unwrap();
let mut parameter = HashMap::<String, String>::new();
parameter.insert("q".to_string(), "coffee".to_string());
let markdown = client.md(parameter).await.expect("request");
```

It returns the search results formatted as Markdown.

### Location API

```rust
let default = HashMap::<String, String>::new();
let client = Client::new(default).unwrap();
let mut parameter = HashMap::<String, String>::new();
parameter.insert("q".to_string(), "Austin".to_string());
let data = client.location(parameter).await.expect("request");
let locations = data.as_array().unwrap();
```

It returns the first 3 locations matching Austin (Texas, Texas, Rochester).

### Image API

Upload an image with the Image API, then use its `image_id` with a Search API engine
supporting uploaded images such as [Google Lens](https://serpapi.com/google-lens-upload-an-image).
Supported formats are jpg, jpeg, png and webp up to 500 KB. Uploaded image IDs expire after 10 minutes.

```rust
let mut default = HashMap::<String, String>::new();
default.insert("api_key".to_string(), "your_secret_key".to_string());
let client = Client::new(default).unwrap();

// upload an image from a file path
let upload = client.upload_image("./image.jpg", HashMap::new()).await?;
let image_id = upload["image_id"].as_str().expect("image id");

// search with google lens using the uploaded image
let mut parameter = HashMap::<String, String>::new();
parameter.insert("engine".to_string(), "google_lens".to_string());
parameter.insert("image_id".to_string(), image_id.to_string());
let results = client.search(parameter).await?;
let visual_matches = results["visual_matches"].as_array().unwrap();
```

An in-memory image can be uploaded with `upload_image_bytes`:

```rust
let upload = client.upload_image_bytes(image_bytes, "image.png", HashMap::new()).await?;
```

`upload_image` returns `Error::SerpApi` when the image is rejected by the API, for instance because of an unsupported format, and `Error::ImageTooLarge` above the 500 KB limit.

[See Image API documentation](https://serpapi.com/image-api) · [See Google Lens image upload documentation](https://serpapi.com/google-lens-upload-an-image)

### Extract API

`extract` returns the content of a public web page as JSON, using the [Extract API](https://serpapi.com/extract-api).
`url` is required. The `engine` parameter, which tells SerpApi which API to run, is always set to `extract`.

```rust
let mut default = HashMap::<String, String>::new();
default.insert("api_key".to_string(), "your_secret_key".to_string());
let client = Client::new(default).unwrap();

let mut parameter = HashMap::<String, String>::new();
parameter.insert("url".to_string(), "https://example.com/".to_string());
let results = client.extract(parameter).await?;
match results["error"].as_str() {
    Some(error) => println!("nothing extracted: {}", error),
    None => {
        println!("{}", results["page_information"]["title"]);
        println!("{}", results["markdown"].as_str().unwrap_or(""));
    }
}
```

The `mode` parameter selects what is returned:
- `scrape` (default): one page, with its text as Markdown in `markdown`.
- `map`: the addresses found on a website, in the `urls` array.
- `crawl`: the page and the pages it links to on the same website, in the `pages` array.

A crawl costs one search credit, the unit SerpApi bills, per extracted page.
Set `max_pages` to limit the cost: it defaults to 10 (maximum 100) and includes the starting page.
`max_depth` is the number of links to follow in a row. It defaults to 2 (maximum 3).

```rust
let mut parameter = HashMap::<String, String>::new();
parameter.insert("url".to_string(), "https://books.toscrape.com/".to_string());
parameter.insert("mode".to_string(), "crawl".to_string());
parameter.insert("max_pages".to_string(), "2".to_string());
let results = client.extract(parameter).await?;
for page in results["pages"].as_array().into_iter().flatten() {
    println!("{}", page["url"]);
}
```

`timeout` is how long SerpApi waits for the page, in milliseconds. It defaults to 30000 and accepts 1000 to 120000.

When there is nothing to extract, the result depends on the reason:

| Reason | Result |
|---|---|
| `url` is missing or empty | `Error::MissingParameter`, no request is sent |
| a parameter is invalid, such as a malformed `url` or a website that does not exist | `Error::SerpApi` with status 400 |
| the page could not be fetched (for example, the website answered with a 403 or 500 error), is not HTML, or is closed to robots by the website's robots.txt file | `Error::SerpApi` with status 503 |
| the page is empty | `Ok`, with an `error` message and no `markdown` |
| one page of a crawl failed | `Ok`, with an `error` message in that page |

A 404 page is extracted like any other page: the result is `Ok` and holds the text of the 404 page.

`extract` always returns JSON, so any `output` parameter is ignored.
To get only the Markdown as a `String`, call `md` with the `extract` engine. `html` works the same way and returns the HTML of the page.

```rust
let mut parameter = HashMap::<String, String>::new();
parameter.insert("engine".to_string(), "extract".to_string());
parameter.insert("url".to_string(), "https://example.com/".to_string());
let markdown = client.md(parameter).await?;
```

When the page is empty, `md` returns the error message as if it was the content of the page, and `html` returns a blank page. Use `extract` to detect an empty page.

> **Note:** a search page that SerpApi already supports, such as a Google search URL, returns the results of that search engine instead.

[See Extract API documentation](https://serpapi.com/extract-api) · [See example](examples/extract.rs)

### Search Archive API

```rust
let mut default = HashMap::<String, String>::new();
default.insert("engine".to_string(), "google".to_string());
default.insert("api_key".to_string(), "your_secret_key".to_string());
let client = Client::new(default).unwrap();

// initialize the search engine
let mut parameter = HashMap::<String, String>::new();
parameter.insert("q".to_string(), "coffee".to_string());
parameter.insert(
    "location".to_string(),
    "Austin, TX, Texas, United States".to_string(),
);
let initial_results = client.search(parameter).await.expect("request");
let mut id = initial_results["search_metadata"]["id"].to_string();
// remove extra quote " from string convertion
id = id.replace("\"", "");

println!("{}", initial_results["search_metadata"]);
assert_ne!(id, "");

// search in archive
let archived_results = client.search_archive(&id).await.expect("request");
let archive_id = archived_results["search_metadata"]["id"].as_str();
let search_id = initial_results["search_metadata"]["id"].as_str();
println!("{}", archived_results);
assert_eq!(archive_id, search_id);
```

The same archived search is available as Markdown:

```rust
let markdown = client.search_archive_md(&id).await.expect("request");
```

### Account API
```rust
let client = Client::new(HashMap::<String, String>::new());
let mut parameter = HashMap::<String, String>::new();
parameter.insert("api_key".to_string(), "your_secret_key".to_string());
let account = client.account(parameter).await.expect("request");
```

It returns your account information.

### Error handling
Every method returns `serpapi::serpapi::Error`, the `api_key` is removed from every error.
`Error::SerpApi` holds the HTTP status and the error message returned by SerpApi.
`Error::MissingParameter` holds the name of a required parameter that is missing or empty, such as `url` for `extract`.

```rust
use serpapi::serpapi::Error;

match client.search(parameter).await {
    Ok(results) => println!("{}", results["search_metadata"]["id"]),
    Err(Error::SerpApi { status: 401, .. }) => eprintln!("invalid api_key"),
    Err(Error::SerpApi { status, message }) => eprintln!("HTTP {}: {}", status, message),
    Err(Error::Http(error)) => eprintln!("network error, retry later: {}", error),
    Err(error) => eprintln!("{}", error),
}
```

The error is `Send` and `Sync`: a search can run in `tokio::spawn`, and `?` converts it into `Box<dyn std::error::Error>` or `anyhow::Error`.

### Technical features
- Search results as JSON with `search`, Markdown with `md`, or raw search engine HTML with `html`
- Image upload for Google Lens and other engines with `upload_image`
- Content of any public web page with `extract`
- Dynamic JSON decoding using Serde JSON
- Asyncronous HTTP request handle method using tokio and reqwest
- Async tests using Tokio

### Change log
- 1.4.0:
  - Client methods return `serpapi::serpapi::Error` instead of `Box<dyn std::error::Error>`. The error is `Send` and `Sync`, so a search can run in `tokio::spawn` and `?` converts it into `anyhow::Error`.
  - `Error::SerpApi { status, message }` exposes the HTTP status and the SerpApi error message, without parsing the error string.
  - This is a breaking change for code naming the error type, such as a function returning `client.search(parameter).await` as `Result<_, Box<dyn std::error::Error>>`. `?` still converts the error into `Box<dyn std::error::Error>`.
  - Add Extract API support with `client.extract(parameter)`. It returns `Error::MissingParameter` when `url` is missing or empty.
- 1.3.0:
  - Add Image API support with `client.upload_image(path, parameter)` and `client.upload_image_bytes(bytes, file_name, parameter)`.
  - Requests are sent over https directly instead of following the http redirect.
  - Security: the `api_key` is removed from every error message. Network errors used to display the full request URL including the `api_key`. The URL is still displayed without it.
  - `search_archive` no longer prints the requested endpoint to stdout.
- 1.2.1: Remove `markdown()` which called a non-existent endpoint, use `client.md(parameter)` and `client.search_archive_md(&id)` to return search results formatted as Markdown.
- 1.2.0: Add `markdown` method to return search results formatted as Markdown.
- 1.1.0: Always reuse the same client object instead of creating a new one for each search.
  - This is a breaking change for the API because the client must be unwrapped in the main function.
    ```rust
    # now: 1.1
    let client = Client::new(default).unwrap();
    # old: 1.0
    let client = Client::new(default);
    ```
- 1.0.0: Initial release

### References
 * https://www.lpalmieri.com/posts/how-to-write-a-rest-client-in-rust-with-reqwest-and-wiremock/
 *  Serdes JSON

## Examples in Rust

To run an example:
```sh
cargo build --example google_search
```
file: (examples/google_search.rs)

The keyword google can be replaced by any supported search engine:
- google
- baidu
- bing
- duckduckgo
- yahoo
- yandex
- ebay
- youtube
- walmart
- home_depot
- apple_app_store
- naver

### Search Bing
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "bing".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/bing_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/bing_search.rs)
see: [https://serpapi.com/bing-search-api](https://serpapi.com/bing-search-api)

### Search Baidu
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "baidu".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/baidu_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/baidu_search.rs)
see: [https://serpapi.com/baidu-search-api](https://serpapi.com/baidu-search-api)

### Search Yahoo
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "yahoo".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("p".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/yahoo_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/yahoo_search.rs)
see: [https://serpapi.com/yahoo-search-api](https://serpapi.com/yahoo-search-api)

### Search YouTube
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "youtube".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("search_query".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let video_results = results["video_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of video_results: {}", video_results.len());
    println!(
        " - video_results first result description: {}",
        results["video_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["video_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} video_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/youtube_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/youtube_search.rs)
see: [https://serpapi.com/youtube-search-api](https://serpapi.com/youtube-search-api)

### Search Walmart
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "walmart".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("query".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/walmart_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/walmart_search.rs)
see: [https://serpapi.com/walmart-search-api](https://serpapi.com/walmart-search-api)

### Search eBay
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "ebay".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("_nkw".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/ebay_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/ebay_search.rs)
see: [https://serpapi.com/ebay-search-api](https://serpapi.com/ebay-search-api)

### Search Naver
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "naver".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("query".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let ads_results = results["ads_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of ads_results: {}", ads_results.len());
    println!(
        " - ads_results first result description: {}",
        results["ads_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["ads_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} ads_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/naver_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/naver_search.rs)
see: [https://serpapi.com/naver-search-api](https://serpapi.com/naver-search-api)

### Search Home Depot
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "home_depot".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "table".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let products = results["products"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of products: {}", products.len());
    println!(
        " - products first result description: {}",
        results["products"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["products"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} products", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/home_depot_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/home_depot_search.rs)
see: [https://serpapi.com/home-depot-search-api](https://serpapi.com/home-depot-search-api)

### Search Apple App Store
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "apple_app_store".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("term".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/apple_app_store_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/apple_app_store_search.rs)
see: [https://serpapi.com/apple-app-store](https://serpapi.com/apple-app-store)

### Search DuckDuckGo
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "duckduckgo".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/duckduckgo_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/duckduckgo_search.rs)
see: [https://serpapi.com/duckduckgo-search-api](https://serpapi.com/duckduckgo-search-api)

### Search Google
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "coffee".to_string());
parameter.insert("engine".to_string(), "google".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_search.rs)
see: [https://serpapi.com/search-api](https://serpapi.com/search-api)

### Search Google Scholar
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_scholar".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_scholar_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_scholar_search.rs)
see: [https://serpapi.com/google-scholar-api](https://serpapi.com/google-scholar-api)

### Search Google autocomplete
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_autocomplete".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let suggestions = results["suggestions"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of suggestions: {}", suggestions.len());
    println!(
        " - suggestions first result description: {}",
        results["suggestions"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["suggestions"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} suggestions", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_autocomplete_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_autocomplete_search.rs)
see: [https://serpapi.com/google-autocomplete-api](https://serpapi.com/google-autocomplete-api)

### Search Google Product
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_product".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "coffee".to_string());
parameter.insert("product_id".to_string(), "4887235756540435899".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let product_results = results["product_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of product_results: {}", product_results.len());
    println!(
        " - product_results first result description: {}",
        results["product_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["product_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} product_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_product_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_product_search.rs)
see: [https://serpapi.com/google-product-api](https://serpapi.com/google-product-api)

### Search Google Reverse Image
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_reverse_image".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert(
    "image_url".to_string(),
    "https://i.imgur.com/5bGzZi7.jpg".to_string(),
);
parameter.insert("max_results".to_string(), "1".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let image_sizes = results["image_sizes"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of image_sizes: {}", image_sizes.len());
    println!(
        " - image_sizes first result description: {}",
        results["image_sizes"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["image_sizes"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} image_sizes", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_reverse_image_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_reverse_image_search.rs)
see: [https://serpapi.com/google-reverse-image](https://serpapi.com/google-reverse-image)

### Search Google local services
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_local_services".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "electrician".to_string());
parameter.insert("data_cid".to_string(), "6745062158417646970".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let local_ads = results["local_ads"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of local_ads: {}", local_ads.len());
    println!(
        " - local_ads first result description: {}",
        results["local_ads"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["local_ads"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} local_ads", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_local_services_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_local_services_search.rs)
see: [https://serpapi.com/google-local-services-api](https://serpapi.com/google-local-services-api)

### Search Google Maps
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_maps".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "pizza".to_string());
parameter.insert(
    "ll".to_string(),
    "@40.7455096,-74.0083012,15.1z".to_string(),
);
parameter.insert("type".to_string(), "search".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let local_results = results["local_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of local_results: {}", local_results.len());
    println!(
        " - local_results first result description: {}",
        results["local_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["local_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} local_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_maps_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_maps_search.rs)
see: [https://serpapi.com/google-maps-api](https://serpapi.com/google-maps-api)

### Search Google Jobs
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_jobs".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let jobs_results = results["jobs_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of jobs_results: {}", jobs_results.len());
    println!(
        " - jobs_results first result description: {}",
        results["jobs_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["jobs_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} jobs_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_jobs_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_jobs_search.rs)
see: [https://serpapi.com/google-jobs-api](https://serpapi.com/google-jobs-api)

### Search Google Play
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_play".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("q".to_string(), "kite".to_string());
parameter.insert("store".to_string(), "apps".to_string());
parameter.insert("max_results".to_string(), "2".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let organic_results = results["organic_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of organic_results: {}", organic_results.len());
    println!(
        " - organic_results first result description: {}",
        results["organic_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["organic_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} organic_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_play_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_play_search.rs)
see: [https://serpapi.com/google-play-api](https://serpapi.com/google-play-api)

### Search Google Images
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_images".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// let's search for coffee in Austin, TX
let mut parameter = HashMap::new();
parameter.insert("engine".to_string(), "google_images".to_string());
parameter.insert("tbm".to_string(), "isch".to_string());
parameter.insert("q".to_string(), "coffee".to_string());
// copy search parameter for the html search
let mut html_parameter = HashMap::new();
html_parameter.clone_from(&parameter);

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
let images_results = results["images_results"].as_array().unwrap();
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");

    println!(" - number of images_results: {}", images_results.len());
    println!(
        " - images_results first result description: {}",
        results["images_results"][0]
    );

    // pagination: fetch up to 2 more pages
    println!("--- Pagination ---");
    let mut next = results["serpapi_pagination"]["next"].as_str().map(String::from);
    for page in 2..=3 {
        let Some(url) = next else { break };
        let page_parameter: HashMap<String, String> =
            reqwest::Url::parse(&url)?.query_pairs().into_owned().collect();
        let page_results = client.search(page_parameter).await?;
        let count = page_results["images_results"].as_array().map_or(0, |r| r.len());
        println!(" - page {}: {} images_results", page, count);
        next = page_results["serpapi_pagination"]["next"].as_str().map(String::from);
    }

    // search returns text
    println!("--- HTML search ---");
    println!(" - raw HTML size {} bytes\n", raw.len());
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_images_search.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_images_search.rs)
see: [https://serpapi.com/images-results](https://serpapi.com/images-results)

### Search Google Lens
```rust
let mut default = HashMap::new();
default.insert("api_key".to_string(), "your_secret_api_key".to_string());
default.insert("engine".to_string(), "google_lens".to_string());
// initialize the search engine
let client = Client::new(default).unwrap();

// upload the image given on the command line,
//  or download a sample image when no path is provided:
//  cargo run --example google_lens_upload_image -- ./image.jpg
println!("uploading...");
let upload = match env::args().nth(1) {
    Some(path) => client.upload_image(&path, HashMap::new()).await?,
    None => {
        let image = reqwest::get("https://i.imgur.com/5bGzZi7.jpg")
            .await?
            .error_for_status()?
            .bytes()
            .await?
            .to_vec();
        client
            .upload_image_bytes(image, "image.jpg", HashMap::new())
            .await?
    }
};
let image_id = upload["image_id"].as_str().unwrap();
println!(" - image uploaded with id: {}", image_id);

// let's search with google lens using the uploaded image
let mut parameter = HashMap::new();
parameter.insert("engine".to_string(), "google_lens".to_string());
parameter.insert("image_id".to_string(), image_id.to_string());

// search returns a JSON as serde_json::Value which can be accessed like a HashMap.
println!("waiting...");
let results = client.search(parameter).await?;
println!("results received");
println!("--- JSON ---");
let status = &results["search_metadata"]["status"];
if status != "Success" {
    println!("search failed with status: {}", status);
} else {
    println!("search is successfull");
    // visual_matches is missing when google lens finds no match
    let count = results["visual_matches"].as_array().map_or(0, |r| r.len());
    println!(" - number of visual_matches: {}", count);
    println!(
        " - visual_matches first result description: {}",
        results["visual_matches"][0]
    );
    println!(
        " - async search completed with {}\n",
        results["search_parameters"]["engine"]
    );
}

print!("ok");
Ok(())

```

 * source code: [examples/google_lens_upload_image.rs](https://github.com/serpapi/serpapi-rust/blob/master/examples/google_lens_upload_image.rs)
see: [https://serpapi.com/google-lens-upload-an-image](https://serpapi.com/google-lens-upload-an-image)

## License

[MIT License](LICENSE)

## Continuous integration
We love "true open source" and "continuous integration", and Test Drive Development (TDD). We are using RSpec to test our infrastructure around the clock using Github Action to achieve the best QoS (Quality Of Service).

The directory spec/ includes specification which serves the dual purposes of examples and functional tests.

Set your secret API key in your shell before running a test.
```bash
export SERPAPI_API_KEY="your_secret_key"
cargo test
```

Contributions are welcome. Feel to submit a pull request!
