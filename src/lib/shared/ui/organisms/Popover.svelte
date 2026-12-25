<script lang="ts" module>
import type { Snippet } from "svelte";
import type { Attachment } from "svelte/attachments";
import type {
  ClassValue,
  HTMLAttributes,
  HTMLButtonAttributes,
} from "svelte/elements";
import type { Placement } from "../behaviors/positioning";
import type { Content, Space } from "../props";

/** Attributes making a button toggle the panel, to spread onto it. */
export type PopoverTriggerAttributes = Pick<
  HTMLButtonAttributes,
  | "aria-haspopup"
  | "aria-expanded"
  | "aria-controls"
  | "onpointerdown"
  | "onclick"
> & { [key: symbol]: Attachment<HTMLElement> };

/** The native attributes go to its panel. */
export type PopoverProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style" | "children" | "popover"
> & {
  /** Bindable. */
  open?: boolean;
  /** What opens it: a `Button`, an `IconButton`... that receives the given attributes. */
  trigger?: Snippet<[PopoverTriggerAttributes]>;
  /** In place of `trigger`, when the parent sets `open`: what it's shown next to, and gives the focus back to. */
  anchor?: HTMLElement;
  /** Flipped when it would overflow the window. */
  placement?: Placement;
  /** Widths of 320, 400 and 512px. `content` is as wide as its content, and `anchor` as what it's shown next to. */
  size?: "sm" | "md" | "lg" | "content" | "anchor";
  /** Names it, unless its header does. */
  label?: string;
  /** Stays in view while its content scrolls: a plain text is its title. */
  header?: Content;
  /** Likewise, after a line. */
  footer?: Snippet;
  /** Around its content. */
  padding?: Space;
  /**
   * Only opened and closed by `open`, without ever taking the focus: for the suggestions of a field, which keeps the
   * focus and handles the keys.
   */
  manual?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Only rendered while it's open. */
  children: Snippet;
};
</script>

<script lang="ts">
  import { createAttachmentKey } from "svelte/attachments";
  import Heading from "../atoms/Heading.svelte";
  import { keepPlaced, placeNextTo } from "../behaviors/positioning";
  import ScrollArea from "../wrappers/ScrollArea.svelte";

  /**
   * A panel that a click opens, over the rest: closed by clicking elsewhere, by Escape, or once the focus leaves it.
   *
   * It takes the focus, or gives it to what has `autofocus` in it. Close it before opening a modal: WebKit's
   * `showModal()` hides it without telling, and it couldn't be opened again.
   *
   * ```svelte
   * <Popover header="Shortcuts">
   *   {#snippet trigger(attributes)}
   *     <IconButton icon={IconQuestionMarkCircle} label="Shortcuts" {...attributes} />
   *   {/snippet}
   *   …
   * </Popover>
   * ```
   */
  let {
    open = $bindable(false),
    trigger,
    anchor,
    placement = "bottom-start",
    size = "md",
    label,
    header,
    footer,
    padding = "md",
    manual = false,
    id: givenId,
    class: extraClass,
    children,
    ...rest
  }: PopoverProps = $props();

  const uid = $props.id();
  const id = $derived(givenId ?? uid);
  const headerId = `${uid}-header`;

  let triggerEl = $state<HTMLElement>();
  let panel = $state<HTMLDivElement>();
  const target = $derived(anchor ?? triggerEl);

  const isShown = () => !!panel?.matches(":popover-open");

  const place = () => {
    if (!panel || !target) return;
    if (size === "anchor")
      panel.style.width = `${target.getBoundingClientRect().width}px`;
    placeNextTo(panel, target, { placement, offset: 6 });
  };

  $effect(() => {
    if (!open || !panel) return;
    if (!isShown()) {
      // `source` makes the target part of the panel for light dismiss, where supported
      panel.showPopover({ source: target });
      // Positioned in the same task as the opening, so it never paints at the default position
      place();
      if (!manual && !panel.contains(document.activeElement))
        panel.focus({ preventScroll: true });
    }
    return keepPlaced(panel, place);
  });
  // Before its content goes, and the focus with it
  $effect.pre(() => {
    if (!open && isShown()) panel?.hidePopover();
  });

  /** Whether the focus was within when it closed: then given back to its target. */
  let hadFocus = false;

  const onbeforetoggle = (event: ToggleEvent) => {
    if (event.newState === "closed")
      hadFocus = !!panel?.contains(document.activeElement);
  };
  const ontoggle = () => {
    open = isShown();
    if (open || !hadFocus) return;
    hadFocus = false;
    // Unless the user moved it elsewhere, e.g. by clicking a field
    const focused = document.activeElement;
    if (!focused || focused === document.body || panel?.contains(focused))
      target?.focus({ preventScroll: true });
  };
  const onfocusout = ({ relatedTarget }: FocusEvent) => {
    if (manual || !(relatedTarget instanceof Node)) return;
    if (!panel?.contains(relatedTarget) && !target?.contains(relatedTarget))
      open = false;
  };

  let wasOpenOnPointerDown = false;
  const onpointerdown = () => (wasOpenOnPointerDown = isShown());
  const onclick = (event: MouseEvent) => {
    // `detail` is 0 for clicks triggered by the keyboard. Otherwise, pressing the button may have closed it already
    open = !(event.detail === 0 ? isShown() : wasOpenOnPointerDown);
    wasOpenOnPointerDown = false;
  };
  const ref = createAttachmentKey();
  const attachTrigger: Attachment<HTMLElement> = (element) => {
    triggerEl = element;
    return () => {
      if (triggerEl === element) triggerEl = undefined;
    };
  };
  const attributes = $derived<PopoverTriggerAttributes>({
    "aria-haspopup": "dialog",
    "aria-expanded": open,
    "aria-controls": id,
    onpointerdown,
    onclick,
    [ref]: attachTrigger,
  });
</script>

{@render trigger?.(attributes)}
<div
  role="dialog"
  tabindex="-1"
  aria-label={label}
  aria-labelledby={!label && header ? headerId : undefined}
  {id}
  {...rest}
  bind:this={panel}
  popover={manual ? "manual" : "auto"}
  class={["popover", size, extraClass]}
  {onbeforetoggle}
  {ontoggle}
  {onfocusout}
>
  {#if open}
    {#if header}
      <header id={headerId} class={[padding === "none" && "apart"]}>
        {#if typeof header === "string"}
          <Heading level={2} size="caption">{header}</Heading>
        {:else}
          {@render header()}
        {/if}
      </header>
    {/if}
    <!-- Not in the way of Tab when the focus stays in a field -->
    <ScrollArea contained {padding} {...manual && { tabindex: -1 }}>
      {@render children()}
    </ScrollArea>
    {#if footer}
      <footer>{@render footer()}</footer>
    {/if}
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .popover {
    /* Reset popover defaults: positioned by script */
    @apply inset-auto m-0 overflow-hidden p-0;
    /* Sizing: scrolls when taller than the viewport */
    @apply max-h-[calc(100dvh-1rem)] max-w-[calc(100vw-1rem)] flex-col;
    @apply rounded-xl text-body surface-overlay;
    @apply transition-opacity duration-fast ease-out focus:outline-hidden starting:opacity-0;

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
  .lg {
    @apply w-128;
  }
  .content {
    @apply w-max max-w-80;
  }

  header {
    @apply -mb-1 shrink-0 px-3 pt-3;
    &.apart {
      @apply mb-0 pb-2;
    }
  }

  footer {
    @apply shrink-0 border-t border-line px-3 py-2;
  }
</style>
