<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLDialogAttributes } from "svelte/elements";

/** The native attributes go to its `<dialog>`. */
export type ModalProps = Omit<
  HTMLDialogAttributes,
  "class" | "style" | "children" | "title" | "open" | "onsubmit"
> & {
  /** Bindable. */
  show: boolean;
  /** Also its name, for screen readers. */
  title: string;
  /**
   * `sm` (28rem) fits a question, `md` (32rem) a form or a message. `lg` takes most of the window, up to 64rem × 52rem,
   * for its content to fill: e.g. an editor. `xl` likewise, up to 72rem × 80rem. Its body is then a flex column of
   * bounded height.
   */
  size?: "sm" | "md" | "lg" | "xl";
  /** Next to its title, e.g. a badge or an action. */
  header?: Snippet;
  /** In a column, with 16px between its elements. It scrolls between the title and the actions, always in view. */
  children: Snippet;
  /** Footer buttons, right-aligned: what has the class `mr-auto` stays on the left. */
  actions?: Snippet;
  /**
   * Makes it a form, around its content and its actions, one of which is then its submit button. Its content can't have a
   * form of its own. Given or not once for all: changing it would render the content again.
   */
  onSubmit?: (event: SubmitEvent) => unknown;
  /**
   * Asked before closing it from its close button, its backdrop or Escape: it closes only once this resolves to `true`,
   * e.g. once what's edited in it is saved. Closing it otherwise, by setting `show`, isn't asked.
   */
  onCloseRequest?: () => boolean | Promise<boolean>;
  closeLabel?: string;
  /** Internal: the edge of the window it's on, for `Drawer`. */
  side?: "left" | "right";
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import Heading from "../atoms/Heading.svelte";
  import IconButton from "../atoms/IconButton.svelte";
  import IconXMark from "../icons/IconXMark.svelte";
  import ScrollArea from "../wrappers/ScrollArea.svelte";

  /** A task that stops the rest of the screen. The focus stays in it, then goes back to where it was. */
  let {
    show = $bindable(),
    title,
    size = "md",
    header,
    children,
    actions,
    onSubmit,
    onCloseRequest,
    closeLabel = "Close",
    side,
    class: extraClass,
    ...rest
  }: ModalProps = $props();

  const titleId = $props.id();
  /** Its content takes the height left, and scrolls by itself if it's meant to. */
  const isFilled = $derived(!!side || size === "lg" || size === "xl");

  let dialog = $state<HTMLDialogElement>();
  $effect(() => {
    if (show) dialog?.showModal();
    else dialog?.close();
  });

  /** While `onCloseRequest` is answering: asked to close again meanwhile, it isn't asked twice. */
  let requesting = false;

  /** Closes it as asked from it (close button, backdrop, Escape), if `onCloseRequest` agrees. */
  const requestClose = async () => {
    if (!onCloseRequest) {
      dialog?.close();
      return;
    }
    if (requesting) return;
    requesting = true;
    try {
      if (await onCloseRequest()) dialog?.close();
    } catch (error) {
      console.error("Could not tell whether to close the modal:", error);
    } finally {
      requesting = false;
    }
  };

  /** Escape is left to a popover shown in it (e.g. a menu), which it closes first. */
  const hasPopoverOpen = () => !!dialog?.querySelector(":popover-open");

  // Asked rather than closed by the browser: from the document, as Escape may also be pressed with nothing focused
  // (e.g. once it left an editor), and handled before the browser, whose own close request can't always be cancelled
  // (Chromium closes the dialog anyway when asked again without the user interacting with the page in between).
  $effect(() => {
    if (!show || !onCloseRequest) return;
    const onkeydown = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented || event.isComposing)
        return;
      // Pressed in another modal, shown over it
      const target =
        event.target instanceof Element ? event.target.closest("dialog") : null;
      if ((target && target !== dialog) || hasPopoverOpen()) return;
      event.preventDefault();
      void requestClose();
    };
    document.addEventListener("keydown", onkeydown);
    return () => document.removeEventListener("keydown", onkeydown);
  });

  const onsubmit = (event: SubmitEvent) => {
    event.preventDefault();
    // Nor does it reach the form that this modal is opened from
    event.stopPropagation();
    onSubmit?.(event);
  };

  /** Whether the press started on the backdrop: selecting a text may end there, which isn't a click on it. */
  let pressedBackdrop = false;
</script>

<dialog
  aria-labelledby={titleId}
  {...rest}
  bind:this={dialog}
  class={["dialog", side ? ["drawer", side] : "modal", size, extraClass]}
  onclose={() => (show = false)}
  oncancel={(event) => {
    // Any other close request, e.g. a popover's Escape: asked too
    if (!onCloseRequest) return;
    event.preventDefault();
    if (!hasPopoverOpen()) void requestClose();
  }}
  onpointerdown={(event) => (pressedBackdrop = event.target === dialog)}
  onclick={(event) => {
    if (event.target === dialog && pressedBackdrop) void requestClose();
  }}
>
  <svelte:element
    this={onSubmit ? "form" : "div"}
    class="panel"
    onsubmit={onSubmit && onsubmit}
  >
    <header>
      <Heading id={titleId} level={2} class="flex-1">{title}</Heading>
      {#if header}
        <div class="aside">{@render header()}</div>
      {/if}
      <IconButton
        icon={IconXMark}
        label={closeLabel}
        hideTooltip
        class="-mr-1.5"
        onclick={() => void requestClose()}
      />
    </header>

    <ScrollArea contained class="flex flex-auto flex-col">
      <div class={["body", isFilled && "filled", !actions && "last"]}>
        {@render children()}
      </div>
    </ScrollArea>

    {#if actions}
      <footer>{@render actions()}</footer>
    {/if}
  </svelte:element>
</dialog>

<style lang="postcss">
  @reference "../theme.css";

  .dialog {
    /* In the top layer */
    @apply fixed max-w-none overflow-hidden border-line bg-surface-raised p-0 text-body text-content shadow-modal outline-hidden;

    &::backdrop {
      background-color: var(--color-backdrop);
      backdrop-filter: blur(4px);
    }
    &[open]::backdrop {
      animation: fade var(--transition-duration-normal) ease-out;
    }
    /* Only while open: a display set otherwise would override the browser's hiding of closed dialogs */
    &[open] {
      @apply flex flex-col;
    }
  }

  .modal {
    /* Centered in the viewport (preflight resets margin to 0) */
    @apply inset-0 m-auto max-h-[calc(100dvh-2rem)] rounded-2xl border;

    &.sm {
      @apply w-[min(28rem,calc(100vw-2rem))];
    }
    &.md {
      @apply w-[min(32rem,calc(100vw-2rem))];
    }
    &.lg {
      @apply h-[min(52rem,calc(100dvh-2rem))] w-[min(64rem,calc(100vw-4rem))];
    }
    &.xl {
      @apply h-[min(80rem,calc(100dvh-2rem))] w-[min(72rem,calc(100vw-4rem))];
    }
    &[open] {
      animation: enter var(--transition-duration-normal) var(--ease-spring);
    }
  }

  .drawer {
    @apply inset-y-0 m-0 h-dvh max-h-none;

    &.right {
      @apply right-0 left-auto border-l;
      --from: 2rem;
    }
    &.left {
      @apply right-auto left-0 border-r;
      --from: -2rem;
    }
    &.sm {
      @apply w-[min(20rem,calc(100vw-4rem))];
    }
    &.md {
      @apply w-[min(28rem,calc(100vw-4rem))];
    }
    &.lg {
      @apply w-[min(40rem,calc(100vw-4rem))];
    }
    &.xl {
      @apply w-[min(56rem,calc(100vw-4rem))];
    }
    &[open] {
      animation: slide var(--transition-duration-slow) var(--ease-emphasized);
    }
  }

  /* As its scroll area, from the height of its content: from 0, as `flex-1`, WebKit on macOS gives the dialog no height */
  .panel {
    @apply flex min-h-0 flex-auto flex-col;
  }

  header {
    @apply flex shrink-0 items-start gap-3 px-6 pt-6 pb-3;
  }

  /* As high as the first line of the title */
  .aside {
    @apply flex min-h-7 shrink-0 items-center gap-2;
  }

  /* Its vertical padding is for the focus indicators, which would be cut */
  .body {
    @apply flex min-w-0 shrink-0 flex-col gap-4 px-6 py-1;

    &.filled {
      @apply min-h-0 flex-1;
    }
    &.last {
      @apply pb-6;
    }
  }

  footer {
    @apply flex shrink-0 flex-wrap items-center justify-end gap-3 px-6 pt-5 pb-6;
  }

  @keyframes enter {
    from {
      opacity: 0;
      transform: translateY(0.5rem) scale(0.96);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  @keyframes slide {
    from {
      opacity: 0;
      transform: translateX(var(--from));
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }
</style>
