// What a choice in the Shapes menu does. No DOM, so `bun test` covers it.

export type ShapesStep = "models" | "posed" | "load" | "switch";

/** Waits for the open models or the posed people, else loads the menu's film if another one is
 *  `loaded`, else switches the loaded film's shapes. `waitsForPosed` is not asked while the
 *  models are missing, since asking starts a fetch. */
export function shapesStep(needsModels: boolean, waitsForPosed: () => boolean, loaded: string, chosen: string): ShapesStep {
  if (needsModels) return "models";
  if (waitsForPosed()) return "posed";
  return loaded === chosen ? "switch" : "load";
}
