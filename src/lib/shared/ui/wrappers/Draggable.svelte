<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { DragItem, DragLayout, DragTexts } from "../behaviors/dragAndDrop";

export type DraggableState = {
  /** While it's moved: to dim it. */
  dragged: boolean;
  /** What to drag it by, to put in its content: only with the prop `handle`. */
  handle: Snippet | undefined;
};

export type DraggableProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  /** As plain data. Its title is told to screen readers. */
  item: DragItem;
  /** It can only be dropped in a `DropZone` that accepts this group. */
  group: string;
  children: Snippet<[DraggableState]>;
  as?: "div" | "li" | "span";
  /**
   * Only drags it by a handle, which its content must show: e.g. if it has a text to select, or a field. Any part of it
   * but its controls drags it otherwise.
   */
  handle?: boolean;
  /** The name of the handle for screen readers. */
  handleLabel?: string;
  /** Tooltip of the handle. */
  handleHint?: string;
  /**
   * On a click on the handle, or on the whole element but its controls without one: to open a menu that also moves it.
   * `expanded` tells whether it's open.
   */
  onHandleClick?: (event: MouseEvent) => void;
  expanded?: boolean;
  /** Bindable: what has the focus to move it, i.e. the handle, or the whole element without one. */
  handleRef?: HTMLElement;
  disabled?: boolean;
  /** On a `board`, the left and right arrows change column. */
  layout?: DragLayout;
  /** How to move it from the keyboard, for screen readers. */
  instructions?: string;
  texts?: Partial<DragTexts>;
  /** That of its content, for the outline of the focus. */
  radius?: "md" | "lg" | "xl";
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import Icon from "../atoms/Icon.svelte";
  import { draggable } from "../behaviors/dragAndDrop";
  import { tooltip } from "../behaviors/tooltip";
  import IconGripVertical from "../icons/IconGripVertical.svelte";

  /** An element that the user can move, with the pointer or from the keyboard (Space, arrows, Space). */
  let {
    item,
    group,
    children,
    as = "div",
    handle = false,
    handleLabel = `Reorder “${item.title}”`,
    handleHint = "Drag to reorder",
    onHandleClick,
    expanded,
    handleRef = $bindable(),
    disabled = false,
    layout = "list",
    instructions = "Press Space to move it with the arrows",
    texts,
    radius = "lg",
    class: extraClass,
    onclick,
    ...rest
  }: DraggableProps = $props();

  const CONTROLS =
    'a[href], button, input, select, textarea, label, [contenteditable]:not([contenteditable="false"])';

  const id = $props.id();
  let element = $state<HTMLElement>();
  let dragged = $state(false);
  const whole = $derived(!handle && !disabled);

  const handleClick = (event: MouseEvent & { currentTarget: HTMLElement }) => {
    onclick?.(event);
    const control = (event.target as Element).closest(CONTROLS);
    if (whole && (!control || !element?.contains(control)))
      onHandleClick?.(event);
  };

  const drag = draggable(() => ({
    item,
    group,
    disabled,
    layout,
    texts,
    // The whole element follows the pointer, rather than its handle alone
    getDragImage: () => (handle ? element : undefined),
    onDraggedChange: (value) => (dragged = value),
  }));
</script>

{#snippet grip()}
  <!-- Not a button: Firefox and WebKit don't drag these. The behavior handles its keys -->
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <span
    bind:this={handleRef}
    class="handle"
    role="button"
    tabindex="0"
    aria-label={handleLabel}
    aria-describedby={id}
    aria-haspopup={onHandleClick ? "menu" : undefined}
    aria-expanded={onHandleClick ? expanded : undefined}
    onclick={onHandleClick}
    {@attach tooltip(dragged || expanded ? null : handleHint)}
    {@attach drag}
  >
    <Icon icon={IconGripVertical} size="md" />
  </span>
{/snippet}

<svelte:element
  this={as}
  bind:this={
    () => element,
    (value) => {
      element = value;
      if (!handle) handleRef = value;
    }
  }
  role={whole && as !== "li" ? "group" : undefined}
  aria-label={whole && as !== "li" ? item.title : undefined}
  aria-describedby={whole ? id : undefined}
  {...rest}
  class={["draggable", `radius-${radius}`, extraClass]}
  data-dragged={dragged || undefined}
  onclick={handleClick}
  {@attach whole ? drag : undefined}
>
  {@render children({ dragged, handle: handle && !disabled ? grip : undefined })}
  {#if !disabled}
    <span {id} hidden>{instructions}</span>
  {/if}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .draggable {
    @apply min-w-0 focus-ring;
    &:global([data-drag-id]) {
      @apply cursor-grab;
    }
  }

  .radius-md {
    @apply rounded-md;
  }
  .radius-lg {
    @apply rounded-lg;
  }
  .radius-xl {
    @apply rounded-xl;
  }

  .handle {
    @apply inline-flex h-7 w-6 shrink-0 cursor-grab items-center justify-center rounded-md text-content-muted focus-ring;
    @apply transition-colors duration-fast hover:text-content-strong;
  }
</style>
