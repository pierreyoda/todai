<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLFieldsetAttributes } from "svelte/elements";
import type { Content, Space } from "../props";

/** The native attributes go to its `<fieldset>`. */
export type FieldSetProps = Omit<
  HTMLFieldsetAttributes,
  "class" | "style" | "children"
> & {
  legend: Content;
  /** Keeps the legend for screen readers only. */
  hideLegend?: boolean;
  /** Help under the group. */
  hint?: Content;
  /** What's wrong with the group. */
  error?: Content | null;
  /** Marks the legend: the controls still have to tell it to screen readers. */
  required?: boolean;
  /** Between its fields. */
  gap?: Space;
  /** Fields or choices. */
  children: Snippet;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import FieldNotes from "./FieldNotes.svelte";

  /** Some fields or choices under one legend. `disabled` disables them all. */
  const {
    legend,
    hideLegend = false,
    hint,
    error,
    required = false,
    gap = "sm",
    children,
    class: extraClass,
    "aria-describedby": describedBy,
    ...rest
  }: FieldSetProps = $props();

  const uid = $props.id();
  const legendId = `${uid}-legend`;
  const notesId = `${uid}-notes`;
  const descriptions = $derived(
    [(hint || error) && notesId, describedBy].filter(Boolean).join(" "),
  );
</script>

<fieldset
  aria-labelledby={legendId}
  {...rest}
  aria-describedby={descriptions || undefined}
  class={["field-set", extraClass]}
>
  <legend class="contents">
    <span id={legendId} class={["legend", hideLegend && "hidden-legend"]}>
      {#if typeof legend === "string"}{legend}{:else}{@render legend()}{/if}
      {#if required}<span class="mark" aria-hidden="true">*</span>{/if}
    </span>
  </legend>
  <div class={["content", `gap-size-${gap}`]}>{@render children()}</div>
  <FieldNotes id={notesId} {hint} {error} />
</fieldset>

<style lang="postcss">
  @reference "../theme.css";

  .field-set {
    @apply m-0 flex min-w-0 flex-col gap-1.5 border-0 p-0;
  }

  /* As `Label`. In a legend without a box: WebKit on macOS would count the height of the legend twice */
  .legend {
    @apply text-control font-medium text-content-strong;
  }
  .field-set:disabled > legend > .legend {
    @apply opacity-50;
  }

  .hidden-legend {
    @apply sr-only;
  }

  .mark {
    @apply text-danger;
  }

  .content {
    @apply flex min-w-0 flex-col;
  }

  .gap-size-xs {
    @apply gap-1;
  }
  .gap-size-sm {
    @apply gap-2;
  }
  .gap-size-md {
    @apply gap-3;
  }
  .gap-size-lg {
    @apply gap-4;
  }
  .gap-size-xl {
    @apply gap-6;
  }
</style>
