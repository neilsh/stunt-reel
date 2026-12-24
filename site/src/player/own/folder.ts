// The game folder the page offers to reopen on the next visit: only the browser's handle to it
// is kept, in IndexedDB, never a file's contents. No DOM, so `bun test` covers it.

/** The parts of a `FileSystemDirectoryHandle` used here; TypeScript's DOM library lacks some. */
export interface FolderHandle {
  readonly kind: "directory";
  readonly name: string;
  values(): AsyncIterable<FolderHandle | FileHandle>;
  requestPermission(options: { mode: "read" }): Promise<PermissionState>;
}

export interface FileHandle {
  readonly kind: "file";
  readonly name: string;
  getFile(): Promise<File>;
}

const STORE = "folders";
const KEY = "game";

/** Runs one request on the store. `idb` is called, not passed, since naming blocked storage can throw. */
function ask<T>(idb: () => IDBFactory, mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    const opening = idb().open("stunt-reel-player", 1);
    opening.onupgradeneeded = () => opening.result.createObjectStore(STORE);
    opening.onerror = () => reject(opening.error);
    opening.onsuccess = () => {
      const db = opening.result;
      try {
        const asked = run(db.transaction(STORE, mode).objectStore(STORE));
        asked.transaction!.oncomplete = () => resolve(asked.result);
        asked.transaction!.onabort = () => reject(asked.transaction!.error);
      } catch (error) {
        reject(error);
      } finally {
        db.close(); // takes effect once the transaction is done
      }
    };
  });
}

/** The folder kept on an earlier visit, or null: none, or storage is blocked. */
export async function keptFolder(idb = () => indexedDB): Promise<FolderHandle | null> {
  try {
    return (await ask(idb, "readonly", (store) => store.get(KEY))) ?? null;
  } catch {
    return null;
  }
}

/** Keeps *folder* in place of any other; false when the browser will not store it. */
export async function keepFolder(folder: FolderHandle, idb = () => indexedDB): Promise<boolean> {
  try {
    await ask(idb, "readwrite", (store) => store.put(folder, KEY));
    return true;
  } catch {
    return false;
  }
}

/** Forgets the kept folder; false when it could not. */
export async function forgetFolder(idb = () => indexedDB): Promise<boolean> {
  try {
    await ask(idb, "readwrite", (store) => store.delete(KEY));
    return true;
  } catch {
    return false;
  }
}

/** Why a folder did not open, for the status line. */
export function folderProblem(name: string, error: unknown): string {
  const kind = (error as { name?: string } | null)?.name;
  if (kind === "NotFoundError") {
    return `${name} is not where it was: it was moved, renamed or deleted, or its drive is not connected. Choose it again with Your files.`;
  }
  if (kind === "NotAllowedError") {
    return `The browser did not let the page read ${name}. Try again, or choose it with Your files.`;
  }
  return `Could not read ${name}: ${error}`;
}
