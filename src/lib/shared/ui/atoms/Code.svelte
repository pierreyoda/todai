<script lang="ts">
import type { Snippet } from "svelte";
import type { Attachment } from "svelte/attachments";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** Some code, a command, the path of a file: what's to be read, or copied, as is. */
type CodeProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  children: Snippet;
  /** On its own lines, rather than in a text. */
  block?: boolean;
  /** Continues on the next line wherever it's too long, e.g. a path. A block scrolls sideways without it. */
  wrap?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  block = false,
  wrap = false,
  class: extraClass,
  ...rest
}: CodeProps = $props();

/** Whether a part of the block is hidden: it then takes the focus, for the arrows to scroll it. */
let overflows = $state(false);
const watchOverflow: Attachment<HTMLElement> = (element) => {
  const measure = () => {
    overflows = element.scrollWidth > element.clientWidth;
  };
  const observer = new ResizeObserver(measure);
  observer.observe(element);
  // The block keeps its size when its code changes
  for (const child of element.children) observer.observe(child);
  return () => observer.disconnect();
};

/** In pixels, for a press of an arrow. */
const STEP = 40;
/** WebKit doesn't always scroll what has the focus by itself. */
const scrollWithKeys = (event: KeyboardEvent & { currentTarget: Element }) => {
  const { currentTarget: element } = event;
  const left = {
    ArrowLeft: element.scrollLeft - STEP,
    ArrowRight: element.scrollLeft + STEP,
    Home: 0,
    End: element.scrollWidth,
  }[event.key];
  if (left === undefined || !overflows) return;
  if (event.metaKey || event.ctrlKey || event.altKey || event.shiftKey) return;
  event.preventDefault();
  element.scrollTo({ left });
};
</script>

{#if block}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (to scroll it with the keyboard) -->
  <pre
    tabindex={overflows ? 0 : undefined}
    onkeydown={scrollWithKeys}
    {...rest}
    class={["block-code", wrap && "wrap", extraClass]}
    {@attach watchOverflow}><code class="content">{@render children()}</code></pre>
{:else}
  <code {...rest} class={["inline-code", wrap && "wrap", extraClass]}
    >{@render children()}</code
  >
{/if}

<style lang="postcss">
  @reference "../theme.css";

  .inline-code {
    @apply rounded-sm bg-fill px-1 py-0.5 font-mono text-small text-content-strong;
    /* With its corners on each line */
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;

    &.wrap {
      @apply break-all;
    }
  }

  .block-code {
    @apply max-w-full overflow-x-auto rounded-lg border border-line bg-fill-subtle p-3 font-mono text-small text-content focus-ring;

    &.wrap {
      @apply break-all whitespace-pre-wrap;
    }
  }

  /* As wide as its longest line, so that its padding is kept at the end of it */
  .content {
    @apply block w-max min-w-full;
    .wrap & {
      @apply w-auto;
    }
  }
</style>
