<script lang="ts" generics="Key extends string">
import { type NotionColor, NotionColorDot } from "#core/integrations";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import { fitInRow } from "../model/changes";

type Item = {
  key: Key;
  name: string;
  /** Notion's. */
  color?: NotionColor;
  /** What sets it apart, e.g. "current". */
  mark?: string;
  /** In a menu only, e.g. its days. */
  detail?: string;
};

/** What to set a value of the selected tickets to: next to each other if there's room, else in a menu. */
type ChoiceRowProps = {
  label: string;
  items: readonly Item[];
  /** Bindable. `null` to keep the value: picking the same one again. */
  picked: Key | null;
  /** The width it can take, in pixels. */
  room: number;
};
let { label, items, picked = $bindable(), room }: ChoiceRowProps = $props();

const pickedItem = $derived(items.find(({ key }) => key === picked));
const isInline = $derived(
  fitInRow(
    items.map(({ name, mark = "" }) => name + mark),
    label,
    room,
  ),
);
const toggle = (key: Key) => (picked = key === picked ? null : key);
</script>

{#snippet content({ name, color, mark }: Item)}
  {#if color}
    <NotionColorDot {color} />
  {/if}
  {name}
  {#if mark}
    <span class="mark">{mark}</span>
  {/if}
{/snippet}

{#if isInline}
  <div class="row" role="group" aria-label={label}>
    <span class="label" aria-hidden="true">{label}</span>
    {#each items as item (item.key)}
      <button
        type="button"
        class="item"
        aria-pressed={item.key === picked}
        onclick={() => toggle(item.key)}
      >
        {@render content(item)}
      </button>
    {/each}
  </div>
{:else}
  <Dropdown>
    <DropdownSelect none={!pickedItem} class="min-w-0 max-w-56">
      {#snippet leading()}
        <span class="label">{label}</span>
        {#if pickedItem?.color}
          <NotionColorDot color={pickedItem.color} />
        {/if}
      {/snippet}
      {pickedItem?.name ?? "Choose"}
    </DropdownSelect>
    <DropdownMenu keepOpenOnClick={false}>
      {#each items as item (item.key)}
        <DropdownItem
          selected={item.key === picked}
          onclick={() => toggle(item.key)}
        >
          <span class="in-menu">
            {@render content(item)}
            {#if item.detail}
              <span class="detail">{item.detail}</span>
            {/if}
          </span>
        </DropdownItem>
      {/each}
    </DropdownMenu>
  </Dropdown>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .row {
    @apply flex items-center gap-1.5;

    > .label {
      @apply mr-1 min-w-(--label-width,0);
    }
  }

  .label {
    @apply shrink-0 text-sm/6 text-slate-300;
  }

  .item {
    @apply inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-md border border-slate-500 px-2.5 py-0.75;
    @apply text-sm/5 text-slate-200 transition-colors hover:border-slate-400 hover:bg-white/5;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-blue-500;

    &[aria-pressed="true"] {
      @apply border-pink-300 bg-pink-400/20 text-white;
    }
  }

  .mark {
    @apply text-xs/5 text-slate-300;
  }

  .in-menu {
    @apply inline-flex min-w-0 items-center gap-1.5;
  }

  .detail {
    @apply ml-1 text-white/50;
  }
</style>
