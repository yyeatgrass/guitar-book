import { describe, expect, it } from "vitest";
import {
  downloadFolderBaseName,
  librarySongForSource,
  librarySourceForDownload,
  songFolderName,
} from "./libraryMatch";
import type { LibrarySong } from "./types";

const hierarchical = (): LibrarySong => ({
  id: "/lib/晴天 — 周杰伦",
  title: "晴天 — 周杰伦",
  directoryPath: "/lib/晴天 — 周杰伦",
  sources: [
    {
      name: "www.jianpu.cn",
      directoryPath: "/lib/晴天 — 周杰伦/www.jianpu.cn",
      files: [
        {
          name: "Sheet.png",
          path: "/lib/晴天 — 周杰伦/www.jianpu.cn/Sheet.png",
        },
      ],
    },
  ],
  files: [
    {
      name: "Sheet.png",
      path: "/lib/晴天 — 周杰伦/www.jianpu.cn/Sheet.png",
    },
  ],
  modifiedAt: 1,
});

const legacyGrouped = (): LibrarySong => ({
  id: "song:下一次爱情来的时候|…",
  title: "下一次爱情来的时候",
  directoryPath: "",
  sources: [
    {
      name: "www.jianpu.cn",
      directoryPath: "/lib/下一次爱情来的时候 — www.jianpu.cn (6)",
      files: [
        {
          name: "Sheet.png",
          path: "/lib/下一次爱情来的时候 — www.jianpu.cn (6)/Sheet.png",
        },
      ],
    },
  ],
  files: [
    {
      name: "Sheet.png",
      path: "/lib/下一次爱情来的时候 — www.jianpu.cn (6)/Sheet.png",
    },
  ],
  modifiedAt: 1,
});

describe("librarySourceForDownload", () => {
  it("matches hierarchical song + source folders", () => {
    const match = librarySourceForDownload(
      [hierarchical()],
      "晴天",
      "周杰伦",
      "www.jianpu.cn",
    );
    expect(match?.source.directoryPath).toBe(
      "/lib/晴天 — 周杰伦/www.jianpu.cn",
    );
  });

  it("matches legacy flat folders grouped under the song title", () => {
    const match = librarySongForSource(
      [legacyGrouped()],
      "下一次爱情来的时候",
      "",
      "www.jianpu.cn",
    );
    expect(match?.title).toBe("下一次爱情来的时候");
  });

  it("does not match a different source site", () => {
    expect(
      librarySongForSource(
        [hierarchical()],
        "晴天",
        "周杰伦",
        "www.siyi007.com",
      ),
    ).toBeUndefined();
  });
});

describe("naming helpers", () => {
  it("builds song and flat legacy names", () => {
    expect(songFolderName("二十二", "")).toBe("二十二");
    expect(downloadFolderBaseName("二十二", "", "简谱之家")).toBe(
      "二十二 — 简谱之家",
    );
  });
});
