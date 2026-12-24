import { expect, test } from "bun:test";
import { sortOwnFiles } from "./files";
import { folderProblem, forgetFolder, keepFolder, keptFolder, type FileHandle, type FolderHandle } from "./folder";
import { droppedFolder, folderFiles } from "./pick";

const file = (name: string, onRead = () => {}): FileHandle => ({
  kind: "file",
  name,
  getFile: async () => (onRead(), new File([name], name)),
});
const folder = (name: string, entries: (FileHandle | FolderHandle)[]): FolderHandle => ({
  kind: "directory",
  name,
  async *values() {
    yield* entries;
  },
  requestPermission: async () => "granted",
});

test("lists a folder's usable files at any depth, with the folder's name first, and opens no others", async () => {
  let opened = 0;
  const game = folder("Stunt", [
    file("PLAYONE.EXE", () => opened++),
    folder("RES", [file("PLANES.RES"), file("music1.xma"), file("MUSIC1.ESS", () => opened++)]),
    folder("SIFILMS", [folder("VAULT", [file("Fly.flm"), file("FLY.ALL")])]),
  ]);
  const files = await folderFiles(game);
  expect(files.map((f) => f.path)).toEqual(["Stunt/RES/PLANES.RES", "Stunt/RES/music1.xma", "Stunt/SIFILMS/VAULT/Fly.flm", "Stunt/SIFILMS/VAULT/FLY.ALL"]);
  expect(opened).toBe(0);
  expect(new TextDecoder().decode(await files[0].bytes())).toBe("PLANES.RES");
  const { films, res, sounds } = sortOwnFiles(files);
  expect([films.length, films[0].all?.path, res.length, sounds.length]).toEqual([1, "Stunt/SIFILMS/VAULT/FLY.ALL", 1, 1]);
});

test("a drop gives a handle only when it is one folder", async () => {
  const drop = (...handles: unknown[]) =>
    ({ items: handles.map((h) => ({ getAsFileSystemHandle: async () => h })) }) as unknown as DataTransfer;
  const game = folder("Stunt", []);
  expect(await droppedFolder(drop(game))).toBe(game);
  expect(await droppedFolder(drop(file("A.FLM")))).toBeNull();
  expect(await droppedFolder(drop(game, game))).toBeNull();
  expect(await droppedFolder(drop({ kind: "directory", name: "Stunt" }))).toBeNull(); // cannot be asked for again
  expect(await droppedFolder({ items: [{}] } as unknown as DataTransfer)).toBeNull();
});

test("blocked storage keeps nothing and does not throw", async () => {
  const blocked = () => {
    throw new DOMException("denied", "SecurityError");
  };
  const none = () => undefined as unknown as IDBFactory;
  for (const idb of [blocked, none]) {
    expect(await keptFolder(idb)).toBeNull();
    expect(await keepFolder(folder("Stunt", []), idb)).toBe(false);
    expect(await forgetFolder(idb)).toBe(false);
  }
});

test("says why a folder did not open", () => {
  expect(folderProblem("Stunt", new DOMException("", "NotFoundError"))).toContain("moved, renamed or deleted");
  expect(folderProblem("Stunt", new DOMException("", "NotAllowedError"))).toContain("did not let the page read Stunt");
  expect(folderProblem("Stunt", new Error("disk"))).toBe("Could not read Stunt: Error: disk");
});
