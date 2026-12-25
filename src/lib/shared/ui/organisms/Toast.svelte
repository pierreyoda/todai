<script lang="ts" module>
import type { HTMLAttributes } from "svelte/elements";
import type { Tone } from "../props";

export type ToastProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style"
> & {
  message: string;
  /** `danger` for what failed: screen readers then say it at once. */
  tone?: Tone;
  /** What it offers to do about it, e.g. undo it. */
  action?: { label: string; onClick: () => void };
  onDismiss?: () => void;
  /** Bindable: its element, which can take the focus. */
  ref?: HTMLDivElement;
};
</script>

<script lang="ts">
  import Icon from "../atoms/Icon.svelte";
  import IconButton from "../atoms/IconButton.svelte";
  import IconCheckCircle from "../icons/IconCheckCircle.svelte";
  import IconExclamationTriangle from "../icons/IconExclamationTriangle.svelte";
  import IconInformationCircle from "../icons/IconInformationCircle.svelte";
  import IconXMark from "../icons/IconXMark.svelte";
  import { colorOf } from "../props";

  /** One temporary message: `Toaster` shows those of the application. */
  let {
    message,
    tone = "neutral",
    action,
    onDismiss,
    ref = $bindable(),
    ...rest
  }: ToastProps = $props();

  const ICONS = {
    neutral: undefined,
    accent: undefined,
    info: IconInformationCircle,
    success: IconCheckCircle,
    warning: IconExclamationTriangle,
    danger: IconExclamationTriangle,
  };
  const icon = $derived(ICONS[tone]);
</script>

<!-- Focused by script only, for its message to be read again before its buttons -->
<div
  bind:this={ref}
  role={tone === "danger" ? "alert" : "status"}
  tabindex="-1"
  {...rest}
  class={["toast", tone !== "neutral" && "toned"]}
  style:--tone={colorOf({ tone })}
>
  {#if icon}
    <Icon {icon} {tone} class="shrink-0" />
  {/if}
  <p class="message" title={message}>{message}</p>
  {#if action}
    <button type="button" class="action" onclick={action.onClick}>
      {action.label}
    </button>
  {/if}
  {#if onDismiss}
    <IconButton
      icon={IconXMark}
      label="Dismiss"
      size="xs"
      hideTooltip
      onclick={onDismiss}
    />
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .toast {
    @apply flex max-w-md min-w-72 items-center gap-3 rounded-xl py-2 pr-2 pl-4 surface-overlay focus-ring;
  }

  .toned {
    border-color: color-mix(in oklab, var(--tone) 30%, transparent);
  }

  .message {
    @apply min-w-0 flex-1 truncate text-body text-content-strong;
  }

  .action {
    @apply shrink-0 cursor-pointer rounded-md px-2 py-1 text-body font-semibold text-accent focus-ring;
    @apply transition-colors duration-fast hover:bg-fill hover:text-content-strong;
  }
</style>
