// Where the film library fetches from: our own site's base, or a release copy's remote base
// (the release zip sets data-remote-base; see python/stunt_reel/player_release.py).

/**
 * The library's base URL: *remoteBase* with a trailing slash when it is non-empty (a copy
 * fetches the kit, the catalogue and the films from there), else *pageBase*.
 */
export function libraryBase(remoteBase: string | undefined, pageBase: string): string {
  if (!remoteBase) return pageBase;
  return remoteBase.endsWith("/") ? remoteBase : `${remoteBase}/`;
}
