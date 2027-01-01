use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::{Duration, Instant};

use laravel::http::client::{self, Response as ClientResponse, reqwest};
use scraper::{ElementRef, Html, Selector};
use serde::Serialize;
use serde_json::Value;
use url::{Host, Url};

const MAX_IMAGES: usize = 24;
const MAX_HTML_BYTES: usize = 2 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;
const FETCH_TIMEOUT: Duration = Duration::from_secs(8);
const UNREACHABLE: &str = "Could not reach this store (timed out or blocked). You can fill in the details manually.";

#[derive(Debug, Clone, Default, Serialize)]
pub struct UrlMetadata {
    pub title: Option<String>,
    pub price_minor: Option<i64>,
    pub currency: Option<String>,
    pub image_url: Option<String>,
    pub images: Vec<String>,
    pub warning: Option<String>,
}

/// Returns true only for globally routable public IP addresses (blocks loopback,
/// private networks, CGNAT, link-local / cloud metadata, multicast, etc.).
pub fn is_safe_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_safe_public_ipv4(v4),
        IpAddr::V6(v6) => is_safe_public_ipv6(v6),
    }
}

fn is_safe_public_ipv4(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    let is_cgnat = a == 100 && (64..=127).contains(&b);
    let is_benchmark = a == 198 && (18..=19).contains(&b);
    let is_reserved_high = a >= 240;

    !ip.is_private()
        && !ip.is_loopback()
        && !ip.is_link_local()
        && !ip.is_broadcast()
        && !ip.is_documentation()
        && !ip.is_unspecified()
        && !ip.is_multicast()
        && !is_cgnat
        && !is_benchmark
        && !is_reserved_high
        && a != 0
}

fn is_safe_public_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_safe_public_ipv4(v4);
    }
    let seg0 = ip.segments()[0];
    let is_ula = (seg0 & 0xfe00) == 0xfc00;
    let is_link_local = (seg0 & 0xffc0) == 0xfe80;

    !ip.is_loopback() && !ip.is_unspecified() && !ip.is_multicast() && !is_ula && !is_link_local
}

/// Returns the public addresses a domain resolved to (empty for IP hosts).
async fn validate_public_url(url: &Url) -> Result<Vec<SocketAddr>, String> {
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err("Only http:// and https:// URLs are supported.".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("URLs with embedded credentials are not supported.".into());
    }

    let Some(host) = url.host() else {
        return Err("Please enter a valid http:// or https:// URL.".into());
    };

    match host {
        Host::Ipv4(v4) => {
            if !is_safe_public_ipv4(v4) {
                return Err("Private or local network URLs cannot be fetched.".into());
            }
            Ok(Vec::new())
        }
        Host::Ipv6(v6) => {
            if !is_safe_public_ipv6(v6) {
                return Err("Private or local network URLs cannot be fetched.".into());
            }
            Ok(Vec::new())
        }
        Host::Domain(domain) => {
            let lower = domain.to_ascii_lowercase();
            if lower == "localhost"
                || lower.ends_with(".localhost")
                || lower.ends_with(".local")
                || lower.ends_with(".internal")
            {
                return Err("Private or local network URLs cannot be fetched.".into());
            }
            let port = url.port_or_known_default().unwrap_or(443);
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((domain, port))
                .await
                .map_err(|_| {
                    "Could not resolve this store's domain. You can fill in the details manually.".to_string()
                })?
                .collect();
            if addrs.iter().any(|addr| !is_safe_public_ip(addr.ip())) {
                return Err("Private or local network URLs cannot be fetched.".into());
            }
            if addrs.is_empty() {
                return Err("Could not resolve this store's domain. You can fill in the details manually.".into());
            }
            Ok(addrs)
        }
    }
}

/// Follows redirects by hand so that every hop is checked, and connects only to the
/// addresses that were checked so that a second DNS lookup can't return a private one.
async fn fetch_public_page(mut url: Url) -> Result<(Url, ClientResponse), String> {
    let deadline = Instant::now() + FETCH_TIMEOUT;

    for _ in 0..=MAX_REDIRECTS {
        let addrs = validate_public_url(&url).await?;
        let domain = url.domain().map(str::to_owned);

        let resp = client::get(url.as_str())
            .header(
                "User-Agent",
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36",
            )
            .header(
                "Accept",
                "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8",
            )
            .header("Accept-Language", "pl-PL,pl;q=0.9,en-US;q=0.8,en;q=0.7")
            .timeout(deadline.saturating_duration_since(Instant::now()))
            .configure_transport(move |transport| {
                let transport = transport.redirect(reqwest::redirect::Policy::none());
                match &domain {
                    Some(domain) => transport.resolve_to_addrs(domain, &addrs),
                    None => transport,
                }
            })
            .await
            .map_err(|_| UNREACHABLE.to_string())?;

        let next = match resp.header("location") {
            Some(location) if resp.redirect() => url.join(location).map_err(|_| UNREACHABLE.to_string())?,
            _ => return Ok((url, resp)),
        };
        url = next;
    }

    Err(UNREACHABLE.into())
}

pub async fn fetch_url_metadata(raw_url: &str) -> UrlMetadata {
    let trimmed = raw_url.trim();
    let Ok(requested_url) = Url::parse(trimmed) else {
        return UrlMetadata {
            warning: Some("Please enter a valid http:// or https:// URL.".into()),
            ..Default::default()
        };
    };
    let (base_url, resp) = match fetch_public_page(requested_url).await {
        Ok(page) => page,
        Err(msg) => {
            return UrlMetadata {
                warning: Some(msg),
                ..Default::default()
            };
        }
    };

    let status = resp.status();
    let raw_html = resp.text();
    let html = if raw_html.len() > MAX_HTML_BYTES {
        let mut end = MAX_HTML_BYTES;
        while !raw_html.is_char_boundary(end) && end > 0 {
            end -= 1;
        }
        &raw_html[..end]
    } else {
        &raw_html
    };

    let mut meta = parse_product_html(html, &base_url);

    if is_bot_challenge_page(status.as_u16(), html, meta.title.as_deref()) {
        return UrlMetadata {
            warning: Some(
                "This store uses bot protection (e.g. Cloudflare) and blocked automated autofill. Please enter the item details manually."
                    .into(),
            ),
            ..Default::default()
        };
    }

    if status.as_u16() >= 400 && meta.price_minor.is_none() && meta.images.is_empty() {
        return UrlMetadata {
            warning: Some(format!(
                "This store blocked automated autofill (HTTP {}). Please enter the item details manually.",
                status.as_u16()
            )),
            ..Default::default()
        };
    }

    if meta.title.is_none() && meta.price_minor.is_none() && meta.images.is_empty() {
        meta.warning = Some(
            "No product metadata was found on this page (it may require JavaScript or anti-bot verification).".into(),
        );
    }

    meta
}

/// Parse product metadata (title, price, currency, and ordered candidate images) from HTML.
pub fn parse_product_html(html: &str, base_url: &Url) -> UrlMetadata {
    let document = Html::parse_document(html);

    let html_title = extract_element_text(&document, "title");
    if is_bot_challenge_page(200, html, html_title.as_deref()) {
        return UrlMetadata {
            warning: Some(
                "This store uses bot protection (e.g. Cloudflare) and blocked automated autofill. Please enter the item details manually."
                    .into(),
            ),
            ..Default::default()
        };
    }

    let mut title: Option<String> = None;
    let mut price_minor: Option<i64> = None;
    let mut currency: Option<String> = None;
    let mut images: Vec<String> = Vec::new();
    let mut seen_images: HashSet<String> = HashSet::new();

    // 1. JSON-LD (schema.org/Product, ProductGroup, Offer, AggregateOffer) — highest accuracy
    let json_ld = extract_json_ld(&document, base_url);
    if title.is_none() {
        title = json_ld.title;
    }
    if price_minor.is_none() {
        price_minor = json_ld.price_minor;
    }
    if currency.is_none() {
        currency = json_ld.currency;
    }
    for img in json_ld.images {
        push_unique_image(&mut images, &mut seen_images, &img, base_url, false);
    }

    // 2. OpenGraph & Twitter meta tags + <link rel="image_src">
    if title.is_none() {
        title = get_meta(&document, &["og:title", "twitter:title"]);
    }
    if price_minor.is_none()
        && let Some(raw_price) = get_meta(
            &document,
            &["product:price:amount", "og:price:amount", "price", "twitter:data1"],
        )
    {
        price_minor = parse_price_to_minor(&raw_price);
        if currency.is_none() {
            currency = detect_currency_from_text(&raw_price);
        }
    }
    if currency.is_none() {
        currency = get_meta(
            &document,
            &["product:price:currency", "og:price:currency", "priceCurrency"],
        )
        .and_then(|c| normalize_currency(&c));
    }

    for meta_img in get_all_meta_values(
        &document,
        &[
            "og:image:secure_url",
            "og:image",
            "og:image:url",
            "twitter:image",
            "twitter:image:src",
        ],
    ) {
        push_unique_image(&mut images, &mut seen_images, &meta_img, base_url, false);
    }
    if let Ok(sel) = Selector::parse(r#"link[rel="image_src"]"#) {
        for el in document.select(&sel) {
            if let Some(href) = el.value().attr("href") {
                push_unique_image(&mut images, &mut seen_images, href, base_url, false);
            }
        }
    }

    // 3. HTML Microdata (itemprop)
    if title.is_none() {
        title = extract_microdata_text(&document, r#"[itemtype*="Product"] [itemprop="name"]"#)
            .or_else(|| extract_microdata_text(&document, r#"[itemprop="name"]"#));
    }
    if price_minor.is_none()
        && let Some(raw_price) = extract_microdata_text(&document, r#"[itemprop="price"]"#)
    {
        price_minor = parse_price_to_minor(&raw_price);
        if currency.is_none() {
            currency = detect_currency_from_text(&raw_price);
        }
    }
    if currency.is_none() {
        currency =
            extract_microdata_text(&document, r#"[itemprop="priceCurrency"]"#).and_then(|c| normalize_currency(&c));
    }
    if let Ok(sel) = Selector::parse(r#"[itemprop="image"]"#) {
        for el in document.select(&sel) {
            for attr in ["content", "src", "href", "data-src"] {
                if let Some(val) = el.value().attr(attr) {
                    push_unique_image(&mut images, &mut seen_images, val, base_url, false);
                }
            }
        }
    }

    // 4. Common e-commerce data-price attributes fallback
    if price_minor.is_none() {
        for selector_str in ["[data-price-amount]", "[data-product-price]", "[data-price]"] {
            if let Ok(sel) = Selector::parse(selector_str) {
                for el in document.select(&sel) {
                    let attr_name = selector_str.trim_matches(['[', ']']);
                    if let Some(raw) = el.value().attr(attr_name)
                        && let Some(parsed) = parse_price_to_minor(raw)
                    {
                        price_minor = Some(parsed);
                        if currency.is_none() {
                            currency = detect_currency_from_text(raw);
                        }
                        break;
                    }
                }
            }
            if price_minor.is_some() {
                break;
            }
        }
    }

    // 5. Fallback title from <h1> or <title>
    if title.is_none() {
        title = extract_element_text(&document, "h1").or_else(|| extract_element_text(&document, "title"));
    }

    // 6. Infer currency from TLD if price was found without explicit currency
    if price_minor.is_some() && currency.is_none() {
        currency = infer_currency_from_host(base_url.host_str().unwrap_or_default());
    }

    // 7. Page <img> gallery candidates (filtered for product photos)
    extract_page_images(&document, base_url, &mut images, &mut seen_images);

    let image_url = images.first().cloned();

    UrlMetadata {
        title: title.map(|t| collapse_whitespace(&t)).filter(|t| !t.is_empty()),
        price_minor,
        currency,
        image_url,
        images,
        warning: None,
    }
}

#[derive(Default)]
struct JsonLdExtraction {
    title: Option<String>,
    price_minor: Option<i64>,
    currency: Option<String>,
    images: Vec<String>,
}

fn extract_json_ld(document: &Html, base_url: &Url) -> JsonLdExtraction {
    let mut result = JsonLdExtraction::default();
    let Ok(sel) = Selector::parse(r#"script[type="application/ld+json"]"#) else {
        return result;
    };

    for script in document.select(&sel) {
        let raw = script.text().collect::<String>();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        walk_json_ld(&value, base_url, &mut result);
    }

    result
}

fn walk_json_ld(value: &Value, base_url: &Url, out: &mut JsonLdExtraction) {
    match value {
        Value::Array(items) => {
            for item in items {
                walk_json_ld(item, base_url, out);
            }
        }
        Value::Object(map) => {
            if let Some(graph) = map.get("@graph") {
                walk_json_ld(graph, base_url, out);
            }

            if is_product_node(map) {
                if out.title.is_none()
                    && let Some(name) = map.get("name").and_then(Value::as_str)
                {
                    let cleaned = collapse_whitespace(name);
                    if !cleaned.is_empty() {
                        out.title = Some(cleaned);
                    }
                }

                if let Some(img) = map.get("image") {
                    collect_json_ld_images(img, base_url, &mut out.images);
                }

                if let Some(offers) = map.get("offers") {
                    extract_offers(offers, out);
                }

                if let Some(variants) = map.get("hasVariant")
                    && let Value::Array(arr) = variants
                {
                    for v in arr {
                        if let Some(v_img) = v.get("image") {
                            collect_json_ld_images(v_img, base_url, &mut out.images);
                        }
                        if out.price_minor.is_none()
                            && let Some(v_offers) = v.get("offers")
                        {
                            extract_offers(v_offers, out);
                        }
                    }
                }
            } else if let Some(main_entity) = map.get("mainEntity") {
                walk_json_ld(main_entity, base_url, out);
            }
        }
        _ => {}
    }
}

fn is_product_node(map: &serde_json::Map<String, Value>) -> bool {
    let Some(ty) = map.get("@type") else {
        return false;
    };
    let matches_product = |s: &str| {
        let lower = s.to_lowercase();
        lower == "product" || lower == "productgroup" || lower.ends_with("/product") || lower.ends_with("/productgroup")
    };
    match ty {
        Value::String(s) => matches_product(s),
        Value::Array(arr) => arr.iter().any(|v| v.as_str().is_some_and(matches_product)),
        _ => false,
    }
}

fn collect_json_ld_images(value: &Value, base_url: &Url, out: &mut Vec<String>) {
    match value {
        Value::String(s) => {
            if let Some(resolved) = resolve_url(s, base_url) {
                out.push(resolved);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                collect_json_ld_images(item, base_url, out);
            }
        }
        Value::Object(obj) => {
            for key in ["url", "contentUrl"] {
                if let Some(s) = obj.get(key).and_then(Value::as_str)
                    && let Some(resolved) = resolve_url(s, base_url)
                {
                    out.push(resolved);
                }
            }
        }
        _ => {}
    }
}

fn extract_offers(offers: &Value, out: &mut JsonLdExtraction) {
    match offers {
        Value::Array(arr) => {
            for item in arr {
                extract_offers(item, out);
                if out.price_minor.is_some() && out.currency.is_some() {
                    break;
                }
            }
        }
        Value::Object(obj) => {
            if out.currency.is_none()
                && let Some(cur) = obj.get("priceCurrency").and_then(Value::as_str)
            {
                out.currency = normalize_currency(cur);
            }

            if out.price_minor.is_none() {
                for key in ["price", "lowPrice"] {
                    if let Some(val) = obj.get(key)
                        && let Some(minor) = parse_json_price(val)
                    {
                        out.price_minor = Some(minor);
                        break;
                    }
                }
            }

            if let Some(spec) = obj.get("priceSpecification") {
                extract_offers(spec, out);
            }

            if let Some(nested) = obj.get("offers") {
                extract_offers(nested, out);
            }
        }
        _ => {}
    }
}

fn parse_json_price(value: &Value) -> Option<i64> {
    match value {
        Value::Number(n) => {
            let f = n.as_f64()?;
            if f > 0.0 && f < 1_000_000_000.0 {
                Some((f * 100.0).round() as i64)
            } else {
                None
            }
        }
        Value::String(s) => parse_price_to_minor(s),
        _ => None,
    }
}

fn get_meta(document: &Html, keys: &[&str]) -> Option<String> {
    let Ok(sel) = Selector::parse("meta[content]") else {
        return None;
    };
    for key in keys {
        for el in document.select(&sel) {
            let prop = el.value().attr("property").unwrap_or_default();
            let name = el.value().attr("name").unwrap_or_default();
            if (prop.eq_ignore_ascii_case(key) || name.eq_ignore_ascii_case(key))
                && let Some(content) = el.value().attr("content")
            {
                let cleaned = collapse_whitespace(content);
                if !cleaned.is_empty() {
                    return Some(cleaned);
                }
            }
        }
    }
    None
}

fn get_all_meta_values(document: &Html, keys: &[&str]) -> Vec<String> {
    let mut values = Vec::new();
    let Ok(sel) = Selector::parse("meta[content]") else {
        return values;
    };
    for key in keys {
        for el in document.select(&sel) {
            let prop = el.value().attr("property").unwrap_or_default();
            let name = el.value().attr("name").unwrap_or_default();
            if (prop.eq_ignore_ascii_case(key) || name.eq_ignore_ascii_case(key))
                && let Some(content) = el.value().attr("content")
            {
                let trimmed = content.trim();
                if !trimmed.is_empty() {
                    values.push(trimmed.to_string());
                }
            }
        }
    }
    values
}

fn extract_microdata_text(document: &Html, selector_str: &str) -> Option<String> {
    let Ok(sel) = Selector::parse(selector_str) else {
        return None;
    };
    for el in document.select(&sel) {
        if let Some(content) = el.value().attr("content") {
            let cleaned = collapse_whitespace(content);
            if !cleaned.is_empty() {
                return Some(cleaned);
            }
        }
        let text = collapse_whitespace(&el.text().collect::<String>());
        if !text.is_empty() {
            return Some(text);
        }
    }
    None
}

fn extract_element_text(document: &Html, selector_str: &str) -> Option<String> {
    let Ok(sel) = Selector::parse(selector_str) else {
        return None;
    };
    for el in document.select(&sel) {
        let text = collapse_whitespace(&el.text().collect::<String>());
        if !text.is_empty() {
            return Some(text);
        }
    }
    None
}

fn extract_page_images(document: &Html, base_url: &Url, images: &mut Vec<String>, seen: &mut HashSet<String>) {
    let Ok(sel) = Selector::parse("img") else {
        return;
    };

    for el in document.select(&sel) {
        if images.len() >= MAX_IMAGES {
            break;
        }
        if is_tiny_img(&el) {
            continue;
        }

        // Prefer high-res lazy/zoom attributes or largest srcset entry
        if let Some(srcset) = el.value().attr("srcset").or_else(|| el.value().attr("data-srcset"))
            && let Some(best) = pick_largest_from_srcset(srcset)
        {
            push_unique_image(images, seen, &best, base_url, true);
        }

        for attr in [
            "data-zoom-image",
            "data-large-image",
            "data-original",
            "data-src",
            "data-lazy-src",
            "src",
        ] {
            if let Some(raw) = el.value().attr(attr) {
                push_unique_image(images, seen, raw, base_url, true);
            }
        }
    }
}

fn is_tiny_img(el: &ElementRef<'_>) -> bool {
    for attr in ["width", "height"] {
        if let Some(val) = el.value().attr(attr) {
            let digits: String = val.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(px) = digits.parse::<u32>()
                && px > 0
                && px < 80
            {
                return true;
            }
        }
    }
    false
}

fn pick_largest_from_srcset(srcset: &str) -> Option<String> {
    let mut best: Option<(u32, String)> = None;
    for candidate in srcset.split(',') {
        let mut parts = candidate.split_whitespace();
        let Some(url_part) = parts.next() else {
            continue;
        };
        let weight = parts
            .next()
            .and_then(|d| {
                if let Some(w) = d.strip_suffix('w') {
                    w.parse::<u32>().ok()
                } else if let Some(x) = d.strip_suffix('x') {
                    x.parse::<f32>().ok().map(|v| (v * 1000.0) as u32)
                } else {
                    None
                }
            })
            .unwrap_or(1);

        if best.as_ref().is_none_or(|(best_w, _)| weight > *best_w) {
            best = Some((weight, url_part.to_string()));
        }
    }
    best.map(|(_, u)| u)
}

fn push_unique_image(
    images: &mut Vec<String>,
    seen: &mut HashSet<String>,
    raw: &str,
    base_url: &Url,
    strict_filter: bool,
) {
    if images.len() >= MAX_IMAGES {
        return;
    }
    let Some(resolved) = resolve_url(raw, base_url) else {
        return;
    };
    if is_ignored_image_url(&resolved, strict_filter) {
        return;
    }
    if seen.insert(resolved.clone()) {
        images.push(resolved);
    }
}

fn resolve_url(raw: &str, base_url: &Url) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.starts_with("data:") || trimmed.starts_with("javascript:") {
        return None;
    }
    let joined = base_url.join(trimmed).ok()?;
    if joined.scheme() == "http" || joined.scheme() == "https" {
        Some(joined.to_string())
    } else {
        None
    }
}

fn is_ignored_image_url(url_str: &str, strict_filter: bool) -> bool {
    let lower = url_str.to_lowercase();
    let path_part = lower.split('?').next().unwrap_or(&lower);
    if path_part.ends_with(".svg") || path_part.ends_with(".ico") {
        return true;
    }
    if strict_filter && path_part.ends_with(".gif") {
        return true;
    }
    if strict_filter {
        const NOISE_TOKENS: &[&str] = &[
            "logo",
            "favicon",
            "sprite",
            "icon",
            "avatar",
            "pixel",
            "tracker",
            "analytics",
            "placeholder",
            "spinner",
            "loading",
            "1x1",
            "badge",
            "payment",
            "mastercard",
            "visa",
            "blik",
            "inpost",
        ];
        if NOISE_TOKENS.iter().any(|token| lower.contains(token)) {
            return true;
        }
    }
    false
}

/// Parse international price strings into integer minor units (e.g. cents / grosze).
/// Supports: "2999.99", "2 999,99 zł", "1,299.50", "1.299,50", "499,-", "1,299".
pub fn parse_price_to_minor(raw: &str) -> Option<i64> {
    // Strip currency symbols & spaces, keep digits, dots, and commas
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    let trimmed = cleaned.trim_matches(['.', ',']);
    if trimmed.is_empty() {
        return None;
    }

    let last_dot = trimmed.rfind('.');
    let last_comma = trimmed.rfind(',');

    let normalized = match (last_dot, last_comma) {
        // Both present: whichever appears last is the decimal separator
        (Some(d), Some(c)) if c > d => trimmed.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => trimmed.replace(',', ""),
        // Only comma present: decimal if 1-2 digits follow it, otherwise thousands separator
        (None, Some(c)) => {
            let decimals = trimmed.len() - c - 1;
            if decimals == 1 || decimals == 2 {
                trimmed.replace(',', ".")
            } else {
                trimmed.replace(',', "")
            }
        }
        // Only dot present: decimal if 1-2 digits follow it and there's only one dot
        (Some(d), None) => {
            let dot_count = trimmed.chars().filter(|ch| *ch == '.').count();
            let decimals = trimmed.len() - d - 1;
            if dot_count == 1 && (decimals == 1 || decimals == 2) {
                trimmed.to_string()
            } else if dot_count > 1 || decimals == 3 {
                trimmed.replace('.', "")
            } else {
                trimmed.to_string()
            }
        }
        (None, None) => trimmed.to_string(),
    };

    let amount: f64 = normalized.parse().ok()?;
    if amount <= 0.0 || amount >= 1_000_000_000.0 {
        return None;
    }
    Some((amount * 100.0).round() as i64)
}

fn normalize_currency(raw: &str) -> Option<String> {
    let upper = raw.trim().to_uppercase();
    match upper.as_str() {
        "PLN" | "ZŁ" | "ZL" => Some("PLN".into()),
        "EUR" | "€" => Some("EUR".into()),
        "USD" | "$" => Some("USD".into()),
        "GBP" | "£" => Some("GBP".into()),
        "CHF" => Some("CHF".into()),
        "CZK" | "KČ" => Some("CZK".into()),
        "UAH" | "₴" => Some("UAH".into()),
        _ if upper.len() == 3 && upper.chars().all(|c| c.is_ascii_alphabetic()) => Some(upper),
        _ => None,
    }
}

fn detect_currency_from_text(raw: &str) -> Option<String> {
    let lower = raw.to_lowercase();
    if lower.contains("zł") || lower.contains("pln") {
        Some("PLN".into())
    } else if lower.contains('€') || lower.contains("eur") {
        Some("EUR".into())
    } else if lower.contains('£') || lower.contains("gbp") {
        Some("GBP".into())
    } else if lower.contains('$') || lower.contains("usd") {
        Some("USD".into())
    } else if lower.contains("chf") {
        Some("CHF".into())
    } else if lower.contains("kč") || lower.contains("czk") {
        Some("CZK".into())
    } else if lower.contains('₴') || lower.contains("uah") {
        Some("UAH".into())
    } else {
        None
    }
}

fn infer_currency_from_host(host: &str) -> Option<String> {
    let lower = host.to_lowercase();
    if lower.ends_with(".pl") {
        Some("PLN".into())
    } else if lower.ends_with(".de")
        || lower.ends_with(".fr")
        || lower.ends_with(".es")
        || lower.ends_with(".it")
        || lower.ends_with(".nl")
    {
        Some("EUR".into())
    } else if lower.ends_with(".co.uk") || lower.ends_with(".uk") {
        Some("GBP".into())
    } else if lower.ends_with(".cz") {
        Some("CZK".into())
    } else if lower.ends_with(".ch") {
        Some("CHF".into())
    } else if lower.ends_with(".ua") {
        Some("UAH".into())
    } else {
        None
    }
}

fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_bot_challenge_page(status: u16, html: &str, title: Option<&str>) -> bool {
    let lower_html = html.to_lowercase();

    const HTML_MARKERS: &[&str] = &[
        "cdn-cgi/challenge-platform",
        "challenges.cloudflare.com",
        "cf-turnstile",
        "_cf_chl_opt",
        "geo.captcha-delivery.com",
        "px-captcha",
        "checking your browser before accessing",
        "enable javascript and cookies to continue",
        "verify you are human",
    ];
    if HTML_MARKERS.iter().any(|marker| lower_html.contains(marker)) {
        return true;
    }

    if let Some(raw_title) = title {
        let normalized_title = raw_title.trim().to_lowercase();
        const CHALLENGE_TITLES: &[&str] = &[
            "just a moment...",
            "just a moment",
            "attention required!",
            "attention required! | cloudflare",
            "access denied",
            "robot or human?",
            "are you a robot?",
            "security check",
            "bot verification",
            "ddos-guard",
            "one more step",
            "pardon our interruption",
            "please wait...",
            "verify you are human",
            "cierpliwości...",
            "chwileczkę...",
        ];
        if CHALLENGE_TITLES
            .iter()
            .any(|t| normalized_title == *t || normalized_title.starts_with(t))
        {
            return true;
        }
    }

    matches!(status, 403 | 429 | 503) && lower_html.contains("cloudflare")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_ld_product_with_multiple_images_and_price() {
        let html = r#"
        <!doctype html>
        <html>
          <head>
            <meta property="og:title" content="Wrong Generic Title" />
            <meta property="og:image" content="https://shop.pl/promo-banner.jpg" />
            <script type="application/ld+json">
            {
              "@context": "https://schema.org/",
              "@type": "Product",
              "name": "LG OLED55C4 55\" 4K TV",
              "image": [
                "https://cdn.shop.pl/tv-front.jpg",
                "https://cdn.shop.pl/tv-side.jpg"
              ],
              "offers": {
                "@type": "Offer",
                "priceCurrency": "PLN",
                "price": "4 899,99"
              }
            }
            </script>
          </head>
          <body>
            <img src="/gallery/tv-back.jpg" width="800" height="600" />
            <img src="/assets/logo.png" width="200" height="60" />
          </body>
        </html>
        "#;

        let base = Url::parse("https://shop.pl/product/lg-oled").unwrap();
        let meta = parse_product_html(html, &base);

        assert_eq!(meta.title.as_deref(), Some("LG OLED55C4 55\" 4K TV"));
        assert_eq!(meta.price_minor, Some(489_999));
        assert_eq!(meta.currency.as_deref(), Some("PLN"));
        assert_eq!(meta.image_url.as_deref(), Some("https://cdn.shop.pl/tv-front.jpg"));
        assert_eq!(
            meta.images,
            vec![
                "https://cdn.shop.pl/tv-front.jpg",
                "https://cdn.shop.pl/tv-side.jpg",
                "https://shop.pl/promo-banner.jpg",
                "https://shop.pl/gallery/tv-back.jpg",
            ]
        );
    }

    #[test]
    fn parses_opengraph_and_microdata_price_fallbacks() {
        let html = r#"
        <html>
          <head>
            <meta property="og:title" content="Sony WH-1000XM5" />
            <meta property="product:price:amount" content="1299.50" />
            <meta property="product:price:currency" content="PLN" />
            <meta property="og:image" content="//cdn.example.com/xm5.webp" />
          </head>
          <body></body>
        </html>
        "#;
        let base = Url::parse("https://example.pl/xm5").unwrap();
        let meta = parse_product_html(html, &base);

        assert_eq!(meta.title.as_deref(), Some("Sony WH-1000XM5"));
        assert_eq!(meta.price_minor, Some(129_950));
        assert_eq!(meta.currency.as_deref(), Some("PLN"));
        assert_eq!(meta.image_url.as_deref(), Some("https://cdn.example.com/xm5.webp"));
    }

    #[test]
    fn rejects_cloudflare_and_bot_challenge_pages() {
        let cf_html = r#"
        <!doctype html>
        <html>
          <head>
            <title>Just a moment...</title>
            <script src="/cdn-cgi/challenge-platform/h/b/orchestrate/chl_page/v1"></script>
          </head>
          <body><p>Enable JavaScript and cookies to continue</p></body>
        </html>
        "#;
        let base = Url::parse("https://shop.pl/lampka-benq.html").unwrap();
        let meta = parse_product_html(cf_html, &base);

        assert!(meta.title.is_none());
        assert!(meta.price_minor.is_none());
        assert!(meta.images.is_empty());
        assert!(meta.warning.is_some());

        let akamai_html = "<html><head><title>Access Denied</title></head><body>Denied</body></html>";
        let meta2 = parse_product_html(akamai_html, &base);
        assert!(meta2.title.is_none());
        assert!(meta2.warning.is_some());
    }

    #[test]
    fn parses_international_price_formats() {
        assert_eq!(parse_price_to_minor("2999.99"), Some(299_999));
        assert_eq!(parse_price_to_minor("2 999,99 zł"), Some(299_999));
        assert_eq!(parse_price_to_minor("1,299.50 USD"), Some(129_950));
        assert_eq!(parse_price_to_minor("1.299,50 €"), Some(129_950));
        assert_eq!(parse_price_to_minor("499,-"), Some(49_900));
        assert_eq!(parse_price_to_minor("1,299"), Some(129_900));
        assert_eq!(parse_price_to_minor("0"), None);
    }
}
