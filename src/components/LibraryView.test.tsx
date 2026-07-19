import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { LibraryView } from "./LibraryView";
import type { LibrarySong } from "../types";

const sampleSong: LibrarySong = {
  id: "/lib/突然的自我",
  title: "突然的自我",
  directoryPath: "/lib/突然的自我",
  sources: [
    {
      name: "Baidu Images",
      directoryPath: "/lib/突然的自我/Baidu Images",
      files: [
        {
          name: "Sheet.webp",
          path: "/lib/突然的自我/Baidu Images/Sheet.webp",
        },
      ],
    },
    {
      name: "www.jianpu.cn",
      directoryPath: "/lib/突然的自我/www.jianpu.cn",
      files: [
        {
          name: "Sheet.png",
          path: "/lib/突然的自我/www.jianpu.cn/Sheet.png",
        },
      ],
    },
  ],
  files: [
    {
      name: "Sheet.webp",
      path: "/lib/突然的自我/Baidu Images/Sheet.webp",
    },
    {
      name: "Sheet.png",
      path: "/lib/突然的自我/www.jianpu.cn/Sheet.png",
    },
  ],
  modifiedAt: 1,
};

describe("LibraryView", () => {
  it("returns to retained search results without starting another search", () => {
    const returnToResults = vi.fn();
    render(
      <LibraryView
        songs={[]}
        libraryRoot="/tmp/Guitar Book"
        loading={false}
        canReturnToResults
        onReturnToResults={returnToResults}
        onRefresh={vi.fn()}
        onOpenPath={vi.fn()}
        onDeleteSong={vi.fn()}
        onDeleteSource={vi.fn()}
      />,
    );

    fireEvent.click(
      screen.getByRole("button", { name: "← Search Results" }),
    );
    expect(returnToResults).toHaveBeenCalledOnce();
  });

  it("keeps source folders collapsed until expanded, and can delete a source", () => {
    const onDeleteSource = vi.fn();
    render(
      <LibraryView
        songs={[sampleSong]}
        libraryRoot="/tmp/Guitar Book"
        loading={false}
        canReturnToResults={false}
        onReturnToResults={vi.fn()}
        onRefresh={vi.fn()}
        onOpenPath={vi.fn()}
        onDeleteSong={vi.fn()}
        onDeleteSource={onDeleteSource}
      />,
    );

    expect(screen.queryByText("Sheet.webp")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Expand song folder" }));
    expect(screen.getByText("Baidu Images")).toBeInTheDocument();
    expect(screen.queryByText("Sheet.webp")).not.toBeInTheDocument();

    fireEvent.click(
      screen.getAllByRole("button", { name: "Expand source folder" })[0],
    );
    expect(screen.getByText("Sheet.webp")).toBeInTheDocument();

    fireEvent.click(screen.getAllByRole("button", { name: "Delete" })[1]);
    expect(onDeleteSource).toHaveBeenCalledWith(
      sampleSong,
      sampleSong.sources[0],
    );
  });
});
