<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { errorMessage } from "#shared/utils/errors.ts";
import Button from "../atoms/Button.svelte";
import IconExclamationTriangle from "../icons/IconExclamationTriangle.svelte";
import type { MessageAction } from "../molecules/InlineMessage.svelte";
import Banner from "./Banner.svelte";

type ErrorBannerProps = {
  /** What failed, e.g. "Could not import the workspace". */
  title: string;
  /** As thrown: the backend rejects commands with its error message, as a string. */
  error: unknown;
  /** Shown after the error's message, e.g. what happens next. */
  hint?: string;
  /** A button to recover, e.g. "Try again". */
  action?: MessageAction;
  onDismiss?: () => void;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  title,
  error,
  hint,
  action,
  onDismiss,
  class: extraClass,
}: ErrorBannerProps = $props();

const message = $derived(errorMessage(error));
</script>

{#snippet detail()}
  {#if message}
    <span class="message">{message}</span>
  {/if}
  {#if hint}
    <span class="message">{hint}</span>
  {/if}
{/snippet}

{#snippet actions()}
  {#if action}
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
{/snippet}

<!-- Comes with a short shake, to catch the eye, instead of sliding -->
<div class={["error", extraClass]}>
  <Banner
    tone="danger"
    icon={IconExclamationTriangle}
    {title}
    detail={message || hint ? detail : undefined}
    stacked
    actions={action ? actions : undefined}
    {onDismiss}
    animated={false}
  />
</div>

<style lang="postcss">
  @reference "../theme.css";

  .error {
    @apply w-full min-w-0;
    animation:
      enter 0.25s var(--ease-spring),
      shake 0.4s 0.25s ease-in-out;
  }

  .message {
    @apply block;
  }

  @keyframes enter {
    from {
      opacity: 0;
      transform: translateY(-0.25rem) scale(0.98);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  @keyframes shake {
    0%,
    100% {
      transform: translateX(0);
    }
    25% {
      transform: translateX(-3px);
    }
    75% {
      transform: translateX(3px);
    }
  }
</style>
