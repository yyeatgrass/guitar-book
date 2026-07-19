import type { LibrarySong, LibrarySource } from "./types";

/** Song-level folder name: `Song` or `Song — Artist`. */
export function songFolderName(song: string, artist: string): string {
  return artist.trim()
    ? `${song.trim()} — ${artist.trim()}`
    : song.trim();
}

export function sourceFolderName(source: string): string {
  return source.trim() || "Web";
}

/** @deprecated Prefer songFolderName + source matching; kept for tests of old flat names. */
export function downloadFolderBaseName(
  song: string,
  artist: string,
  source: string,
): string {
  return `${songFolderName(song, artist)} — ${sourceFolderName(source)}`;
}

function sourceNameMatches(folderName: string, sourceName: string): boolean {
  const expected = sourceFolderName(sourceName);
  if (folderName === expected) return true;
  if (!folderName.startsWith(`${expected} (`)) return false;
  return / \(\d+\)$/.test(folderName);
}

export function librarySourceForDownload(
  songs: LibrarySong[],
  song: string,
  artist: string,
  sourceName: string,
): { song: LibrarySong; source: LibrarySource } | undefined {
  const title = songFolderName(song, artist);
  const entry = songs.find((item) => item.title === title);
  if (!entry) return undefined;
  const source = entry.sources.find((item) =>
    sourceNameMatches(item.name, sourceName),
  );
  if (!source) return undefined;
  return { song: entry, source };
}

/** True when this song+source already has sheet files in the library. */
export function librarySongForSource(
  songs: LibrarySong[],
  song: string,
  artist: string,
  sourceName: string,
): LibrarySong | undefined {
  return librarySourceForDownload(songs, song, artist, sourceName)?.song;
}
