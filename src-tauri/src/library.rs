use crate::models::{AppSettings, LibraryFile, LibrarySong};
use std::{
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
pub fn delete_song_folder(root: String, directory_path: String) -> Result<(), String> {
    let root = fs::canonicalize(root).map_err(|error| error.to_string())?;
    let candidate = validated_library_path(&root, Path::new(&directory_path))?;
    if candidate.parent() != Some(root.as_path()) {
        return Err("Refusing to delete a folder outside the library root.".into());
    }
    fs::remove_dir_all(candidate).map_err(|error| error.to_string())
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

pub fn new_download_directory(
    root: &Path,
    song: &str,
    artist: &str,
    source: &str,
) -> Result<PathBuf, String> {
    fs::create_dir_all(root).map_err(|error| error.to_string())?;
    let song_title = if artist.trim().is_empty() {
        song.trim().to_string()
    } else {
        format!("{} — {}", song.trim(), artist.trim())
    };
    let source = if source.trim().is_empty() {
        "Web"
    } else {
        source.trim()
    };
    let base_name = sanitize_component(&format!("{song_title} — {source}"));

    for number in 1.. {
        let name = if number == 1 {
            base_name.clone()
        } else {
            format!("{base_name} ({number})")
        };
        let candidate = root.join(name);
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
    unreachable!()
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

fn scan_library_path(root: &Path) -> Result<Vec<LibrarySong>, String> {
    fs::create_dir_all(root).map_err(|error| error.to_string())?;
    let mut songs = Vec::new();

    for entry in fs::read_dir(root).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let directory = entry.path();
        if !directory.is_dir() {
            continue;
        }

        let mut files = fs::read_dir(&directory)
            .map_err(|error| error.to_string())?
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
        if files.is_empty() {
            continue;
        }

        let modified_at = fs::metadata(&directory)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |duration| duration.as_secs());
        let title = directory
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Guitar Sheet")
            .to_string();
        let directory_path = directory.to_string_lossy().into_owned();
        songs.push(LibrarySong {
            id: directory_path.clone(),
            title,
            directory_path,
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
    fn scans_song_directories_and_supported_pages() {
        let temporary = tempfile::tempdir().unwrap();
        let folder = temporary.path().join("晴天 — 周杰伦");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("Sheet-1.png"), b"one").unwrap();
        fs::write(folder.join("Sheet-2.pdf"), b"two").unwrap();
        fs::write(folder.join("notes.txt"), b"ignore").unwrap();

        let songs = scan_library_path(temporary.path()).unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].files.len(), 2);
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
    fn creates_a_separate_source_named_folder_for_every_download() {
        let temporary = tempfile::tempdir().unwrap();
        let first = new_download_directory(temporary.path(), "二十二", "", "简谱之家").unwrap();
        let second = new_download_directory(temporary.path(), "二十二", "", "简谱之家").unwrap();
        let third = new_download_directory(temporary.path(), "二十二", "", "Chordie").unwrap();

        assert_eq!(first.file_name().unwrap(), "二十二 — 简谱之家");
        assert_eq!(second.file_name().unwrap(), "二十二 — 简谱之家 (2)");
        assert_eq!(third.file_name().unwrap(), "二十二 — Chordie");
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
}
