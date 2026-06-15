use anyhow::{Result, anyhow};
use scraper::{ElementRef, Html, Selector};
use url::Url;

use crate::models::CarListing;

pub struct ListingSelectors {
    item: Selector,
    title: Selector,
    price: Selector,
    link: Selector,
}

impl ListingSelectors {
    pub fn new(item: &str, title: &str, price: &str, link: &str) -> Result<Self> {
        Ok(Self {
            item: parse_selector("item", item)?,
            title: parse_selector("title", title)?,
            price: parse_selector("price", price)?,
            link: parse_selector("link", link)?,
        })
    }
}

pub fn parse_listings(
    html: &str,
    source_url: &str,
    selectors: &ListingSelectors,
) -> Vec<CarListing> {
    let document = Html::parse_document(html);

    document
        .select(&selectors.item)
        .filter_map(|item| parse_listing(item, source_url, selectors))
        .collect()
}

fn parse_listing(
    item: ElementRef<'_>,
    source_url: &str,
    selectors: &ListingSelectors,
) -> Option<CarListing> {
    let title = item
        .select(&selectors.title)
        .next()
        .map(normalized_text)
        .filter(|text| !text.is_empty())?;

    let price = item
        .select(&selectors.price)
        .next()
        .map(normalized_text)
        .filter(|text| !text.is_empty());

    let url = item
        .select(&selectors.link)
        .next()
        .and_then(|link| link.value().attr("href"))
        .and_then(|href| absolutize_url(source_url, href));

    Some(CarListing {
        title,
        price,
        url,
        source_url: source_url.to_owned(),
    })
}

fn parse_selector(name: &str, selector: &str) -> Result<Selector> {
    Selector::parse(selector)
        .map_err(|err| anyhow!("invalid {name} selector `{selector}`: {err:?}"))
}

fn normalized_text(element: ElementRef<'_>) -> String {
    element
        .text()
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
}

fn absolutize_url(source_url: &str, href: &str) -> Option<String> {
    Url::parse(source_url)
        .ok()
        .and_then(|base| base.join(href).ok())
        .map(|url| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_listing_fields() {
        let html = r#"
            <article class="listing">
                <a class="listing-link" href="/cars/1">
                    <h2 class="title">2022 Toyota Corolla</h2>
                </a>
                <span class="price">  950,000 TL </span>
            </article>
        "#;
        let selectors = ListingSelectors::new(".listing", ".title", ".price", ".listing-link")
            .expect("valid selectors");

        let listings = parse_listings(html, "https://example.com/search", &selectors);

        assert_eq!(
            listings,
            vec![CarListing {
                title: "2022 Toyota Corolla".to_owned(),
                price: Some("950,000 TL".to_owned()),
                url: Some("https://example.com/cars/1".to_owned()),
                source_url: "https://example.com/search".to_owned(),
            }]
        );
    }

    #[test]
    fn skips_items_without_title() {
        let html = r#"<article class="listing"><span class="price">123</span></article>"#;
        let selectors =
            ListingSelectors::new(".listing", ".title", ".price", "a").expect("valid selectors");

        let listings = parse_listings(html, "https://example.com/search", &selectors);

        assert!(listings.is_empty());
    }
}
