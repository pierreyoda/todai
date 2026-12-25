<script lang="ts" module>
import type { CheckboxProps } from "../atoms/Checkbox.svelte";
import type { FieldBaseProps } from "./Field.svelte";

/** The native attributes go to its `<input>`. */
export type FieldCheckboxProps = Omit<FieldBaseProps, "hint" | "orientation"> &
  Omit<CheckboxProps, keyof FieldBaseProps | "invalid"> & {
    /** Under the label. */
    description?: FieldBaseProps["hint"];
  };
</script>

<script lang="ts">
  import Checkbox from "../atoms/Checkbox.svelte";
  import FieldOption from "./FieldOption.svelte";

  /** One option that is on or off. */
  let {
    label,
    hideLabel,
    description,
    error,
    required,
    id,
    class: extraClass,
    checked = $bindable(false),
    indeterminate = $bindable(false),
    ref = $bindable(),
    "aria-describedby": describedBy,
    ...checkboxProps
  }: FieldCheckboxProps = $props();
</script>

<FieldOption
  {label}
  {hideLabel}
  {description}
  {error}
  {required}
  {id}
  {describedBy}
  disabled={checkboxProps.disabled}
  class={extraClass}
>
  {#snippet children(control)}
    <Checkbox
      {...checkboxProps}
      {...control}
      bind:checked
      bind:indeterminate
      bind:ref
    />
  {/snippet}
</FieldOption>
