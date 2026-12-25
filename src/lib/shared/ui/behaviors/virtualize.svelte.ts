import type { Attachment } from "svelte/attachments";

/** The items to show, `end` excluded, and the room of the others before and after them, in pixels. */
export type VisibleRange = {
  start: number;
  end: number;
  before: number;
  after: number;
};

/** The items of a list, all of the same height, that are in the visible part: with some around, for a fast scroll. */
export const visibleRange = ({
  offset,
  height,
  itemHeight,
  count,
  overscan = 5,
}: {
  /** How far it's scrolled. */
  offset: number;
  /** That of the visible part. */
  height: number;
  itemHeight: number;
  count: number;
  overscan?: number;
}): VisibleRange => {
  const clamp = (index: number) => Math.min(count, Math.max(0, index));
  const start = clamp(Math.floor(offset / itemHeight) - overscan);
  const end = clamp(Math.ceil((offset + height) / itemHeight) + overscan);
  return {
    start,
    end,
    before: start * itemHeight,
    after: (count - end) * itemHeight,
  };
};

/**
 * Shows only the visible part of a long list. Attach it to what scrolls, show the items of `range`, and give its `before`
 * and `after` to the padding around them. Each item needs `aria-setsize` and `aria-posinset`, as the others aren't there.
 *
 * Must be created during component initialization.
 */
export class Virtualizer {
  #getOptions: () => { count: number; itemHeight: number; overscan?: number };
  #offset = $state(0);
  #height = $state(0);

  readonly range = $derived.by(() =>
    visibleRange({
      ...this.#getOptions(),
      offset: this.#offset,
      height: this.#height,
    }),
  );

  constructor(
    getOptions: () => { count: number; itemHeight: number; overscan?: number },
  ) {
    this.#getOptions = getOptions;
  }

  readonly attach: Attachment<HTMLElement> = (element) => {
    const onScroll = () => {
      this.#offset = element.scrollTop;
    };
    const observer = new ResizeObserver(() => {
      this.#height = element.clientHeight;
    });
    onScroll();
    observer.observe(element);
    element.addEventListener("scroll", onScroll, { passive: true });
    return () => {
      observer.disconnect();
      element.removeEventListener("scroll", onScroll);
    };
  };
}
