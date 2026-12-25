<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import IconCheckCircle from "../icons/IconCheckCircle.svelte";
import IconDocumentDuplicate from "../icons/IconDocumentDuplicate.svelte";

/** Copies a short text to the clipboard, e.g. an ID shown next to it. Only an icon, a check for a moment once copied. */
type CopyButtonProps = {
  text: string;
  class?: ClassValue;
};
const { text, class: extraClass }: CopyButtonProps = $props();

/** How long it tells that it's copied. */
const COPIED_MS = 1500;

/** What was just copied: not `text` anymore if it changed since. */
let copied = $state<string>();
let timer: ReturnType<typeof setTimeout> | undefined;
const isCopied = $derived(copied === text);

const copy = async () => {
  const copying = text;
  try {
    await navigator.clipboard.writeText(copying);
  } catch {
    toasts.show(`Could not copy ${copying}`, { tone: "error" });
    return;
  }
  copied = copying;
  clearTimeout(timer);
  timer = setTimeout(() => (copied = undefined), COPIED_MS);
};

$effect(() => () => clearTimeout(timer));
</script>

<button
  type="button"
  class={["copy", isCopied && "copied", extraClass]}
  aria-label={`Copy ${text}`}
  title={`Copy ${text}`}
  onclick={copy}
>
  {#if isCopied}
    <IconCheckCircle />
  {:else}
    <IconDocumentDuplicate />
  {/if}
</button>
<span class="sr-only" role="status">{isCopied ? `Copied ${text}` : ""}</span>

<style lang="postcss">
  @reference "tailwindcss";

  .copy {
    @apply grid size-7 shrink-0 cursor-pointer place-items-center rounded-md text-slate-400 transition-colors hover:bg-white/10 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .copied {
    @apply text-emerald-400 hover:text-emerald-400;
  }
</style>
