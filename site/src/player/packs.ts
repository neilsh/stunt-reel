// The saved shape-pack order: which packs the visitor keeps, in the order the page fits them,
// and which they dropped. Pure: the page owns the storage, so `bun test` covers it.

/** The order the page fits with: the kept packs first-wins, and the packs the visitor dropped. */
export interface PackSetting { order: string[]; dropped: string[]; }

/** Pack names a later build renamed, mapped one way before a saved setting is filtered. */
const RENAMED_PACKS: ReadonlyMap<string, string> = new Map([["parts", "stunt-gen"]]);

/** The storage value for `setting`: JSON `{"order": [...], "dropped": [...]}`. */
export function serializePacks(setting: PackSetting): string {
  return JSON.stringify({ order: setting.order, dropped: setting.dropped });
}

/** `known` = the pack names the build offers, in the build's default order (`defaults`, a subset-ordered list of known names that the default fit uses). `stored` = raw localStorage text or null.
 * Rules:
 *  - null, unparseable JSON, or a wrong shape (order/dropped not string arrays) -> the default setting: order = defaults filtered to names in `known`, dropped = [].
 *  - names renamed by a later build (`parts` -> `stunt-gen`) map before filtering, so a saved position and dropped state survive;
 *  - names not in `known` are removed from order and dropped (the build no longer has them); duplicates keep the first.
 *  - a name in `known` that is in neither order nor dropped (new in a later build): if it is in `defaults`, insert it into order right after its nearest predecessor in `defaults` that is present in order (at the front if none is); if it is not in `defaults`, put it in dropped.
 * Never mutates its arguments. */
export function readPacks(stored: string | null, known: readonly string[], defaults: readonly string[]): PackSetting {
  const knownNames = new Set(known);
  const fallback = (): PackSetting => ({ order: defaults.filter((name) => knownNames.has(name)), dropped: [] });
  if (stored === null) return fallback();

  let parsed: unknown;
  try {
    parsed = JSON.parse(stored);
  } catch {
    return fallback();
  }
  if (!isStoredSetting(parsed)) return fallback();

  const renamed = (names: readonly string[]): string[] =>
    names.map((name) => RENAMED_PACKS.get(name) ?? name);

  const seen = new Set<string>();
  const order = knownOnce(renamed(parsed.order), knownNames, seen);
  const dropped = knownOnce(renamed(parsed.dropped), knownNames, seen);

  for (let index = 0; index < defaults.length; index++) {
    const name = defaults[index];
    if (!knownNames.has(name) || seen.has(name)) continue;
    let at = 0;
    for (let earlier = index - 1; earlier >= 0; earlier--) {
      const place = order.indexOf(defaults[earlier]);
      if (place >= 0) {
        at = place + 1;
        break;
      }
    }
    order.splice(at, 0, name);
    seen.add(name);
  }

  for (const name of known) {
    if (seen.has(name)) continue;
    dropped.push(name);
    seen.add(name);
  }
  return { order, dropped };
}

/** True when `setting.order` equals `defaults` (filtered to known) and nothing is dropped except names not in defaults. Signature: isDefaultPacks(setting, known, defaults). Used to skip the order zips. */
export function isDefaultPacks(setting: PackSetting, known: readonly string[], defaults: readonly string[]): boolean {
  const knownNames = new Set(known);
  const expected = defaults.filter((name) => knownNames.has(name));
  if (setting.order.length !== expected.length) return false;
  if (setting.order.some((name, index) => name !== expected[index])) return false;
  const defaultNames = new Set(defaults);
  return setting.dropped.every((name) => !defaultNames.has(name));
}

/** `setting` with the pack at `index` of `order` swapped with its neighbour (`delta` -1 up, +1 down); unchanged when out of range. */
export function movePack(setting: PackSetting, index: number, delta: -1 | 1): PackSetting {
  const order = [...setting.order];
  const dropped = [...setting.dropped];
  const target = index + delta;
  if (index < 0 || index >= order.length || target < 0 || target >= order.length) return { order, dropped };
  const moved = order[index];
  order[index] = order[target];
  order[target] = moved;
  return { order, dropped };
}

/** Keep or drop `pack`: dropping removes it from order and appends to dropped; keeping removes it from dropped and appends to the END of order. */
export function setKept(setting: PackSetting, pack: string, keep: boolean): PackSetting {
  const order = setting.order.filter((name) => name !== pack);
  const dropped = setting.dropped.filter((name) => name !== pack);
  if (keep) order.push(pack);
  else dropped.push(pack);
  return { order, dropped };
}

/** The names of `names` that `known` has, first-wins, adding each kept name to `seen`. */
function knownOnce(names: readonly string[], known: ReadonlySet<string>, seen: Set<string>): string[] {
  const kept: string[] = [];
  for (const name of names) {
    if (!known.has(name) || seen.has(name)) continue;
    seen.add(name);
    kept.push(name);
  }
  return kept;
}

/** Whether `value` is a JSON object with string `order` and `dropped` arrays. */
function isStoredSetting(value: unknown): value is PackSetting {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const stored = value as Record<string, unknown>;
  return isStringArray(stored.order) && isStringArray(stored.dropped);
}

function isStringArray(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((name) => typeof name === "string");
}

/** Which of a rebuilt pack row's `controls` takes the focus `label` had: the same one, else
 *  another button, else any that is enabled. A button first, since a key on the box drops the pack. */
export function refocus<T extends { label: string | null; disabled: boolean; button: boolean }>(
  label: string | null,
  controls: readonly T[],
): T | undefined {
  const enabled = controls.filter((control) => !control.disabled);
  return enabled.find((control) => control.label === label) ?? enabled.find((control) => control.button) ?? enabled[0];
}
