use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub id: String,
    pub title: String,
    pub detail: String,
    pub source_name: String,
    pub page_url: String,
    pub format: Option<String>,
    pub download_kind: Option<String>,
    pub download_url: Option<String>,
    #[serde(default)]
    pub alternate_download_urls: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub results: Vec<SearchResult>,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImageSearchHit {
    pub id: String,
    pub title: String,
    pub provider: String,
    pub thumbnail_url: String,
    pub image_url: String,
    pub page_url: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageSearchResponse {
    pub google: Vec<ImageSearchHit>,
    pub baidu: Vec<ImageSearchHit>,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub library_root: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFile {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySource {
    pub name: String,
    pub directory_path: String,
    pub files: Vec<LibraryFile>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySong {
    pub id: String,
    pub title: String,
    /// Song-level folder when using `Song/source/` layout; may be empty for legacy flat groups.
    pub directory_path: String,
    pub sources: Vec<LibrarySource>,
    /// Flattened sheet files across all sources (for counts / search).
    pub files: Vec<LibraryFile>,
    pub modified_at: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadOutcome {
    pub directory_path: String,
    pub saved_files: Vec<String>,
    /// True when the song+source folder already had sheet files, so nothing was fetched.
    #[serde(default)]
    pub already_downloaded: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub result_id: String,
    pub completed: usize,
    pub total: usize,
}
