/** The Sun menu's label for the preset `name`, one of the player's `sun_presets()`. */
export function sunLabel(name: string): string {
  if (name === "film") return "Film's own";
  return name.charAt(0).toUpperCase() + name.slice(1);
}
