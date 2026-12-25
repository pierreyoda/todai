export type Side = "top" | "right" | "bottom" | "left";
/** Aligned on the start or the end of its anchor, or centered on it. */
export type Placement = Side | `${Side}-${"start" | "end"}`;

type Rect = Pick<DOMRect, "top" | "right" | "bottom" | "left">;
type Size = { width: number; height: number };

/** Minimum distance kept between a floating element and the viewport edges. */
export const VIEWPORT_MARGIN = 8;

const OPPOSITE_SIDE: Record<Side, Side> = {
  top: "bottom",
  right: "left",
  bottom: "top",
  left: "right",
};

const clamp = (value: number, min: number, max: number) =>
  // `min` wins when the element is bigger than the available space
  Math.max(min, Math.min(value, max));

/**
 * Viewport coordinates of a `floating` element placed next to `anchor`.
 *
 * The element is flipped to the opposite side when it overflows the viewport and the
 * opposite side has room, then shifted to stay within the viewport.
 *
 * @param offset Distance between the anchor and the element, along the placement side.
 * @param alignOffset Shift along the other axis, away from the aligned edge: none if it's centered.
 */
export const computePosition = ({
  anchor,
  floating: { width, height },
  viewport,
  placement,
  offset = 0,
  alignOffset = 0,
}: {
  anchor: Rect;
  floating: Size;
  viewport: Size;
  placement: Placement;
  offset?: number;
  alignOffset?: number;
}): { x: number; y: number; side: Side } => {
  const [preferredSide, align] = placement.split("-") as [
    Side,
    "start" | "end" | undefined,
  ];

  const mainAxis: Record<Side, number> = {
    top: anchor.top - offset - height,
    right: anchor.right + offset,
    bottom: anchor.bottom + offset,
    left: anchor.left - offset - width,
  };
  const fits: Record<Side, boolean> = {
    top: mainAxis.top >= VIEWPORT_MARGIN,
    right: mainAxis.right + width <= viewport.width - VIEWPORT_MARGIN,
    bottom: mainAxis.bottom + height <= viewport.height - VIEWPORT_MARGIN,
    left: mainAxis.left >= VIEWPORT_MARGIN,
  };
  const opposite = OPPOSITE_SIDE[preferredSide];
  const side =
    !fits[preferredSide] && fits[opposite] ? opposite : preferredSide;

  const vertical = side === "top" || side === "bottom";
  const alongAxis = (start: number, end: number, size: number) => {
    if (align === "start") return start + alignOffset;
    if (align === "end") return end - size - alignOffset;
    return (start + end - size) / 2;
  };
  const crossAxis = vertical
    ? alongAxis(anchor.left, anchor.right, width)
    : alongAxis(anchor.top, anchor.bottom, height);

  const x = vertical ? crossAxis : mainAxis[side];
  const y = vertical ? mainAxis[side] : crossAxis;
  return {
    x: clamp(x, VIEWPORT_MARGIN, viewport.width - width - VIEWPORT_MARGIN),
    y: clamp(y, VIEWPORT_MARGIN, viewport.height - height - VIEWPORT_MARGIN),
    side,
  };
};

/** Puts a shown popover next to `anchor`, as `computePosition` tells, and returns the side it's on. */
export const placeNextTo = (
  floating: HTMLElement,
  anchor: Element,
  options: { placement: Placement; offset?: number; alignOffset?: number },
): Side => {
  const { x, y, side } = computePosition({
    anchor: anchor.getBoundingClientRect(),
    floating: floating.getBoundingClientRect(),
    viewport: {
      width: document.documentElement.clientWidth,
      height: document.documentElement.clientHeight,
    },
    ...options,
  });
  floating.style.left = `${x}px`;
  floating.style.top = `${y}px`;
  return side;
};

/**
 * Calls `place` whenever what's floating has to follow its anchor: the window's size, a scroll anywhere, or its own size
 * (e.g. once its content is loaded). Returns what stops it.
 */
export const keepPlaced = (
  floating: HTMLElement,
  place: () => void,
): (() => void) => {
  const resized = new ResizeObserver(place);
  resized.observe(floating);
  window.addEventListener("resize", place);
  window.addEventListener("scroll", place, { capture: true, passive: true });
  return () => {
    resized.disconnect();
    window.removeEventListener("resize", place);
    window.removeEventListener("scroll", place, { capture: true });
  };
};
