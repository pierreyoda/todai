<script lang="ts">
import type { Snippet } from "svelte";
import Text from "../atoms/Text.svelte";
import type { Content } from "../props";
import type { FieldBaseProps, FieldControl } from "./Field.svelte";
import FieldNotes from "./FieldNotes.svelte";

/** As `Field`, for a control before its label: the base of `FieldCheckbox` and `FieldSwitch`. */
type FieldOptionProps = Omit<FieldBaseProps, "hint" | "orientation"> & {
  /** Under the label. */
  description?: Content;
  /** Ids of other elements that describe the control. */
  describedBy?: string | null;
  disabled?: boolean | null;
  /** The control: receives the attributes to give it. */
  children: Snippet<[control: FieldControl]>;
};
const {
  label,
  hideLabel = false,
  description,
  error,
  required = false,
  id,
  class: extraClass,
  describedBy,
  disabled = false,
  children,
}: FieldOptionProps = $props();

const uid = $props.id();
const controlId = $derived(id ?? `${uid}-control`);
const descriptionId = `${uid}-description`;
const notesId = `${uid}-notes`;

// Only the attributes that apply: spread on a control, the others don't erase its own
const control = $derived.by(() => {
  const attributes: FieldControl = { id: controlId };
  const descriptions = [
    error && notesId,
    description && descriptionId,
    describedBy,
  ];
  const ids = descriptions.filter(Boolean).join(" ");
  if (ids) attributes["aria-describedby"] = ids;
  if (error) attributes["aria-invalid"] = true;
  if (required) attributes.required = true;
  return attributes;
});
</script>

{#snippet content(value: Content)}
  {#if typeof value === "string"}{value}{:else}{@render value()}{/if}
{/snippet}

<div class={["option", disabled && "disabled", extraClass]}>
  <span class="control">{@render children(control)}</span>
  <!-- Rather than a `Label`: its weight depends on the description -->
  <label
    for={controlId}
    class={["label", description && "titled", hideLabel && "hidden-label"]}
  >
    {@render content(label)}
    {#if required}<span class="mark" aria-hidden="true">*</span>{/if}
  </label>
  {#if description}
    <div id={descriptionId} class="under">
      <Text level="muted">{@render content(description)}</Text>
    </div>
  {/if}
  {#if error}
    <div class="under"><FieldNotes id={notesId} {error} /></div>
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .option {
    @apply grid min-w-0 grid-cols-[auto_1fr] gap-y-0.5;
  }

  /* As high as the first line of the label */
  .control {
    @apply inline-flex h-6 items-center;
  }

  .label {
    @apply min-w-0 cursor-pointer pl-2.5 text-control text-content-strong select-none;
    &.titled {
      @apply font-medium;
    }
    &.hidden-label {
      @apply sr-only;
    }
    .disabled & {
      @apply cursor-not-allowed opacity-50;
    }
  }

  .mark {
    @apply text-danger;
  }

  .under {
    @apply col-start-2 min-w-0 pl-2.5;
  }
</style>
