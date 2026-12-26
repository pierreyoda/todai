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

/** Those that scroll `element`, from the closest one. */
const scrollersOf = (element: Element): Element[] => {
  const scrollers: Element[] = [];
  for (let at = element.parentElement; at; at = at.parentElement) {
    const { overflowX, overflowY } = getComputedStyle(at);
    if (/auto|scroll/.test(`${overflowX} ${overflowY}`)) scrollers.push(at);
  }
  return scrollers;
};

/** What the user does to look elsewhere. */
const MOVES = ["wheel", "touchmove", "pointerdown", "keydown"] as const;

/**
 * Keeps `element` in view as long as it has the focus: what's around it may still load, and take the room of the list that
 * it's in. Stops as soon as the user does something.
 */
const keepInView = (element: HTMLElement, scroll: () => void) => {
  const resize = new ResizeObserver(() => {
    if (element.isConnected) scroll();
    else stop();
  });
  for (const scroller of scrollersOf(element)) {
    resize.observe(scroller);
    for (const child of scroller.children) resize.observe(child);
  }
  const listening = new AbortController();
  const stop = () => {
    resize.disconnect();
    listening.abort();
  };
  const { signal } = listening;
  element.addEventListener("blur", stop, { signal });
  for (const move of MOVES)
    window.addEventListener(move, stop, {
      capture: true,
      passive: true,
      signal,
    });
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
  const scroll = () =>
    element.scrollIntoView({
      block: large ? "nearest" : "center",
      inline: "nearest",
    });
  scroll();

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

  keepInView(element, scroll);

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
