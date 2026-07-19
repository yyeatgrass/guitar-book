use crate::models::{AppSettings, LibraryFile, LibrarySong, LibrarySource};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use tauri::{AppHandle, Manager};

const SETTINGS_FILE: &str = "settings.json";
const SUPPORTED_EXTENSIONS: &[&str] = &[
    "pdf", "musicxml", "xml", "mxl", "gp", "gp3", "gp4", "gp5", "gpx", "png", "jpg", "jpeg", "webp",
];

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<AppSettings, String> {
    load_settings(&app)
}

#[tauri::command]
pub fn set_library_root(app: AppHandle, path: String) -> Result<AppSettings, String> {
    let root = PathBuf::from(path);
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let settings = AppSettings {
        library_root: root.to_string_lossy().into_owned(),
    };
    save_settings(&app, &settings)?;
    Ok(settings)
}

#[tauri::command]
pub fn scan_library(root: String) -> Result<Vec<LibrarySong>, String> {
    scan_library_path(Path::new(&root))
}

#[tauri::command]
pub fn delete_song_folder(root: String, directory_paths: Vec<String>) -> Result<(), String> {
    let root = fs::canonicalize(root).map_err(|error| error.to_string())?;
    let mut parents = Vec::new();
    for directory_path in directory_paths {
        if directory_path.trim().is_empty() {
            continue;
        }
        let candidate = validated_library_path(&root, Path::new(&directory_path))?;
        if !is_deletable_library_folder(&root, &candidate) {
            return Err(
                "Refusing to delete a folder outside the library song/source layout.".into(),
            );
        }
        if let Some(parent) = candidate.parent().map(Path::to_path_buf) {
            if parent != root {
                parents.push(parent);
            }
        }
        fs::remove_dir_all(&candidate).map_err(|error| error.to_string())?;
    }
    for parent in parents {
        let _ = remove_dir_if_empty(&parent);
    }
    Ok(())
}

#[tauri::command]
pub fn open_library_path(root: String, path: String) -> Result<(), String> {
    let root = fs::canonicalize(root).map_err(|error| error.to_string())?;
    let candidate = validated_library_path(&root, Path::new(&path))?;
    open::that(candidate).map_err(|error| error.to_string())
}

pub fn load_settings(app: &AppHandle) -> Result<AppSettings, String> {
    let path = settings_path(app)?;
    if let Ok(data) = fs::read(&path) {
        if let Ok(settings) = serde_json::from_slice::<AppSettings>(&data) {
            fs::create_dir_all(&settings.library_root).map_err(|error| error.to_string())?;
            return Ok(settings);
        }
    }

    let root = dirs::download_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Guitar Book");
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let settings = AppSettings {
        library_root: root.to_string_lossy().into_owned(),
    };
    save_settings(app, &settings)?;
    Ok(settings)
}

pub fn song_folder_name(song: &str, artist: &str) -> String {
    let song_title = if artist.trim().is_empty() {
        song.trim().to_string()
    } else {
        format!("{} — {}", song.trim(), artist.trim())
    };
    sanitize_component(&song_title)
}

pub fn source_folder_name(source: &str) -> String {
    let source = if source.trim().is_empty() {
        "Web"
    } else {
        source.trim()
    };
    sanitize_component(source)
}

/// Existing source folders for this song, including legacy flat `Song — source` copies.
pub fn existing_download_directories(
    root: &Path,
    song: &str,
    artist: &str,
    source: &str,
) -> Vec<PathBuf> {
    let song_name = song_folder_name(song, artist);
    let source_name = source_folder_name(source);
    let mut matched = Vec::new();

    let hierarchical = root.join(&song_name).join(&source_name);
    if hierarchical.is_dir() {
        matched.push(hierarchical);
    }

    let legacy_base = sanitize_component(&format!("{song_name} — {source_name}"));
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            if name == legacy_base || is_numbered_folder_name(name, &legacy_base) {
                matched.push(path);
            }
        }
    }

    matched.sort_by(|left, right| {
        (
            !is_hierarchical_source_path(root, left),
            folder_suffix_number(left),
        )
            .cmp(&(
                !is_hierarchical_source_path(root, right),
                folder_suffix_number(right),
            ))
    });
    matched
}

fn is_hierarchical_source_path(root: &Path, path: &Path) -> bool {
    path.parent()
        .and_then(|song| song.parent())
        .is_some_and(|parent| parent == root)
}

fn is_numbered_folder_name(name: &str, base_name: &str) -> bool {
    let prefix = format!("{base_name} (");
    if !name.starts_with(&prefix) || !name.ends_with(')') {
        return false;
    }
    name[prefix.len()..name.len() - 1]
        .parse::<u32>()
        .is_ok_and(|number| number >= 2)
}

fn folder_suffix_number(path: &Path) -> u32 {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return u32::MAX;
    };
    if let Some(start) = name.rfind(" (") {
        if name.ends_with(')') {
            if let Ok(number) = name[start + 2..name.len() - 1].parse::<u32>() {
                return number;
            }
        }
    }
    1
}

pub fn sheet_files_in_directory(directory: &Path) -> Vec<String> {
    collect_sheet_files(directory)
        .into_iter()
        .map(|file| file.path)
        .collect()
}

fn collect_sheet_files(directory: &Path) -> Vec<LibraryFile> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|value| value.to_str())
                    .is_some_and(|extension| {
                        SUPPORTED_EXTENSIONS.contains(&extension.to_lowercase().as_str())
                    })
        })
        .map(|path| LibraryFile {
            name: path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("Sheet")
                .to_string(),
            path: path.to_string_lossy().into_owned(),
        })
        .collect::<Vec<_>>();
    files.sort_by_key(|file| file.name.to_lowercase());
    files
}

/// `libraryRoot / Song — Artist? / source / Sheet…`
pub fn new_download_directory(
    root: &Path,
    song: &str,
    artist: &str,
    source: &str,
) -> Result<PathBuf, String> {
    fs::create_dir_all(root).map_err(|error| error.to_string())?;
    if let Some(existing) = existing_download_directories(root, song, artist, source)
        .into_iter()
        .next()
    {
        return Ok(existing);
    }

    let candidate = root
        .join(song_folder_name(song, artist))
        .join(source_folder_name(source));
    fs::create_dir_all(&candidate).map_err(|error| error.to_string())?;
    Ok(candidate)
}

pub fn sanitize_component(value: &str) -> String {
    let invalid = [
        '/', '\\', ':', '?', '%', '*', '|', '"', '<', '>', '\n', '\r', '\t',
    ];
    let mut result: String = value
        .chars()
        .map(|character| {
            if invalid.contains(&character) {
                '-'
            } else {
                character
            }
        })
        .collect();
    result = result
        .trim_matches(|character: char| {
            character.is_whitespace() || character == '.' || character == '-'
        })
        .chars()
        .take(150)
        .collect();
    if result.is_empty() {
        "Guitar Sheet".into()
    } else {
        result
    }
}

pub fn unique_path(directory: &Path, filename: &str) -> PathBuf {
    let original = directory.join(filename);
    if !original.exists() {
        return original;
    }
    let path = Path::new(filename);
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("Sheet");
    let extension = path.extension().and_then(|value| value.to_str());
    for number in 2.. {
        let candidate = match extension {
            Some(extension) => directory.join(format!("{stem} {number}.{extension}")),
            None => directory.join(format!("{stem} {number}")),
        };
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}

fn validated_library_path(root: &Path, candidate: &Path) -> Result<PathBuf, String> {
    let candidate = fs::canonicalize(candidate).map_err(|error| error.to_string())?;
    if candidate == root || candidate.starts_with(root) {
        Ok(candidate)
    } else {
        Err("Refusing to open a path outside the configured library.".into())
    }
}

fn is_deletable_library_folder(root: &Path, candidate: &Path) -> bool {
    let Some(parent) = candidate.parent() else {
        return false;
    };
    if parent == root {
        return true;
    }
    parent.parent() == Some(root)
}

fn remove_dir_if_empty(path: &Path) -> std::io::Result<()> {
    let mut entries = fs::read_dir(path)?;
    if entries.next().is_none() {
        fs::remove_dir(path)?;
    }
    Ok(())
}

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_config_dir()
        .map_err(|error| error.to_string())?;
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    Ok(directory.join(SETTINGS_FILE))
}

fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let data = serde_json::to_vec_pretty(settings).map_err(|error| error.to_string())?;
    fs::write(settings_path(app)?, data).map_err(|error| error.to_string())
}

fn modified_at(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_secs())
}

fn strip_numbered_suffix(name: &str) -> &str {
    if let Some(start) = name.rfind(" (") {
        if name.ends_with(')')
            && name[start + 2..name.len() - 1]
                .parse::<u32>()
                .is_ok_and(|number| number >= 2)
        {
            return &name[..start];
        }
    }
    name
}

/// Split legacy flat folder `Song — Artist — source` into song title + source label.
fn parse_legacy_flat_name(name: &str) -> Option<(String, String)> {
    let base = strip_numbered_suffix(name);
    let parts: Vec<&str> = base.split(" — ").collect();
    if parts.len() < 2 {
        return None;
    }
    let source = parts[parts.len() - 1].trim();
    let song = parts[..parts.len() - 1].join(" — ");
    if song.is_empty() || source.is_empty() {
        return None;
    }
    Some((song, source.to_string()))
}

fn scan_library_path(root: &Path) -> Result<Vec<LibrarySong>, String> {
    fs::create_dir_all(root).map_err(|error| error.to_string())?;

    // song title -> (optional song dir, sources)
    let mut grouped: BTreeMap<String, (Option<PathBuf>, Vec<LibrarySource>)> = BTreeMap::new();

    for entry in fs::read_dir(root).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let folder_name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Guitar Sheet")
            .to_string();

        let mut source_dirs = Vec::new();
        let mut has_nested_sources = false;
        if let Ok(children) = fs::read_dir(&path) {
            for child in children.filter_map(Result::ok) {
                let child_path = child.path();
                if !child_path.is_dir() {
                    continue;
                }
                let files = collect_sheet_files(&child_path);
                if files.is_empty() {
                    continue;
                }
                has_nested_sources = true;
                let source_name = child_path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or("Web")
                    .to_string();
                source_dirs.push(LibrarySource {
                    name: source_name,
                    directory_path: child_path.to_string_lossy().into_owned(),
                    files,
                });
            }
        }

        let loose_files = collect_sheet_files(&path);

        if has_nested_sources {
            let (song_dir, sources) = grouped.entry(folder_name.clone()).or_default();
            *song_dir = Some(path.clone());
            sources.extend(source_dirs);
            if !loose_files.is_empty() {
                sources.push(LibrarySource {
                    name: "Other".into(),
                    directory_path: path.to_string_lossy().into_owned(),
                    files: loose_files,
                });
            }
            continue;
        }

        if loose_files.is_empty() {
            continue;
        }

        if let Some((song_title, source_name)) = parse_legacy_flat_name(&folder_name) {
            let (_song_dir, sources) = grouped.entry(song_title).or_default();
            sources.push(LibrarySource {
                name: source_name,
                directory_path: path.to_string_lossy().into_owned(),
                files: loose_files,
            });
        } else {
            let (song_dir, sources) = grouped.entry(folder_name).or_default();
            sources.push(LibrarySource {
                name: "Downloaded".into(),
                directory_path: path.to_string_lossy().into_owned(),
                files: loose_files,
            });
            *song_dir = Some(path);
        }
    }

    let mut songs = Vec::new();
    for (title, (song_dir, mut sources)) in grouped {
        if sources.is_empty() {
            continue;
        }
        sources.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.directory_path.cmp(&right.directory_path))
        });
        // Deduplicate source dirs that might appear twice.
        sources.dedup_by(|left, right| left.directory_path == right.directory_path);

        let mut files = sources
            .iter()
            .flat_map(|source| source.files.clone())
            .collect::<Vec<_>>();
        files.sort_by_key(|file| file.name.to_lowercase());

        let modified_at = sources
            .iter()
            .map(|source| modified_at(Path::new(&source.directory_path)))
            .chain(song_dir.as_ref().map(|path| modified_at(path)))
            .max()
            .unwrap_or(0);

        let directory_path = song_dir
            .as_ref()
            .map(|path| path.to_string_lossy().into_owned())
            .unwrap_or_default();
        // Stable across source add/remove so the library UI can keep a song expanded.
        let id = if directory_path.is_empty() {
            format!("song:{title}")
        } else {
            directory_path.clone()
        };

        songs.push(LibrarySong {
            id,
            title,
            directory_path,
            sources,
            files,
            modified_at,
        });
    }

    songs.sort_by_key(|song| std::cmp::Reverse(song.modified_at));
    Ok(songs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_windows_and_macos_filename_characters() {
        assert_eq!(sanitize_component("../My:Guitar/Study?"), "My-Guitar-Study");
        assert_eq!(sanitize_component("..."), "Guitar Sheet");
    }

    #[test]
    fn scans_hierarchical_song_and_source_folders() {
        let temporary = tempfile::tempdir().unwrap();
        let song = temporary.path().join("晴天 — 周杰伦");
        let jianpu = song.join("www.jianpu.cn");
        let ug = song.join("Ultimate Guitar");
        fs::create_dir_all(&jianpu).unwrap();
        fs::create_dir_all(&ug).unwrap();
        fs::write(jianpu.join("Sheet.png"), b"one").unwrap();
        fs::write(ug.join("Sheet.pdf"), b"two").unwrap();
        fs::write(jianpu.join("notes.txt"), b"ignore").unwrap();

        let songs = scan_library_path(temporary.path()).unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].title, "晴天 — 周杰伦");
        assert_eq!(songs[0].sources.len(), 2);
        assert_eq!(songs[0].files.len(), 2);
        assert!(songs[0]
            .sources
            .iter()
            .any(|source| source.name == "www.jianpu.cn"));
    }

    #[test]
    fn groups_legacy_flat_folders_under_the_same_song() {
        let temporary = tempfile::tempdir().unwrap();
        let one = temporary.path().join("下一次爱情来的时候 — www.jianpu.cn");
        let two = temporary
            .path()
            .join("下一次爱情来的时候 — www.siyi007.com");
        let numbered = temporary
            .path()
            .join("下一次爱情来的时候 — www.jianpu.cn (6)");
        fs::create_dir(&one).unwrap();
        fs::create_dir(&two).unwrap();
        fs::create_dir(&numbered).unwrap();
        fs::write(one.join("Sheet.png"), b"a").unwrap();
        fs::write(two.join("Sheet.png"), b"b").unwrap();
        fs::write(numbered.join("Sheet.png"), b"c").unwrap();

        let songs = scan_library_path(temporary.path()).unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].title, "下一次爱情来的时候");
        assert_eq!(songs[0].id, "song:下一次爱情来的时候");
        assert_eq!(songs[0].sources.len(), 3);
        assert!(songs[0].directory_path.is_empty());
    }

    #[test]
    fn creates_duplicate_safe_paths() {
        let temporary = tempfile::tempdir().unwrap();
        fs::write(temporary.path().join("Sheet.png"), b"one").unwrap();
        assert_eq!(
            unique_path(temporary.path(), "Sheet.png")
                .file_name()
                .unwrap(),
            "Sheet 2.png"
        );
    }

    #[test]
    fn creates_song_then_source_subfolders() {
        let temporary = tempfile::tempdir().unwrap();
        let first = new_download_directory(temporary.path(), "二十二", "", "简谱之家").unwrap();
        let second = new_download_directory(temporary.path(), "二十二", "", "简谱之家").unwrap();
        let third = new_download_directory(temporary.path(), "二十二", "", "Chordie").unwrap();

        assert_eq!(
            first.strip_prefix(temporary.path()).unwrap(),
            Path::new("二十二").join("简谱之家")
        );
        assert_eq!(second, first);
        assert_eq!(
            third.strip_prefix(temporary.path()).unwrap(),
            Path::new("二十二").join("Chordie")
        );
        assert!(temporary.path().join("二十二").is_dir());
    }

    #[test]
    fn finds_legacy_and_hierarchical_source_folders() {
        let temporary = tempfile::tempdir().unwrap();
        let legacy = temporary
            .path()
            .join("下一次爱情来的时候 — www.jianpu.cn (6)");
        fs::create_dir(&legacy).unwrap();
        fs::write(legacy.join("Sheet.png"), b"sheet").unwrap();

        let found = existing_download_directories(
            temporary.path(),
            "下一次爱情来的时候",
            "",
            "www.jianpu.cn",
        );
        assert_eq!(found, vec![legacy.clone()]);

        let hierarchical =
            new_download_directory(temporary.path(), "晴天", "周杰伦", "www.jianpu.cn").unwrap();
        fs::write(hierarchical.join("Sheet.png"), b"new").unwrap();
        let found_new =
            existing_download_directories(temporary.path(), "晴天", "周杰伦", "www.jianpu.cn");
        assert_eq!(found_new[0], hierarchical);
    }

    #[test]
    fn allows_only_paths_inside_the_configured_library() {
        let library = tempfile::tempdir().unwrap();
        let song = library.path().join("Song");
        fs::create_dir(&song).unwrap();
        let page = song.join("Sheet.png");
        fs::write(&page, b"sheet").unwrap();
        let root = fs::canonicalize(library.path()).unwrap();

        assert_eq!(
            validated_library_path(&root, &page).unwrap(),
            fs::canonicalize(&page).unwrap()
        );
        let outside = tempfile::NamedTempFile::new().unwrap();
        assert!(validated_library_path(&root, outside.path()).is_err());
    }

    #[test]
    fn deletes_source_folder_and_empty_song_parent() {
        let library = tempfile::tempdir().unwrap();
        let source = library.path().join("Song").join("Web");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("Sheet.png"), b"x").unwrap();
        let root = library.path().to_string_lossy().into_owned();
        delete_song_folder(root, vec![source.to_string_lossy().into_owned()]).unwrap();
        assert!(!library.path().join("Song").exists());
    }
}
