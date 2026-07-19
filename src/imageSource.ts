import type { ImageSearchHit } from "./types";

export function isHotlinkProtected(url: string): boolean {
  const lower = url.toLowerCase();
  return [
    "douyinpic.com",
    "douyinvod.com",
    "byteimg.com",
    "tiktokcdn",
    "ibyteimg.com",
    "xhscdn.com",
  ].some((marker) => lower.includes(marker));
}

function isSearchCdnUrl(url: string): boolean {
  try {
    return isAggregatorOrCdnHost(new URL(url).hostname);
  } catch {
    return false;
  }
}

/**
 * Prefer Baidu/Google CDN previews first — many original hosts fail TLS/404 —
 * then fall back to the original image URL.
 */
export function imageDownloadCandidates(hit: ImageSearchHit): string[] {
  const ordered: string[] = [];
  const push = (url?: string) => {
    if (url && !ordered.includes(url)) ordered.push(url);
  };

  // Reliable preview CDNs first when available.
  if (hit.thumbnailUrl && isSearchCdnUrl(hit.thumbnailUrl)) {
    push(hit.thumbnailUrl);
  }
  if (hit.imageUrl && isSearchCdnUrl(hit.imageUrl)) {
    push(hit.imageUrl);
  }
  if (hit.imageUrl && !isHotlinkProtected(hit.imageUrl)) {
    push(hit.imageUrl);
  }
  push(hit.thumbnailUrl);
  push(hit.imageUrl);
  return ordered;
}

export function pickImageDownloadUrl(hit: ImageSearchHit): string {
  return imageDownloadCandidates(hit)[0] || hit.thumbnailUrl || hit.imageUrl;
}

export function isUselessOpenUrl(url: string): boolean {
  try {
    const parsed = new URL(url);
    const host = parsed.hostname.replace(/^www\./, "");
    const path = parsed.pathname.replace(/\/+$/, "") || "/";
    if (
      (host === "image.baidu.com" || host === "baidu.com") &&
      (path === "/" || path === "")
    ) {
      return true;
    }
    if (
      (host === "google.com" || host === "images.google.com") &&
      (path === "/" || path === "/imghp")
    ) {
      return true;
    }
  } catch {
    return !url;
  }
  return false;
}

/** Open the source page when available; otherwise open the image itself. */
export function openUrlForImage(hit: ImageSearchHit): string {
  if (hit.pageUrl && !isUselessOpenUrl(hit.pageUrl)) {
    return hit.pageUrl;
  }
  return hit.imageUrl || hit.thumbnailUrl || hit.pageUrl;
}

/** Hosts that are search/CDN pipes, not the real sheet website. */
export function isAggregatorOrCdnHost(hostname: string): boolean {
  const host = hostname.toLowerCase();
  const bare = host.replace(/^www\./, "");
  return (
    bare === "baidu.com" ||
    bare === "image.baidu.com" ||
    bare.endsWith(".baidu.com") ||
    bare.endsWith(".bdstatic.com") ||
    bare === "google.com" ||
    bare === "images.google.com" ||
    bare.endsWith(".google.com") ||
    bare.endsWith(".gstatic.com") ||
    bare.endsWith(".ggpht.com") ||
    bare.endsWith(".googleusercontent.com") ||
    isHotlinkProtected(`https://${host}/`)
  );
}

/** Folder suffix: real source domain (e.g. www.siyi007.com), not "Baidu Images". */
export function sourceLabelForImage(hit: ImageSearchHit): string {
  for (const url of [hit.pageUrl, hit.imageUrl, hit.thumbnailUrl]) {
    if (!url || isUselessOpenUrl(url)) continue;
    try {
      const hostname = new URL(url).hostname;
      if (hostname && !isAggregatorOrCdnHost(hostname)) {
        return hostname;
      }
    } catch {
      // ignore invalid URLs
    }
  }
  return hit.provider;
}
