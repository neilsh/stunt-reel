// The camera preview strip (#2574): plain DOM buttons, one per film camera, each holding a
// canvas the wasm player draws that camera's view into. Pure: the page owns the player.

/** The player's camera views, as the strip needs them. */
export interface PreviewHost {
  /** The loaded film's camera names, in slot order. */
  film_cameras(): string[];
  /** Hands over the strip's canvases, matched in order to `film_cameras()`. */
  set_previews(canvases: HTMLCanvasElement[]): void;
  /** Takes the canvases back when the strip closes. */
  clear_previews(): void;
}

/** The strip the page toggles: each open builds a button per camera. */
export interface PreviewStrip {
  open(): void;
  close(): void;
  refresh(): void;
  readonly isOpen: boolean;
}

/** Builds the strip over `container`, calling `choose` with a camera's index when its button is clicked. */
export function createPreviewStrip(opts: {
  container: HTMLElement;
  host: PreviewHost;
  choose: (index: number) => void;
  document?: Document;
}): PreviewStrip {
  const doc = opts.document ?? globalThis.document;
  let buttons: HTMLButtonElement[] = [];
  let isOpen = false;

  const strip: PreviewStrip = {
    open() {
      if (isOpen) return;
      const names = opts.host.film_cameras();
      const canvases: HTMLCanvasElement[] = [];
      buttons = names.map((name, index) => {
        const button = doc.createElement("button");
        button.type = "button";
        const canvas = doc.createElement("canvas");
        canvas.width = 160;
        canvas.height = 120;
        const label = doc.createElement("span");
        label.textContent = name;
        button.append(canvas, label);
        button.addEventListener("click", () => opts.choose(index));
        canvases.push(canvas);
        return button;
      });
      opts.container.append(...buttons);
      opts.container.hidden = false;
      isOpen = true;
      if (canvases.length > 0) opts.host.set_previews(canvases);
    },
    close() {
      if (!isOpen) return;
      for (const button of buttons) button.remove();
      buttons = [];
      opts.container.hidden = true;
      isOpen = false;
      opts.host.clear_previews();
    },
    refresh() {
      if (!isOpen) return;
      strip.close();
      strip.open();
    },
    get isOpen() {
      return isOpen;
    },
  };
  return strip;
}
