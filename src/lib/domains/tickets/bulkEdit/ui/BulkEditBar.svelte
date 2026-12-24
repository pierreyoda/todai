<script lang="ts">
import { cubicOut } from "svelte/easing";
import { prefersReducedMotion } from "svelte/motion";
import { fly } from "svelte/transition";
import { NotionColorDot } from "#core/integrations";
import Button from "#shared/ui/Button.svelte";
import {
  Dropdown,
  DropdownItem,
  DropdownMenu,
  DropdownSelect,
} from "#shared/ui/dropdown/index.ts";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import type { NotionOption } from "../../links/model/types";
import { fitInBar, MAX_CHANGES } from "../model/changes";
import type { BulkEdit } from "../model/types";
import OptionPill from "./OptionPill.svelte";

/** Floats over the bottom of a list while some of its tickets are selected: picks what to change them to. */
type BulkEditBarProps = {
  /** How many tickets are selected. */
  count: number;
  edit: BulkEdit;
  /** The room that it has, in pixels. */
  width: number;
  onReview: (option: NotionOption) => void;
  /** Picks the options, without any yet. */
  onConfigure: () => void;
  onClear: () => void;
};
const { count, edit, width, onReview, onConfigure, onClear }: BulkEditBarProps =
  $props();

let pickedId = $state<NotionOption["id"] | null>(null);
/** Not one that the settings don't have anymore. */
const picked = $derived(edit.options.find(({ id }) => id === pickedId));
const isTooMany = $derived(count > MAX_CHANGES);
const isInline = $derived(
  fitInBar(
    edit.options.map(({ name }) => name),
    edit.column.name,
    width,
  ),
);
</script>

<div
  class="bar"
  role="group"
  aria-label="With the selected tickets"
  transition:fly={{
    y: 24,
    duration: prefersReducedMotion.current ? 0 : 180,
    easing: cubicOut,
  }}
>
  <span class="count" role="status">{count} selected</span>
  {#if edit.options.length === 0}
    <Button style="outline" size="sm" onclick={onConfigure}>
      Choose the statuses…
    </Button>
  {:else}
    {#if isInline}
      <div class="options" role="group" aria-label={edit.column.name}>
        <span class="column" aria-hidden="true">{edit.column.name}</span>
        {#each edit.options as option (option.id)}
          <button
            type="button"
            class="option"
            aria-pressed={option.id === pickedId}
            onclick={() =>
              (pickedId = option.id === pickedId ? null : option.id)}
          >
            <NotionColorDot color={option.color} />
            {option.name}
          </button>
        {/each}
      </div>
    {:else}
      <Dropdown>
        <DropdownSelect none={!picked} class="min-w-0 max-w-56">
          {#snippet leading()}
            <span class="column">{edit.column.name}</span>
            {#if picked}
              <NotionColorDot color={picked.color} />
            {/if}
          {/snippet}
          {picked?.name ?? "Choose"}
        </DropdownSelect>
        <DropdownMenu keepOpenOnClick={false}>
          {#each edit.options as option (option.id)}
            <DropdownItem
              selected={option.id === pickedId}
              onclick={() => (pickedId = option.id)}
            >
              <OptionPill {option} />
            </DropdownItem>
          {/each}
        </DropdownMenu>
      </Dropdown>
    {/if}
    {#if isTooMany}
      <span class="limit" role="alert">{MAX_CHANGES} at most</span>
    {/if}
    <Button
      size="sm"
      class="shrink-0"
      disabled={!picked || isTooMany}
      onclick={() => picked && onReview(picked)}
    >
      Review…
    </Button>
  {/if}
  <Button
    style="plain"
    size="sm"
    class="shrink-0"
    aria-label="Clear the selection"
    title="Clear the selection (Esc)"
    onclick={onClear}
  >
    <IconXMark class="self-center" />
  </Button>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  /* Centered with its margins rather than a transform, which its transition sets */
  .bar {
    @apply absolute inset-x-3 bottom-4 z-10 mx-auto flex w-max max-w-[calc(100%-1.5rem)] items-center gap-3;
    @apply rounded-xl border border-slate-500 bg-slate-700 py-2 pr-2 pl-4 shadow-xl shadow-slate-950/50;
  }

  .count {
    @apply shrink-0 text-sm/6 font-medium text-white tabular-nums;
  }

  .options {
    @apply flex items-center gap-1.5;
  }

  .column {
    @apply shrink-0 text-sm/6 text-slate-300;
  }

  .options > .column {
    @apply mr-1;
  }

  .option {
    @apply inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-md border border-slate-500 px-2.5 py-0.75;
    @apply text-sm/5 text-slate-200 transition-colors hover:border-slate-400 hover:bg-white/5;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-blue-500;

    &[aria-pressed="true"] {
      @apply border-pink-300 bg-pink-400/20 text-white;
    }
  }

  .limit {
    @apply shrink-0 text-sm/6 text-amber-300;
  }
</style>
