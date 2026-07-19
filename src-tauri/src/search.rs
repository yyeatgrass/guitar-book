use crate::models::{SearchResponse, SearchResult};
use futures::join;
use quick_xml::de::from_str;
use reqwest::Client;
use scraper::{Html, Selector};
use serde::Deserialize;
use std::{collections::HashSet, future::Future, time::Duration};
use tokio::time::timeout;
use url::Url;

const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36 GuitarBook/2.0";
const SOURCE_TIMEOUT: Duration = Duration::from_secs(7);
const MAX_RESULTS_PER_SOURCE: usize = 6;
const MAX_TOTAL_RESULTS: usize = 50;

#[tauri::command]
pub async fn search_sheets(
    song: String,
    artist: String,
    instrument: String,
) -> Result<SearchResponse, String> {
    let song = song.trim().to_string();
    let artist = artist.trim().to_string();
    if song.is_empty() {
        return Err("Enter a song name.".into());
    }
    if !matches!(instrument.as_str(), "guitar" | "piano") {
        return Err("Choose guitar or piano sheets.".into());
    }

    let client = Client::builder()
        .user_agent(USER_AGENT)
        .cookie_store(true)
        .redirect(reqwest::redirect::Policy::limited(5))
        .connect_timeout(Duration::from_secs(3))
        .timeout(SOURCE_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())?;
    let terms = if artist.is_empty() {
        song.clone()
    } else {
        format!("{song} {artist}")
    };
    let quoted = format!("\"{song}\"");
    let artist_part = if artist.is_empty() {
        String::new()
    } else {
        format!(" {artist}")
    };
    let (international_query, chinese_query) = if instrument == "piano" {
        (
            format!("{quoted}{artist_part} piano sheet music score pdf"),
            format!("{terms} 钢琴谱 五线谱 曲谱"),
        )
    } else {
        (
            format!("{quoted}{artist_part} guitar chords tabs sheet music pdf"),
            format!("{terms} 吉他谱 吉他和弦谱 六线谱"),
        )
    };

    let (
        jianpu,
        jitapai,
        chordie,
        ultimate,
        songsterr,
        commons,
        google,
        baidu,
        sogou,
        so360,
        yahoo,
        bing_en,
        bing_zh,
    ) = join!(
        with_deadline(
            search_jianpujia(&client, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_jitapai(&client, &terms, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_chordie(&client, &terms, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_ultimate_guitar(&client, &terms, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_songsterr(&client, &terms, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(search_commons(&client, &terms, &instrument), SOURCE_TIMEOUT),
        with_deadline(
            search_google(&client, &international_query, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_baidu(&client, &chinese_query, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_sogou(&client, &chinese_query, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_so360(&client, &chinese_query, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_yahoo(&client, &international_query, &song, &instrument),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_bing(&client, &international_query, &song, &instrument, "en"),
            SOURCE_TIMEOUT
        ),
        with_deadline(
            search_bing(&client, &chinese_query, &song, &instrument, "zh-Hans"),
            SOURCE_TIMEOUT
        )
    );

    // Prefer a mix of catalogs so one site cannot dominate the list.
    let batches = [
        chordie, ultimate, songsterr, jitapai, jianpu, commons, so360, sogou, baidu, google, yahoo,
        bing_en, bing_zh,
    ];
    let mut seen_urls = HashSet::new();
    let mut source_counts = std::collections::HashMap::<String, usize>::new();
    let mut results = Vec::new();
    for batch_results in batches.into_iter().flatten() {
        for result in batch_results {
            let key = result.page_url.to_lowercase();
            if !seen_urls.insert(key) {
                continue;
            }
            let count = source_counts.entry(result.source_name.clone()).or_insert(0);
            if *count >= MAX_RESULTS_PER_SOURCE {
                continue;
            }
            *count += 1;
            results.push(result);
            if results.len() >= MAX_TOTAL_RESULTS {
                break;
            }
        }
        if results.len() >= MAX_TOTAL_RESULTS {
            break;
        }
    }

    Ok(SearchResponse {
        results,
        warning: None,
    })
}

async fn with_deadline<F>(operation: F, duration: Duration) -> Result<Vec<SearchResult>, String>
where
    F: Future<Output = Result<Vec<SearchResult>, String>>,
{
    timeout(duration, operation)
        .await
        .map_err(|_| format!("Source timed out after {} seconds", duration.as_secs()))?
}

pub fn parse_jianpujia_results(html: &str, song: &str, instrument: &str) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let path = if instrument == "piano" {
        "/gangqinpu/"
    } else {
        "/jitapu/"
    };
    let selector = Selector::parse(&format!("a[href^=\"{path}\"]")).expect("valid selector");
    let mut seen = HashSet::new();

    document
        .select(&selector)
        .filter_map(|element| {
            let href = element.value().attr("href")?;
            if !href.ends_with(".html") || !seen.insert(href.to_string()) {
                return None;
            }
            let title = element
                .value()
                .attr("title")
                .map(str::to_string)
                .unwrap_or_else(|| element.text().collect::<String>())
                .trim()
                .to_string();
            let title = clean_title(&title);
            // Path already selects guitar vs piano; require the song match only.
            if !fuzzy_contains(&normalize(&title), &normalize(song)) {
                return None;
            }
            let page_url = Url::parse("https://www.jianpujia.com")
                .ok()?
                .join(href)
                .ok()?
                .to_string();
            Some(SearchResult {
                id: format!("简谱之家|{page_url}"),
                title,
                detail: if instrument == "piano" {
                    "Chinese piano-sheet result · 中文钢琴谱".into()
                } else {
                    "Chinese guitar-sheet result · 中文吉他谱".into()
                },
                source_name: "简谱之家".into(),
                page_url: page_url.clone(),
                format: None,
                download_kind: Some(format!("jianpujia-{instrument}")),
                alternate_download_urls: None,
                download_url: Some(page_url),
            })
        })
        .collect()
}

fn parse_chordie_results(html: &str, song: &str) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let result_selector = Selector::parse(".songListContent").expect("valid selector");
    let link_selector = Selector::parse("a[href^=\"/chord.pere/\"]").expect("valid selector");
    let span_selector = Selector::parse("span").expect("valid selector");
    let mut seen = HashSet::new();

    document
        .select(&result_selector)
        .filter_map(|result| {
            let link = result.select(&link_selector).next()?;
            let href = link.value().attr("href")?;
            if !seen.insert(href.to_string()) {
                return None;
            }
            let mut spans = link.select(&span_selector);
            let title = spans.next()?.text().collect::<String>().trim().to_string();
            let artist = spans.next()?.text().collect::<String>().trim().to_string();
            if !fuzzy_contains(&normalize(&title), &normalize(song)) {
                return None;
            }
            let page_url = Url::parse("https://www.chordie.com")
                .ok()?
                .join(href)
                .ok()?;
            Some(SearchResult {
                id: format!("Chordie|{page_url}"),
                title,
                detail: if artist.is_empty() {
                    "Guitar chords or tablature".into()
                } else {
                    format!("{artist} · Guitar chords or tablature")
                },
                source_name: "Chordie".into(),
                page_url: page_url.to_string(),
                format: None,
                download_kind: None,
                alternate_download_urls: None,
                download_url: None,
            })
        })
        .collect()
}

fn is_relevant(title: &str, detail: &str, song: &str, instrument: &str) -> bool {
    let cleaned_title = clean_title(title);
    let title = normalize(&cleaned_title);
    let text = normalize(&clean_title(&format!("{cleaned_title} {detail}")));
    let song = normalize(song);
    let terms: &[&str] = if instrument == "piano" {
        &[
            "piano",
            "sheet music",
            "score",
            "钢琴谱",
            "钢琴简谱",
            "钢琴",
            "五线谱",
            "曲谱",
        ]
    } else {
        &[
            "guitar",
            "chord",
            "tabs",
            "tablature",
            "sheet music",
            "吉他谱",
            "吉他和弦",
            "和弦谱",
            "六线谱",
            "曲谱",
        ]
    };
    fuzzy_contains(&title, &song) && terms.iter().any(|term| text.contains(&normalize(term)))
}

fn clean_title(value: &str) -> String {
    value
        .chars()
        .filter(|character| {
            let value = *character as u32;
            // Drop private-use highlight markers used by Chinese search engines.
            !(0xE000..=0xF8FF).contains(&value)
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn make_web_result(
    source_name: &str,
    title: String,
    detail: String,
    page_url: String,
) -> Option<SearchResult> {
    let url = Url::parse(&page_url).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let source_name = if source_name == "auto" {
        display_name_for_host(url.host_str().unwrap_or("Web"))
    } else {
        source_name.to_string()
    };
    let format = supported_format(url.path());
    let (download_kind, download_url) = if format.is_some() {
        (Some("direct".into()), Some(page_url.clone()))
    } else {
        (None, None)
    };
    Some(SearchResult {
        id: format!("{source_name}|{page_url}"),
        title,
        detail,
        source_name,
        page_url,
        format: format.map(str::to_string),
        download_kind,
        alternate_download_urls: None,
        download_url,
    })
}

fn display_name_for_host(host: &str) -> String {
    let host = host.trim_start_matches("www.").to_lowercase();
    match host.as_str() {
        "jianpujia.com" => "简谱之家".into(),
        "jitapai.com" => "吉他派".into(),
        "kuwanjitar.com" => "酷玩吉他".into(),
        "xiaoyegejitar.com" => "小叶歌吉他".into(),
        "tan8.com" => "弹琴吧".into(),
        "gangqinpu.com" => "虫虫钢琴".into(),
        "jitashe.org" | "jitashe.net" => "吉他社".into(),
        "91jtp.com" => "91吉他谱".into(),
        "ultimate-guitar.com" | "tabs.ultimate-guitar.com" => "Ultimate Guitar".into(),
        "songsterr.com" => "Songsterr".into(),
        "chordie.com" => "Chordie".into(),
        "commons.wikimedia.org" => "Wikimedia Commons".into(),
        "doc88.com" => "道客巴巴".into(),
        "docin.com" => "豆丁网".into(),
        "bilibili.com" => "哔哩哔哩".into(),
        other => other.to_string(),
    }
}

fn slugify_path_segment(value: &str) -> String {
    let mut slug = String::new();
    let mut previous_dash = false;
    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
            previous_dash = false;
        } else if !previous_dash {
            slug.push('-');
            previous_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}

fn decode_html_entities(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

fn unwrap_yahoo_url(href: &str) -> Option<String> {
    let encoded = href.split("/RU=").nth(1)?.split('/').next()?;
    let decoded = urlencoding_decode(encoded);
    if decoded.starts_with("http://") || decoded.starts_with("https://") {
        Some(decoded)
    } else {
        None
    }
}

fn urlencoding_decode(value: &str) -> String {
    let mut decoded = Vec::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (from_hex(bytes[index + 1]), from_hex(bytes[index + 2]))
            {
                decoded.push((high << 4) | low);
                index += 3;
                continue;
            }
        }
        decoded.push(if bytes[index] == b'+' {
            b' '
        } else {
            bytes[index]
        });
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn from_hex(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

fn unwrap_google_url(href: &str) -> Option<String> {
    let href = href.trim();
    if href.starts_with("http://") || href.starts_with("https://") {
        if href.contains("google.") {
            return None;
        }
        return Some(href.to_string());
    }
    let absolute = if href.starts_with("/url?") {
        format!("https://www.google.com{href}")
    } else {
        return None;
    };
    let parsed = Url::parse(&absolute).ok()?;
    for (key, value) in parsed.query_pairs() {
        if matches!(key.as_ref(), "q" | "url")
            && (value.starts_with("http://") || value.starts_with("https://"))
            && !value.contains("google.")
        {
            return Some(value.into_owned());
        }
    }
    None
}

pub fn parse_google_results(html: &str, song: &str, instrument: &str) -> Vec<SearchResult> {
    let lowered = html.to_lowercase();
    if lowered.contains("enablejs")
        || lowered.contains("unusual traffic")
        || lowered.contains("detected unusual")
    {
        return Vec::new();
    }

    let document = Html::parse_document(html);
    let selector = Selector::parse("a[href]").expect("valid selector");
    let mut seen = HashSet::new();
    let mut results = Vec::new();

    for element in document.select(&selector) {
        let href = element.value().attr("href").unwrap_or_default();
        let Some(page_url) = unwrap_google_url(href) else {
            continue;
        };
        if !seen.insert(page_url.clone()) {
            continue;
        }
        let title = element.text().collect::<String>().trim().to_string();
        let title = clean_title(&title);
        if title.len() < 3 {
            continue;
        }
        if !is_relevant(&title, &page_url, song, instrument) {
            continue;
        }
        if let Some(result) = make_web_result("auto", title, "Found via Google".into(), page_url) {
            results.push(result);
        }
        if results.len() >= 12 {
            break;
        }
    }
    results
}

pub fn parse_baidu_results(html: &str, song: &str, instrument: &str) -> Vec<SearchResult> {
    let lowered = html.to_lowercase();
    if lowered.contains("wappass.baidu.com") || lowered.contains("captcha") || html.contains("验证")
    {
        return Vec::new();
    }

    let document = Html::parse_document(html);
    let selector = Selector::parse("h3 a[href], .c-title a[href], a[mu]").expect("valid selector");
    let mut seen = HashSet::new();
    let mut results = Vec::new();

    for element in document.select(&selector) {
        let title = clean_title(&element.text().collect::<String>());
        if title.len() < 2 {
            continue;
        }
        let page_url = element
            .value()
            .attr("mu")
            .or_else(|| element.value().attr("href"))
            .unwrap_or_default()
            .to_string();
        if !(page_url.starts_with("http://") || page_url.starts_with("https://")) {
            continue;
        }
        if page_url.contains("baidu.com") {
            continue;
        }
        if !seen.insert(page_url.clone()) {
            continue;
        }
        if !is_relevant(&title, &page_url, song, instrument) {
            continue;
        }
        if let Some(result) = make_web_result("auto", title, "Found via Baidu".into(), page_url) {
            results.push(result);
        }
        if results.len() >= 12 {
            break;
        }
    }
    results
}

pub fn parse_sogou_results(html: &str, song: &str, instrument: &str) -> Vec<SearchResult> {
    if html.to_lowercase().contains("antispider") {
        return Vec::new();
    }
    let document = Html::parse_document(html);
    let selector = Selector::parse("[data-url]").expect("valid selector");
    let mut seen = HashSet::new();
    let mut results = Vec::new();

    for element in document.select(&selector) {
        let page_url = element
            .value()
            .attr("data-url")
            .unwrap_or_default()
            .to_string();
        if !(page_url.starts_with("http://") || page_url.starts_with("https://")) {
            continue;
        }
        if page_url.contains("sogou.com") {
            continue;
        }
        if !seen.insert(page_url.clone()) {
            continue;
        }
        let title = element
            .value()
            .attr("data-title")
            .map(urlencoding_decode)
            .filter(|value| value.len() >= 2)
            .or_else(|| {
                let text = element.text().collect::<String>().trim().to_string();
                (text.len() >= 2).then_some(text)
            })
            .map(|value| clean_title(&value));
        let Some(title) = title else {
            continue;
        };
        if title.len() < 2 {
            continue;
        }
        if !is_relevant(&title, &page_url, song, instrument) {
            continue;
        }
        if let Some(result) =
            make_web_result("auto", title, "Found via Sogou · 搜狗".into(), page_url)
        {
            results.push(result);
        }
        if results.len() >= 12 {
            break;
        }
    }
    results
}

pub fn parse_so360_results(html: &str, song: &str, instrument: &str) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("a[data-mdurl]").expect("valid selector");
    let mut seen = HashSet::new();
    let mut results = Vec::new();

    for element in document.select(&selector) {
        let page_url = element
            .value()
            .attr("data-mdurl")
            .unwrap_or_default()
            .to_string();
        if !(page_url.starts_with("http://") || page_url.starts_with("https://")) {
            continue;
        }
        if page_url.contains("so.com") || page_url.contains("qhimg.com") {
            continue;
        }
        if !seen.insert(page_url.clone()) {
            continue;
        }
        let title = clean_title(&element.text().collect::<String>());
        if title.len() < 2 {
            continue;
        }
        if !is_relevant(&title, &page_url, song, instrument) {
            continue;
        }
        if let Some(result) =
            make_web_result("auto", title, "Found via 360 Search".into(), page_url)
        {
            results.push(result);
        }
        if results.len() >= 12 {
            break;
        }
    }
    results
}

pub fn parse_yahoo_results(html: &str, song: &str, instrument: &str) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("h3 a[href], a[href*='/RU=']").expect("valid selector");
    let mut seen = HashSet::new();
    let mut results = Vec::new();

    for element in document.select(&selector) {
        let href = element.value().attr("href").unwrap_or_default();
        let page_url = if href.contains("/RU=") {
            unwrap_yahoo_url(href)
        } else if href.starts_with("http://") || href.starts_with("https://") {
            Some(href.to_string())
        } else {
            None
        };
        let Some(page_url) = page_url else {
            continue;
        };
        if page_url.contains("yahoo.com") || page_url.contains("guce.") {
            continue;
        }
        if !seen.insert(page_url.clone()) {
            continue;
        }
        let title = clean_title(&element.text().collect::<String>());
        if title.len() < 3 {
            continue;
        }
        if !is_relevant(&title, &page_url, song, instrument) {
            continue;
        }
        if let Some(result) = make_web_result("auto", title, "Found via Yahoo".into(), page_url) {
            results.push(result);
        }
        if results.len() >= 12 {
            break;
        }
    }
    results
}

pub fn parse_ultimate_guitar_results(html: &str, song: &str) -> Vec<SearchResult> {
    let Some(start) = html.find(r#"data-content=""#) else {
        return Vec::new();
    };
    let payload_start = start + r#"data-content=""#.len();
    let rest = &html[payload_start..];
    let Some(end) = rest.find(r#""></div>"#) else {
        return Vec::new();
    };
    let encoded = &rest[..end];
    let json_text = decode_html_entities(encoded);
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&json_text) else {
        return Vec::new();
    };
    let Some(items) = value
        .pointer("/store/page/data/results")
        .and_then(|value| value.as_array())
    else {
        return Vec::new();
    };

    let mut seen = HashSet::new();
    let mut results = Vec::new();
    for item in items {
        let title = item
            .get("song_name")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .trim()
            .to_string();
        let artist = item
            .get("artist_name")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .trim()
            .to_string();
        let page_url = item
            .get("tab_url")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string();
        let kind = item
            .get("type")
            .and_then(|value| value.as_str())
            .unwrap_or("Tab");
        if !page_url.starts_with("https://tabs.ultimate-guitar.com/") {
            continue;
        }
        if !fuzzy_contains(&normalize(&title), &normalize(song)) {
            continue;
        }
        if !seen.insert(page_url.clone()) {
            continue;
        }
        results.push(SearchResult {
            id: format!("Ultimate Guitar|{page_url}"),
            title,
            detail: if artist.is_empty() {
                format!("{kind} · Ultimate Guitar")
            } else {
                format!("{artist} · {kind}")
            },
            source_name: "Ultimate Guitar".into(),
            page_url,
            format: None,
            download_kind: None,
            alternate_download_urls: None,
            download_url: None,
        });
        if results.len() >= 10 {
            break;
        }
    }
    results
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn fuzzy_contains(text: &str, query: &str) -> bool {
    if query.is_empty() || text.contains(query) {
        return !query.is_empty();
    }

    let text: Vec<char> = text.chars().collect();
    let query: Vec<char> = query.chars().collect();
    if text.is_empty() || query.len() < 2 {
        return false;
    }

    let allowed = if query.len() <= 4 {
        1
    } else {
        (query.len() / 5).clamp(1, 2)
    };
    let minimum = query.len().saturating_sub(allowed).max(1);
    let maximum = (query.len() + allowed).min(text.len());

    (minimum..=maximum).any(|length| {
        text.windows(length)
            .any(|window| levenshtein_with_limit(window, &query, allowed) <= allowed)
    })
}

fn levenshtein_with_limit(left: &[char], right: &[char], limit: usize) -> usize {
    if left.len().abs_diff(right.len()) > limit {
        return limit + 1;
    }
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    for (left_index, left_char) in left.iter().enumerate() {
        let mut current = vec![left_index + 1; right.len() + 1];
        for (right_index, right_char) in right.iter().enumerate() {
            current[right_index + 1] = (current[right_index] + 1)
                .min(previous[right_index + 1] + 1)
                .min(previous[right_index] + usize::from(left_char != right_char));
        }
        previous = current;
    }
    previous[right.len()]
}

pub fn parse_jitapai_results(html: &str, song: &str) -> Vec<SearchResult> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("a[href]").expect("valid selector");
    let mut seen = HashSet::new();
    let mut results = Vec::new();

    for element in document.select(&selector) {
        let href = element.value().attr("href").unwrap_or_default();
        let page_url = if href.starts_with("http://") || href.starts_with("https://") {
            href.to_string()
        } else if href.starts_with('/') {
            format!("https://www.jitapai.com{href}")
        } else {
            continue;
        };
        if !page_url.contains("jitapai.com/") || !page_url.ends_with(".html") {
            continue;
        }
        // Skip topic hubs; keep numbered sheet pages.
        let path = Url::parse(&page_url)
            .ok()
            .map(|url| url.path().to_string())
            .unwrap_or_default();
        if !path
            .trim_start_matches('/')
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
        {
            continue;
        }
        if !seen.insert(page_url.clone()) {
            continue;
        }
        let title = clean_title(&element.text().collect::<String>());
        if title.len() < 2 || !fuzzy_contains(&normalize(&title), &normalize(song)) {
            continue;
        }
        results.push(SearchResult {
            id: format!("吉他派|{page_url}"),
            title,
            detail: "Chinese guitar-sheet result · 中文吉他谱".into(),
            source_name: "吉他派".into(),
            page_url,
            format: None,
            download_kind: None,
            alternate_download_urls: None,
            download_url: None,
        });
        if results.len() >= 10 {
            break;
        }
    }
    results
}

pub fn parse_songsterr_results(json: &str, song: &str, instrument: &str) -> Vec<SearchResult> {
    let Ok(items) = serde_json::from_str::<Vec<SongsterrSong>>(json) else {
        return Vec::new();
    };
    let mut results = Vec::new();
    for item in items {
        if !fuzzy_contains(&normalize(&item.title), &normalize(song)) {
            continue;
        }
        let has_matching_track = item.tracks.iter().any(|track| {
            let name = normalize(&format!("{} {}", track.instrument, track.name));
            if instrument == "piano" {
                name.contains("piano") || name.contains("keyboard")
            } else {
                name.contains("guitar")
            }
        });
        if !has_matching_track && instrument == "piano" {
            continue;
        }
        let artist_slug = slugify_path_segment(&item.artist);
        let title_slug = slugify_path_segment(&item.title);
        let page_url = if artist_slug.is_empty() || title_slug.is_empty() {
            format!("https://www.songsterr.com/a/wsa/song-tab-s{}", item.song_id)
        } else {
            format!(
                "https://www.songsterr.com/a/wsa/{artist_slug}-{title_slug}-tab-s{}",
                item.song_id
            )
        };
        let detail = if item.artist.trim().is_empty() {
            format!(
                "{} · interactive tab",
                if instrument == "piano" {
                    "Piano"
                } else {
                    "Guitar"
                }
            )
        } else {
            format!("{} · interactive tab", item.artist.trim())
        };
        results.push(SearchResult {
            id: format!("Songsterr|{page_url}"),
            title: item.title,
            detail,
            source_name: "Songsterr".into(),
            page_url,
            format: None,
            download_kind: None,
            alternate_download_urls: None,
            download_url: None,
        });
        if results.len() >= 10 {
            break;
        }
    }
    results
}

async fn search_jitapai(
    client: &Client,
    terms: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    if instrument != "guitar" {
        return Ok(Vec::new());
    }
    let html = client
        .get("https://www.jitapai.com/")
        .query(&[("s", terms)])
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    Ok(parse_jitapai_results(&html, song))
}

async fn search_songsterr(
    client: &Client,
    terms: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    let json = client
        .get("https://www.songsterr.com/api/songs")
        .query(&[("pattern", terms), ("size", "12")])
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    Ok(parse_songsterr_results(&json, song, instrument))
}

async fn search_chordie(
    client: &Client,
    terms: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    if instrument != "guitar" {
        return Ok(Vec::new());
    }
    let collapsed = collapse_duplicate_characters(terms);
    let queries = if collapsed == terms {
        vec![terms.to_string()]
    } else {
        vec![terms.to_string(), collapsed]
    };
    let mut results = Vec::new();
    let mut seen = HashSet::new();
    for query in queries {
        let mut url =
            Url::parse("https://www.chordie.com/result.php").map_err(|e| e.to_string())?;
        url.query_pairs_mut().append_pair("q", &query);
        let html = client
            .get(url)
            .send()
            .await
            .map_err(|error| error.to_string())?
            .error_for_status()
            .map_err(|error| error.to_string())?
            .text()
            .await
            .map_err(|error| error.to_string())?;
        for result in parse_chordie_results(&html, song) {
            if seen.insert(result.page_url.clone()) {
                results.push(result);
            }
        }
    }
    Ok(results)
}

fn collapse_duplicate_characters(value: &str) -> String {
    let mut previous = None;
    value
        .chars()
        .filter(|character| {
            let keep = character.is_whitespace() || previous != Some(*character);
            previous = Some(*character);
            keep
        })
        .collect()
}

async fn search_ultimate_guitar(
    client: &Client,
    terms: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    if instrument != "guitar" {
        return Ok(Vec::new());
    }
    let html = client
        .get("https://www.ultimate-guitar.com/search.php")
        .query(&[("search_type", "title"), ("value", terms)])
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    Ok(parse_ultimate_guitar_results(&html, song))
}

async fn search_google(
    client: &Client,
    query: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    let html = client
        .get("https://www.google.com/search")
        .query(&[
            ("q", query),
            ("hl", "en"),
            ("gl", "us"),
            ("num", "12"),
            ("pws", "0"),
        ])
        .header("Accept-Language", "en-US,en;q=0.9")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    Ok(parse_google_results(&html, song, instrument))
}

async fn search_baidu(
    client: &Client,
    query: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    let _ = client.get("https://www.baidu.com/").send().await;
    let html = client
        .get("https://www.baidu.com/s")
        .query(&[("wd", query)])
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    Ok(parse_baidu_results(&html, song, instrument))
}

async fn search_sogou(
    client: &Client,
    query: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    let html = client
        .get("https://www.sogou.com/web")
        .query(&[("query", query)])
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    Ok(parse_sogou_results(&html, song, instrument))
}

async fn search_so360(
    client: &Client,
    query: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    let html = client
        .get("https://www.so.com/s")
        .query(&[("q", query)])
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    Ok(parse_so360_results(&html, song, instrument))
}

async fn search_yahoo(
    client: &Client,
    query: &str,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    let html = client
        .get("https://search.yahoo.com/search")
        .query(&[("p", query)])
        .header("Accept-Language", "en-US,en;q=0.9")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    Ok(parse_yahoo_results(&html, song, instrument))
}

async fn search_jianpujia(
    client: &Client,
    song: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    let response = client
        .post("https://www.jianpujia.com/e/search/index.php")
        .form(&[
            ("show", "title"),
            ("tempid", "1"),
            ("tbname", "news"),
            ("mid", "1"),
            ("dopost", "search"),
            ("keyboard", song),
        ])
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    let html = response.text().await.map_err(|error| error.to_string())?;
    Ok(parse_jianpujia_results(&html, song, instrument))
}

async fn search_commons(
    client: &Client,
    terms: &str,
    instrument: &str,
) -> Result<Vec<SearchResult>, String> {
    let search_terms = format!("{terms} {instrument} sheet music");
    let response = client
        .get("https://commons.wikimedia.org/w/api.php")
        .query(&[
            ("action", "query"),
            ("generator", "search"),
            ("gsrsearch", search_terms.as_str()),
            ("gsrnamespace", "6"),
            ("gsrlimit", "15"),
            ("prop", "info|imageinfo"),
            ("inprop", "url"),
            ("iiprop", "url"),
            ("format", "json"),
            ("formatversion", "2"),
            ("origin", "*"),
        ])
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json::<CommonsResponse>()
        .await
        .map_err(|error| error.to_string())?;

    Ok(response
        .query
        .map(|query| query.pages)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|page| {
            let title = page.title.trim_start_matches("File:").to_string();
            let format = supported_format(&title)?;
            let page_url = page.fullurl?;
            let download_url = page.imageinfo?.first()?.url.clone();
            Some(SearchResult {
                id: format!("Wikimedia Commons|{page_url}"),
                title,
                detail: format!("{format} · freely licensed or public domain"),
                source_name: "Wikimedia Commons".into(),
                page_url,
                format: Some(format.into()),
                download_kind: Some("direct".into()),
                alternate_download_urls: None,
                download_url: Some(download_url),
            })
        })
        .collect())
}

async fn search_bing(
    client: &Client,
    query: &str,
    song: &str,
    instrument: &str,
    language: &str,
) -> Result<Vec<SearchResult>, String> {
    let market = if language.starts_with("zh") {
        "zh-CN"
    } else {
        "en-US"
    };
    let xml = client
        .get("https://www.bing.com/search")
        .query(&[
            ("q", query),
            ("format", "rss"),
            ("setlang", language),
            ("setmkt", market),
            ("ensearch", "1"),
            ("count", "20"),
        ])
        .header(
            "Accept-Language",
            if language.starts_with("zh") {
                "zh-CN,zh;q=0.9,en;q=0.8"
            } else {
                "en-US,en;q=0.9"
            },
        )
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .await
        .map_err(|error| error.to_string())?;
    let rss: Rss = from_str(&xml).map_err(|error| error.to_string())?;

    Ok(rss
        .channel
        .items
        .into_iter()
        .filter(|item| is_relevant(&item.title, &item.description, song, instrument))
        .filter_map(|item| {
            make_web_result("auto", item.title, strip_tags(&item.description), item.link)
        })
        .collect())
}

fn supported_format(filename: &str) -> Option<&'static str> {
    let extension = filename.rsplit('.').next()?.to_lowercase();
    match extension.as_str() {
        "pdf" => Some("PDF"),
        "musicxml" | "xml" | "mxl" => Some("MusicXML"),
        "gp" | "gp3" | "gp4" | "gp5" | "gpx" => Some("Guitar Pro"),
        "png" | "jpg" | "jpeg" | "webp" => Some("Image"),
        _ => None,
    }
}

fn strip_tags(value: &str) -> String {
    regex::Regex::new("<[^>]+>")
        .expect("valid regex")
        .replace_all(value, "")
        .trim()
        .to_string()
}

#[derive(Deserialize)]
struct SongsterrSong {
    #[serde(rename = "songId")]
    song_id: u64,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    tracks: Vec<SongsterrTrack>,
}

#[derive(Deserialize)]
struct SongsterrTrack {
    #[serde(default)]
    instrument: String,
    #[serde(default)]
    name: String,
}

#[derive(Deserialize)]
struct CommonsResponse {
    query: Option<CommonsQuery>,
}

#[derive(Deserialize)]
struct CommonsQuery {
    pages: Vec<CommonsPage>,
}

#[derive(Deserialize)]
struct CommonsPage {
    title: String,
    fullurl: Option<String>,
    imageinfo: Option<Vec<CommonsImageInfo>>,
}

#[derive(Deserialize)]
struct CommonsImageInfo {
    url: String,
}

#[derive(Deserialize)]
struct Rss {
    channel: RssChannel,
}

#[derive(Deserialize)]
struct RssChannel {
    #[serde(rename = "item", default)]
    items: Vec<RssItem>,
}

#[derive(Deserialize)]
struct RssItem {
    #[serde(default)]
    title: String,
    #[serde(default)]
    link: String,
    #[serde(default)]
    description: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_actual_chinese_guitar_results() {
        let html = r#"
            <a href="/jitapu/377461.html" title="晴天吉他谱_周杰伦_G调弹唱谱">晴天</a>
            <a href="/jianpu/123.html" title="晴天简谱">晴天简谱</a>
        "#;
        let results = parse_jianpujia_results(html, "晴天", "guitar");
        assert_eq!(results.len(), 1);
        assert_eq!(
            results[0].page_url,
            "https://www.jianpujia.com/jitapu/377461.html"
        );
    }

    #[test]
    fn separates_piano_results_from_guitar_results() {
        let html = r#"
            <a href="/jitapu/1.html" title="晴天吉他谱">晴天吉他谱</a>
            <a href="/gangqinpu/2.html" title="晴天钢琴谱">晴天钢琴谱</a>
        "#;
        let results = parse_jianpujia_results(html, "晴天", "piano");
        assert_eq!(results.len(), 1);
        assert!(results[0].page_url.contains("/gangqinpu/"));
    }

    #[test]
    fn parses_typo_tolerant_chordie_results() {
        let html = r#"
          <div class="songListContent">
            <a href="/chord.pere/example/wonderful-tonight.html">
              <span>Wonderful Tonight</span><span>Eric Clapton</span>
            </a>
          </div>
        "#;
        let results = parse_chordie_results(html, "Wonderfull Tonight");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_name, "Chordie");
        assert_eq!(results[0].title, "Wonderful Tonight");
    }

    #[test]
    fn parses_google_and_marks_direct_pdf_downloads() {
        let html = r#"
          <a href="/url?q=https://example.com/hey-jude-guitar-chords.pdf&amp;sa=U">
            Hey Jude guitar chords PDF
          </a>
          <a href="/url?q=https://example.com/unrelated.html&amp;sa=U">Weather report</a>
        "#;
        let results = parse_google_results(html, "Hey Jude", "guitar");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_name, "example.com");
        assert_eq!(results[0].download_kind.as_deref(), Some("direct"));
        assert!(results[0].page_url.ends_with(".pdf"));
    }

    #[test]
    fn parses_baidu_and_sogou_chinese_web_results() {
        let baidu = r#"
          <h3><a mu="https://example.com/hey-jude-jita.html">Hey Jude吉他谱</a></h3>
        "#;
        let sogou = r#"
          <div data-url="https://www.91jtp.com/84817.html"
               data-title="Hey%20Jude%E5%90%89%E4%BB%96%E8%B0%B1-The%20Beatles"></div>
        "#;
        let baidu_results = parse_baidu_results(baidu, "Hey Jude", "guitar");
        let sogou_results = parse_sogou_results(sogou, "Hey Jude", "guitar");
        assert_eq!(baidu_results.len(), 1);
        assert_eq!(baidu_results[0].source_name, "example.com");
        assert_eq!(sogou_results.len(), 1);
        assert_eq!(sogou_results[0].source_name, "91吉他谱");
        assert!(sogou_results[0].title.contains("Hey Jude"));
    }

    #[test]
    fn accepts_highlighted_chinese_piano_titles() {
        let sogou = r#"
          <div data-url="https://www.gangqinpu.com/album/977799_1.htm"
               data-title="%EE%90%8A%E7%AA%81%E7%84%B6%E7%9A%84%E8%87%AA%E6%88%91%E9%92%A2%E7%90%B4%E8%B0%B1%EE%90%8B%E5%BC%B9%E5%A5%8F"></div>
        "#;
        let results = parse_sogou_results(sogou, "突然的自我", "piano");
        assert_eq!(results.len(), 1);
        assert!(results[0].title.contains("突然的自我"));
        assert!(results[0].title.contains("钢琴谱"));
        assert!(!results[0].title.contains('\u{e40a}'));
    }

    #[test]
    fn parses_360_piano_web_results() {
        let html = r#"
          <h3><a data-mdurl="https://www.tan8.com/yuepu-103040.html"
                 href="https://www.so.com/link?m=x">《突然的自我,钢琴谱》高还原完整版</a></h3>
          <h3><a data-mdurl="https://www.example.com/unrelated.html"
                 href="https://www.so.com/link?m=y">Weather report</a></h3>
        "#;
        let results = parse_so360_results(html, "突然的自我", "piano");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_name, "弹琴吧");
        assert!(results[0].page_url.contains("tan8.com"));
    }

    #[test]
    fn parses_jitapai_and_songsterr_catalogs() {
        let jitapai = r#"
          <a href="https://www.jitapai.com/202246293.html">突然的自我吉他谱 伍佰</a>
          <a href="https://www.jitapai.com/topic/2020250">突然的自我</a>
        "#;
        let songsterr = r#"
          [{"songId":1380,"artist":"Eric Clapton","title":"Wonderful Tonight",
            "tracks":[{"instrument":"Electric Guitar (clean)","name":"lead"}]}]
        "#;
        let jp = parse_jitapai_results(jitapai, "突然的自我");
        let ss = parse_songsterr_results(songsterr, "Wonderful Tonight", "guitar");
        assert_eq!(jp.len(), 1);
        assert_eq!(jp[0].source_name, "吉他派");
        assert_eq!(ss.len(), 1);
        assert_eq!(ss[0].source_name, "Songsterr");
        assert!(ss[0].page_url.contains("tab-s1380"));
    }

    #[test]
    fn parses_ultimate_guitar_tab_catalog() {
        let html = r#"
          <div class="js-store" data-content="{&quot;store&quot;:{&quot;page&quot;:{&quot;data&quot;:{&quot;results&quot;:[{&quot;song_name&quot;:&quot;Hey Jude&quot;,&quot;artist_name&quot;:&quot;The Beatles&quot;,&quot;type&quot;:&quot;Chords&quot;,&quot;tab_url&quot;:&quot;https://tabs.ultimate-guitar.com/tab/the-beatles/hey-jude-chords-17275&quot;},{&quot;song_name&quot;:&quot;Hey Jude&quot;,&quot;artist_name&quot;:&quot;The Beatles&quot;,&quot;type&quot;:&quot;Official&quot;,&quot;tab_url&quot;:&quot;https://www.ultimate-guitar.com/pro/?x=1&quot;}]}}}}"></div>
        "#;
        let results = parse_ultimate_guitar_results(html, "hey jude");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_name, "Ultimate Guitar");
        assert!(results[0].page_url.contains("tabs.ultimate-guitar.com"));
    }

    #[test]
    fn creates_a_common_repeated_letter_spelling_variant() {
        assert_eq!(
            collapse_duplicate_characters("Wonderfull Tonight"),
            "Wonderful Tonight"
        );
    }

    #[test]
    fn empty_source_does_not_create_placeholders() {
        assert!(parse_jianpujia_results("<p>没有找到相关曲谱</p>", "不存在", "guitar").is_empty());
    }

    #[test]
    fn filters_irrelevant_web_results() {
        assert!(is_relevant(
            "Blackbird guitar chords",
            "The Beatles",
            "Blackbird",
            "guitar"
        ));
        assert!(!is_relevant(
            "Blackbird OSINT tool",
            "GitHub",
            "Blackbird",
            "guitar"
        ));
        assert!(is_relevant("晴天钢琴谱", "周杰伦", "晴天", "piano"));
        assert!(is_relevant("晴天吉他谱", "周杰伦", "晴夭", "guitar"));
        assert!(is_relevant(
            "Wonderful Tonight guitar chords",
            "Eric Clapton",
            "Wonderfull Tonight",
            "guitar"
        ));
        assert!(!is_relevant(
            "Yesterday guitar chords",
            "The Beatles",
            "Wonderful Tonight",
            "guitar"
        ));
    }

    #[tokio::test]
    async fn slow_sources_are_bounded_by_a_deadline() {
        let result = with_deadline(
            async {
                tokio::time::sleep(Duration::from_millis(100)).await;
                Ok(Vec::new())
            },
            Duration::from_millis(5),
        )
        .await;
        assert!(result.unwrap_err().contains("timed out"));
    }

    #[tokio::test]
    #[ignore = "live network smoke test"]
    async fn live_chinese_catalog_returns_actual_results() {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .cookie_store(true)
            .build()
            .unwrap();
        let results = search_jianpujia(&client, "晴天", "guitar").await.unwrap();
        assert!(!results.is_empty());
        assert!(results
            .iter()
            .all(|result| result.page_url.contains("/jitapu/")));
    }

    #[tokio::test]
    #[ignore = "live network smoke test"]
    async fn live_english_catalog_corrects_small_typos() {
        let client = Client::builder().user_agent(USER_AGENT).build().unwrap();
        let results = search_chordie(
            &client,
            "Wonderfull Tonight",
            "Wonderfull Tonight",
            "guitar",
        )
        .await
        .unwrap();
        assert!(results
            .iter()
            .any(|result| result.title.eq_ignore_ascii_case("Wonderful Tonight")));
    }

    #[tokio::test]
    #[ignore = "live network smoke test"]
    async fn live_english_web_search_finds_international_tabs() {
        let response = search_sheets("Hey Jude".into(), String::new(), "guitar".into())
            .await
            .unwrap();
        assert!(
            response.results.iter().any(|result| {
                matches!(
                    result.source_name.as_str(),
                    "Ultimate Guitar"
                        | "Google"
                        | "Yahoo"
                        | "Sogou"
                        | "Baidu"
                        | "360 Search"
                        | "Chordie"
                )
            }),
            "expected at least one major English/Chinese web source"
        );
    }

    #[tokio::test]
    #[ignore = "live network smoke test"]
    async fn live_piano_search_finds_chinese_results() {
        let response = search_sheets("突然的自我".into(), String::new(), "piano".into())
            .await
            .unwrap();
        assert!(
            !response.results.is_empty(),
            "piano search should find Chinese web piano sheets"
        );
        assert!(response.results.iter().any(|result| {
            let blob = format!("{} {}", result.title, result.detail);
            blob.contains("钢琴") || blob.to_lowercase().contains("piano") || blob.contains("曲谱")
        }));
    }

    #[tokio::test]
    #[ignore = "live network smoke test"]
    async fn live_full_search_finishes_within_deadline() {
        let started = std::time::Instant::now();
        let response = search_sheets("晴天".into(), "周杰伦".into(), "guitar".into())
            .await
            .unwrap();
        assert!(started.elapsed() < Duration::from_secs(10));
        assert!(response.results.len() <= MAX_TOTAL_RESULTS);
    }

    #[tokio::test]
    #[ignore = "live network smoke test"]
    async fn live_chinese_search_uses_multiple_catalog_sources() {
        let response = search_sheets("突然的自我".into(), String::new(), "guitar".into())
            .await
            .unwrap();
        let sources: HashSet<_> = response
            .results
            .iter()
            .map(|result| result.source_name.as_str())
            .collect();
        assert!(
            sources.len() >= 2,
            "expected multiple source sites, got {sources:?}"
        );
        assert!(
            sources.contains("简谱之家") || sources.contains("吉他派"),
            "expected a Chinese catalog source, got {sources:?}"
        );
    }
}
