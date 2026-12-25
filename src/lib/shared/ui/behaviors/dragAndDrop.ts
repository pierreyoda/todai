import { attachDraggable, attachDroppable, dndState } from "@thisux/sveltednd";
import type { Attachment } from "svelte/attachments";

import { type DropPlacement, placeAfterDrop } from "./reorder";

/** What's dragged: as plain data, as it's serialized during a drag. Its title is told to screen readers. */
export type DragItem = { id: string; title: string };

/**
 * How the keys go from a place to another: in a `list`, all the arrows go to the previous or the next one. On a `board`,
 * the left and right ones change column.
 */
export type DragLayout = "list" | "board";

/** What screen readers are told while an item is moved from the keyboard. */
export type DragTexts = {
  /** What the item is, besides its role. */
  role: string;
  /** `area` is the label of the column, on a board: without a `place` if it's empty. */
  position: (
    where: { place: number; total: number } | null,
    area: string | null,
  ) => string;
  taken: (title: string, position: string) => string;
  moved: (title: string, position: string) => string;
  dropped: (title: string, position: string) => string;
  cancelled: (title: string) => string;
};

export const DEFAULT_DRAG_TEXTS: DragTexts = {
  role: "draggable",
  position: (where, area) =>
    [area, where && `position ${where.place} of ${where.total}`]
      .filter(Boolean)
      .join(", "),
  taken: (title, position) =>
    `${title} taken: ${position}. Move it with the arrows, drop it with Space, cancel with Escape.`,
  moved: (title, position) => `${title}: ${position}`,
  dropped: (title, position) => `${title} dropped: ${position}`,
  cancelled: (title) => `${title} is back in its place`,
};

export type DraggableOptions = {
  item: DragItem;
  /** It can only be dropped in the zones of this group. */
  group: string;
  disabled?: boolean;
  layout?: DragLayout;
  /** What follows the pointer: the element itself by default, e.g. its whole row if it's a handle. */
  getDragImage?: () => HTMLElement | undefined;
  /** Not on a mere click, which starts a drag too. */
  onDraggedChange?: (dragged: boolean) => void;
  texts?: Partial<DragTexts>;
};

export type DroppableOptions = {
  group: string;
  disabled?: boolean;
  /** Next to which edges the item is dropped: those of its left and right if `horizontal`. */
  orientation?: "vertical" | "horizontal";
  /** The name of an area that contains other zones, e.g. a column: what's dropped in none of these goes to it. */
  area?: string;
  onDrop: (item: DragItem, placement: DropPlacement) => void;
};

/** The element where the library writes what it tells, by its id. */
const LIVE_REGION_ID = "sveltednd-live-region";
/** How long the dropped item may take to be at its new place: it's often saved first. */
const REFOCUS_MS = 2000;

const ZONE = "[data-drop-zone]";
const AREA = "[data-drop-area]";

const areaOf = (element: Element | null) =>
  element?.closest<HTMLElement>(AREA) ?? null;

/** Where the item taken from `source` would be dropped now, in words. */
const describePosition = (source: HTMLElement, texts: DragTexts): string => {
  const { targetElement: target, dropPosition } = dndState;
  if (!target) return "";
  const area = areaOf(target);
  const name = area?.dataset.dropArea ?? null;
  if (area === target) return texts.position(null, name);

  // Those of the same column, or of the same list
  const group = target.dataset.sveltedndGroup;
  const zones = [
    ...(area ?? document).querySelectorAll<HTMLElement>(ZONE),
  ].filter(
    (zone) => zone.dataset.sveltedndGroup === group && !zone.matches(AREA),
  );
  const from = zones.findIndex((zone) => zone.contains(source));
  return texts.position(
    placeAfterDrop({
      source: from < 0 ? null : from,
      target: zones.indexOf(target),
      placement: dropPosition ?? "before",
      count: zones.length,
    }),
    name,
  );
};

/** What's out of a modal isn't read while it's open: what tells the moves goes in it. */
const placeLiveRegion = (element: HTMLElement) => {
  let region = document.getElementById(LIVE_REGION_ID);
  if (!region) {
    region = document.createElement("div");
    region.id = LIVE_REGION_ID;
    region.setAttribute("role", "status");
    region.setAttribute("aria-live", "assertive");
    region.style.cssText =
      "position:absolute;width:1px;height:1px;margin:-1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap";
  }
  const parent = element.closest("dialog") ?? document.body;
  if (region.parentElement !== parent) parent.append(region);
};

/** Presses a key for the library only: a real one is trusted. */
const press = (key: string) =>
  document.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));

/** Goes to the next column on this side, whatever the number of cards until there: stays where it is without one. */
const changeArea = (key: "ArrowLeft" | "ArrowRight") => {
  const start = areaOf(dndState.targetElement);
  let steps = 0;
  for (;;) {
    const before = dndState.targetElement;
    press(key);
    if (dndState.targetElement === before) break;
    steps += 1;
    if (areaOf(dndState.targetElement) !== start) return;
  }
  const back = key === "ArrowLeft" ? "ArrowRight" : "ArrowLeft";
  for (; steps > 0; steps--) press(back);
};

/** What the library leaves to do while an item is moved from the keyboard. Returns what ends it. */
const followKeyboard = (element: HTMLElement, layout: DragLayout) => {
  placeLiveRegion(element);
  const onKeydown = (event: KeyboardEvent) => {
    if (!event.isTrusted) return;
    if (event.key === "Tab") {
      // The focus stays on what's being moved, until it's dropped
      event.preventDefault();
    } else if (
      layout === "board" &&
      (event.key === "ArrowLeft" || event.key === "ArrowRight")
    ) {
      event.preventDefault();
      event.stopImmediatePropagation();
      changeArea(event.key);
    }
  };
  // The pointer may rest on the list: scrolling it with the keys mustn't make what's then under it the target
  const onPointerMove = (event: PointerEvent) => event.stopPropagation();
  const onPointerDown = () => press("Escape");
  window.addEventListener("keydown", onKeydown, true);
  window.addEventListener("pointermove", onPointerMove, true);
  window.addEventListener("pointerdown", onPointerDown, true);
  return () => {
    window.removeEventListener("keydown", onKeydown, true);
    window.removeEventListener("pointermove", onPointerMove, true);
    window.removeEventListener("pointerdown", onPointerDown, true);
  };
};

let stopRefocusing: (() => void) | undefined;

/** Moving an element in the page takes the focus from it: gives it back, unless the user goes elsewhere meanwhile. */
export const keepDragFocus = (id: DragItem["id"], group: string): void => {
  stopRefocusing?.();
  const selector = `[data-drag-id="${CSS.escape(id)}"][data-drag-group="${CSS.escape(group)}"]`;
  const refocus = () => {
    const { activeElement } = document;
    if (activeElement && activeElement !== document.body) return;
    document.querySelector<HTMLElement>(selector)?.focus();
  };
  const observer = new MutationObserver(refocus);
  observer.observe(document.body, { childList: true, subtree: true });
  const timer = setTimeout(() => stopRefocusing?.(), REFOCUS_MS);
  stopRefocusing = () => {
    observer.disconnect();
    clearTimeout(timer);
    stopRefocusing = undefined;
  };
  refocus();
};

/**
 * Lets the user move the element, with the pointer or from the keyboard: Space takes it, the arrows move it, Space drops
 * it and Escape cancels. The controls it contains keep their clicks and their keys.
 *
 * `Draggable` is the usual way to use it.
 */
export const draggable =
  (getOptions: () => DraggableOptions): Attachment<HTMLElement> =>
  (element) => {
    const {
      item,
      group,
      disabled = false,
      layout = "list",
      getDragImage,
      onDraggedChange,
      texts: ownTexts,
    } = getOptions();
    const texts = { ...DEFAULT_DRAG_TEXTS, ...ownTexts };
    let timer: ReturnType<typeof setTimeout> | undefined;
    let stopFollowing: (() => void) | undefined;

    const detach = attachDraggable<DragItem>({
      container: `drag:${item.id}`,
      containerGroup: group,
      dragData: { id: item.id, title: item.title },
      disabled,
      // The order of the places: column by column, else as one reads, even on several lines
      direction: layout === "board" ? "horizontal" : "vertical",
      attributes: { draggingClass: "grabbed" },
      keyboard: {
        announcements: {
          grabbed: () =>
            texts.taken(item.title, describePosition(element, texts)),
          moved: () =>
            texts.moved(item.title, describePosition(element, texts)),
          dropped: () => texts.dropped(item.title, lastPosition),
          cancelled: () => texts.cancelled(item.title),
          invalid: () => texts.cancelled(item.title),
        },
      },
      callbacks: {
        onDragStart: ({ dragInput }) => {
          if (dragInput === "pointer") return;
          if (dragInput === "keyboard")
            stopFollowing = followKeyboard(element, layout);
          // Once its drag image is taken, so that it isn't dimmed too
          timer = setTimeout(() => onDraggedChange?.(true));
        },
        onDragEnd: ({ dragInput }) => {
          clearTimeout(timer);
          stopFollowing?.();
          stopFollowing = undefined;
          onDraggedChange?.(false);
          if (dragInput === "keyboard") keepDragFocus(item.id, group);
        },
      },
    })(element);

    if (!disabled) {
      element.dataset.dragId = item.id;
      element.dataset.dragGroup = group;
      // The library's holds all the instructions: they're a description
      element.setAttribute("aria-roledescription", texts.role);
    }

    /** The library forgets the target before it tells the drop. */
    let lastPosition = "";
    const onKeydown = (event: KeyboardEvent) => {
      if (event.key === " " || event.key === "Enter")
        lastPosition = describePosition(element, texts);
    };
    const onDragStart = (event: DragEvent) => {
      const image = getDragImage?.();
      if (!image || !event.dataTransfer) return;
      const { left, top } = image.getBoundingClientRect();
      event.dataTransfer.setDragImage(
        image,
        event.clientX - left,
        event.clientY - top,
      );
    };
    // Before the library's, on the document
    window.addEventListener("keydown", onKeydown, true);
    element.addEventListener("dragstart", onDragStart);
    return () => {
      window.removeEventListener("keydown", onKeydown, true);
      element.removeEventListener("dragstart", onDragStart);
      delete element.dataset.dragId;
      delete element.dataset.dragGroup;
      detach?.();
      clearTimeout(timer);
      stopFollowing?.();
    };
  };

let zoneCount = 0;

/**
 * Lets the elements of the same group be dropped on this one, next to it. While one is over it, the element has the class
 * `drop-target`, and the library marks the edge where it would go: `DropZone` draws both.
 */
export const droppable =
  (getOptions: () => DroppableOptions): Attachment<HTMLElement> =>
  (element) => {
    const {
      group,
      disabled = false,
      orientation = "vertical",
      area,
      onDrop,
    } = getOptions();
    zoneCount += 1;
    if (!disabled) element.dataset.dropZone = "";
    if (area !== undefined) element.dataset.dropArea = area;

    const detach = attachDroppable<DragItem>({
      container: `zone:${zoneCount}`,
      containerGroup: group,
      disabled,
      direction: orientation,
      attributes: { dragOverClass: "drop-target" },
      callbacks: {
        onDragOver: ({ dragInput }) => {
          // With the pointer, what scrolls does near its edges. With the keys, it has to follow
          if (dragInput === "keyboard")
            element.scrollIntoView({ block: "nearest", inline: "nearest" });
        },
        onDrop: ({
          isDragging,
          sourceContainerGroup,
          draggedItem,
          dropPosition,
          dragInput,
        }) => {
          // The library also gives what comes from another group, or from another application
          if (!isDragging || sourceContainerGroup !== group) return;
          const drop = () => onDrop(draggedItem, dropPosition ?? "after");
          // Once the library is done: it would tell the drop of nothing, if this removes the element
          if (dragInput === "keyboard") setTimeout(drop);
          else drop();
        },
      },
    })(element);
    return () => {
      detach?.();
      delete element.dataset.dropZone;
      delete element.dataset.dropArea;
    };
  };
