<script lang="ts" module>
import type { Snippet } from "svelte";
import type { Attachment } from "svelte/attachments";
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import type { Content } from "../props";

/** Attributes making a button show the panel, to spread onto it. */
export type HoverCardTriggerAttributes = Pick<
  HTMLButtonAttributes,
  "aria-haspopup" | "aria-expanded" | "aria-controls" | "onclick"
> & { [key: symbol]: Attachment<HTMLButtonElement> };

export type HoverCardProps = {
  /** Bindable: e.g. set to `false` once a link in it is followed. */
  open?: boolean;
  /** What shows it, by hovering or activating it: an `IconButton` without its tooltip, a `Button`... */
  trigger: Snippet<[HoverCardTriggerAttributes]>;
  /** Names the panel. */
  label: string;
  /** Stays in view while its content scrolls: a plain text is its title. */
  header?: Content;
  /** Likewise, after a line. */
  footer?: Snippet;
  /** Widths of 320 and 400px. `content` is as wide as its content. */
  size?: "sm" | "md" | "content";
  /** For the placement of its trigger only. */
  class?: ClassValue;
  /** Only rendered while it's shown. Receives the element it scrolls in. */
  children: Snippet<[scroller: HTMLElement | undefined]>;
};
</script>

<script lang="ts">
  import { createAttachmentKey } from "svelte/attachments";
  import Heading from "../atoms/Heading.svelte";
  import { HoverPopover } from "../behaviors/hoverPopover.svelte";
  import ScrollArea from "../wrappers/ScrollArea.svelte";

  /** A panel that hovering its trigger shows, for a preview of what it stands for. With the keyboard, Enter shows it. */
  let {
    open = $bindable(false),
    trigger,
    label,
    header,
    footer,
    size = "sm",
    class: extraClass,
    children,
  }: HoverCardProps = $props();

  const id = $props.id();
  let scroller = $state<HTMLDivElement>();

  const popover = new HoverPopover({
    get open() {
      return open;
    },
    set open(value) {
      open = value;
    },
  });

  const ref = createAttachmentKey();
  const attachTrigger: Attachment<HTMLButtonElement> = (element) => {
    popover.button = element;
    return () => {
      if (popover.button === element) popover.button = undefined;
    };
  };
  const attributes = $derived<HoverCardTriggerAttributes>({
    "aria-haspopup": "dialog",
    "aria-expanded": open,
    "aria-controls": id,
    onclick: popover.onclick,
    [ref]: attachTrigger,
  });
</script>

<span
  class={["group", extraClass]}
  role="presentation"
  onpointerenter={popover.onpointerenter}
  onpointerleave={popover.onpointerleave}
>
  {@render trigger(attributes)}
  <div
    bind:this={popover.panel}
    {id}
    popover="manual"
    role="dialog"
    aria-label={label}
    class={["panel", size]}
  >
    {#if open}
      {#if header}
        <header>
          {#if typeof header === "string"}
            <Heading level={2} size="caption">{header}</Heading>
          {:else}
            {@render header()}
          {/if}
        </header>
      {/if}
      <!-- What's long scrolls within, rather than growing past the window -->
      <ScrollArea bind:ref={scroller} contained padding="md" class="max-h-66">
        {@render children(scroller)}
      </ScrollArea>
      {#if footer}
        <footer>{@render footer()}</footer>
      {/if}
    {/if}
  </div>
</span>

<style lang="postcss">
  @reference "../theme.css";

  .group {
    @apply inline-flex shrink-0;
  }

  /* As `Popover` */
  .panel {
    /* Reset popover defaults: positioned by script */
    @apply inset-auto m-0 overflow-hidden p-0;
    @apply max-h-[calc(100dvh-1rem)] max-w-[calc(100vw-1rem)] flex-col;
    @apply rounded-xl text-body surface-overlay;
    @apply transition-opacity duration-fast ease-out starting:opacity-0;

    /* Only while shown: a display set otherwise would override the browser's hiding of closed popovers */
    &:popover-open {
      @apply flex;
    }
  }

  .sm {
    @apply w-80;
  }
  .md {
    @apply w-100;
  }
  .content {
    @apply w-max max-w-80;
  }

  header {
    @apply -mb-1 shrink-0 px-3 pt-3;
  }

  footer {
    @apply shrink-0 border-t border-line px-3 py-2;
  }
</style>
