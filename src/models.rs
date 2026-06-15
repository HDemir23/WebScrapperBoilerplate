use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CarListing {
    pub title: String,
    pub price: Option<String>,
    pub url: Option<String>,
    pub source_url: String,
}
