import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { SearchResultRow } from "./SearchResults";
import type { SearchResult } from "../types";

const result: SearchResult = {
  id: "source|https://example.com/sheet",
  title: "晴天吉他谱",
  detail: "中文吉他谱",
  sourceName: "简谱之家",
  pageUrl: "https://example.com/sheet",
  downloadKind: "jianpujia-guitar",
  downloadUrl: "https://example.com/sheet",
};

describe("SearchResultRow", () => {
  it("offers source and download actions for downloadable results", () => {
    const viewSource = vi.fn();
    const download = vi.fn();
    render(
      <SearchResultRow
        result={result}
        downloadState={{ status: "idle" }}
        onViewSource={viewSource}
        onDownload={download}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "View Source" }));
    fireEvent.click(screen.getByRole("button", { name: "Download" }));
    expect(viewSource).toHaveBeenCalledWith(result);
    expect(download).toHaveBeenCalledWith(result);
  });

  it("does not show a fake download for unsupported web pages", () => {
    render(
      <SearchResultRow
        result={{ ...result, downloadKind: undefined, downloadUrl: undefined }}
        downloadState={{ status: "idle" }}
        onViewSource={vi.fn()}
        onDownload={vi.fn()}
      />,
    );
    expect(screen.queryByRole("button", { name: "Download" })).toBeNull();
  });
});
