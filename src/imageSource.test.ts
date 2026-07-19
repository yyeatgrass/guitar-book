import { describe, expect, it } from "vitest";
import { imageDownloadCandidates, sourceLabelForImage } from "./imageSource";
import type { ImageSearchHit } from "./types";

const base: ImageSearchHit = {
  id: "x",
  title: "下次爱情来的时候吉他谱",
  provider: "Baidu Images",
  thumbnailUrl: "https://img0.baidu.com/it/u=1.jpg",
  imageUrl: "https://img0.baidu.com/it/u=1.jpg",
  pageUrl: "https://www.siyi007.com/sheet/123.html",
};

describe("sourceLabelForImage", () => {
  it("uses the source website hostname for library folders", () => {
    expect(sourceLabelForImage(base)).toBe("www.siyi007.com");
  });

  it("skips Baidu/Google CDN hosts and falls back to provider", () => {
    expect(
      sourceLabelForImage({
        ...base,
        pageUrl: "https://image.baidu.com/",
        imageUrl: "https://img2.baidu.com/it/u=2.jpg",
        thumbnailUrl: "https://img2.baidu.com/it/u=2.jpg",
      }),
    ).toBe("Baidu Images");
  });

  it("prefers a real page host over a Baidu thumbnail host", () => {
    expect(
      sourceLabelForImage({
        ...base,
        pageUrl: "https://music.example.org/tabs/qing-tian",
        imageUrl: "https://img1.baidu.com/it/u=3.jpg",
      }),
    ).toBe("music.example.org");
  });

  it("tries Baidu CDN preview before fragile original hosts", () => {
    const candidates = imageDownloadCandidates({
      ...base,
      thumbnailUrl: "https://img0.baidu.com/it/u=preview.jpg",
      imageUrl:
        "https://img.youngjita.com/keepgoing/1home_user/1/202112/sheet.png",
    });
    expect(candidates[0]).toContain("baidu.com");
    expect(candidates).toContain(
      "https://img.youngjita.com/keepgoing/1home_user/1/202112/sheet.png",
    );
  });
});
