import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { LibraryView } from "./LibraryView";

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
      />,
    );

    fireEvent.click(
      screen.getByRole("button", { name: "← Search Results" }),
    );
    expect(returnToResults).toHaveBeenCalledOnce();
  });
});
