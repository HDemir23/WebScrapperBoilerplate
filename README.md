# CarScrapper

Rust ile yazilmis, CSS selector tabanli web scraper boilerplate'i.

## Ozellikler

- `reqwest` ile async HTTP istekleri
- `scraper` crate'i ile HTML parse etme
- CLI uzerinden URL ve selector ayarlari
- CSV veya JSON cikti
- User-Agent, timeout ve istekler arasi bekleme ayarlari
- Temiz moduler yapi: `fetcher`, `parser`, `output`, `models`

## Kurulum

```bash
cargo build
```

## Kullanim

Varsayilan selector'larla tek URL scrape etmek:

```bash
cargo run -- --url "https://example.com/cars" --output cars.csv
```

Siteye gore selector'lari vermek:

```bash
cargo run -- \
  --url "https://example.com/cars" \
  --item-selector ".listing-card" \
  --title-selector ".listing-title" \
  --price-selector ".listing-price" \
  --link-selector "a.listing-link" \
  --output cars.json \
  --format json
```

Birden fazla URL:

```bash
cargo run -- \
  --url "https://example.com/cars?page=1" \
  --url "https://example.com/cars?page=2" \
  --delay-ms 1500 \
  --output cars.csv
```

## CLI

```text
--url              Scrape edilecek URL. Birden fazla kez kullanilabilir.
--item-selector    Her ilan kartini secen CSS selector.
--title-selector   Ilan basligini secen CSS selector.
--price-selector   Ilan fiyatini secen CSS selector.
--link-selector    Ilan linkini secen CSS selector.
--output           Cikti dosyasi.
--format           csv veya json.
--user-agent       HTTP User-Agent.
--timeout-secs     HTTP timeout.
--delay-ms         URL'ler arasinda beklenecek sure.
```

## Notlar

Her site icin `robots.txt`, kullanim sartlari ve rate limit kurallarini kontrol et. Dinamik render edilen sitelerde HTML icinde veri yoksa Playwright/Chrome tabanli bir katman eklemek gerekir.
