import type {
  DownloadState,
  ImageSearchHit,
  Instrument,
  SearchResult,
} from "../types";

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

interface ImageGalleryProps {
  google: ImageSearchHit[];
  baidu: ImageSearchHit[];
  loading: boolean;
  warning?: string;
  downloadStates: Record<string, DownloadState>;
  onOpenImage: (hit: ImageSearchHit) => void;
  onDownloadImage: (hit: ImageSearchHit) => void;
}

function ImageProviderSection({
  label,
  hits,
  downloadStates,
  onOpenImage,
  onDownloadImage,
}: {
  label: string;
  hits: ImageSearchHit[];
  downloadStates: Record<string, DownloadState>;
  onOpenImage: (hit: ImageSearchHit) => void;
  onDownloadImage: (hit: ImageSearchHit) => void;
}) {
  if (!hits.length) return null;
  return (
    <section className="image-provider">
      <div className="image-provider-label">
        <span>{label}</span>
        <strong>{hits.length}</strong>
      </div>
      <ul className="image-grid">
        {hits.map((hit) => {
          const state = downloadStates[hit.id] ?? { status: "idle" };
          const downloading = state.status === "downloading";
          const finished = state.status === "finished";
          return (
            <li key={hit.id} className="image-card">
              <button
                type="button"
                className="image-thumb"
                onClick={() => onOpenImage(hit)}
                title={hit.title}
              >
                <img
                  src={hit.thumbnailUrl}
                  alt=""
                  loading="lazy"
                  referrerPolicy="no-referrer"
                />
              </button>
              <p className="image-title" title={hit.title}>
                {hit.title}
              </p>
              <div className="image-actions">
                <button type="button" onClick={() => onOpenImage(hit)}>
                  Open
                </button>
                <button
                  type="button"
                  className="primary"
                  onClick={() => onDownloadImage(hit)}
                  disabled={downloading || finished}
                  title={
                    finished
                      ? `Saved to ${state.directoryPath}`
                      : "Save into this song’s library folder"
                  }
                >
                  {downloading && <span className="spinner" />}
                  {downloading
                    ? `${state.completed}/${state.total || "…"}`
                    : finished
                      ? "✓ Downloaded"
                      : "Download"}
                </button>
              </div>
              {state.status === "failed" && (
                <p className="image-error">{state.message}</p>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}

export function ImageResultsGallery({
  google,
  baidu,
  loading,
  warning,
  downloadStates,
  onOpenImage,
  onDownloadImage,
}: ImageGalleryProps) {
  const hasHits = google.length > 0 || baidu.length > 0;

  return (
    <section className="image-results">
      <header className="image-results-header">
        <div>
          <span className="eyebrow">Sheet images</span>
          <h2>Top image matches</h2>
        </div>
        {loading && (
          <span className="image-loading">
            <span className="spinner" /> Loading previews…
          </span>
        )}
      </header>
      {warning && !hasHits && !loading && (
        <p className="image-empty">{warning}</p>
      )}
      {!loading && !hasHits && !warning && (
        <p className="image-empty">
          No inline image previews were available. Use the buttons below to
          search Google or Baidu Images in your browser.
        </p>
      )}
      <ImageProviderSection
        label="Google Images"
        hits={google}
        downloadStates={downloadStates}
        onOpenImage={onOpenImage}
        onDownloadImage={onDownloadImage}
      />
      <ImageProviderSection
        label="Baidu Images / 百度图片"
        hits={baidu}
        downloadStates={downloadStates}
        onOpenImage={onOpenImage}
        onDownloadImage={onDownloadImage}
      />
    </section>
  );
}

interface SearchResultsProps {
  title: string;
  instrument: Instrument;
  results: SearchResult[];
  warning?: string;
  searching: boolean;
  downloadStates: Record<string, DownloadState>;
  imageGoogle: ImageSearchHit[];
  imageBaidu: ImageSearchHit[];
  imagesLoading: boolean;
  imagesWarning?: string;
  onViewSource: (result: SearchResult) => void;
  onDownload: (result: SearchResult) => void;
  onOpenImage: (hit: ImageSearchHit) => void;
  onDownloadImage: (hit: ImageSearchHit) => void;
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
  imageGoogle,
  imageBaidu,
  imagesLoading,
  imagesWarning,
  onViewSource,
  onDownload,
  onOpenImage,
  onDownloadImage,
  onSearchGoogle,
  onSearchBaidu,
}: SearchResultsProps) {
  const sheetLabel = instrument === "piano" ? "Piano" : "Guitar";
  const imageGallery = (
    <ImageResultsGallery
      google={imageGoogle}
      baidu={imageBaidu}
      loading={imagesLoading}
      warning={imagesWarning}
      downloadStates={downloadStates}
      onOpenImage={onOpenImage}
      onDownloadImage={onDownloadImage}
    />
  );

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
      <div className="results empty-with-images">
        <div className="empty-state compact">
          <span className="empty-icon">♫</span>
          <h2>No Matching {sheetLabel} Sheets</h2>
          <p>
            {warning ??
              "No actual result pages were found. Try another spelling or add the artist."}
          </p>
        </div>
        {imageGallery}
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
      {imageGallery}
      <WebSearchActions
        onSearchGoogle={onSearchGoogle}
        onSearchBaidu={onSearchBaidu}
      />
    </div>
  );
}
