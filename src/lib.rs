//! Fast and easy search scraping package for Rust
//!
//! This Rust package enables to scrape and parse search results from Google, Bing, Baidu, Yandex, Yahoo, Ebay, Apple, Youtube, Naver, Home depot and more...
//! The package is powered by [SerpApi](https://serpapi.com) which delivered a consistent JSON format accross search engines.
//! SerpApi.com enables to do localized search, leverage advanced search engine features and a lot more...
//! A completed documentation is available at [SerpApi](https://serpapi.com).
//!
//! Search results are available as JSON with `search`, as [Markdown](https://serpapi.com/markdown-output)
//! optimized for LLMs and AI agents with `md`, or as raw search engine HTML with `html`.
//!
//! Images can be uploaded with `upload_image` using the [Image API](https://serpapi.com/image-api)
//! and searched with engines such as Google Lens.
//!
//! The content of any public web page is available with `extract` using the
//! [Extract API](https://serpapi.com/extract-api).
//!
pub mod serpapi;
