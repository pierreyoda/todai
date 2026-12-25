import type { Attachment } from "svelte/attachments";
import { prefersReducedMotion } from "svelte/motion";

/** Those of the tokens `duration-slow` and `ease-emphasized`. */
const MOTION = { duration: 300, easing: "cubic-bezier(0.32, 0.72, 0, 1)" };
/** That of the token `duration-fast`. */
const LEAVE = { duration: 150, easing: "ease-out", fill: "forwards" } as const;

type Place = { left: number; top: number };

const placesOf = (list: HTMLElement): Map<HTMLElement, Place> => {
  const places = new Map<HTMLElement, Place>();
  for (const item of list.children) {
    if (item instanceof HTMLElement)
      places.set(item, { left: item.offsetLeft, top: item.offsetTop });
  }
  return places;
};

/**
 * Attached to a list: its items slide to their new places when their order changes, or when one comes or goes, and the
 * new ones fade in. Nothing moves with reduced motion.
 */
export const animateMoves: Attachment<HTMLElement> = (list) => {
  let places = placesOf(list);

  const onChange = () => {
    const before = places;
    places = placesOf(list);
    if (prefersReducedMotion.current) return;
    for (const [item, { left, top }] of places) {
      const old = before.get(item);
      if (!old) {
        item.animate(
          [{ opacity: 0, transform: "scale(0.96)" }, { opacity: 1 }],
          MOTION,
        );
      } else if (old.left !== left || old.top !== top) {
        const from = `translate(${old.left - left}px, ${old.top - top}px)`;
        item.animate([{ transform: from }, { transform: "none" }], MOTION);
      }
    }
  };
  const changes = new MutationObserver(onChange);
  changes.observe(list, { childList: true });
  // Otherwise its items would seem to come from where they were in a window of another size
  const sizes = new ResizeObserver(() => {
    places = placesOf(list);
  });
  sizes.observe(list);

  return () => {
    changes.disconnect();
    sizes.disconnect();
  };
};

/** Fades the item of a list that contains `element`, before what removes it: `animateMoves` then closes the gap. */
export const fadeItemOut = async (element: Element): Promise<void> => {
  const item = element.closest("li");
  if (!item || prefersReducedMotion.current) return;
  const animation = item.animate(
    [{ opacity: 1 }, { opacity: 0, transform: "scale(0.96)" }],
    LEAVE,
  );
  // Also when it's gone before the end
  await animation.finished.catch(() => {});
  // Shown again if it couldn't be removed
  setTimeout(() => animation.cancel(), 1000);
};
