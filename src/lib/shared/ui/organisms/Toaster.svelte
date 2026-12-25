<script lang="ts">
import { cubicOut } from "svelte/easing";
import { prefersReducedMotion } from "svelte/motion";
import { fade, fly } from "svelte/transition";
import { toasts as appToasts, type Toasts } from "../../utils/toasts.svelte";
import Toast from "./Toast.svelte";

/**
 * The temporary messages, at the bottom of the window. Paused while pointed at or focused, so that an action stays in
 * reach. F6 goes to the last one, from anywhere: F6 again or Escape goes back.
 */
type ToasterProps = {
  /** Those of the application by default. */
  toasts?: Toasts;
};
const { toasts = appToasts }: ToasterProps = $props();

let section = $state<HTMLElement>();
/** By the ID of their toast. */
const elements: Record<number, HTMLDivElement | undefined> = $state({});
/** What had the focus before the toasts. */
let origin: HTMLElement | null = null;

const hasFocus = () => !!section?.contains(document.activeElement);

const enter = () => {
  const last = toasts.items.at(-1);
  if (!last) return false;
  const from = document.activeElement;
  // Not always possible: a modal keeps the focus in it
  elements[last.id]?.focus();
  if (!hasFocus()) return false;
  origin = from instanceof HTMLElement ? from : null;
  return true;
};

const goBack = () => {
  if (origin?.isConnected && origin !== document.body) origin.focus();
  // It's gone, or there was none
  if (hasFocus()) (document.activeElement as HTMLElement).blur();
  origin = null;
};

/** Before the toast `id` goes away with the focus: to the one after it, or before it, else back to the page. */
const leave = (id: number) => {
  if (!elements[id]?.contains(document.activeElement)) return;
  const index = toasts.items.findIndex((toast) => toast.id === id);
  const next = toasts.items[index + 1] ?? toasts.items[index - 1];
  if (next) elements[next.id]?.focus();
  else goBack();
};
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key !== "F6" || event.isComposing || event.defaultPrevented)
      return;
    if (hasFocus()) goBack();
    else if (!enter()) return;
    event.preventDefault();
  }}
/>

<!-- The keys are those of its buttons: they only come to it -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section
  bind:this={section}
  class="toaster"
  aria-label="Notifications"
  onpointerenter={() => toasts.pause()}
  onpointerleave={() => {
    if (!hasFocus()) toasts.resume();
  }}
  onfocusin={() => toasts.pause()}
  onfocusout={(event) => {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
      toasts.resume();
    }
  }}
  onkeydown={(event) => {
    if (event.key !== "Escape" || event.isComposing) return;
    event.preventDefault();
    event.stopPropagation();
    goBack();
  }}
>
  {#each toasts.items as { id, message, tone, action } (id)}
    <div
      class="item"
      in:fly={{
        y: 16,
        duration: prefersReducedMotion.current ? 0 : 200,
        easing: cubicOut,
      }}
      out:fade={{ duration: prefersReducedMotion.current ? 0 : 150 }}
    >
      <Toast
        bind:ref={elements[id]}
        {message}
        tone={tone === "error" ? "danger" : "neutral"}
        action={action && {
          label: action.label,
          onClick: () => {
            leave(id);
            toasts.act(id);
          },
        }}
        onDismiss={() => {
          leave(id);
          toasts.dismiss(id);
        }}
      />
    </div>
  {/each}
</section>

<style lang="postcss">
  @reference "../theme.css";

  .toaster {
    /* Over everything, centered at the bottom; only the toasts catch the pointer */
    @apply pointer-events-none fixed inset-x-0 bottom-5 z-toast flex flex-col items-center gap-2 px-4;
    /* Centered on the page's content rather than the window: past the side panel, as wide as `Sidebar` makes it */
    @apply transition-[left] duration-slow ease-emphasized;
    :global(body:has([data-sidebar="expanded"])) & {
      @apply left-64;
    }
    :global(body:has([data-sidebar="collapsed"])) & {
      @apply left-[calc(--spacing(15)+1px)];
    }
  }

  .item {
    @apply pointer-events-auto max-w-full;
  }
</style>
