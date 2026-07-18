import { useMemo, useState } from "react";
import type { LibrarySong } from "../types";

interface LibraryViewProps {
  songs: LibrarySong[];
  libraryRoot: string;
  loading: boolean;
  canReturnToResults: boolean;
  onReturnToResults: () => void;
  onRefresh: () => void;
  onOpenPath: (path: string) => void;
  onDeleteSong: (song: LibrarySong) => void;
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
}: LibraryViewProps) {
  const [query, setQuery] = useState("");
  const [expanded, setExpanded] = useState<Set<string>>(new Set());
  const filtered = useMemo(() => {
    const search = query.trim().toLocaleLowerCase();
    if (!search) return songs;
    return songs.filter(
      (song) =>
        song.title.toLocaleLowerCase().includes(search) ||
        song.files.some((file) =>
          file.name.toLocaleLowerCase().includes(search),
        ),
    );
  }, [query, songs]);

  const toggle = (id: string) => {
    setExpanded((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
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
          <p>Downloaded songs will appear here in their own folders.</p>
        </div>
      ) : !filtered.length ? (
        <div className="empty-state">
          <h2>No library matches</h2>
          <p>Try a different search.</p>
        </div>
      ) : (
        <div className="song-list">
          {filtered.map((song) => {
            const isOpen = expanded.has(song.id);
            return (
              <article className="song-folder" key={song.id}>
                <div className="song-header">
                  <button
                    className="disclosure"
                    aria-label={isOpen ? "Collapse folder" : "Expand folder"}
                    onClick={() => toggle(song.id)}
                  >
                    {isOpen ? "⌄" : "›"}
                  </button>
                  <span className="folder-icon">▰</span>
                  <button className="song-title" onClick={() => toggle(song.id)}>
                    <strong>{song.title}</strong>
                    <span>
                      {song.files.length}{" "}
                      {song.files.length === 1 ? "page" : "pages"} ·{" "}
                      {new Date(song.modifiedAt * 1000).toLocaleString()}
                    </span>
                  </button>
                  <button onClick={() => onOpenPath(song.directoryPath)}>
                    Open Folder
                  </button>
                  <button
                    className="danger-quiet"
                    onClick={() => onDeleteSong(song)}
                    title="Delete song folder"
                  >
                    Delete
                  </button>
                </div>
                {isOpen && (
                  <div className="file-list">
                    {song.files.map((file) => (
                      <div className="file-row" key={file.path}>
                        <span>▤</span>
                        <span>{file.name}</span>
                        <button onClick={() => onOpenPath(file.path)}>Open</button>
                      </div>
                    ))}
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
