export interface SearchResult {
  id: string;
  title: string;
  detail: string;
  sourceName: string;
  pageUrl: string;
  format?: string;
  downloadKind?: "direct" | "jianpujia-guitar" | "jianpujia-piano";
  downloadUrl?: string;
}

export interface SearchResponse {
  results: SearchResult[];
  warning?: string;
}

export interface AppSettings {
  libraryRoot: string;
}

export interface LibraryFile {
  name: string;
  path: string;
}

export interface LibrarySong {
  id: string;
  title: string;
  directoryPath: string;
  files: LibraryFile[];
  modifiedAt: number;
}

export interface DownloadOutcome {
  directoryPath: string;
  savedFiles: string[];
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
