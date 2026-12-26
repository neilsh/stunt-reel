// Files dropped anywhere on the page (#3272): a drop the page leaves alone, the browser opens
// itself. No DOM, so `bun test` covers it.

/** Calls `give` with every drop of files on `target`, and `over` with whether files hover it.
 *  Drags of anything else, such as selected text, are left to the browser. */
export function takeFileDrops(target: EventTarget, give: (data: DataTransfer) => void, over: (hovering: boolean) => void) {
  const files = (event: Event) => {
    const data = (event as DragEvent).dataTransfer;
    return data?.types.includes("Files") ? data : null;
  };
  target.addEventListener("dragover", (event) => {
    if (!files(event)) return;
    event.preventDefault();
    over(true);
  });
  target.addEventListener("dragleave", (event) => {
    // Leaving for another of the page's elements is not leaving the page.
    if (!(event as DragEvent).relatedTarget) over(false);
  });
  target.addEventListener("drop", (event) => {
    over(false);
    const data = files(event);
    if (!data) return;
    event.preventDefault();
    give(data);
  });
}
