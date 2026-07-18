import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "./api";
import { LibraryView } from "./components/LibraryView";
import { SearchResults } from "./components/SearchResults";
import { SearchSidebar } from "./components/SearchSidebar";
import type {
  DownloadProgress,
  DownloadState,
  Instrument,
  LibrarySong,
  SearchResult,
} from "./types";
import "./styles.css";

export default function App() {
  const [song, setSong] = useState("");
  const [artist, setArtist] = useState("");
  const [instrument, setInstrument] = useState<Instrument>("guitar");
  const [searchedSong, setSearchedSong] = useState("");
  const [searchedArtist, setSearchedArtist] = useState("");
  const [searchedInstrument, setSearchedInstrument] =
    useState<Instrument>("guitar");
  const [libraryRoot, setLibraryRoot] = useState("");
  const [songs, setSongs] = useState<LibrarySong[]>([]);
  const [results, setResults] = useState<SearchResult[]>([]);
  const [warning, setWarning] = useState<string>();
  const [mode, setMode] = useState<"library" | "results">("library");
  const [searching, setSearching] = useState(false);
  const [libraryLoading, setLibraryLoading] = useState(true);
  const [error, setError] = useState<string>();
  const [downloadStates, setDownloadStates] = useState<
    Record<string, DownloadState>
  >({});

  const refreshLibrary = useCallback(async (root = libraryRoot) => {
    if (!root) return;
    setLibraryLoading(true);
    try {
      setSongs(await api.scanLibrary(root));
    } catch (reason) {
      setError(String(reason));
    } finally {
      setLibraryLoading(false);
    }
  }, [libraryRoot]);

  useEffect(() => {
    api
      .getSettings()
      .then((settings) => {
        setLibraryRoot(settings.libraryRoot);
        return refreshLibrary(settings.libraryRoot);
      })
      .catch((reason) => setError(String(reason)));
  }, [refreshLibrary]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    listen<DownloadProgress>("download-progress", ({ payload }) => {
      setDownloadStates((current) => ({
        ...current,
        [payload.resultId]: {
          status: "downloading",
          completed: payload.completed,
          total: payload.total,
        },
      }));
    }).then((dispose) => {
      unlisten = dispose;
    });
    return () => unlisten?.();
  }, []);

  const search = async () => {
    if (!song.trim()) return;
    const currentSong = song.trim();
    const currentArtist = artist.trim();
    const currentInstrument = instrument;
    setSearchedSong(currentSong);
    setSearchedArtist(currentArtist);
    setSearchedInstrument(currentInstrument);
    setMode("results");
    setSearching(true);
    setWarning(undefined);
    setResults([]);
    setError(undefined);
    try {
      const response = await api.search(
        currentSong,
        currentArtist,
        currentInstrument,
      );
      setResults(response.results);
      setWarning(response.warning);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setSearching(false);
    }
  };

  const chooseLibrary = async () => {
    const selected = await open({
      directory: true,
      multiple: false,
      defaultPath: libraryRoot || undefined,
      title: "Choose Guitar Book Library",
    });
    if (typeof selected !== "string") return;
    try {
      const settings = await api.setLibraryRoot(selected);
      setLibraryRoot(settings.libraryRoot);
      await refreshLibrary(settings.libraryRoot);
      setMode("library");
    } catch (reason) {
      setError(String(reason));
    }
  };

  const download = async (result: SearchResult) => {
    setDownloadStates((current) => ({
      ...current,
      [result.id]: { status: "downloading", completed: 0, total: 0 },
    }));
    try {
      const outcome = await api.download(
        result,
        searchedSong,
        searchedArtist,
        libraryRoot,
      );
      setDownloadStates((current) => ({
        ...current,
        [result.id]: {
          status: "finished",
          directoryPath: outcome.directoryPath,
        },
      }));
      await refreshLibrary();
    } catch (reason) {
      setDownloadStates((current) => ({
        ...current,
        [result.id]: { status: "failed", message: String(reason) },
      }));
    }
  };

  const deleteSong = async (librarySong: LibrarySong) => {
    if (!window.confirm(`Delete “${librarySong.title}” and all of its pages?`)) {
      return;
    }
    try {
      await api.deleteSong(libraryRoot, librarySong.directoryPath);
      await refreshLibrary();
    } catch (reason) {
      setError(String(reason));
    }
  };

  const openExternalUrl = async (url: string) => {
    try {
      await openUrl(url);
    } catch (reason) {
      setError(`Couldn’t open the source: ${String(reason)}`);
    }
  };

  const openLocalPath = async (path: string) => {
    if (!path) return;
    try {
      await api.openLibraryPath(libraryRoot, path);
    } catch (reason) {
      setError(`Couldn’t open the file or folder: ${String(reason)}`);
    }
  };

  const searchedTitle = searchedArtist
    ? `${searchedSong} — ${searchedArtist}`
    : searchedSong;
  const searchTitle = `${searchedTitle} · ${
    searchedInstrument === "guitar" ? "Guitar" : "Piano"
  }`;
  const externalSearchTerms = [
    searchedSong,
    searchedArtist,
    searchedInstrument === "guitar"
      ? "guitar chords tabs sheet music"
      : "piano sheet music score",
  ]
    .filter(Boolean)
    .join(" ");
  const openImageSearch = (provider: "google" | "baidu") => {
    const query = encodeURIComponent(externalSearchTerms);
    const url =
      provider === "google"
        ? `https://www.google.com/search?tbm=isch&q=${query}`
        : `https://image.baidu.com/search/index?tn=baiduimage&word=${query}`;
    void openExternalUrl(url);
  };

  return (
    <main className="app-shell">
      <SearchSidebar
        song={song}
        artist={artist}
        instrument={instrument}
        libraryRoot={libraryRoot}
        searching={searching}
        onSongChange={setSong}
        onArtistChange={setArtist}
        onInstrumentChange={setInstrument}
        onSearch={search}
        onShowLibrary={() => {
          setMode("library");
          void refreshLibrary();
        }}
        onChooseLibrary={chooseLibrary}
        onOpenLibrary={() => void openLocalPath(libraryRoot)}
      />
      <section className="content">
        {error && (
          <div className="global-error">
            <span>{error}</span>
            <button onClick={() => setError(undefined)}>Dismiss</button>
          </div>
        )}
        {mode === "results" ? (
          <SearchResults
            title={searchTitle}
            instrument={searchedInstrument}
            results={results}
            warning={warning}
            searching={searching}
            downloadStates={downloadStates}
            onViewSource={(result) => void openExternalUrl(result.pageUrl)}
            onDownload={download}
            onSearchGoogle={() => openImageSearch("google")}
            onSearchBaidu={() => openImageSearch("baidu")}
          />
        ) : (
          <LibraryView
            songs={songs}
            libraryRoot={libraryRoot}
            loading={libraryLoading}
            canReturnToResults={Boolean(searchedSong)}
            onReturnToResults={() => setMode("results")}
            onRefresh={() => void refreshLibrary()}
            onOpenPath={(path) => void openLocalPath(path)}
            onDeleteSong={deleteSong}
          />
        )}
      </section>
    </main>
  );
}
