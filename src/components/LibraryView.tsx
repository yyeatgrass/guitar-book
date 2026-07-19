import { useMemo, useState } from "react";
import type { LibrarySong, LibrarySource } from "../types";

interface LibraryViewProps {
  songs: LibrarySong[];
  libraryRoot: string;
  loading: boolean;
  canReturnToResults: boolean;
  onReturnToResults: () => void;
  onRefresh: () => void;
  onOpenPath: (path: string) => void;
  onDeleteSong: (song: LibrarySong) => void;
  onDeleteSource: (song: LibrarySong, source: LibrarySource) => void;
}

export function LibraryView({
  songs,
  libraryRoot,
  loading,
  canReturnToResults,
  onReturnToResults,
  onRefresh,
  onOpenPath,
  onDeleteSong,
  onDeleteSource,
}: LibraryViewProps) {
  const [query, setQuery] = useState("");
  const [expandedSongs, setExpandedSongs] = useState<Set<string>>(new Set());
  const [expandedSources, setExpandedSources] = useState<Set<string>>(
    new Set(),
  );
  const filtered = useMemo(() => {
    const search = query.trim().toLocaleLowerCase();
    if (!search) return songs;
    return songs.filter(
      (song) =>
        song.title.toLocaleLowerCase().includes(search) ||
        song.sources.some((source) =>
          source.name.toLocaleLowerCase().includes(search),
        ) ||
        song.files.some((file) =>
          file.name.toLocaleLowerCase().includes(search),
        ),
    );
  }, [query, songs]);

  const songExpandKey = (song: LibrarySong) =>
    song.directoryPath || `title:${song.title}`;

  const toggleSong = (key: string) => {
    setExpandedSongs((current) => {
      const next = new Set(current);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const toggleSource = (directoryPath: string) => {
    setExpandedSources((current) => {
      const next = new Set(current);
      if (next.has(directoryPath)) next.delete(directoryPath);
      else next.add(directoryPath);
      return next;
    });
  };

  return (
    <div className="library">
      <header className="content-header">
        <div>
          <span className="eyebrow">Local collection</span>
          <h1>My Library</h1>
          <p className="root-caption">{libraryRoot}</p>
        </div>
        <div className="header-actions">
          {canReturnToResults && (
            <button onClick={onReturnToResults}>← Search Results</button>
          )}
          <button onClick={onRefresh} disabled={loading}>
            ↻ Refresh
          </button>
          <button onClick={() => onOpenPath(libraryRoot)}>Open Folder</button>
        </div>
      </header>

      <input
        className="library-search"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        placeholder="Search your library"
      />

      {loading ? (
        <div className="empty-state">
          <span className="large-spinner" />
          <p>Scanning library…</p>
        </div>
      ) : !songs.length ? (
        <div className="empty-state">
          <span className="empty-icon">□</span>
          <h2>Your Library Is Empty</h2>
          <p>Downloaded songs will appear here with a folder per source.</p>
        </div>
      ) : !filtered.length ? (
        <div className="empty-state">
          <h2>No library matches</h2>
          <p>Try a different search.</p>
        </div>
      ) : (
        <div className="song-list">
          {filtered.map((song) => {
            const expandKey = songExpandKey(song);
            const songOpen = expandedSongs.has(expandKey);
            const openPath =
              song.directoryPath || song.sources[0]?.directoryPath;
            const sourceCount = song.sources.length;
            return (
              <article className="song-folder" key={expandKey}>
                <div className="song-header">
                  <button
                    className="disclosure"
                    aria-label={
                      songOpen ? "Collapse song folder" : "Expand song folder"
                    }
                    onClick={() => toggleSong(expandKey)}
                  >
                    {songOpen ? "⌄" : "›"}
                  </button>
                  <span className="folder-icon">▰</span>
                  <button
                    className="song-title"
                    onClick={() => toggleSong(expandKey)}
                  >
                    <strong>{song.title}</strong>
                    <span>
                      {sourceCount}{" "}
                      {sourceCount === 1 ? "source" : "sources"} ·{" "}
                      {song.files.length}{" "}
                      {song.files.length === 1 ? "page" : "pages"} ·{" "}
                      {new Date(song.modifiedAt * 1000).toLocaleString()}
                    </span>
                  </button>
                  {openPath && (
                    <button onClick={() => onOpenPath(openPath)}>
                      Open Folder
                    </button>
                  )}
                  <button
                    className="danger-quiet"
                    onClick={() => onDeleteSong(song)}
                    title="Delete song folder"
                  >
                    Delete
                  </button>
                </div>
                {songOpen && (
                  <div className="file-list">
                    {song.sources.map((source) => {
                      const sourceOpen = expandedSources.has(
                        source.directoryPath,
                      );
                      return (
                        <div
                          className="source-block"
                          key={source.directoryPath}
                        >
                          <div className="source-header">
                            <button
                              className="disclosure source-disclosure"
                              aria-label={
                                sourceOpen
                                  ? "Collapse source folder"
                                  : "Expand source folder"
                              }
                              onClick={() =>
                                toggleSource(source.directoryPath)
                              }
                            >
                              {sourceOpen ? "⌄" : "›"}
                            </button>
                            <button
                              className="source-title"
                              onClick={() =>
                                toggleSource(source.directoryPath)
                              }
                            >
                              <strong>{source.name}</strong>
                              <span>
                                {source.files.length}{" "}
                                {source.files.length === 1 ? "page" : "pages"}
                              </span>
                            </button>
                            <button
                              onClick={() =>
                                onOpenPath(source.directoryPath)
                              }
                            >
                              Open
                            </button>
                            <button
                              className="danger-quiet"
                              onClick={() => onDeleteSource(song, source)}
                              title="Delete this source folder"
                            >
                              Delete
                            </button>
                          </div>
                          {sourceOpen &&
                            source.files.map((file) => (
                              <div className="file-row" key={file.path}>
                                <span>▤</span>
                                <span>{file.name}</span>
                                <button onClick={() => onOpenPath(file.path)}>
                                  Open
                                </button>
                              </div>
                            ))}
                        </div>
                      );
                    })}
                  </div>
                )}
              </article>
            );
          })}
        </div>
      )}
    </div>
  );
}
