import { createContext, flushSync } from "svelte";

import { type Placement, placeNextTo } from "./positioning";
import { findTypeahead } from "./typeahead";

/** What receives focus when a menu opens. */
export type MenuFocusTarget = "first" | "last" | "menu" | "none";

/** Plain items, checkbox ones (`menuitemcheckbox`), and choices (`menuitemradio`). */
const ITEM_SELECTOR = '[role^="menuitem"]:not([aria-disabled="true"])';
/** Delay before hovering an item opens its submenu, or closes a sibling's: gives the pointer time to travel diagonally. */
const HOVER_DELAY_MS = 100;
const TYPEAHEAD_RESET_MS = 500;

/** Root menus open below their button; submenus overlap their parent's padding so their first item lines up with the trigger item. */
const MENU_OFFSETS = { offset: 8, alignOffset: 0 };
const SUBMENU_OFFSETS = { offset: 6, alignOffset: -5 };

/** The text of an item, without what's only shown: e.g. the initial of an avatar. */
const labelOf = (node: Node): string => {
  if (node instanceof Text) return node.data;
  if (node instanceof Element && node.getAttribute("aria-hidden") === "true")
    return "";
  return [...node.childNodes].map(labelOf).join("");
};

/**
 * State of one menu level (the root menu or a submenu), shared by its trigger, its popover and its items.
 *
 * The menu is a `popover="auto"` element: the browser handles light dismiss (click outside, Escape) and
 * closing nested submenus, `open` mirrors it through `toggle` events.
 */
export class MenuState {
  readonly parent: MenuState | null;
  readonly triggerId: string;
  readonly menuId: string;

  open = $state(false);
  /** Whether it was ever opened: its items are only rendered then, as a list can have a menu of many items per line. */
  used = $state(false);
  triggerEl = $state<HTMLElement>();
  menuEl = $state<HTMLElement>();
  /** Set by the menu component. */
  getPlacement: () => Placement = () => "bottom-start";
  /** Set by the menu component: whether clicking one of its items leaves the dropdown open. */
  getKeepOpenOnClick: () => boolean = () => true;
  /** The submenu currently open from this menu, if any. */
  openChild: MenuState | null = null;

  #onOpenChange?: (open: boolean) => void;
  #restoreFocusOnClose = false;
  #hoverTimer: ReturnType<typeof setTimeout> | undefined;
  #typeahead = "";
  #typeaheadTimer: ReturnType<typeof setTimeout> | undefined;

  constructor({
    id,
    parent,
    onOpenChange,
  }: {
    id: string;
    parent: MenuState | null;
    onOpenChange?: (open: boolean) => void;
  }) {
    this.parent = parent;
    this.triggerId = `${id}-trigger`;
    this.menuId = `${id}-menu`;
    this.#onOpenChange = onOpenChange;
  }

  get root(): MenuState {
    return this.parent?.root ?? this;
  }

  /** Opens the menu if needed, then moves focus to `focus`. */
  show(focus: MenuFocusTarget = "menu") {
    const menuEl = this.menuEl;
    if (!menuEl) return;
    if (!menuEl.matches(":popover-open")) {
      if (!this.used) {
        // Rendered at once: the position depends on the size of the menu, and the focus on its items
        this.used = true;
        flushSync();
      }
      // `source` makes the trigger part of the popover for light dismiss, where supported
      menuEl.showPopover({ source: this.triggerEl });
      // Positioned in the same task as the opening, so it never paints at the default position
      this.position();
      this.#setOpen(true);
    }
    this.#focus(focus);
  }

  /** Closes the menu, and its open submenus. */
  hide() {
    if (this.menuEl?.matches(":popover-open")) {
      this.menuEl.hidePopover();
      // Without waiting for the `toggle` event: a modal opened by an item gives the focus back to what has it before
      this.#restoreFocus();
    }
  }

  position() {
    const { menuEl, triggerEl } = this;
    if (!menuEl || !triggerEl) return;
    placeNextTo(menuEl, triggerEl, {
      placement: this.getPlacement(),
      ...(this.parent ? SUBMENU_OFFSETS : MENU_OFFSETS),
    });
  }

  /** Runs `action` after the hover delay, cancelling any pending one. */
  scheduleHover(action: () => void) {
    this.cancelHover();
    this.#hoverTimer = setTimeout(action, HOVER_DELAY_MS);
  }

  cancelHover() {
    clearTimeout(this.#hoverTimer);
  }

  /** Hovered items take the focus, which is what highlights them. */
  hoverItem(item: HTMLElement) {
    if (item.matches(ITEM_SELECTOR)) {
      if (document.activeElement !== item) item.focus({ preventScroll: true });
    } else {
      this.unhoverItem(item);
    }
  }

  unhoverItem(item: HTMLElement) {
    if (document.activeElement === item) {
      this.menuEl?.focus({ preventScroll: true });
    }
  }

  handleBeforeToggle(event: ToggleEvent) {
    if (event.newState === "closed") {
      // Must be checked before the menu hides: focus is lost afterwards
      this.#restoreFocusOnClose = !!this.menuEl?.contains(
        document.activeElement,
      );
    }
  }

  handleToggle(event: ToggleEvent) {
    const open = event.newState === "open";
    this.#setOpen(open);
    if (open) return;

    this.cancelHover();
    this.#restoreFocus();
  }

  /** Returns the focus to the trigger, unless the user moved it elsewhere (e.g. clicked an input outside). */
  #restoreFocus() {
    const focused = document.activeElement;
    if (
      this.#restoreFocusOnClose &&
      (!focused || focused === document.body || this.menuEl?.contains(focused))
    ) {
      this.triggerEl?.focus({ preventScroll: true });
    }
    this.#restoreFocusOnClose = false;
  }

  handleKeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    // Keys pressed in a submenu bubble up to its parent menus
    const target = event.target as HTMLElement;
    if (target.closest('[role="menu"]') !== this.menuEl) return;

    const items = this.#items();
    const index = items.indexOf(document.activeElement as HTMLElement);
    switch (event.key) {
      case "ArrowDown":
        items[(index + 1) % items.length]?.focus();
        break;
      case "ArrowUp":
        items[index <= 0 ? items.length - 1 : index - 1]?.focus();
        break;
      case "Home":
      case "PageUp":
        items[0]?.focus();
        break;
      case "End":
      case "PageDown":
        items.at(-1)?.focus();
        break;
      case "ArrowLeft":
        if (!this.parent) return;
        this.hide();
        break;
      case "Tab": {
        // Items are out of the tab sequence: close everything instead of letting focus escape from a hidden menu
        const root = this.root;
        root.hide();
        root.triggerEl?.focus();
        break;
      }
      default:
        if (!this.#searchTypeahead(event, items, index)) {
          return;
        }
    }
    event.preventDefault();
  }

  #setOpen(open: boolean) {
    if (this.open === open) return;
    this.open = open;
    if (this.parent) {
      if (open) {
        this.parent.openChild = this;
      } else if (this.parent.openChild === this) {
        this.parent.openChild = null;
      }
    }
    this.#onOpenChange?.(open);
  }

  /** The enabled items of this menu, excluding the ones of its submenus. */
  #items(): HTMLElement[] {
    const menuEl = this.menuEl;
    if (!menuEl) return [];
    return [...menuEl.querySelectorAll<HTMLElement>(ITEM_SELECTOR)].filter(
      (item) => item.closest('[role="menu"]') === menuEl,
    );
  }

  #focus(target: MenuFocusTarget) {
    switch (target) {
      case "first":
        this.#items()[0]?.focus();
        break;
      case "last":
        this.#items().at(-1)?.focus();
        break;
      case "menu":
        this.menuEl?.focus();
        break;
    }
  }

  /** Focuses the next item starting with the typed characters. */
  #searchTypeahead(
    event: KeyboardEvent,
    items: HTMLElement[],
    index: number,
  ): boolean {
    const { key } = event;
    if (key.length !== 1 || event.ctrlKey || event.metaKey || event.altKey) {
      return false;
    }
    // Space activates the focused item, unless it continues a search
    if (key === " " && !this.#typeahead) return false;

    clearTimeout(this.#typeaheadTimer);
    this.#typeahead += key;
    this.#typeaheadTimer = setTimeout(
      () => (this.#typeahead = ""),
      TYPEAHEAD_RESET_MS,
    );

    items[findTypeahead(items.map(labelOf), this.#typeahead, index)]?.focus();
    return true;
  }
}

export const [getMenuContext, setMenuContext] = createContext<MenuState>();
