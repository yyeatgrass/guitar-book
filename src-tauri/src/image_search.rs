use crate::models::{ImageSearchHit, ImageSearchResponse};
use crate::sheet_image_filter::filter_sheet_like_images;
use futures::join;
use regex::Regex;
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;
use std::{collections::HashSet, time::Duration};
use tokio::time::timeout;
use url::Url;

const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36 GuitarBook/2.0";
const IMAGE_TIMEOUT: Duration = Duration::from_secs(8);
/// Fetch extra candidates so staff-image filtering can still fill the top 10.
const MAX_IMAGE_CANDIDATES: usize = 28;

#[tauri::command]
pub async fn search_sheet_images(
    song: String,
    artist: String,
    instrument: String,
) -> Result<ImageSearchResponse, String> {
    let (international_query, chinese_query) = image_queries(&song, &artist, &instrument)?;
    let client = image_client()?;

    let (google, baidu) = join!(
        with_deadline(
            fetch_google_images(&client, &international_query),
            IMAGE_TIMEOUT
        ),
        with_deadline(fetch_baidu_images(&client, &chinese_query), IMAGE_TIMEOUT)
    );

    let mut warnings = Vec::new();
    let google_hits = match google {
        Ok(hits) => filter_sheet_like_images(&client, hits, "https://www.google.com/").await,
        Err(error) => {
            warnings.push(format!("Google Images: {error}"));
            Vec::new()
        }
    };
    let baidu_hits = match baidu {
        Ok(hits) => filter_sheet_like_images(&client, hits, "https://image.baidu.com/").await,
        Err(error) => {
            warnings.push(format!("Baidu Images: {error}"));
            Vec::new()
        }
    };

    Ok(ImageSearchResponse {
        google: google_hits,
        baidu: baidu_hits,
        warning: if warnings.is_empty() {
            None
        } else {
            Some(warnings.join(" · "))
        },
    })
}

#[tauri::command]
pub async fn search_google_sheet_images(
    song: String,
    artist: String,
    instrument: String,
) -> Result<Vec<ImageSearchHit>, String> {
    let (international_query, _) = image_queries(&song, &artist, &instrument)?;
    let client = image_client()?;
    let hits = with_deadline(
        fetch_google_images(&client, &international_query),
        IMAGE_TIMEOUT,
    )
    .await?;
    Ok(filter_sheet_like_images(&client, hits, "https://www.google.com/").await)
}

#[tauri::command]
pub async fn search_baidu_sheet_images(
    song: String,
    artist: String,
    instrument: String,
) -> Result<Vec<ImageSearchHit>, String> {
    let (_, chinese_query) = image_queries(&song, &artist, &instrument)?;
    let client = image_client()?;
    let hits = with_deadline(fetch_baidu_images(&client, &chinese_query), IMAGE_TIMEOUT).await?;
    Ok(filter_sheet_like_images(&client, hits, "https://image.baidu.com/").await)
}

fn image_client() -> Result<Client, String> {
    Client::builder()
        .user_agent(USER_AGENT)
        .cookie_store(true)
        .redirect(reqwest::redirect::Policy::limited(5))
        .connect_timeout(Duration::from_secs(3))
        .timeout(IMAGE_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())
}

fn image_queries(song: &str, artist: &str, instrument: &str) -> Result<(String, String), String> {
    let song = song.trim();
    let artist = artist.trim();
    if song.is_empty() {
        return Err("Enter a song name.".into());
    }
    if !matches!(instrument, "guitar" | "piano") {
        return Err("Choose guitar or piano sheets.".into());
    }
    let terms = if artist.is_empty() {
        song.to_string()
    } else {
        format!("{song} {artist}")
    };
    Ok(if instrument == "piano" {
        (
            format!("{terms} piano sheet music score"),
            format!("{terms} 钢琴谱 五线谱"),
        )
    } else {
        (
            format!("{terms} guitar chords tabs sheet music"),
            format!("{terms} 吉他谱 吉他和弦谱"),
        )
    })
}

async fn with_deadline<T, F>(operation: F, duration: Duration) -> Result<T, String>
where
    F: std::future::Future<Output = Result<T, String>>,
{
    timeout(duration, operation)
        .await
        .map_err(|_| String::from("Timed out."))?
}

async fn fetch_google_images(client: &Client, query: &str) -> Result<Vec<ImageSearchHit>, String> {
    let html = client
        .get("https://www.google.com/search")
        .query(&[
            ("q", query),
            ("tbm", "isch"),
            ("hl", "en"),
            ("gl", "us"),
            ("safe", "active"),
            ("pws", "0"),
        ])
        .header("Accept-Language", "en-US,en;q=0.9")
        .header("Accept", "text/html,application/xhtml+xml")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    let hits = parse_google_images(&html);
    if hits.is_empty() {
        Err("No image previews returned.".into())
    } else {
        Ok(hits)
    }
}

fn image_candidate_limit_reached(hits: &[ImageSearchHit]) -> bool {
    hits.len() >= MAX_IMAGE_CANDIDATES
}

async fn fetch_baidu_images(client: &Client, query: &str) -> Result<Vec<ImageSearchHit>, String> {
    let _ = client
        .get("https://image.baidu.com/")
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .send()
        .await;

    let response = client
        .get("https://image.baidu.com/search/acjson")
        .query(&[
            ("tn", "resultjson_com"),
            ("logid", "1"),
            ("ipn", "rj"),
            ("ct", "201326592"),
            ("fp", "result"),
            ("queryWord", query),
            ("cl", "2"),
            ("lm", "-1"),
            ("ie", "utf-8"),
            ("oe", "utf-8"),
            ("st", "-1"),
            ("word", query),
            ("pn", "0"),
            ("rn", "30"),
        ])
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .header("Referer", "https://image.baidu.com/")
        .header("Accept", "application/json,text/plain,*/*")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;

    let hits = parse_baidu_images(&response);
    if hits.is_empty() {
        // Fallback: scrape the HTML image index page.
        let html = client
            .get("https://image.baidu.com/search/index")
            .query(&[("tn", "baiduimage"), ("word", query)])
            .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
            .header("Referer", "https://image.baidu.com/")
            .send()
            .await
            .map_err(|error| error.to_string())?
            .error_for_status()
            .map_err(|error| error.to_string())?
            .text()
            .await
            .map_err(|error| error.to_string())?;
        let html_hits = parse_baidu_images_html(&html);
        if html_hits.is_empty() {
            Err("No image previews returned.".into())
        } else {
            Ok(html_hits)
        }
    } else {
        Ok(hits)
    }
}

fn parse_google_images(html: &str) -> Vec<ImageSearchHit> {
    let mut hits = Vec::new();
    let mut seen = HashSet::new();

    // Classic embedded metadata: "ou" original URL, "tu" thumbnail, "ru" referrer page.
    let pair_re = Regex::new(
        r#""ou":"(https?://[^"]+)".{0,800}?"tu":"(https?://[^"]+)".{0,800}?"ru":"(https?://[^"]+)""#,
    )
    .expect("valid regex");
    for capture in pair_re.captures_iter(html) {
        let image_url = decode_json_url(&capture[1]);
        let thumbnail_url = decode_json_url(&capture[2]);
        let page_url = decode_json_url(&capture[3]);
        push_hit(
            &mut hits,
            &mut seen,
            "Google Images",
            title_from_url(&image_url),
            &thumbnail_url,
            &image_url,
            &page_url,
        );
        if image_candidate_limit_reached(&hits) {
            return hits;
        }
    }

    // Alternate order of fields.
    let alt_re = Regex::new(
        r#""tu":"(https?://[^"]+)".{0,800}?"ou":"(https?://[^"]+)".{0,800}?"ru":"(https?://[^"]+)""#,
    )
    .expect("valid regex");
    for capture in alt_re.captures_iter(html) {
        let thumbnail_url = decode_json_url(&capture[1]);
        let image_url = decode_json_url(&capture[2]);
        let page_url = decode_json_url(&capture[3]);
        push_hit(
            &mut hits,
            &mut seen,
            "Google Images",
            title_from_url(&image_url),
            &thumbnail_url,
            &image_url,
            &page_url,
        );
        if image_candidate_limit_reached(&hits) {
            return hits;
        }
    }

    if hits.is_empty() {
        // Broader fallback when classic metadata pairs are absent.
        let url_re = Regex::new(r#""(https?://[^"]+\.(?:jpg|jpeg|png|webp|gif)(?:\?[^"]*)?)""#)
            .expect("valid");
        for capture in url_re.captures_iter(html) {
            let image_url = decode_json_url(&capture[1]);
            if image_url.contains("gstatic.com")
                || image_url.contains("google.com/images")
                || image_url.contains("encrypted-tbn")
            {
                continue;
            }
            push_hit(
                &mut hits,
                &mut seen,
                "Google Images",
                title_from_url(&image_url),
                &image_url,
                &image_url,
                &image_url,
            );
            if image_candidate_limit_reached(&hits) {
                break;
            }
        }
    }

    hits
}

#[derive(Deserialize)]
struct BaiduImageResponse {
    #[serde(default)]
    data: Vec<BaiduImageItem>,
}

#[derive(Deserialize, Default)]
struct BaiduImageItem {
    #[serde(default, rename = "thumbURL")]
    thumb_url: String,
    #[serde(default, rename = "middleURL")]
    middle_url: String,
    #[serde(default, rename = "hoverURL")]
    hover_url: String,
    #[serde(default, rename = "objURL")]
    obj_url: String,
    #[serde(default, rename = "replaceUrl")]
    replace_url: Vec<BaiduReplaceUrl>,
    #[serde(default, rename = "fromURL")]
    from_url: String,
    #[serde(default, rename = "fromPageTitle")]
    from_page_title: String,
    #[serde(default)]
    title: String,
}

#[derive(Deserialize, Default)]
struct BaiduReplaceUrl {
    #[serde(default, rename = "ObjURL")]
    obj_url: String,
    #[serde(default, rename = "ObjUrl")]
    obj_url_alt: String,
}

fn parse_baidu_images(body: &str) -> Vec<ImageSearchHit> {
    let trimmed = body.trim_start_matches('\u{feff}');
    if let Ok(parsed) = serde_json::from_str::<BaiduImageResponse>(trimmed) {
        return baidu_items_to_hits(parsed.data);
    }

    // Sometimes Baidu returns slightly invalid JSON; fall back to loose Value walking.
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        if let Some(items) = value.get("data").and_then(|item| item.as_array()) {
            let mut hits = Vec::new();
            let mut seen = HashSet::new();
            for item in items {
                let thumb = string_field(item, &["thumbURL", "thumbUrl"]);
                let middle = string_field(item, &["middleURL", "middleUrl", "hoverURL"]);
                let obj = string_field(item, &["objURL", "objUrl"]);
                let page = string_field(item, &["fromURL", "fromUrl"]);
                let title = string_field(item, &["fromPageTitle", "title"]);
                let thumbnail_url = first_http_url(&[thumb.clone(), middle.clone(), obj.clone()]);
                let image_url = prefer_downloadable_image(&obj, &middle, &thumb);
                if image_url.is_empty() || thumbnail_url.is_empty() {
                    continue;
                }
                let title = if title.is_empty() {
                    title_from_url(&image_url)
                } else {
                    html_unescape(&title)
                };
                push_hit(
                    &mut hits,
                    &mut seen,
                    "Baidu Images",
                    title,
                    &thumbnail_url,
                    &image_url,
                    &resolve_open_url(&page, &image_url),
                );
                if image_candidate_limit_reached(&hits) {
                    break;
                }
            }
            return hits;
        }
    }

    Vec::new()
}

fn baidu_items_to_hits(items: Vec<BaiduImageItem>) -> Vec<ImageSearchHit> {
    let mut hits = Vec::new();
    let mut seen = HashSet::new();
    for item in items {
        let replace = item
            .replace_url
            .iter()
            .find_map(|entry| {
                let candidate = if !entry.obj_url.is_empty() {
                    entry.obj_url.clone()
                } else {
                    entry.obj_url_alt.clone()
                };
                if looks_like_http(&candidate) {
                    Some(candidate)
                } else {
                    None
                }
            })
            .unwrap_or_default();
        let original = first_http_url(&[item.obj_url, replace]);
        let middle = first_http_url(&[item.middle_url.clone(), item.hover_url.clone()]);
        let thumb = item.thumb_url.clone();
        let thumbnail_url = first_http_url(&[thumb.clone(), middle.clone(), original.clone()]);
        let image_url = prefer_downloadable_image(&original, &middle, &thumb);
        if image_url.is_empty() || thumbnail_url.is_empty() {
            continue;
        }
        let title = if !item.from_page_title.is_empty() {
            html_unescape(&item.from_page_title)
        } else if !item.title.is_empty() {
            html_unescape(&item.title)
        } else {
            title_from_url(&image_url)
        };
        push_hit(
            &mut hits,
            &mut seen,
            "Baidu Images",
            title,
            &thumbnail_url,
            &image_url,
            &resolve_open_url(&item.from_url, &image_url),
        );
        if image_candidate_limit_reached(&hits) {
            break;
        }
    }
    hits
}

fn parse_baidu_images_html(html: &str) -> Vec<ImageSearchHit> {
    let mut hits = Vec::new();
    let mut seen = HashSet::new();
    let re = Regex::new(r#""thumbURL":"(https?://[^"]+)".{0,400}?"middleURL":"(https?://[^"]+)""#)
        .expect("valid regex");
    for capture in re.captures_iter(html) {
        let thumbnail_url = decode_json_url(&capture[1]);
        let image_url = decode_json_url(&capture[2]);
        push_hit(
            &mut hits,
            &mut seen,
            "Baidu Images",
            title_from_url(&image_url),
            &thumbnail_url,
            &image_url,
            &image_url,
        );
        if image_candidate_limit_reached(&hits) {
            break;
        }
    }
    hits
}

fn push_hit(
    hits: &mut Vec<ImageSearchHit>,
    seen: &mut HashSet<String>,
    provider: &str,
    title: String,
    thumbnail_url: &str,
    image_url: &str,
    page_url: &str,
) {
    if !looks_like_http(thumbnail_url) || !looks_like_http(image_url) {
        return;
    }
    let key = image_url.to_lowercase();
    if !seen.insert(key) {
        return;
    }
    hits.push(ImageSearchHit {
        id: format!("{provider}|{image_url}"),
        title: truncate(&title, 80),
        provider: provider.into(),
        thumbnail_url: thumbnail_url.into(),
        image_url: image_url.into(),
        page_url: resolve_open_url(page_url, image_url),
    });
}

fn decode_json_url(value: &str) -> String {
    value
        .replace(r"\u003d", "=")
        .replace(r"\u0026", "&")
        .replace(r"\/", "/")
        .replace(r"\u003c", "<")
        .replace(r"\u003e", ">")
}

fn html_unescape(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("<strong>", "")
        .replace("</strong>", "")
}

fn title_from_url(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|parsed| {
            parsed
                .path_segments()
                .and_then(|mut parts| parts.next_back().map(str::to_string))
        })
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Sheet image".into())
}

fn looks_like_http(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}

/// Prefer a real source page; never fall back to search-engine homepages.
fn resolve_open_url(raw_page: &str, image_url: &str) -> String {
    let mut candidate = decode_json_url(raw_page.trim());
    if !looks_like_http(&candidate) {
        candidate = percent_decode_lightweight(&candidate);
    }
    if looks_like_http(&candidate) && !is_useless_open_url(&candidate) {
        return candidate;
    }
    if looks_like_http(image_url) {
        return image_url.to_string();
    }
    candidate
}

fn is_useless_open_url(url: &str) -> bool {
    let lower = url.trim().trim_end_matches('/').to_lowercase();
    matches!(
        lower.as_str(),
        "https://image.baidu.com"
            | "http://image.baidu.com"
            | "https://www.baidu.com"
            | "http://www.baidu.com"
            | "https://www.google.com"
            | "http://www.google.com"
            | "https://www.google.com/imghp"
            | "https://images.google.com"
    ) || lower.starts_with("https://image.baidu.com/?")
        || lower.starts_with("http://image.baidu.com/?")
}

fn percent_decode_lightweight(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(
                std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or(""),
                16,
            ) {
                out.push(value);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn first_http_url(candidates: &[String]) -> String {
    candidates
        .iter()
        .find(|value| looks_like_http(value))
        .cloned()
        .unwrap_or_default()
}

fn is_hotlink_protected(url: &str) -> bool {
    let lower = url.to_lowercase();
    [
        "douyinpic.com",
        "douyinvod.com",
        "byteimg.com",
        "tiktokcdn",
        "ibyteimg.com",
        "xhscdn.com",
        "sns-webpic",
        "sinaimg.cn/large",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

/// Prefer CDN URLs that usually allow saving (Baidu img*/bdstatic) over signed
/// Douyin/TikTok originals that return 403 without their app cookies.
fn prefer_downloadable_image(original: &str, middle: &str, thumb: &str) -> String {
    let candidates = [original, middle, thumb];
    if let Some(url) = candidates
        .iter()
        .find(|url| looks_like_http(url) && !is_hotlink_protected(url))
    {
        return (*url).to_string();
    }
    first_http_url(&[middle.to_string(), thumb.to_string(), original.to_string()])
}

fn string_field(value: &Value, keys: &[&str]) -> String {
    for key in keys {
        if let Some(text) = value.get(*key).and_then(|item| item.as_str()) {
            if !text.is_empty() {
                return text.to_string();
            }
        }
    }
    String::new()
}

fn truncate(value: &str, max: usize) -> String {
    let trimmed = value.trim();
    if trimmed.chars().count() <= max {
        return trimmed.to_string();
    }
    trimmed.chars().take(max).collect::<String>() + "…"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_google_image_metadata_pairs() {
        let html = r#"
          [{"ou":"https://cdn.example.com/hey-jude-guitar.png","tu":"https://encrypted.example.com/thumb1.jpg","ru":"https://sheets.example.com/hey-jude"},
           {"ou":"https://cdn.example.com/hey-jude-tabs.jpg","tu":"https://encrypted.example.com/thumb2.jpg","ru":"https://tabs.example.com/hey-jude"}]
        "#;
        let hits = parse_google_images(html);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].provider, "Google Images");
        assert_eq!(
            hits[0].image_url,
            "https://cdn.example.com/hey-jude-guitar.png"
        );
        assert_eq!(
            hits[0].thumbnail_url,
            "https://encrypted.example.com/thumb1.jpg"
        );
        assert_eq!(hits[0].page_url, "https://sheets.example.com/hey-jude");
    }

    #[test]
    fn parses_baidu_acjson_payload() {
        let body = r#"{
          "data": [
            {
              "thumbURL": "https://img0.baidu.com/thumb1.jpg",
              "middleURL": "https://img0.baidu.com/middle1.jpg",
              "objURL": "https://music.example.com/晴天吉他谱.png",
              "fromURL": "https://music.example.com/qingtian",
              "fromPageTitle": "晴天吉他谱_周杰伦"
            },
            {
              "thumbURL": "https://img0.baidu.com/thumb2.jpg",
              "middleURL": "https://img0.baidu.com/middle2.jpg",
              "objURL": "",
              "fromURL": "https://music.example.com/qingtian-2",
              "fromPageTitle": "晴天 六线谱"
            },
            {}
          ]
        }"#;
        let hits = parse_baidu_images(body);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].provider, "Baidu Images");
        assert_eq!(
            hits[0].image_url,
            "https://music.example.com/晴天吉他谱.png"
        );
        assert_eq!(hits[0].title, "晴天吉他谱_周杰伦");
        assert_eq!(hits[1].image_url, "https://img0.baidu.com/middle2.jpg");
    }

    #[test]
    fn prefers_baidu_cdn_over_douyin_hotlink() {
        let body = r#"{
          "data": [{
            "thumbURL": "https://img2.baidu.com/it/u=1&fm=253&fmt=auto&app=138&f=JPEG?w=800&h=1000",
            "middleURL": "https://img2.baidu.com/it/u=1&fm=253&fmt=auto&app=138&f=JPEG?w=800&h=1000",
            "objURL": "https://p3-pc-sign.douyinpic.com/tos-cn-i-0813/sheet.webp?x-signature=abc",
            "fromURL": "https://www.douyin.com/video/1",
            "fromPageTitle": "抖音吉他谱"
          }]
        }"#;
        let hits = parse_baidu_images(body);
        assert_eq!(hits.len(), 1);
        assert!(hits[0].image_url.contains("baidu.com"));
        assert!(!hits[0].image_url.contains("douyinpic.com"));
    }

    #[test]
    fn open_url_uses_image_when_baidu_source_missing() {
        let body = r#"{
          "data": [{
            "thumbURL": "https://img0.baidu.com/thumb.jpg",
            "middleURL": "https://img0.baidu.com/middle.jpg",
            "objURL": "",
            "fromURL": "",
            "fromPageTitle": "晴天吉他谱"
          }]
        }"#;
        let hits = parse_baidu_images(body);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].page_url, "https://img0.baidu.com/middle.jpg");
        assert!(!hits[0].page_url.contains("image.baidu.com"));
    }

    #[test]
    fn open_url_decodes_percent_encoded_baidu_from_url() {
        let encoded = "https%3A%2F%2Fwww.jitapuji.com%2Fsheet%2F123.html";
        assert_eq!(
            resolve_open_url(encoded, "https://img0.baidu.com/x.jpg"),
            "https://www.jitapuji.com/sheet/123.html"
        );
        assert_eq!(
            resolve_open_url("https://image.baidu.com/", "https://img0.baidu.com/x.jpg"),
            "https://img0.baidu.com/x.jpg"
        );
    }

    #[test]
    fn caps_google_image_candidates() {
        let mut html = String::from("[");
        for index in 0..40 {
            html.push_str(&format!(
                r#"{{"ou":"https://cdn.example.com/sheet-{index}.png","tu":"https://t.example.com/{index}.jpg","ru":"https://page.example.com/{index}"}},"#
            ));
        }
        html.push(']');
        let hits = parse_google_images(&html);
        assert_eq!(hits.len(), MAX_IMAGE_CANDIDATES);
    }
    #[tokio::test]
    #[ignore]
    async fn live_fetches_baidu_or_google_images() {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .cookie_store(true)
            .build()
            .unwrap();
        let baidu = fetch_baidu_images(&client, "晴天 吉他谱").await;
        let google = fetch_google_images(&client, "Wonderful Tonight guitar chords").await;
        println!("baidu={baidu:?}");
        println!("google={google:?}");
        assert!(
            baidu.as_ref().map(|v| !v.is_empty()).unwrap_or(false)
                || google.as_ref().map(|v| !v.is_empty()).unwrap_or(false),
            "expected at least one provider to return images"
        );
    }
}
