import type { Attachment } from "svelte/attachments";
import { placeNextTo, type Side } from "./positioning";

/** How long hovering takes to show the tooltip, unless one was just shown: moving along a list then shows each at once. */
const SHOW_DELAY_MS = 400;
const WARM_MS = 300;
/** How long leaving its element takes to hide it: moving on to the next one within it moves the tooltip instead. */
const HIDE_DELAY_MS = 80;

const TRANSFORM_ORIGIN: Record<Side, string> = {
  top: "bottom center",
  right: "left center",
  bottom: "top center",
  left: "right center",
};

type TooltipOptions = {
  /** Muted text after the label, e.g. a shortcut. */
  hint?: string;
  /** Side of the element it's shown on, flipped when it would overflow the viewport. */
  side?: Side;
  /** Distance from the element. */
  offset?: number;
};

/** The one tooltip, created once first shown: a manual popover, on top of everything without being clipped. */
let tooltipEl: HTMLElement | undefined;
let labelEl: HTMLElement;
let hintEl: HTMLElement;

/** The element it's shown for, and when it was last hidden. */
let anchor: HTMLElement | null = null;
let hiddenAt = Number.NEGATIVE_INFINITY;
/** Showing it (for `pending`) or hiding it, after a delay. */
let timer: ReturnType<typeof setTimeout> | undefined;
let pending: HTMLElement | null = null;

const cancel = () => {
  clearTimeout(timer);
  pending = null;
};

const getTooltip = (): HTMLElement => {
  if (tooltipEl) return tooltipEl;
  tooltipEl = document.createElement("div");
  tooltipEl.popover = "manual";
  // Only a visual hint: it repeats what its element is already named
  tooltipEl.setAttribute("aria-hidden", "true");
  tooltipEl.className = [
    // Reset popover defaults: it's positioned by script
    "pointer-events-none inset-auto m-0 overflow-visible",
    // Layout: only while open, as a `display` would otherwise override the hidden popover's
    "open:flex items-center gap-2 rounded-md px-2 py-1 whitespace-nowrap",
    // Surface and typography, like the menus
    "surface-overlay text-small font-medium text-content-strong",
    // Showing: grows out of its element. Moving on to the next one: slides there.
    "transition-[opacity,scale] duration-fast ease-out starting:scale-90 starting:opacity-0",
    "data-moving:transition-[opacity,scale,top,left]",
  ].join(" ");
  labelEl = document.createElement("span");
  hintEl = document.createElement("kbd");
  hintEl.className = "font-sans text-content-muted";
  tooltipEl.append(labelEl, hintEl);
  document.body.append(tooltipEl);
  return tooltipEl;
};

const onKeydown = (event: KeyboardEvent) => {
  if (event.key === "Escape") hide();
};

/** Whether the focus comes from a menu, a popover or a modal that closes: the user already knows its button. */
const isGivenBack = (from: EventTarget | null): boolean =>
  from instanceof Element &&
  !!from.closest("[popover], dialog")?.matches(":not(:popover-open, [open])");

function show(
  element: HTMLElement,
  label: string,
  { hint, side = "right", offset = 8 }: TooltipOptions,
) {
  cancel();
  const tooltip = getTooltip();
  labelEl.textContent = label;
  hintEl.textContent = hint ?? "";
  hintEl.hidden = !hint;

  const moving = anchor !== null;
  anchor = element;
  tooltip.toggleAttribute("data-moving", moving);
  if (!moving) {
    tooltip.showPopover();
    // Hidden by any press, scroll or Escape: its element may move, or be gone
    document.addEventListener("pointerdown", hide, true);
    document.addEventListener("keydown", onKeydown, true);
    window.addEventListener("scroll", hide, { capture: true, passive: true });
  }

  const placed = placeNextTo(tooltip, element, { placement: side, offset });
  tooltip.style.transformOrigin = TRANSFORM_ORIGIN[placed];
}

function hide() {
  cancel();
  if (!anchor) return;
  anchor = null;
  hiddenAt = performance.now();
  tooltipEl?.hidePopover();
  document.removeEventListener("pointerdown", hide, true);
  document.removeEventListener("keydown", onKeydown, true);
  window.removeEventListener("scroll", hide, { capture: true });
}

/**
 * Shows `label` next to the element while it's hovered with a mouse, or focused with the keyboard: e.g. the name of an
 * icon whose label is hidden. Only visual, so the element must already be named so (e.g. by its hidden label, or
 * `aria-label`). Nothing is shown without a `label`.
 *
 * ```svelte
 * <a href="/calendar" {@attach tooltip(collapsed ? "Calendar" : null)}>
 * ```
 */
export const tooltip =
  (
    label: string | null | undefined,
    options: TooltipOptions = {},
  ): Attachment<HTMLElement> =>
  (element) => {
    if (!label) return;

    const onPointerEnter = (event: PointerEvent) => {
      if (event.pointerType !== "mouse") return;
      cancel();
      // Already shown for another element, or just hidden: right away
      if (anchor || performance.now() - hiddenAt < WARM_MS) {
        show(element, label, options);
      } else {
        pending = element;
        timer = setTimeout(() => show(element, label, options), SHOW_DELAY_MS);
      }
    };
    const onPointerLeave = (event: PointerEvent) => {
      if (event.pointerType !== "mouse") return;
      cancel();
      if (anchor === element) timer = setTimeout(hide, HIDE_DELAY_MS);
    };
    const onFocusIn = ({ relatedTarget }: FocusEvent) => {
      if (!element.matches(":focus-visible") || isGivenBack(relatedTarget))
        return;
      cancel();
      // Not at once: no popover can be shown while another one closes, which may be what moved the focus
      pending = element;
      timer = setTimeout(() => show(element, label, options));
    };
    const onFocusOut = () => {
      if (anchor === element) hide();
      else if (pending === element) cancel();
    };

    element.addEventListener("pointerenter", onPointerEnter);
    element.addEventListener("pointerleave", onPointerLeave);
    element.addEventListener("focusin", onFocusIn);
    element.addEventListener("focusout", onFocusOut);
    return () => {
      element.removeEventListener("pointerenter", onPointerEnter);
      element.removeEventListener("pointerleave", onPointerLeave);
      element.removeEventListener("focusin", onFocusIn);
      element.removeEventListener("focusout", onFocusOut);
      // E.g. its label gone, or the element itself: not shown for it anymore, nor about to be
      if (anchor === element) hide();
      else if (pending === element) cancel();
    };
  };
