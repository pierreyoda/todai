import type { Attachment } from "svelte/attachments";

export type RovingOrientation = "horizontal" | "vertical" | "both" | "grid";

type MoveOptions = {
  orientation?: RovingOrientation;
  /** The number of items per row of a `grid`. */
  columns?: number;
  /** After the last item comes the first one. Not in a `grid`. */
  loop?: boolean;
};

export type RovingFocusOptions = MoveOptions & {
  /** The selector of the items: by default, the children that can have the focus. */
  items?: string;
  /** The selector of the item where Tab enters: by default, the one that is selected, checked, pressed or current. */
  current?: string;
  /** After a key moved the focus, e.g. to select the item too. */
  onMove?: (item: HTMLElement, index: number) => void;
};

const DEFAULT_ITEMS =
  ":scope > :is(button, a[href], input, [role='tab'], [role='radio'], [role='option'], [role='gridcell'], [tabindex])";
const DEFAULT_CURRENT =
  '[aria-selected="true"], [aria-checked="true"], [aria-pressed="true"], [aria-current]:not([aria-current="false"]), :checked';

type Move = { step: number; from: number; min: number; max: number };

/** Where a key goes from the item at `index`: null if the key isn't for these items, or if there is nowhere to go. */
export const nextIndex = (
  key: string,
  {
    index,
    count,
    orientation = "horizontal",
    columns = 1,
    loop = true,
    ctrl = false,
    isEnabled = () => true,
  }: MoveOptions & {
    index: number;
    count: number;
    /** In a grid, Control makes Home and End go to its limits rather than to those of the row. */
    ctrl?: boolean;
    isEnabled?: (index: number) => boolean;
  },
): number | null => {
  const isGrid = orientation === "grid";
  const horizontal = orientation !== "vertical";
  const vertical = orientation !== "horizontal";
  const last = count - 1;
  const rowStart = index - (index % columns);
  const inRow = isGrid && !ctrl;

  const move = ((): Move | null => {
    switch (key) {
      case "ArrowRight":
        return horizontal ? { step: 1, from: index, min: 0, max: last } : null;
      case "ArrowLeft":
        return horizontal ? { step: -1, from: index, min: 0, max: last } : null;
      case "ArrowDown":
        return vertical
          ? { step: isGrid ? columns : 1, from: index, min: 0, max: last }
          : null;
      case "ArrowUp":
        return vertical
          ? { step: isGrid ? -columns : -1, from: index, min: 0, max: last }
          : null;
      case "Home": {
        const min = inRow ? rowStart : 0;
        return { step: 1, from: min - 1, min, max: last };
      }
      case "End": {
        const max = inRow ? Math.min(rowStart + columns - 1, last) : last;
        return { step: -1, from: max + 1, min: 0, max };
      }
      default:
        return null;
    }
  })();
  if (!move) return null;

  const loops = loop && !isGrid;
  let next = move.from;
  for (let tries = 0; tries < count; tries++) {
    next += move.step;
    if (loops) next = (next + count) % count;
    else if (next < move.min || next > move.max) return null;
    if (isEnabled(next)) return next;
  }
  return null;
};

const isEnabled = (item: HTMLElement) =>
  !item.matches(':disabled, [aria-disabled="true"]');

/**
 * Makes a group of items a single stop of the Tab key, where the arrows, Home and End move the focus. The attachment owns
 * the `tabindex` of the items: don't give them any.
 *
 * ```svelte
 * <div role="tablist" {@attach rovingFocus({ items: '[role="tab"]', onMove: (tab) => tab.click() })}>
 * ```
 */
export const rovingFocus =
  ({
    items: selector = DEFAULT_ITEMS,
    current = DEFAULT_CURRENT,
    onMove,
    ...moveOptions
  }: RovingFocusOptions = {}): Attachment<HTMLElement> =>
  (root) => {
    const getItems = () => [...root.querySelectorAll<HTMLElement>(selector)];
    let lastFocused: HTMLElement | undefined;

    /** Tab enters on the focused item, else the current one, else where the focus was, else the first. */
    const refresh = () => {
      const items = getItems();
      const enabled = items.filter(isEnabled);
      const stop =
        enabled.find((item) => item === document.activeElement) ??
        enabled.find((item) => item.matches(current)) ??
        enabled.find((item) => item === lastFocused) ??
        enabled[0];
      for (const item of items) {
        const tabIndex = item === stop ? "0" : "-1";
        // Only if it changes, as the observer below would call this again
        if (item.getAttribute("tabindex") !== tabIndex) {
          item.setAttribute("tabindex", tabIndex);
        }
      }
    };

    const onFocusIn = (event: FocusEvent) => {
      const item = getItems().find((item) => item === event.target);
      if (!item) return;
      lastFocused = item;
      refresh();
    };
    const onFocusOut = (event: FocusEvent) => {
      // Not while it moves inside. `activeElement` is still the item that loses the focus until the next task
      if (!root.contains(event.relatedTarget as Node | null)) {
        queueMicrotask(refresh);
      }
    };
    const onKeydown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.isComposing) return;
      if (event.altKey || event.metaKey || event.shiftKey) return;
      const isLimit = event.key === "Home" || event.key === "End";
      if (event.ctrlKey && !(isLimit && moveOptions.orientation === "grid")) {
        return;
      }
      const items = getItems();
      // Not for the keys of what an item contains, e.g. a text field
      const index = items.indexOf(event.target as HTMLElement);
      if (index < 0) return;
      const next = nextIndex(event.key, {
        ...moveOptions,
        index,
        count: items.length,
        ctrl: event.ctrlKey,
        isEnabled: (i) => isEnabled(items[i]),
      });
      if (next === null) return;
      // Nor does it scroll the page
      event.preventDefault();
      items[next].focus();
      onMove?.(items[next], next);
    };

    refresh();
    const observer = new MutationObserver(refresh);
    observer.observe(root, {
      childList: true,
      subtree: true,
      attributeFilter: [
        "aria-selected",
        "aria-checked",
        "aria-pressed",
        "aria-current",
        "aria-disabled",
        "disabled",
      ],
    });
    root.addEventListener("focusin", onFocusIn);
    root.addEventListener("focusout", onFocusOut);
    root.addEventListener("keydown", onKeydown);
    return () => {
      observer.disconnect();
      root.removeEventListener("focusin", onFocusIn);
      root.removeEventListener("focusout", onFocusOut);
      root.removeEventListener("keydown", onKeydown);
    };
  };
