<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import Button from "../atoms/Button.svelte";
import IconTile from "../atoms/IconTile.svelte";
import IconArrowPath from "../icons/IconArrowPath.svelte";
import IconExclamationTriangle from "../icons/IconExclamationTriangle.svelte";
import type { Content } from "../props";

/** A screen that can't load: `ErrorBanner` is for an action that failed. */
type ErrorStateProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style" | "title"
> & {
  /** What can't load, e.g. "Could not load the note". */
  title: string;
  /** Why, or what to do about it. */
  detail?: Content;
  /** Adds a button to load it again. */
  onRetry?: () => void;
  retryLabel?: string;
  /** While it loads again. */
  pending?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  title,
  detail,
  onRetry,
  retryLabel = "Try again",
  pending = false,
  class: extraClass,
  ...rest
}: ErrorStateProps = $props();
</script>

<div role="alert" {...rest} class={["failure", extraClass]}>
  <IconTile
    icon={IconExclamationTriangle}
    tone="danger"
    shape="circle"
    size="lg"
    class="mb-1"
  />
  <p class="title">{title}</p>
  {#if detail}
    <p class="detail">
      {#if typeof detail === "string"}{detail}{:else}{@render detail()}{/if}
    </p>
  {/if}
  {#if onRetry}
    <Button
      variant="secondary"
      size="sm"
      icon={IconArrowPath}
      class="mt-2"
      {pending}
      onclick={onRetry}
    >
      {retryLabel}
    </Button>
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .failure {
    @apply flex min-w-0 grow flex-col items-center justify-center gap-2 self-stretch p-8 text-center;
  }

  .title {
    @apply max-w-md text-control font-semibold text-content-strong;
  }

  /* Messages hold paths: wrapped anywhere rather than overflowing */
  .detail {
    @apply max-w-md text-body wrap-anywhere text-content-muted;
  }
</style>
