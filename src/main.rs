mod fetcher;
mod models;
mod output;
mod parser;

use std::{path::PathBuf, time::Duration};

use anyhow::{Context, Result, bail};
use clap::Parser;
use output::OutputFormat;
use tokio::time::sleep;
use tracing::{info, warn};

#[derive(Debug, Parser)]
#[command(author, version, about = "CSS selector based web scraper boilerplate")]
struct Cli {
    #[arg(long = "url", required = true)]
    urls: Vec<String>,

    #[arg(long, default_value = ".listing")]
    item_selector: String,

    #[arg(long, default_value = ".title")]
    title_selector: String,

    #[arg(long, default_value = ".price")]
    price_selector: String,

    #[arg(long, default_value = "a")]
    link_selector: String,

    #[arg(long, default_value = "cars.csv")]
    output: PathBuf,

    #[arg(long, value_enum, default_value = "csv")]
    format: OutputFormat,

    #[arg(long, default_value = "CarScrapper/0.1")]
    user_agent: String,

    #[arg(long, default_value_t = 30)]
    timeout_secs: u64,

    #[arg(long, default_value_t = 1_000)]
    delay_ms: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();

    let cli = Cli::parse();
    if cli.urls.is_empty() {
        bail!("at least one --url is required");
    }

    let selectors = parser::ListingSelectors::new(
        &cli.item_selector,
        &cli.title_selector,
        &cli.price_selector,
        &cli.link_selector,
    )?;
    let client = fetcher::build_client(&cli.user_agent, cli.timeout_secs)?;

    let mut listings = Vec::new();
    for (index, url) in cli.urls.iter().enumerate() {
        info!(%url, "fetching page");
        let html = fetcher::fetch_html(&client, url).await?;

        let mut page_listings = parser::parse_listings(&html, url, &selectors);
        if page_listings.is_empty() {
            warn!(%url, "no listings matched the configured selectors");
        } else {
            info!(%url, count = page_listings.len(), "parsed listings");
        }

        listings.append(&mut page_listings);

        if index + 1 < cli.urls.len() && cli.delay_ms > 0 {
            sleep(Duration::from_millis(cli.delay_ms)).await;
        }
    }

    output::write_listings(&listings, &cli.output, cli.format)
        .with_context(|| format!("failed to write {}", cli.output.display()))?;

    info!(
        count = listings.len(),
        output = %cli.output.display(),
        "scrape completed"
    );

    Ok(())
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
}
