<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";
import type { Content, IconComponent, Tone } from "../props";

export type BannerProps = {
  tone?: Tone;
  icon?: IconComponent;
  title: Content;
  /** After the title, less visible. */
  detail?: Content;
  /** For a detail of more than a few words: under the title. */
  stacked?: boolean;
  /** `sm` is for a notice among others: lower, with a bare icon. */
  size?: "sm" | "md";
  /** Its buttons. */
  actions?: Snippet;
  /** Adds a button to hide it: the parent does it. */
  onDismiss?: () => void;
  /** What this button does, e.g. "Hide until tomorrow". */
  dismissLabel?: string;
  /** What it's about, e.g. a list to pick from. */
  children?: Snippet;
  /** Adds a button that opens and closes this content. */
  collapsible?: boolean;
  /** Bindable: whether this content is shown. By default, unless it's collapsible. */
  open?: boolean;
  openLabel?: string;
  closeLabel?: string;
  /** What went wrong with one of its actions. */
  error?: string;
  /** Names it for screen readers: its title by default, if it's a text. */
  label?: string;
  /** Whether it slides as it comes and goes. */
  animated?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import { prefersReducedMotion } from "svelte/motion";
  import { slide } from "svelte/transition";
  import Button from "../atoms/Button.svelte";
  import Icon from "../atoms/Icon.svelte";
  import IconButton from "../atoms/IconButton.svelte";
  import IconTile from "../atoms/IconTile.svelte";
  import Surface from "../atoms/Surface.svelte";
  import IconChevronDown from "../icons/IconChevronDown.svelte";
  import IconXMark from "../icons/IconXMark.svelte";
  import { colorOf } from "../props";

  /** A message at the top of a screen, with what to do about it. It never takes the focus. */
  let {
    tone = "neutral",
    icon,
    title,
    detail,
    stacked = false,
    size = "md",
    actions,
    onDismiss,
    dismissLabel = "Dismiss",
    children,
    collapsible = false,
    open = $bindable(!collapsible),
    openLabel = "Review",
    closeLabel = "Hide",
    error,
    label = typeof title === "string" ? title : undefined,
    animated = true,
    class: extraClass,
  }: BannerProps = $props();

  const contentId = $props.id();
  /** The one of its icon: a tip or an offer has the accent. */
  const iconTone = $derived(tone === "neutral" ? "accent" : tone);
  const duration = $derived(
    animated && !prefersReducedMotion.current ? 200 : 0,
  );
</script>

{#snippet content(it: Content)}
  {#if typeof it === "string"}{it}{:else}{@render it()}{/if}
{/snippet}

<!-- Something wrong is said at once by screen readers -->
<svelte:element
  this={tone === "danger" ? "div" : "aside"}
  role={tone === "danger" ? "alert" : undefined}
  aria-label={tone === "danger" ? undefined : label}
  class={["banner", extraClass]}
  transition:slide={{ duration }}
>
  <Surface {tone}>
    <div class={["line", size, stacked && "stacked"]}>
      {#if icon && size === "sm"}
        <Icon {icon} size="md" tone={iconTone} class="mx-0.5 shrink-0" />
      {:else if icon}
        <IconTile {icon} tone={iconTone} shape="circle" size="sm" class="mr-1" />
      {/if}
      <div class="text">
        <p
          class="title"
          style:color={tone === "neutral" ? undefined : colorOf({ tone })}
        >
          {@render content(title)}
        </p>
        {#if detail}
          <p class="detail">{@render content(detail)}</p>
        {/if}
      </div>
      {#if collapsible || actions || onDismiss}
        <div class="actions">
          {#if collapsible}
            <Button
              variant="ghost"
              size="sm"
              aria-expanded={open}
              aria-controls={open ? contentId : undefined}
              onclick={() => (open = !open)}
            >
              {open ? closeLabel : openLabel}
              <span class={["chevron", open && "turned"]}>
                <Icon icon={IconChevronDown} />
              </span>
            </Button>
          {/if}
          {@render actions?.()}
          {#if onDismiss}
            <IconButton
              icon={IconXMark}
              label={dismissLabel}
              size="xs"
              onclick={onDismiss}
            />
          {/if}
        </div>
      {/if}
    </div>
    {#if error}
      <p class="error" role="alert">{error}</p>
    {/if}
    {#if children && open}
      <div id={contentId} class="content" transition:slide={{ duration }}>
        {@render children()}
      </div>
    {/if}
  </Surface>
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .banner {
    @apply min-w-0 shrink-0;
  }

  /* Its buttons go under the text when there's no room for them beside it */
  .line {
    @apply flex flex-wrap items-center gap-2;
  }
  .sm {
    @apply py-2 pr-2 pl-3;
  }
  .md {
    @apply px-3 py-2.5;
  }

  .text {
    @apply flex min-w-0 flex-1 basis-60 flex-wrap items-baseline gap-x-1.5 text-body;
  }

  .title {
    @apply font-medium text-content-strong;
  }

  /* Messages hold paths: wrapped anywhere rather than overflowing */
  .detail {
    @apply min-w-0 wrap-anywhere text-content-muted;
  }

  .stacked {
    .text {
      @apply flex-col gap-0.5;
    }
    .detail {
      @apply text-small text-content;
    }
  }

  .actions {
    @apply ml-auto flex shrink-0 flex-wrap items-center justify-end gap-2;
  }

  .chevron {
    @apply inline-flex transition-transform duration-normal;
  }
  .turned {
    @apply rotate-180;
  }

  .content {
    @apply border-t border-line-subtle px-3 py-2;
  }

  .error {
    @apply px-3 pb-2.5 text-body wrap-anywhere text-danger;
  }
</style>
