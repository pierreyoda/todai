<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content, Tone } from "../props";

/** What to do about a message. */
export type MessageAction = {
  label: string;
  /** For screen readers, if the label isn't enough among others alike: it must contain it. */
  description?: string;
  onClick: () => void;
  disabled?: boolean;
  pending?: boolean;
};

export type InlineMessageProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style" | "title"
> & {
  /** More about it, or all of it without a title. */
  children?: Snippet;
  tone?: Exclude<Tone, "neutral" | "accent">;
  title?: Content;
  /** A button, or some markup for other actions. */
  action?: MessageAction | Snippet;
  /** `plain` has no background: only an icon and its words, e.g. under a field or in a list. */
  variant?: "tinted" | "plain";
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import Button from "../atoms/Button.svelte";
  import Icon from "../atoms/Icon.svelte";
  import IconCheckCircle from "../icons/IconCheckCircle.svelte";
  import IconExclamationTriangle from "../icons/IconExclamationTriangle.svelte";
  import IconInformationCircle from "../icons/IconInformationCircle.svelte";
  import { colorOf } from "../props";

  /** A message near its cause. Screen readers say it without moving the focus, at once if something is wrong. */
  const {
    children,
    tone = "info",
    title,
    action,
    variant = "tinted",
    class: extraClass,
    ...rest
  }: InlineMessageProps = $props();

  const ICONS = {
    info: IconInformationCircle,
    success: IconCheckCircle,
    warning: IconExclamationTriangle,
    danger: IconExclamationTriangle,
  };
</script>

<div
  role={tone === "danger" ? "alert" : "status"}
  {...rest}
  class={["message", variant, extraClass]}
  style:--tone={colorOf({ tone })}
>
  <span class="icon"><Icon icon={ICONS[tone]} /></span>
  <div class="content">
    {#if title}
      <p class="title">
        {#if typeof title === "string"}{title}{:else}{@render title()}{/if}
      </p>
    {/if}
    {#if children}
      <div class={["text", !title && "alone"]}>{@render children()}</div>
    {/if}
    {#if typeof action === "function"}
      <div class="actions">{@render action()}</div>
    {/if}
  </div>
  {#if action && typeof action !== "function"}
    <Button
      variant="secondary"
      size="xs"
      aria-label={action.description}
      disabled={action.disabled}
      pending={action.pending}
      onclick={action.onClick}
    >
      {action.label}
    </Button>
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .message {
    @apply flex min-w-0 items-start gap-2 text-body;
  }

  .tinted {
    @apply rounded-xl border p-3;
    border-color: color-mix(in oklab, var(--tone) 30%, transparent);
    background-color: color-mix(in oklab, var(--tone) 10%, transparent);
  }

  /* Centered on the first line */
  .icon {
    @apply inline-flex h-5 shrink-0 items-center;
    color: var(--tone);
  }

  /* Messages hold paths: wrapped anywhere rather than overflowing */
  .content {
    @apply flex min-w-0 flex-1 flex-col gap-1 wrap-anywhere;
  }

  .title {
    @apply font-medium text-content-strong;
  }

  .text {
    @apply text-content;
  }
  .plain .title,
  .plain .text.alone {
    color: var(--tone);
  }

  .actions {
    @apply mt-1 flex flex-wrap items-center gap-2;
  }
</style>
