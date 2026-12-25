<script lang="ts">
import type { Attachment } from "svelte/attachments";

import Dot from "../atoms/Dot.svelte";
import Icon from "../atoms/Icon.svelte";
import Text from "../atoms/Text.svelte";
import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
import type { Combobox } from "../behaviors/combobox.svelte";
import IconCheck from "../icons/IconCheck.svelte";
import IconPlus from "../icons/IconPlus.svelte";
import Popover from "./Popover.svelte";

/** The list of `FieldCombobox` and `FieldTokens`, which keep the focus. */
type ComboboxListProps = {
  combobox: Combobox;
  /** The field that it's under, as wide as it. */
  anchor?: HTMLElement;
  label: string;
  /** The value that has a mark. */
  selected?: string | null;
  searching: boolean;
  /** Shown when there is nothing to pick. */
  emptyText: string;
  searchingText: string;
  createLabel: (typed: string) => string;
};
const {
  combobox,
  anchor,
  label,
  selected = null,
  searching,
  emptyText,
  searchingText,
  createLabel,
}: ComboboxListProps = $props();

const count = $derived(combobox.items.length);
/** Their labels stay aligned if only some have one. */
const hasColors = $derived(combobox.items.some(({ color }) => color));
const note = $derived.by(() => {
  if (searching) return searchingText;
  return count === 0 ? emptyText : null;
});

const keepInView = (isActive: boolean): Attachment<HTMLElement> => {
  return (element) => {
    if (isActive) element.scrollIntoView({ block: "nearest" });
  };
};
</script>

<!-- The list itself is in the panel: next to it, what tells that there is nothing isn't an option -->
<Popover
  bind:open={combobox.open}
  {anchor}
  manual
  size="anchor"
  padding="none"
  role={undefined}
  tabindex={undefined}
>
  {#if count > 0}
    <div role="listbox" id={combobox.listId} aria-label={label} class="list">
      {#each combobox.items as item, index (item.value)}
        <!-- svelte-ignore a11y_click_events_have_key_events: the input handles the keys -->
        <!-- svelte-ignore a11y_interactive_supports_focus: the input keeps the focus, and tells which one is active -->
        <div
          role="option"
          id={combobox.itemId(index)}
          aria-selected={selected === null
            ? index === combobox.active
            : item.value === selected}
          aria-disabled={item.disabled || undefined}
          class={["option", index === combobox.active && "active"]}
          onpointerdown={(event) => event.preventDefault()}
          onmousedown={(event) => event.preventDefault()}
          onpointermove={() => combobox.highlight(index)}
          onclick={() => combobox.pick(item)}
          {@attach keepInView(index === combobox.active)}
        >
          {#if item.isNew}
            <span class="icon"><Icon icon={IconPlus} /></span>
          {:else if hasColors}
            <span class="icon">
              {#if item.color}<Dot color={item.color} />{/if}
            </span>
          {/if}
          <span class="label">
            {item.isNew ? createLabel(item.label) : item.label}
          </span>
          {#if item.detail}<span class="detail">{item.detail}</span>{/if}
          {#if selected !== null && item.value === selected}
            <span class="mark"><Icon icon={IconCheck} /></span>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
  {#if note}
    <div class="note" aria-hidden="true">
      <Text size="small" level="muted">{note}</Text>
    </div>
  {/if}
</Popover>
<VisuallyHidden role="status">
  {#if combobox.open}{note ?? (count === 1 ? "1 result" : `${count} results`)}{/if}
</VisuallyHidden>

<style lang="postcss">
  @reference "../theme.css";

  .list {
    @apply max-h-72 overflow-y-auto overscroll-contain p-1;
  }

  /* As a `DropdownItem` */
  .option {
    @apply flex cursor-default items-center gap-3 rounded-lg px-3 py-1.5 text-control text-content-strong select-none;
    @apply aria-disabled:cursor-not-allowed aria-disabled:opacity-50;
  }

  .active {
    --color-content-muted: var(--color-content-on-solid);
    --color-accent: var(--color-content-on-solid);
    @apply bg-selection text-content-on-solid;
  }

  .icon {
    @apply inline-flex min-w-4 shrink-0 items-center justify-center text-content-muted;
  }

  .label {
    @apply min-w-0 flex-1 truncate;
  }

  .detail {
    @apply shrink-0 text-small text-content-muted;
  }

  .mark {
    @apply inline-flex shrink-0 text-accent;
  }

  .note {
    @apply px-4 py-3;
  }
</style>
