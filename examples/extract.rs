// example for the Extract API: get the content of a public web page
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

    let mut default = HashMap::new();
    default.insert("api_key".to_string(), api_key);
    let client = Client::new(default)?;

    // extract one page
    println!("--- Scrape ---");
    let mut parameter = HashMap::new();
    parameter.insert("url".to_string(), "https://example.com/".to_string());
    let results = client.extract(parameter).await?;
    // an empty page has an error message instead of the content
    if let Some(error) = results["error"].as_str() {
        println!("nothing extracted: {}", error);
    } else {
        println!("title: {}", results["page_information"]["title"]);
        println!("{}", results["markdown"].as_str().unwrap_or("no content"));
        // inline_links is missing when the page has no link
        let links = results["inline_links"].as_array().map_or(0, |l| l.len());
        println!("number of links: {}", links);
    }

    // get only the Markdown, as a String
    println!("--- Markdown only ---");
    let mut parameter = HashMap::new();
    parameter.insert("engine".to_string(), "extract".to_string());
    parameter.insert("url".to_string(), "https://example.com/".to_string());
    let markdown = client.md(parameter).await?;
    println!("{}", markdown);

    // list the URLs of a website
    println!("--- Map ---");
    let mut parameter = HashMap::new();
    parameter.insert("url".to_string(), "https://books.toscrape.com/".to_string());
    parameter.insert("mode".to_string(), "map".to_string());
    let results = client.extract(parameter).await?;
    let urls = results["urls"].as_array().cloned().unwrap_or_default();
    println!("number of urls: {}", urls.len());
    for entry in urls.iter().take(5) {
        println!(" - {}", entry["url"].as_str().unwrap_or("no url"));
    }

    // extract several pages of a website, each one costs one search credit
    println!("--- Crawl ---");
    let mut parameter = HashMap::new();
    parameter.insert("url".to_string(), "https://books.toscrape.com/".to_string());
    parameter.insert("mode".to_string(), "crawl".to_string());
    parameter.insert("max_pages".to_string(), "2".to_string());
    let results = client.extract(parameter).await?;
    let pages = results["pages"].as_array().cloned().unwrap_or_default();
    for page in &pages {
        let url = page["url"].as_str().unwrap_or("no url");
        // a page that failed has its own error message
        match page["error"].as_str() {
            Some(error) => println!(" - {}: {}", url, error),
            None => {
                let size = page["markdown"].as_str().map_or(0, |m| m.len());
                println!(" - {}: {} bytes of Markdown", url, size);
            }
        }
    }

    print!("ok");
    Ok(())
}
