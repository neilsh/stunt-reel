// Gathering the visitor's own files (#2416) from a drop, which may hold folders, or from the
// folder and file pickers, as `OwnFile`s with their paths under what was given.
import { isUsable, type OwnFile } from "./files";
import type { FolderHandle } from "./folder";

const fromFile = (file: File, path: string): OwnFile => ({
  path,
  size: file.size,
  bytes: async () => new Uint8Array(await file.arrayBuffer()),
});

/** Files chosen with a file input: a folder's (`webkitdirectory`) carry their relative paths. */
export function chosenFiles(list: FileList): OwnFile[] {
  return [...list].map((file) => fromFile(file, file.webkitRelativePath || file.name));
}

/** The files of *folder*, at any depth, that `sortOwnFiles` can use, with the paths a file input gives. */
export async function folderFiles(folder: FolderHandle, path = folder.name): Promise<OwnFile[]> {
  const files: OwnFile[] = [];
  for await (const entry of folder.values()) {
    const at = `${path}/${entry.name}`;
    if (entry.kind === "directory") files.push(...(await folderFiles(entry, at)));
    else if (isUsable(at)) files.push(fromFile(await entry.getFile(), at));
  }
  return files;
}

/** The handle of a drop that is one folder, or null, also where the browser cannot ask to read it
 *  again on a later visit. Call it before any `await`: the drop's items do not outlive the event. */
export async function droppedFolder(data: DataTransfer): Promise<FolderHandle | null> {
  const [item, ...others] = data.items as unknown as { getAsFileSystemHandle?(): Promise<{ kind: string } | null> }[];
  if (others.length > 0) return null;
  const handle = await item?.getAsFileSystemHandle?.().catch(() => null);
  return handle?.kind === "directory" && "requestPermission" in handle ? (handle as FolderHandle) : null;
}

/** Every file of a drop, walking into any dropped folders. */
export async function droppedFiles(data: DataTransfer): Promise<OwnFile[]> {
  const entries = [...data.items]
    .map((item) => item.webkitGetAsEntry?.())
    .filter((entry): entry is FileSystemEntry => !!entry);
  // A browser without entries still gives the dropped files themselves.
  if (entries.length === 0) return chosenFiles(data.files);
  const files: OwnFile[] = [];
  for (const entry of entries) await walk(entry, files);
  return files;
}

async function walk(entry: FileSystemEntry, into: OwnFile[]): Promise<void> {
  const path = entry.fullPath.replace(/^\//, "");
  if (entry.isFile) {
    const file = await new Promise<File>((resolve, reject) => (entry as FileSystemFileEntry).file(resolve, reject));
    into.push(fromFile(file, path));
    return;
  }
  const reader = (entry as FileSystemDirectoryEntry).createReader();
  // readEntries hands a folder's entries over in batches, then an empty one.
  for (;;) {
    const batch = await new Promise<FileSystemEntry[]>((resolve, reject) => reader.readEntries(resolve, reject));
    if (batch.length === 0) return;
    for (const child of batch) await walk(child, into);
  }
}
