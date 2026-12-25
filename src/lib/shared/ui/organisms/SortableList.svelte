<script lang="ts" module>
import type { Snippet } from "svelte";
import type { DragTexts } from "../behaviors/dragAndDrop";
import type { DropPlacement } from "../behaviors/reorder";
import type { DraggableState } from "../wrappers/Draggable.svelte";
import type { ListProps } from "./List.svelte";

/** `item` moved right before or after `target`: `items` is the whole list then. */
export type Reorder<Item> = {
  item: Item;
  target: Item;
  placement: DropPlacement;
  items: Item[];
};

export type SortableListProps<Item extends { id: string }> = Omit<
  ListProps<Item>,
  "items" | "item" | "itemKey" | "children" | "ref"
> & {
  items: readonly Item[];
  /**
   * The content of a row, already in its `li`: e.g. a `ListItem` as a `div`, which receives `handle` and `dragged`. While
   * the list can't be reordered, there is no handle.
   */
  item: Snippet<[item: Item, state: DraggableState, index: number]>;
  /** Its name, told to screen readers when it moves. */
  itemTitle: (item: Item) => string;
  /** Called with each move, however the user makes it. Nothing moves until `items` changes. */
  onReorder: (change: Reorder<Item>) => void;
  /** Without a handle, each row is dragged by any of its parts but its controls. */
  handle?: boolean;
  /** `horizontal` puts its items in a row, which continues on the next line. */
  orientation?: "vertical" | "horizontal";
  /** E.g. while a filter hides some of its items. */
  disabled?: boolean;
  /**
   * The menu that a click on a handle opens, to move the row without dragging it. `none` is only for rows that already
   * have these moves in their own menu.
   */
  moves?: "menu" | "none";
  moveLabels?: Record<"previous" | "next" | "first" | "last", string>;
  handleHint?: string;
  instructions?: string;
  /** What screen readers are told. */
  texts?: Partial<DragTexts>;
};
</script>

<script lang="ts" generics="Item extends { id: string }">
  import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
  import { DEFAULT_DRAG_TEXTS, keepDragFocus } from "../behaviors/dragAndDrop";
  import { moveNextTo, stepOf } from "../behaviors/reorder";
  import DropdownItem from "../molecules/DropdownItem.svelte";
  import Draggable from "../wrappers/Draggable.svelte";
  import DropZone from "../wrappers/DropZone.svelte";
  import Inline from "../wrappers/Inline.svelte";
  import Dropdown from "./Dropdown.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import List from "./List.svelte";

  /**
   * A list that the user can reorder: by dragging a row, from the keyboard (Space, arrows, Space, or Alt with an arrow),
   * or with the menu of its handle.
   *
   * ```svelte
   * <SortableList {items} itemTitle={({ name }) => name} onReorder={({ items }) => save(items)} label="Statuses">
   *   {#snippet item(status, { handle, dragged })}
   *     <ListItem as="div" title={status.name} {handle} {dragged} />
   *   {/snippet}
   * </SortableList>
   * ```
   */
  const {
    items,
    item: content,
    itemTitle,
    onReorder,
    handle = true,
    orientation = "vertical",
    disabled = false,
    moves = "menu",
    moveLabels = orientation === "vertical"
      ? {
          previous: "Move up",
          next: "Move down",
          first: "Move to the top",
          last: "Move to the bottom",
        }
      : {
          previous: "Move left",
          next: "Move right",
          first: "Move to the start",
          last: "Move to the end",
        },
    handleHint = moves === "menu"
      ? "Drag to reorder, or click for more"
      : "Drag to reorder",
    instructions = moves === "menu"
      ? "Press Space to move it with the arrows, or click it for a menu"
      : "Press Space to move it with the arrows",
    texts: ownTexts,
    gap = "none",
    label,
    class: extraClass,
    ...rest
  }: SortableListProps<Item> = $props();

  const STEPS = ["previous", "next", "first", "last"] as const;
  type Step = (typeof STEPS)[number];

  /** Its rows can't be dropped in another list. */
  const group = $props.id();
  const texts = $derived({ ...DEFAULT_DRAG_TEXTS, ...ownTexts });

  /** Told to screen readers after a move that isn't a drag: the library tells the others. */
  let told = $state("");

  const move = (id: string, targetId: string, placement: DropPlacement) => {
    const moved = items.find((item) => item.id === id);
    const target = items.find((item) => item.id === targetId);
    if (!moved || !target) return false;
    const reordered = moveNextTo(items, id, targetId, placement);
    // E.g. dropped on itself, or right after the one before it
    if (reordered.every((item, index) => item.id === items[index].id))
      return false;
    onReorder({ item: moved, target, placement, items: reordered });
    return true;
  };

  const moveByStep = (moved: Item, to: Step) => {
    const step = stepOf(items, moved.id, to);
    if (!step) return;
    const place = items.findIndex(({ id }) => id === step.targetId) + 1;
    keepDragFocus(moved.id, group);
    if (move(moved.id, step.targetId, step.placement))
      told = texts.moved(
        itemTitle(moved),
        texts.position({ place, total: items.length }, null),
      );
  };

  const onkeydown = (event: KeyboardEvent, item: Item) => {
    if (disabled || event.isComposing) return;
    if (!event.altKey || event.metaKey || event.ctrlKey || event.shiftKey)
      return;
    // From what moves it only: in a field, these keys move in the text
    if (!(event.target as HTMLElement).dataset.dragId) return;
    const steps: Partial<Record<string, Step>> = {
      ArrowUp: "previous",
      ArrowLeft: "previous",
      ArrowDown: "next",
      ArrowRight: "next",
    };
    const to = steps[event.key];
    if (!to) return;
    event.preventDefault();
    moveByStep(item, to);
  };

  /** One menu for all the rows, next to the handle that opened it. */
  let menuItem = $state.raw<Item>();
  let menuAnchor = $state<HTMLElement>();
  let menuOpen = $state(false);
  let wasOpenFor: string | undefined;

  const openMenu = (event: MouseEvent, item: Item) => {
    // Pressing the handle already closed it, if it was open
    if (wasOpenFor === item.id) return;
    menuItem = item;
    menuAnchor = event.currentTarget as HTMLElement;
    menuOpen = true;
  };
</script>

{#snippet row(item: Item, index: number)}
  {@const title = itemTitle(item)}
  <DropZone
    as="li"
    accepts={group}
    {orientation}
    {gap}
    {disabled}
    class={orientation === "horizontal" ? "max-w-full" : undefined}
    onDrop={(dropped, placement) => move(dropped.id, item.id, placement)}
    onkeydown={(event) => onkeydown(event, item)}
    onpointerdowncapture={() => {
      wasOpenFor = menuOpen ? menuItem?.id : undefined;
    }}
  >
    <Draggable
      item={{ id: item.id, title }}
      {group}
      {handle}
      {handleHint}
      {instructions}
      {disabled}
      texts={ownTexts}
      expanded={menuOpen && menuItem?.id === item.id}
      onHandleClick={moves === "menu" && !disabled
        ? (event) => openMenu(event, item)
        : undefined}
    >
      {#snippet children(state)}
        {@render content(item, state, index)}
      {/snippet}
    </Draggable>
  </DropZone>
{/snippet}

{#if orientation === "vertical"}
  <List {items} item={row} {gap} {label} class={extraClass} {...rest} />
{:else}
  <Inline as="ul" role="list" aria-label={label} {gap} wrap class={extraClass}>
    {#each items as item, index (item.id)}
      {@render row(item, index)}
    {/each}
  </Inline>
{/if}
{#if moves === "menu" && !disabled}
  <Dropdown bind:open={menuOpen} anchor={menuAnchor}>
    <DropdownMenu
      label={menuItem && `Reorder “${itemTitle(menuItem)}”`}
      keepOpenOnClick={false}
    >
      {#if menuItem}
        {@const moved = menuItem}
        {#each STEPS as step (step)}
          <DropdownItem
            disabled={!stepOf(items, moved.id, step)}
            onclick={() => moveByStep(moved, step)}
          >
            {moveLabels[step]}
          </DropdownItem>
        {/each}
      {/if}
    </DropdownMenu>
  </Dropdown>
{/if}
<VisuallyHidden role="status">{told}</VisuallyHidden>
