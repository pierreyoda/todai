const RING = "2px solid var(--color-accent)";
const TINT =
  "inset 0 0 0 100vmax color-mix(in oklab, var(--color-accent) 12%, transparent)";
const NO_TINT = "inset 0 0 0 100vmax transparent";

/** Once what contains it doesn't move anymore, e.g. a section that opens. */
const settled = async (element: Element) => {
  const moves: Promise<unknown>[] = [];
  for (let at: Element | null = element; at; at = at.parentElement) {
    for (const animation of at.getAnimations()) {
      // Those that never end are only for the look
      if (animation.effect?.getComputedTiming().endTime !== Infinity)
        moves.push(animation.finished);
    }
  }
  await Promise.allSettled(moves);
};

type RevealOptions = {
  /** As tall as what contains it, e.g. a column: only scrolls as needed, and highlights its edge. */
  large?: boolean;
};

/**
 * Shows an element to the user, who asked for it from elsewhere: scrolls to it, gives it the focus, and highlights it for
 * a moment. The next Tab goes to its first control.
 */
export const reveal = async (
  element: HTMLElement,
  { large = false }: RevealOptions = {},
): Promise<void> => {
  await settled(element);
  if (!element.isConnected) return;
  element.scrollIntoView({
    block: large ? "nearest" : "center",
    inline: "nearest",
  });

  // Only from here: a click on it, or Tab, doesn't stop on it
  element.tabIndex = -1;
  // Inside it, as what contains it can cut it
  element.style.outlineOffset = "-2px";
  element.focus({ preventScroll: true });
  element.addEventListener(
    "blur",
    () => {
      element.removeAttribute("tabindex");
      element.style.outlineOffset = "";
    },
    { once: true },
  );

  // Its ring then becomes that of the focus, if the keyboard is used
  const on = {
    outline: RING,
    ...(large ? {} : { boxShadow: TINT }),
  };
  const off = large ? {} : { boxShadow: NO_TINT };
  element.animate(
    [off, { ...on, offset: 0.08 }, { ...on, offset: 0.55 }, off],
    { duration: 2200, easing: "ease-out" },
  );
};
