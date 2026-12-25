<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { IconComponent } from "../props";

export type Tab<Value extends string> = {
  value: Value;
  label: string;
  icon?: IconComponent;
  disabled?: boolean;
};

/** The native attributes go to the list of the tabs. */
export type TabsProps<Value extends string> = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children" | "id"
> & {
  tabs: readonly Tab<Value>[];
  /** Bindable: the tab whose content is shown. */
  value: Value;
  /** What they're for, for screen readers. */
  label: string;
  onChange?: (value: Value) => void;
  /**
   * The content of a tab. Without it, the parent draws the contents wherever they are: elements with the role
   * `tabpanel`, with the IDs given by `tabPanelId` and `tabId`, from the `id` given here.
   */
  panel?: Snippet<[value: Value]>;
  /** Keeps the contents of all the tabs, hidden, so that they don't lose their state. */
  keepPanels?: boolean;
  id?: string;
  size?: "sm" | "md";
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts" generics="Value extends string">
  import Icon from "../atoms/Icon.svelte";
  import { rovingFocus } from "../behaviors/rovingFocus";
  import { tabId, tabPanelId } from "./tabIds";

  /** Some contents in the same place, one at a time: moving to a tab shows its content. */
  const uid = $props.id();
  let {
    tabs,
    value = $bindable(),
    label,
    onChange,
    panel,
    keepPanels = false,
    id = uid,
    size = "sm",
    class: extraClass,
    ...rest
  }: TabsProps<Value> = $props();

  const show = (next: Value) => {
    if (next === value) return;
    value = next;
    onChange?.(next);
  };
</script>

{#snippet list(placement?: ClassValue)}
  <div
    {...rest}
    class={["list", size, placement]}
    role="tablist"
    aria-label={label}
    {@attach rovingFocus({
      items: '[role="tab"]',
      onMove: (tab) => tab.click(),
    })}
  >
    {#each tabs as tab (tab.value)}
      <!-- Only names a content that's there -->
      <button
        type="button"
        role="tab"
        id={tabId(id, tab.value)}
        class="tab"
        disabled={tab.disabled}
        aria-selected={tab.value === value}
        aria-controls={!panel || keepPanels || tab.value === value
          ? tabPanelId(id, tab.value)
          : undefined}
        onclick={() => show(tab.value)}
      >
        {#if tab.icon}<Icon icon={tab.icon} size="sm" />{/if}
        {tab.label}
      </button>
    {/each}
  </div>
{/snippet}

{#if panel}
  <div class={["tabs", extraClass]}>
    {@render list()}
    {#each tabs as tab (tab.value)}
      {#if keepPanels || tab.value === value}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex (as the pattern asks: what it says may have no control) -->
        <div
          id={tabPanelId(id, tab.value)}
          class="panel"
          role="tabpanel"
          tabindex="0"
          aria-labelledby={tabId(id, tab.value)}
          hidden={tab.value !== value}
        >
          {@render panel(tab.value)}
        </div>
      {/if}
    {/each}
  </div>
{:else}
  {@render list(extraClass)}
{/if}

<style lang="postcss">
  @reference "../theme.css";

  .tabs {
    @apply flex min-h-0 min-w-0 flex-col gap-3;
  }

  /* As a segmented control: the tab whose content is shown is lifted */
  .list {
    @apply inline-flex max-w-full shrink-0 gap-0.5 self-start justify-self-start overflow-x-auto rounded-lg border border-line bg-fill p-0.5;
  }

  .tab {
    @apply inline-flex shrink-0 cursor-pointer items-center gap-1.5 rounded-md font-medium whitespace-nowrap text-content-muted focus-ring-inset;
    @apply transition-colors duration-fast hover:text-content-strong;
    @apply disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:text-content-muted;
    .sm > & {
      @apply h-6 px-2.5 text-small;
    }
    .md > & {
      @apply h-7 px-3 text-control;
    }

    &[aria-selected="true"] {
      @apply bg-fill-strong text-content-strong;
      :global(svg) {
        @apply text-accent;
      }
    }
  }

  .panel {
    @apply min-h-0 min-w-0 flex-1 rounded-sm focus-ring;
  }
</style>
