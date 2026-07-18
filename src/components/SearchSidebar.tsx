import type { Instrument } from "../types";

interface SearchSidebarProps {
  song: string;
  artist: string;
  instrument: Instrument;
  libraryRoot: string;
  searching: boolean;
  onSongChange: (value: string) => void;
  onArtistChange: (value: string) => void;
  onInstrumentChange: (value: Instrument) => void;
  onSearch: () => void;
  onShowLibrary: () => void;
  onChooseLibrary: () => void;
  onOpenLibrary: () => void;
}

export function SearchSidebar({
  song,
  artist,
  instrument,
  libraryRoot,
  searching,
  onSongChange,
  onArtistChange,
  onInstrumentChange,
  onSearch,
  onShowLibrary,
  onChooseLibrary,
  onOpenLibrary,
}: SearchSidebarProps) {
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    if (song.trim() && !searching) onSearch();
  };

  return (
    <aside className="sidebar">
      <div className="brand">
        <span className="brand-mark">♬</span>
        <div>
          <strong>Guitar Book</strong>
          <span>吉他书</span>
        </div>
      </div>

      <section>
        <h2>Find by song</h2>
        <form onSubmit={submit} className="search-form">
          <label>
            Song name
            <input
              value={song}
              onChange={(event) => onSongChange(event.target.value)}
              placeholder="Song name / 歌曲名"
              autoFocus
            />
          </label>
          <label>
            Artist <span className="optional">(optional)</span>
            <input
              value={artist}
              onChange={(event) => onArtistChange(event.target.value)}
              placeholder="Artist / 歌手"
            />
          </label>
          <fieldset className="instrument-picker">
            <legend>Sheet type</legend>
            <label>
              <input
                type="radio"
                name="instrument"
                checked={instrument === "guitar"}
                onChange={() => onInstrumentChange("guitar")}
              />
              Guitar
            </label>
            <label>
              <input
                type="radio"
                name="instrument"
                checked={instrument === "piano"}
                onChange={() => onInstrumentChange("piano")}
              />
              Piano
            </label>
          </fieldset>
          <button className="primary wide" disabled={!song.trim() || searching}>
            {searching ? <span className="spinner" /> : "⌕"}
            {searching ? "Searching…" : "Search Sheets"}
          </button>
        </form>
      </section>

      <section>
        <h2>My Library</h2>
        <p className="folder-path" title={libraryRoot}>
          {libraryRoot}
        </p>
        <div className="sidebar-actions">
          <button onClick={onShowLibrary}>▤ Show My Library</button>
          <button onClick={onChooseLibrary}>▣ Choose Library Folder…</button>
          <button onClick={onOpenLibrary}>□ Open Folder</button>
        </div>
      </section>

      <p className="legal-note">
        ◇ Results include Chinese and international websites. Respect each
        source’s copyright, purchase, and access terms.
      </p>
    </aside>
  );
}
