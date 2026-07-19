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
  ImageSearchHit,
  Instrument,
  LibrarySong,
  LibrarySource,
  SearchResult,
} from "./types";
import {
  imageDownloadCandidates,
  openUrlForImage,
  sourceLabelForImage,
} from "./imageSource";
import { librarySourceForDownload } from "./libraryMatch";
import "./styles.css";

function imageHitToResult(hit: ImageSearchHit): SearchResult {
  const candidates = imageDownloadCandidates(hit);
  const downloadUrl = candidates[0] || hit.thumbnailUrl || hit.imageUrl;
  const alternateDownloadUrls = candidates.slice(1);
  const extension = downloadUrl
    .split("?")[0]
    ?.split(".")
    .pop()
    ?.toLowerCase();
  const format =
    extension && ["png", "jpg", "jpeg", "webp", "gif", "pdf"].includes(extension)
      ? extension === "pdf"
        ? "PDF"
        : "Image"
      : "Image";
  return {
    id: hit.id,
    title: hit.title,
    detail: `Image preview · ${hit.provider}`,
    sourceName: sourceLabelForImage(hit),
    pageUrl: hit.pageUrl || downloadUrl,
    format,
    downloadKind: "direct",
    downloadUrl,
    alternateDownloadUrls:
      alternateDownloadUrls.length > 0 ? alternateDownloadUrls : undefined,
  };
}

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
  const [imageGoogle, setImageGoogle] = useState<ImageSearchHit[]>([]);
  const [imageBaidu, setImageBaidu] = useState<ImageSearchHit[]>([]);
  const [imagesLoading, setImagesLoading] = useState(false);
  const [imagesWarning, setImagesWarning] = useState<string>();
  const [mode, setMode] = useState<"library" | "results">("library");
  const [searching, setSearching] = useState(false);
  const [libraryLoading, setLibraryLoading] = useState(true);
  const [error, setError] = useState<string>();
  const [downloadStates, setDownloadStates] = useState<
    Record<string, DownloadState>
  >({});

  const refreshLibrary = useCallback(
    async (root = libraryRoot, options?: { quiet?: boolean }) => {
      if (!root) return;
      if (!options?.quiet) setLibraryLoading(true);
      try {
        setSongs(await api.scanLibrary(root));
      } catch (reason) {
        setError(String(reason));
      } finally {
        if (!options?.quiet) setLibraryLoading(false);
      }
    },
    [libraryRoot],
  );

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

  useEffect(() => {
    if (!searchedSong || songs.length === 0) return;
    const markables: Array<{ id: string; sourceName: string }> = [
      ...results.map((result) => ({
        id: result.id,
        sourceName: result.sourceName,
      })),
      ...[...imageGoogle, ...imageBaidu].map((hit) => ({
        id: hit.id,
        sourceName: sourceLabelForImage(hit),
      })),
    ];
    if (markables.length === 0) return;

    setDownloadStates((current) => {
      let changed = false;
      const next = { ...current };
      for (const item of markables) {
        if (next[item.id]?.status === "finished") continue;
        if (next[item.id]?.status === "downloading") continue;
        const match = librarySourceForDownload(
          songs,
          searchedSong,
          searchedArtist,
          item.sourceName,
        );
        if (!match) continue;
        next[item.id] = {
          status: "finished",
          directoryPath: match.source.directoryPath,
        };
        changed = true;
      }
      return changed ? next : current;
    });
  }, [
    songs,
    results,
    imageGoogle,
    imageBaidu,
    searchedSong,
    searchedArtist,
  ]);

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
    setImagesLoading(true);
    setWarning(undefined);
    setImagesWarning(undefined);
    setResults([]);
    setImageGoogle([]);
    setImageBaidu([]);
    setDownloadStates({});
    setError(undefined);
    const sheetsPromise = api.search(
      currentSong,
      currentArtist,
      currentInstrument,
    );
    const googleImagesPromise = api
      .searchGoogleImages(currentSong, currentArtist, currentInstrument)
      .then((hits) => {
        setImageGoogle(hits);
      })
      .catch((reason) => {
        setImagesWarning((current) =>
          [current, `Google Images: ${String(reason)}`]
            .filter(Boolean)
            .join(" · "),
        );
      });
    const baiduImagesPromise = api
      .searchBaiduImages(currentSong, currentArtist, currentInstrument)
      .then((hits) => {
        setImageBaidu(hits);
      })
      .catch((reason) => {
        setImagesWarning((current) =>
          [current, `Baidu Images: ${String(reason)}`]
            .filter(Boolean)
            .join(" · "),
        );
      });
    try {
      const response = await sheetsPromise;
      setResults(response.results);
      setWarning(response.warning);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setSearching(false);
    }
    await Promise.allSettled([googleImagesPromise, baiduImagesPromise]);
    setImagesLoading(false);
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
      const paths = librarySong.directoryPath
        ? [librarySong.directoryPath]
        : librarySong.sources.map((source) => source.directoryPath);
      await api.deleteSong(libraryRoot, paths);
      await refreshLibrary();
    } catch (reason) {
      setError(String(reason));
    }
  };

  const deleteSource = async (
    librarySong: LibrarySong,
    source: LibrarySource,
  ) => {
    if (
      !window.confirm(
        `Delete “${source.name}” under “${librarySong.title}”?`,
      )
    ) {
      return;
    }
    // Keep the song row expanded: update in place, then quiet-refresh from disk.
    setSongs((current) =>
      current.flatMap((song) => {
        if (song.id !== librarySong.id) return [song];
        const sources = song.sources.filter(
          (entry) => entry.directoryPath !== source.directoryPath,
        );
        if (sources.length === 0) return [];
        return [
          {
            ...song,
            sources,
            files: sources.flatMap((entry) => entry.files),
          },
        ];
      }),
    );
    try {
      await api.deleteSong(libraryRoot, [source.directoryPath]);
      await refreshLibrary(libraryRoot, { quiet: true });
    } catch (reason) {
      setError(String(reason));
      await refreshLibrary(libraryRoot, { quiet: true });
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
            imageGoogle={imageGoogle}
            imageBaidu={imageBaidu}
            imagesLoading={imagesLoading}
            imagesWarning={imagesWarning}
            onViewSource={(result) => void openExternalUrl(result.pageUrl)}
            onDownload={download}
            onOpenImage={(hit) => void openExternalUrl(openUrlForImage(hit))}
            onDownloadImage={(hit) => void download(imageHitToResult(hit))}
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
            onDeleteSource={deleteSource}
          />
        )}
      </section>
    </main>
  );
}
