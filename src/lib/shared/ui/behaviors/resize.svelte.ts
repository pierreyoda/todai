import type { Attachment } from "svelte/attachments";

type ResizeOptions = {
  /** The size of what's before the separator, in the unit of the caller, e.g. a percentage. */
  value: number;
  min: number;
  max: number;
  /** What an arrow adds. */
  step?: number;
  /** `horizontal` changes a width. */
  orientation?: "horizontal" | "vertical";
  /** How much of `value` a pixel is: 1 by default, e.g. `100 / width` for a percentage. */
  perPixel?: () => number;
  onResize: (value: number) => void;
  /** Once the pointer is released, or after a key: e.g. to save it. */
  onEnd?: (value: number) => void;
};

const clamp = (value: number, { min, max }: { min: number; max: number }) =>
  Math.min(max, Math.max(min, value));

/** The size that a key gives: null if it isn't one of these. */
export const resizedByKey = (
  key: string,
  {
    value,
    min,
    max,
    step = 10,
    orientation = "horizontal",
  }: Pick<ResizeOptions, "value" | "min" | "max" | "step" | "orientation">,
): number | null => {
  const [less, more] =
    orientation === "horizontal"
      ? ["ArrowLeft", "ArrowRight"]
      : ["ArrowUp", "ArrowDown"];
  const next = {
    [less]: value - step,
    [more]: value + step,
    Home: min,
    End: max,
  }[key];
  return next === undefined ? null : clamp(next, { min, max });
};

/**
 * Makes an element the separator that changes the size of what's before it, with the pointer or the arrows, Home and End.
 * It must have a name (`aria-label`).
 *
 * ```svelte
 * <div aria-label="Width of the list" {@attach resize(() => ({ value: width, min: 200, max: 600, onResize }))}></div>
 * ```
 */
export const resize =
  (getOptions: () => ResizeOptions): Attachment<HTMLElement> =>
  (element) => {
    element.setAttribute("role", "separator");
    element.tabIndex = 0;
    element.style.touchAction = "none";
    // Apart from the listeners, which stay during a drag
    $effect(() => {
      const { orientation = "horizontal", value, min, max } = getOptions();
      const attributes = {
        // That of the line itself
        orientation: orientation === "horizontal" ? "vertical" : "horizontal",
        valuenow: Math.round(value),
        valuemin: Math.round(min),
        valuemax: Math.round(max),
      };
      for (const [name, content] of Object.entries(attributes))
        element.setAttribute(`aria-${name}`, String(content));
    });

    let start: { at: number; value: number } | undefined;
    const positionOf = (event: PointerEvent) =>
      getOptions().orientation === "vertical" ? event.clientY : event.clientX;

    const onPointerDown = (event: PointerEvent) => {
      if (event.button !== 0) return;
      // Nor does it select the text around
      event.preventDefault();
      element.focus({ preventScroll: true });
      element.setPointerCapture(event.pointerId);
      start = { at: positionOf(event), value: getOptions().value };
    };
    const onPointerMove = (event: PointerEvent) => {
      if (!start) return;
      const { min, max, perPixel, onResize } = getOptions();
      const moved = (positionOf(event) - start.at) * (perPixel?.() ?? 1);
      onResize(clamp(start.value + moved, { min, max }));
    };
    const onRelease = () => {
      if (!start) return;
      start = undefined;
      const { value, onEnd } = getOptions();
      onEnd?.(value);
    };
    const onKeydown = (event: KeyboardEvent) => {
      if (event.metaKey || event.ctrlKey || event.altKey) return;
      const { onResize, onEnd, ...options } = getOptions();
      const next = resizedByKey(event.key, options);
      if (next === null) return;
      event.preventDefault();
      onResize(next);
      onEnd?.(next);
    };

    element.addEventListener("pointerdown", onPointerDown);
    element.addEventListener("pointermove", onPointerMove);
    element.addEventListener("lostpointercapture", onRelease);
    element.addEventListener("keydown", onKeydown);
    return () => {
      element.removeEventListener("pointerdown", onPointerDown);
      element.removeEventListener("pointermove", onPointerMove);
      element.removeEventListener("lostpointercapture", onRelease);
      element.removeEventListener("keydown", onKeydown);
    };
  };
