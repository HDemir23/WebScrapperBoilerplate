use std::{fs::File, path::Path};

use anyhow::{Context, Result};
use clap::ValueEnum;

use crate::models::CarListing;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Csv,
    Json,
}

pub fn write_listings(
    listings: &[CarListing],
    output_path: &Path,
    format: OutputFormat,
) -> Result<()> {
    if let Some(parent) = output_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create output directory {}", parent.display()))?;
    }

    match format {
        OutputFormat::Csv => write_csv(listings, output_path),
        OutputFormat::Json => write_json(listings, output_path),
    }
}

fn write_csv(listings: &[CarListing], output_path: &Path) -> Result<()> {
    let mut writer = csv::Writer::from_path(output_path)
        .with_context(|| format!("failed to create CSV {}", output_path.display()))?;

    for listing in listings {
        writer
            .serialize(listing)
            .with_context(|| format!("failed to write CSV row for {}", listing.title))?;
    }

    writer
        .flush()
        .with_context(|| format!("failed to flush CSV {}", output_path.display()))
}

fn write_json(listings: &[CarListing], output_path: &Path) -> Result<()> {
    let file = File::create(output_path)
        .with_context(|| format!("failed to create JSON {}", output_path.display()))?;

    serde_json::to_writer_pretty(file, listings)
        .with_context(|| format!("failed to write JSON {}", output_path.display()))
}
