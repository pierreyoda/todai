<script lang="ts">
import { tick, untrack } from "svelte";
import type { ClassValue } from "svelte/elements";
import type { TextProps } from "../atoms/Text.svelte";

/**
 * A text that becomes a field once clicked. Enter or leaving the field saves it, unless it's empty, and Escape cancels
 * the change.
 */
type EditableTextProps = Pick<TextProps, "size" | "level" | "weight"> & {
  as?: "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "span" | "div";
  /** Bindable. */
  value: string;
  /** Accessible label of the text field, visually hidden. */
  label: string;
  /** Keeps its line breaks: Shift+Enter adds one. */
  multiline?: boolean;
  /** Once saved, if it changed. */
  onCommit?: (value: string) => void;
  /** Only shows the text. */
  disabled?: boolean;
  /** Bindable: whether the text field is shown, e.g. to start editing from a menu rather than a click on the text. */
  editing?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};

let {
  as = "span",
  value = $bindable(),
  label,
  size = "control",
  level = "strong",
  weight = "medium",
  multiline = false,
  onCommit,
  disabled = false,
  class: extraClass,
  editing = $bindable(false),
}: EditableTextProps = $props();

let draft = $state("");
let trigger = $state<HTMLButtonElement>();

const invalid = $derived(draft.trim() === "");

// Started from the text or by the parent: either way, the draft starts from the current text
$effect.pre(() => {
  if (editing) draft = untrack(() => value);
});

const startEditing = () => (editing = true);

const stopEditing = (save: boolean) => {
  // The input can blur right after Enter/Escape already closed it.
  if (!editing) return;
  editing = false;
  if (!save || invalid) return;
  const saved = draft.trim();
  const changed = saved !== value;
  value = saved;
  if (changed) onCommit?.(saved);
};

const onkeydown = async (event: KeyboardEvent) => {
  // Enter also picks what an input method suggests
  if (event.isComposing) return;
  const saves = event.key === "Enter" && !(multiline && event.shiftKey);
  if (!saves && event.key !== "Escape") return;
  event.preventDefault();
  stopEditing(saves);
  await tick();
  // Not after a blur: the focus is then already on its way to another element
  trigger?.focus();
};

const focusAtEnd = (input: HTMLInputElement | HTMLTextAreaElement) => {
  input.focus();
  input.setSelectionRange(input.value.length, input.value.length);
};
</script>

<!-- The text and its field share the element, so both get the same typography -->
<svelte:element
  this={as}
  class={[
    "editable-text",
    size,
    `level-${level}`,
    weight,
    multiline && "multiline",
    extraClass,
  ]}
>
  {#if editing}
    <span class="field">
      <!-- Invisible copy of the text, sizing the field to its content. The space is for a last empty line -->
      <span class="sizer" aria-hidden="true">{draft}{multiline ? " " : ""}</span>
      {#if multiline}
        <textarea
          rows="1"
          bind:value={draft}
          aria-label={label}
          aria-invalid={invalid}
          onblur={() => stopEditing(true)}
          {onkeydown}
          {@attach focusAtEnd}
        ></textarea>
      {:else}
        <input
          type="text"
          size="1"
          bind:value={draft}
          aria-label={label}
          aria-invalid={invalid}
          onblur={() => stopEditing(true)}
          {onkeydown}
          {@attach focusAtEnd}
        />
      {/if}
    </span>
  {:else if disabled}
    {value}
  {:else}
    <button type="button" bind:this={trigger} onclick={startEditing}>
      {value}
    </button>
  {/if}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  /* Left-aligned whatever the surrounding alignment, like its field, and with the same line breaks */
  .editable-text {
    @apply min-w-0 text-left text-wrap;
  }

  .caption {
    @apply text-caption;
  }
  .small {
    @apply text-small;
  }
  .body {
    @apply text-body;
  }
  .control {
    @apply text-control;
  }

  .level-strong {
    @apply text-content-strong;
  }
  .level-default {
    @apply text-content;
  }
  .level-muted {
    @apply text-content-muted;
  }

  .regular {
    @apply font-normal;
  }
  .medium {
    @apply font-medium;
  }
  .semibold {
    @apply font-semibold;
  }

  /* Same box for the text and its field, offset so the text stays aligned with its surroundings */
  button,
  .sizer,
  input,
  textarea {
    @apply -mx-1 rounded-sm px-1;
  }

  /* As wide as the text, so entering edit mode doesn't change the layout; grows while typing */
  .field {
    @apply inline-grid max-w-full grid-cols-[minmax(0,auto)] align-top;
  }

  .sizer,
  input,
  textarea {
    @apply col-start-1 row-start-1;
  }

  .sizer {
    @apply invisible whitespace-pre;
    .multiline & {
      @apply wrap-break-word whitespace-pre-wrap;
    }
  }

  button {
    /* With its margins, or its text would wrap as soon as its container is only as wide as it */
    @apply max-w-[calc(100%+(--spacing(2)))] cursor-text text-left wrap-break-word focus-ring;
    .multiline & {
      @apply whitespace-pre-wrap;
    }
    &:hover {
      @apply bg-fill;
    }
  }

  input,
  textarea {
    /* Layout */
    @apply w-[calc(100%+(--spacing(2)))] min-w-0 resize-none appearance-none overflow-hidden bg-fill;
    /* Typography: inherited from the surrounding text */
    @apply [font:inherit] tracking-[inherit] text-inherit;
    @apply focus-ring;
    &[aria-invalid="true"] {
      outline-color: var(--color-danger);
    }
  }
</style>
