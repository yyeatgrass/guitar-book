import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { ImageResultsGallery } from "./SearchResults";
import type { ImageSearchHit } from "../types";

const googleHit: ImageSearchHit = {
  id: "google|https://cdn.example.com/a.png",
  title: "Hey Jude guitar",
  provider: "Google Images",
  thumbnailUrl: "https://cdn.example.com/a-thumb.jpg",
  imageUrl: "https://cdn.example.com/a.png",
  pageUrl: "https://sheets.example.com/hey-jude",
};

const baiduHit: ImageSearchHit = {
  id: "baidu|https://cdn.example.com/b.png",
  title: "晴天吉他谱",
  provider: "Baidu Images",
  thumbnailUrl: "https://cdn.example.com/b-thumb.jpg",
  imageUrl: "https://cdn.example.com/b.png",
  pageUrl: "https://music.example.com/qingtian",
};

describe("ImageResultsGallery", () => {
  it("renders top image previews with the same Download action as sheets", () => {
    const onOpen = vi.fn();
    const onDownload = vi.fn();
    render(
      <ImageResultsGallery
        google={[googleHit]}
        baidu={[baiduHit]}
        loading={false}
        downloadStates={{}}
        onOpenImage={onOpen}
        onDownloadImage={onDownload}
      />,
    );

    expect(screen.getByText("Google Images")).toBeInTheDocument();
    expect(screen.getByText("Baidu Images / 百度图片")).toBeInTheDocument();
    expect(screen.getByText("Hey Jude guitar")).toBeInTheDocument();
    expect(
      document.querySelector(`img[src="${googleHit.thumbnailUrl}"]`),
    ).toBeTruthy();

    fireEvent.click(screen.getAllByRole("button", { name: "Open" })[0]);
    fireEvent.click(screen.getAllByRole("button", { name: "Download" })[1]);
    expect(onOpen).toHaveBeenCalledWith(googleHit);
    expect(onDownload).toHaveBeenCalledWith(baiduHit);
  });

  it("shows Downloaded state after an image is saved to the library", () => {
    render(
      <ImageResultsGallery
        google={[googleHit]}
        baidu={[]}
        loading={false}
        downloadStates={{
          [googleHit.id]: {
            status: "finished",
            directoryPath: "/tmp/Guitar Book/Hey Jude — Google Images",
          },
        }}
        onOpenImage={vi.fn()}
        onDownloadImage={vi.fn()}
      />,
    );
    expect(
      screen.getByRole("button", { name: "✓ Downloaded" }),
    ).toBeDisabled();
  });

  it("shows a loading hint while image previews are fetching", () => {
    render(
      <ImageResultsGallery
        google={[]}
        baidu={[]}
        loading
        downloadStates={{}}
        onOpenImage={vi.fn()}
        onDownloadImage={vi.fn()}
      />,
    );
    expect(screen.getByText(/Loading previews/)).toBeInTheDocument();
  });
});
