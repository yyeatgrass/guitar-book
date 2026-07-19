export interface SearchResult {
  id: string;
  title: string;
  detail: string;
  sourceName: string;
  pageUrl: string;
  format?: string;
  downloadKind?: "direct" | "jianpujia-guitar" | "jianpujia-piano";
  downloadUrl?: string;
  /** Extra URLs to try when the primary download host fails (TLS/404/etc.). */
  alternateDownloadUrls?: string[];
}

export interface SearchResponse {
  results: SearchResult[];
  warning?: string;
}

export interface ImageSearchHit {
  id: string;
  title: string;
  provider: string;
  thumbnailUrl: string;
  imageUrl: string;
  pageUrl: string;
}

export interface ImageSearchResponse {
  google: ImageSearchHit[];
  baidu: ImageSearchHit[];
  warning?: string;
}

export interface AppSettings {
  libraryRoot: string;
}

export interface LibraryFile {
  name: string;
  path: string;
}

export interface LibrarySource {
  name: string;
  directoryPath: string;
  files: LibraryFile[];
}

export interface LibrarySong {
  id: string;
  title: string;
  /** Song folder for `Song/source/` layout; empty when only legacy flat folders exist. */
  directoryPath: string;
  sources: LibrarySource[];
  files: LibraryFile[];
  modifiedAt: number;
}

export interface DownloadOutcome {
  directoryPath: string;
  savedFiles: string[];
  /** True when this song+source was already in the library. */
  alreadyDownloaded?: boolean;
}

export interface DownloadProgress {
  resultId: string;
  completed: number;
  total: number;
}

export type Instrument = "guitar" | "piano";

export type DownloadState =
  | { status: "idle" }
  | { status: "downloading"; completed: number; total: number }
  | { status: "finished"; directoryPath: string }
  | { status: "failed"; message: string };
