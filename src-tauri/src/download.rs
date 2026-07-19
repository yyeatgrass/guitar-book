use crate::{
    library::{
        existing_download_directories, new_download_directory, sheet_files_in_directory,
        unique_path,
    },
    models::{DownloadOutcome, DownloadProgress, SearchResult},
};
use reqwest::Client;
use scraper::{Html, Selector};
use std::{collections::HashSet, fs, path::Path, time::Duration};
use tauri::Emitter;
use url::Url;

const MAX_FILE_SIZE: u64 = 100 * 1024 * 1024;
const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36 GuitarBook/2.0";

#[tauri::command]
pub async fn download_sheet(
    window: tauri::Window,
    result: SearchResult,
    song: String,
    artist: String,
    library_root: String,
) -> Result<DownloadOutcome, String> {
    let library_root = Path::new(&library_root);
    if let Some(existing) =
        existing_download_directories(library_root, &song, &artist, &result.source_name)
            .into_iter()
            .find(|directory| !sheet_files_in_directory(directory).is_empty())
    {
        let saved_files = sheet_files_in_directory(&existing);
        return Ok(DownloadOutcome {
            directory_path: existing.to_string_lossy().into_owned(),
            saved_files,
            already_downloaded: true,
        });
    }

    let client = Client::builder()
        .user_agent(USER_AGENT)
        .redirect(reqwest::redirect::Policy::limited(5))
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|error| error.to_string())?;
    let assets = resolve_assets(&client, &result).await?;
    if assets.is_empty() {
        return Err("No downloadable sheet files were found on this page.".into());
    }

    let directory =
        new_download_directory(library_root, &song, &artist, &result.source_name)?;
    let referer = download_referer(&result);
    let mut saved_files = Vec::new();
    for (index, asset_url) in assets.iter().enumerate() {
        let candidates = download_candidates_for_asset(&result, asset_url);
        let (bytes, content_type, used_url) =
            fetch_first_working_asset(&client, &candidates, referer.as_deref()).await?;
        if bytes.len() as u64 > MAX_FILE_SIZE {
            return Err("A sheet file exceeded the 100 MB limit.".into());
        }

        let extension = asset_extension(&used_url, content_type.as_deref());
        let filename = if assets.len() == 1 {
            format!("Sheet.{extension}")
        } else {
            format!("Sheet-{}.{extension}", index + 1)
        };
        let destination = unique_path(&directory, &filename);
        fs::write(&destination, &bytes).map_err(|error| error.to_string())?;
        saved_files.push(destination.to_string_lossy().into_owned());
        let _ = window.emit(
            "download-progress",
            DownloadProgress {
                result_id: result.id.clone(),
                completed: index + 1,
                total: assets.len(),
            },
        );
    }

    Ok(DownloadOutcome {
        directory_path: directory.to_string_lossy().into_owned(),
        saved_files,
        already_downloaded: false,
    })
}

fn download_referer(result: &SearchResult) -> Option<String> {
    let download_host = result
        .download_url
        .as_deref()
        .and_then(|url| Url::parse(url).ok())
        .and_then(|url| url.host_str().map(str::to_lowercase));
    if download_host
        .as_deref()
        .is_some_and(|host| host.contains("baidu.com") || host.contains("bdstatic.com"))
        || result.detail.contains("Baidu Images")
    {
        return Some("https://image.baidu.com/".into());
    }
    if download_host.as_deref().is_some_and(|host| {
        host.contains("google.") || host.contains("gstatic.com") || host.contains("ggpht.com")
    }) || result.detail.contains("Google Images")
    {
        return Some("https://www.google.com/".into());
    }
    if !result.page_url.is_empty() {
        return Some(result.page_url.clone());
    }
    None
}

fn download_candidates_for_asset(result: &SearchResult, primary: &Url) -> Vec<Url> {
    let mut urls = vec![primary.clone()];
    if let Some(alternates) = &result.alternate_download_urls {
        for alternate in alternates {
            if let Ok(url) = Url::parse(alternate) {
                if !urls
                    .iter()
                    .any(|existing| existing.as_str() == url.as_str())
                {
                    urls.push(url);
                }
            }
        }
    }
    // Some broken hosts fail HTTPS handshake but still answer poorly on HTTP;
    // keep HTTPS first, then try HTTP as a last resort for each candidate.
    let mut expanded = Vec::new();
    for url in urls {
        expanded.push(url.clone());
        if url.scheme() == "https" {
            let mut http = url;
            if http.set_scheme("http").is_ok()
                && !expanded
                    .iter()
                    .any(|existing| existing.as_str() == http.as_str())
            {
                expanded.push(http);
            }
        }
    }
    expanded
}

async fn fetch_first_working_asset(
    client: &Client,
    candidates: &[Url],
    referer: Option<&str>,
) -> Result<(Vec<u8>, Option<String>, Url), String> {
    let mut errors = Vec::new();
    for candidate in candidates {
        let attempt_referer = referer.or_else(|| {
            candidate.host_str().and_then(|host| {
                let host = host.to_lowercase();
                if host.contains("baidu.com") || host.contains("bdstatic.com") {
                    Some("https://image.baidu.com/")
                } else if host.contains("google.") || host.contains("gstatic.com") {
                    Some("https://www.google.com/")
                } else {
                    None
                }
            })
        });
        match fetch_asset_bytes(client, candidate, attempt_referer).await {
            Ok((bytes, content_type)) => return Ok((bytes, content_type, candidate.clone())),
            Err(error) => errors.push(format!("{} → {error}", candidate.as_str())),
        }
    }
    let summary = errors.into_iter().take(2).collect::<Vec<_>>().join(" · ");
    Err(
        if summary.contains("handshake")
            || summary.contains("error sending request")
            || summary.contains("ssl")
            || summary.contains("tls")
        {
            "This image host couldn’t be reached (TLS/network). Try another preview — the Baidu/Google thumbnail is tried automatically when available.".into()
        } else if summary.contains("404") {
            "This image link is no longer available (404). Try another preview.".into()
        } else {
            format!("Couldn't download this image. {summary}")
        },
    )
}

async fn fetch_asset_bytes(
    client: &Client,
    asset_url: &Url,
    referer: Option<&str>,
) -> Result<(Vec<u8>, Option<String>), String> {
    let mut request = client
        .get(asset_url.clone())
        .header(
            reqwest::header::ACCEPT,
            "image/avif,image/webp,image/apng,image/*,*/*;q=0.8",
        )
        .header(reqwest::header::ACCEPT_LANGUAGE, "zh-CN,zh;q=0.9,en;q=0.8");
    if let Some(referer) = referer {
        request = request.header(reqwest::header::REFERER, referer);
    }
    let response = request.send().await.map_err(|error| error.to_string())?;
    if response.status() == reqwest::StatusCode::FORBIDDEN {
        return Err(
            "This image host blocked direct saving (403). Try Open, or pick another preview."
                .into(),
        );
    }
    let response = response
        .error_for_status()
        .map_err(|error| error.to_string())?;
    if response
        .content_length()
        .is_some_and(|length| length > MAX_FILE_SIZE)
    {
        return Err("A sheet file exceeded the 100 MB limit.".into());
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let bytes = response
        .bytes()
        .await
        .map_err(|error| error.to_string())?
        .to_vec();
    Ok((bytes, content_type))
}

pub fn extract_jianpujia_assets(html: &str, page_url: &Url, instrument: &str) -> Vec<Url> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("img, a").expect("valid selector");
    let mut seen = HashSet::new();

    document
        .select(&selector)
        .filter_map(|element| {
            ["src", "href", "data-src", "data-original"]
                .iter()
                .find_map(|attribute| element.value().attr(attribute))
        })
        .filter_map(|value| page_url.join(value).ok())
        .filter(|url| {
            let host_matches = url
                .host_str()
                .is_some_and(|host| host.to_lowercase().ends_with("jianpujia.com"));
            let path = url.path().to_lowercase();
            let supported = ["png", "jpg", "jpeg", "webp", "pdf"]
                .iter()
                .any(|extension| path.ends_with(&format!(".{extension}")));
            let instrument_path = if instrument == "piano" {
                path.contains("gangqin")
            } else {
                path.contains("jita")
            };
            host_matches
                && supported
                && instrument_path
                && !path.contains("logo")
                && !path.contains("qrcode")
        })
        .filter(|url| seen.insert(url.as_str().to_string()))
        .collect()
}

async fn resolve_assets(client: &Client, result: &SearchResult) -> Result<Vec<Url>, String> {
    match (
        result.download_kind.as_deref(),
        result.download_url.as_deref(),
    ) {
        (Some("direct"), Some(url)) => {
            Ok(vec![Url::parse(url).map_err(|error| error.to_string())?])
        }
        (Some(kind), Some(url)) if kind.starts_with("jianpujia-") => {
            let instrument = kind.trim_start_matches("jianpujia-");
            let page_url = Url::parse(url).map_err(|error| error.to_string())?;
            let html = client
                .get(page_url.clone())
                .send()
                .await
                .map_err(|error| error.to_string())?
                .error_for_status()
                .map_err(|error| error.to_string())?
                .text()
                .await
                .map_err(|error| error.to_string())?;
            let assets = extract_jianpujia_assets(&html, &page_url, instrument);
            if assets.is_empty() {
                Err("No downloadable sheet images were found on this page.".into())
            } else {
                Ok(assets)
            }
        }
        _ => Err("This source does not expose a direct downloadable sheet.".into()),
    }
}

fn asset_extension(url: &Url, content_type: Option<&str>) -> String {
    let path_extension = Path::new(url.path())
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_lowercase);
    if path_extension
        .as_deref()
        .is_some_and(|extension| ["pdf", "png", "jpg", "jpeg", "webp"].contains(&extension))
    {
        return path_extension.unwrap();
    }
    match content_type.unwrap_or("").split(';').next().unwrap_or("") {
        "application/pdf" => "pdf",
        "image/png" => "png",
        "image/webp" => "webp",
        _ => "jpg",
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_only_sheet_assets_from_chinese_pages() {
        let html = r#"
            <img src="https://image.jianpujia.com/jianpudq/jita30/page1.png">
            <img data-original="//image.jianpujia.com/jianpudq/jita30/page2.jpg">
            <img data-src="https://image.jianpujia.com/jianpudq/gangqin/page3.png">
            <img src="/skin/logo.png">
            <img src="https://ads.example.com/jita-banner.jpg">
        "#;
        let page = Url::parse("https://www.jianpujia.com/jitapu/123.html").unwrap();
        let guitar_assets = extract_jianpujia_assets(html, &page, "guitar");
        let piano_assets = extract_jianpujia_assets(html, &page, "piano");
        assert_eq!(guitar_assets.len(), 2);
        assert_eq!(piano_assets.len(), 1);
        assert!(guitar_assets
            .iter()
            .all(|asset| asset.host_str() == Some("image.jianpujia.com")));
    }

    #[tokio::test]
    #[ignore = "live network smoke test"]
    async fn live_download_source_exposes_sheet_assets() {
        let page_url = "https://www.jianpujia.com/jitapu/191846.html";
        let result = SearchResult {
            id: format!("简谱之家|{page_url}"),
            title: "晴天吉他谱".into(),
            detail: String::new(),
            source_name: "简谱之家".into(),
            page_url: page_url.into(),
            format: None,
            download_kind: Some("jianpujia-guitar".into()),
            alternate_download_urls: None,
            download_url: Some(page_url.into()),
        };
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap();
        let assets = resolve_assets(&client, &result).await.unwrap();
        assert!(!assets.is_empty());
        let response = client.get(assets[0].clone()).send().await.unwrap();
        assert!(response.status().is_success());
    }
}
