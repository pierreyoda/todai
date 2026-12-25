<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { TreeNode, TreeRow } from "./tree";

/** The native attributes go to the tree itself. */
export type TreeListProps<Item> = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  items: readonly TreeNode<Item>[];
  /** Its name, for screen readers. */
  label: string;
  /** Bindable: the IDs of the open items. */
  expanded?: readonly string[];
  /** Bindable: the ID of the selected item. */
  selected?: string | null;
  /** Once an item is pressed. Without it, pressing an item opens or closes it. */
  onSelect?: (item: TreeNode<Item>) => void;
  /** Before the label of an item, e.g. a dot. */
  leading?: Snippet<[item: TreeNode<Item>]>;
  /** At the end of its row: only to read, as the keys are those of the tree. */
  trailing?: Snippet<[item: TreeNode<Item>]>;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts" generics="Item extends object">
  import Icon from "../atoms/Icon.svelte";
  import IconChevronRight from "../icons/IconChevronRight.svelte";
  import { treeAction, visibleRows } from "./tree";

  /** A hierarchy, whose items open and close: a single stop of the Tab key, where the arrows move. */
  let {
    items,
    label,
    expanded = $bindable([]),
    selected = $bindable(null),
    onSelect,
    leading,
    trailing,
    class: extraClass,
    ...rest
  }: TreeListProps<Item> = $props();

  let tree = $state<HTMLElement>();
  const rows = $derived(visibleRows(items, expanded));
  /** Where the focus was last. */
  let focusedId = $state<string | null>(null);
  /** Where Tab enters: always in view, even once the item that had the focus isn't. */
  const stopId = $derived(
    [focusedId, selected].find((id) =>
      rows.some(({ node }) => node.id === id),
    ) ?? rows[0]?.node.id,
  );

  const toggle = (id: string) => {
    expanded = expanded.includes(id)
      ? expanded.filter((other) => other !== id)
      : [...expanded, id];
  };

  const press = ({ node, hasChildren }: TreeRow<Item>) => {
    if (onSelect) {
      selected = node.id;
      onSelect(node);
    } else if (hasChildren) toggle(node.id);
  };

  const onkeydown = (event: KeyboardEvent, index: number) => {
    if (event.isComposing || event.altKey || event.ctrlKey || event.metaKey) {
      return;
    }
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      press(rows[index]);
      return;
    }
    const action = treeAction(event.key, index, rows);
    if (!action) return;
    // Nor does it scroll the page
    event.preventDefault();
    if (action.type === "focus") {
      tree
        ?.querySelectorAll<HTMLElement>(':scope > [role="treeitem"]')
        [action.index]?.focus();
    } else toggle(action.id);
  };
</script>

<ul
  bind:this={tree}
  {...rest}
  class={["tree", extraClass]}
  role="tree"
  aria-label={label}
>
  {#each rows as row, index (row.node.id)}
    {@const { node, level, hasChildren, isExpanded } = row}
    <li
      class={["item", selected === node.id && "selected"]}
      style:--level={level - 1}
      role="treeitem"
      tabindex={node.id === stopId ? 0 : -1}
      aria-level={level}
      aria-posinset={row.position}
      aria-setsize={row.siblings}
      aria-expanded={hasChildren ? isExpanded : undefined}
      aria-selected={selected === node.id}
      onfocus={() => (focusedId = node.id)}
      onclick={() => press(row)}
      onkeydown={(event) => onkeydown(event, index)}
    >
      <!-- For the pointer only: the arrows do it from the keyboard -->
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <span
        class={["chevron", isExpanded && "open"]}
        onclick={(event) => {
          if (!hasChildren) return;
          event.stopPropagation();
          toggle(node.id);
        }}
      >
        {#if hasChildren}<Icon icon={IconChevronRight} size="xs" />{/if}
      </span>
      {@render leading?.(node)}
      <span class="label" title={node.label}>{node.label}</span>
      {#if trailing}
        <span class="trailing">{@render trailing(node)}</span>
      {/if}
    </li>
  {/each}
</ul>

<style lang="postcss">
  @reference "../theme.css";

  .tree {
    @apply flex min-w-0 flex-col;
  }

  .item {
    @apply flex min-w-0 shrink-0 cursor-pointer items-center gap-2 rounded-lg py-1 pr-2 select-none focus-ring-inset;
    @apply transition-colors duration-fast hover:bg-fill;
    /* As deep as its level */
    padding-left: calc(--spacing(1) + var(--level) * --spacing(5));
  }

  .selected,
  .selected:hover {
    @apply bg-fill-strong;
  }

  .chevron {
    @apply -mr-1 grid size-6 shrink-0 place-items-center rounded-md text-content-muted;
    > :global(*) {
      @apply transition-transform duration-fast;
    }
    &.open > :global(*) {
      @apply rotate-90;
    }
    &:not(:empty):hover {
      @apply text-content-strong;
    }
  }

  .label {
    @apply min-w-0 flex-1 truncate text-control text-content-strong;
  }

  .trailing {
    @apply flex shrink-0 items-center gap-2 text-small text-content;
  }
</style>
