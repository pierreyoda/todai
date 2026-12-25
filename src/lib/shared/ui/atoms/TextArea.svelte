<script lang="ts" module>
import type { ClassValue, HTMLTextareaAttributes } from "svelte/elements";

/** The native attributes go to its `<textarea>`. */
export type TextAreaProps = Omit<
  HTMLTextareaAttributes,
  "class" | "style" | "value"
> & {
  /** Bindable. */
  value?: string;
  /** Its height, or the least of it with `autoGrow`. */
  rows?: number;
  /** Monospace, e.g. to write Markdown. */
  mono?: boolean;
  /**
   * Takes its container's height rather than `rows` lines, without resize handle: the container must be a flex column
   * of bounded height.
   */
  fill?: boolean;
  /** As high as its text, rather than resized by hand. */
  autoGrow?: boolean;
  /** `aria-invalid` does the same. */
  invalid?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner `<textarea>`. */
  ref?: HTMLTextAreaElement;
};
</script>

<script lang="ts">
  /** A long text input without a label: prefer `FieldTextArea`, or put it in a `Field`. */
  let {
    value = $bindable(""),
    rows = 3,
    mono = false,
    fill = false,
    autoGrow = false,
    invalid = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: TextAreaProps = $props();
</script>

<span
  class={[
    "control",
    mono && "mono",
    fill && "fill",
    autoGrow && "auto-grow",
    extraClass,
  ]}
>
  <textarea
    aria-invalid={invalid || undefined}
    {...rest}
    bind:this={ref}
    {rows}
    bind:value
  ></textarea>
  {#if autoGrow}
    <!-- Invisible copy of the text in the same cell, which gives its height to the field. The space is for a last empty line -->
    <span class="sizer" aria-hidden="true">{value}{" "}</span>
  {/if}
</span>

<style lang="postcss">
  @reference "../theme.css";

  @layer components {
    /* In a layer, for a placement class to replace it */
    .control {
      @apply w-full;
    }
  }

  .control {
    @apply grid min-w-0;
    &:has(textarea:disabled) {
      @apply opacity-50;
    }
  }

  .fill {
    @apply min-h-0 flex-1 grid-rows-[minmax(0,1fr)];
  }

  textarea,
  .sizer {
    @apply col-start-1 row-start-1 min-w-0 border border-line px-3 py-1.5 text-control;
    .mono & {
      @apply font-mono;
    }
    /* A writing area rather than a field: roomier */
    .fill & {
      @apply px-3.5 py-3;
    }
  }

  textarea {
    @apply w-full resize-y appearance-none rounded-lg bg-fill text-content-strong placeholder:text-content-muted placeholder:opacity-100 focus-ring-inset;
    @apply transition-[border-color,background-color] duration-fast;
    @apply enabled:hover:border-line-strong disabled:cursor-not-allowed disabled:resize-none;
    &[aria-invalid="true"] {
      @apply border-danger;
    }
    .fill &,
    .auto-grow & {
      @apply resize-none;
    }
    .auto-grow & {
      @apply overflow-hidden;
    }
  }

  .sizer {
    @apply invisible overflow-hidden wrap-break-word whitespace-pre-wrap;
  }
</style>
