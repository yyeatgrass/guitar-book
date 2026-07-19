import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  DownloadOutcome,
  ImageSearchHit,
  LibrarySong,
  Instrument,
  SearchResponse,
  SearchResult,
} from "./types";

export const api = {
  getSettings: () => invoke<AppSettings>("get_settings"),
  setLibraryRoot: (path: string) =>
    invoke<AppSettings>("set_library_root", { path }),
  scanLibrary: (root: string) =>
    invoke<LibrarySong[]>("scan_library", { root }),
  search: (song: string, artist: string, instrument: Instrument) =>
    invoke<SearchResponse>("search_sheets", { song, artist, instrument }),
  searchGoogleImages: (song: string, artist: string, instrument: Instrument) =>
    invoke<ImageSearchHit[]>("search_google_sheet_images", {
      song,
      artist,
      instrument,
    }),
  searchBaiduImages: (song: string, artist: string, instrument: Instrument) =>
    invoke<ImageSearchHit[]>("search_baidu_sheet_images", {
      song,
      artist,
      instrument,
    }),
  download: (
    result: SearchResult,
    song: string,
    artist: string,
    libraryRoot: string,
  ) =>
    invoke<DownloadOutcome>("download_sheet", {
      result,
      song,
      artist,
      libraryRoot,
    }),
  deleteSong: (root: string, directoryPaths: string[]) =>
    invoke<void>("delete_song_folder", { root, directoryPaths }),
  openLibraryPath: (root: string, path: string) =>
    invoke<void>("open_library_path", { root, path }),
};
