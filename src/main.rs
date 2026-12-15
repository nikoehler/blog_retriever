use std::io::BufReader;

use anyhow::Result;
use reqwest::blocking::Client;
use reqwest::header::USER_AGENT;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct HnItem {
    title: Option<String>,
    url: Option<String>,
}

fn meta_filter_retriever(client: &Client) -> Result<()> {
    const URL: &str = "https://rss.metafilter.com/popular-posts.rss";

    let bytes = client
        .get(URL)
        .header(USER_AGENT, "rust-web-api-client")
        .send()?
        .error_for_status()?;

    let channel = rss::Channel::read_from(BufReader::new(bytes))?;

    for item in &channel.items {
        let author = item
            .dublin_core_ext()
            .and_then(|dc| dc.creators().first().cloned());
        println!(
            "{}  [{}]\n    {}\n",
            item.title().unwrap_or(""),
            author.as_deref().unwrap_or("?"),
            item.link().unwrap_or("")
        );
    }
    Ok(())
}

fn lobster_retrieval(client: &Client) -> Result<()> {
    const URL: &str = "https://lobsterss.org/hottest.rss?min_score=50";
    let bytes = client
        .get(URL)
        .header(USER_AGENT, "rust-web-api-client")
        .send()?
        .error_for_status()?;

    let channel = rss::Channel::read_from(BufReader::new(bytes))?;

    for item in &channel.items {
        println!(
            "{}\n source: {}\n comments: {}\n tags: {}\n",
            item.title().unwrap_or(""),
            item.link().unwrap_or(""),
            item.comments().unwrap_or(""),
            item.categories()
                .iter()
                .map(|c| c.name())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    Ok(())
}

fn hn_retrieval(client: &Client) -> Result<()> {
    let suffix: &str = "beststories";
    let request_url: String = format!(
        "https://hacker-news.firebaseio.com/v0/{}.json?print=pretty",
        suffix
    );
    let response = client
        .get(&request_url)
        .header(USER_AGENT, "rust-web-api-client")
        .send()?;

    if response.status().is_success() {
        let content = response.text().unwrap();
        let ids: Vec<u64> = serde_json::from_str(&content).unwrap();

        for id in ids.iter().take(10) {
            let id_url_request =
                format!("https://hacker-news.firebaseio.com/v0/item/{id}.json?print=pretty");
            let comments_url = format!("https://news.ycombinator.com/item?id={id}");
            let item: HnItem = client
                .get(&id_url_request)
                .header(USER_AGENT, "rust-web-api-client")
                .send()?
                .json()?;
            if let Some(title) = &item.title {
                println!();
                println!("{title}");
                println!("Article: {}", item.url.as_deref().unwrap_or("(Ask HN"));
                println!("Comments: {comments_url}");
                println!();
            }
        }
    } else {
        println!("Unable to reach HN.")
    }

    Ok(())
}

fn main() -> Result<()> {
    let client = Client::builder()
        .user_agent("rust-web-api-client")
        .build()?;

    println!("Hacker News: ");
    if let Err(e) = hn_retrieval(&client) {
        eprintln!("hn_retriever failed: {e:#}");
    }
    println!("Meta Filter: ");
    println!();
    if let Err(e) = meta_filter_retriever(&client) {
        eprintln!("meta_filter_retriever failed: {e:#}");
    }
    println!("Lobster: ");
    println!();
    if let Err(e) = lobster_retrieval(&client) {
        eprintln!("lobster_retriever failed: {e:#}");
    }
    Ok(())
}
