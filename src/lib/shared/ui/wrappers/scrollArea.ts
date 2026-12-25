/** What can receive the focus with Tab, unless it's hidden. */
const CONTROLS = [
  "a[href]",
  "button:not(:disabled)",
  "input:not(:disabled)",
  "select:not(:disabled)",
  "textarea:not(:disabled)",
  "summary",
  "[contenteditable]:not([contenteditable='false'])",
  "[tabindex]",
]
  .map((selector) => `${selector}:not([tabindex^='-'], [inert] *)`)
  .join(", ");

/** Whether Tab can reach something in `area`, which then scrolls with it. */
export const hasControl = (area: HTMLElement): boolean => {
  for (const element of area.querySelectorAll(CONTROLS)) {
    if (element.checkVisibility({ visibilityProperty: true })) return true;
  }
  return false;
};

export type Edges = { start: boolean; end: boolean };

/** On which sides there is more to see, along an axis. The sizes are rounded: a pixel isn't a content. */
export const hiddenEdges = ({
  position,
  visible,
  total,
}: {
  position: number;
  visible: number;
  total: number;
}): Edges => ({
  start: position > 1,
  end: total - visible - position > 1,
});
