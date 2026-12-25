/**
 * Whether something is over the page: a modal, a menu, a popover. A key of the page, e.g. Escape or a shortcut, is then
 * for it. A tooltip doesn't count: it's only shown, and hidden from screen readers.
 */
export const hasOverlayOpen = (): boolean =>
  !!document.querySelector(
    'dialog[open], :popover-open:not([aria-hidden="true"])',
  );
