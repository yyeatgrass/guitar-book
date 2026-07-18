import type { DownloadState, Instrument, SearchResult } from "../types";

interface SearchResultRowProps {
  result: SearchResult;
  downloadState: DownloadState;
  onViewSource: (result: SearchResult) => void;
  onDownload: (result: SearchResult) => void;
}

export function SearchResultRow({
  result,
  downloadState,
  onViewSource,
  onDownload,
}: SearchResultRowProps) {
  const downloading = downloadState.status === "downloading";
  const finished = downloadState.status === "finished";

  return (
    <article className="result-row">
      <div className="result-icon">{result.format ? "♪" : "◎"}</div>
      <div className="result-copy">
        <h3>{result.title}</h3>
        <strong>{result.sourceName}</strong>
        <p>{result.detail}</p>
        {downloadState.status === "failed" && (
          <p className="error">{downloadState.message}</p>
        )}
      </div>
      <div className="result-actions">
        <button onClick={() => onViewSource(result)}>View Source</button>
        {result.downloadKind && (
          <button
            className="primary"
            onClick={() => onDownload(result)}
            disabled={downloading || finished}
            title={
              finished
                ? `Saved to ${downloadState.directoryPath}`
                : "Save into this song’s library folder"
            }
          >
            {downloading && <span className="spinner" />}
            {downloading
              ? `${downloadState.completed}/${downloadState.total || "…"}`
              : finished
                ? "✓ Downloaded"
                : "Download"}
          </button>
        )}
      </div>
    </article>
  );
}

interface SearchResultsProps {
  title: string;
  instrument: Instrument;
  results: SearchResult[];
  warning?: string;
  searching: boolean;
  downloadStates: Record<string, DownloadState>;
  onViewSource: (result: SearchResult) => void;
  onDownload: (result: SearchResult) => void;
  onSearchGoogle: () => void;
  onSearchBaidu: () => void;
}

function WebSearchActions({
  onSearchGoogle,
  onSearchBaidu,
}: Pick<SearchResultsProps, "onSearchGoogle" | "onSearchBaidu">) {
  return (
    <div className="web-search-actions">
      <span>Search more sheet images:</span>
      <button onClick={onSearchGoogle}>Google Images</button>
      <button onClick={onSearchBaidu}>Baidu Images / 百度图片</button>
    </div>
  );
}

export function SearchResults({
  title,
  instrument,
  results,
  warning,
  searching,
  downloadStates,
  onViewSource,
  onDownload,
  onSearchGoogle,
  onSearchBaidu,
}: SearchResultsProps) {
  const sheetLabel = instrument === "piano" ? "Piano" : "Guitar";

  if (searching) {
    return (
      <div className="empty-state">
        <span className="large-spinner" />
        <h2>Searching for {title}</h2>
        <p>Checking web sources on the Internet...</p>
      </div>
    );
  }

  if (!results.length) {
    return (
      <div className="empty-state">
        <span className="empty-icon">♫</span>
        <h2>No Matching {sheetLabel} Sheets</h2>
        <p>
          {warning ??
            "No actual result pages were found. Try another spelling or add the artist."}
        </p>
        <WebSearchActions
          onSearchGoogle={onSearchGoogle}
          onSearchBaidu={onSearchBaidu}
        />
      </div>
    );
  }

  return (
    <div className="results">
      <header className="content-header">
        <div>
          <span className="eyebrow">Search results</span>
          <h1>{title}</h1>
        </div>
        <span className="result-count">{results.length} matches</span>
      </header>
      {warning && <div className="warning">{warning}</div>}
      <div className="result-list">
        {results.map((result) => (
          <SearchResultRow
            key={result.id}
            result={result}
            downloadState={downloadStates[result.id] ?? { status: "idle" }}
            onViewSource={onViewSource}
            onDownload={onDownload}
          />
        ))}
      </div>
      <p className="results-footer">
        Only actual matching pages are shown. Sources with no matches do not
        appear.
      </p>
      <WebSearchActions
        onSearchGoogle={onSearchGoogle}
        onSearchBaidu={onSearchBaidu}
      />
    </div>
  );
}
