<script lang="ts" module>
import type { SelectProps } from "../atoms/Select.svelte";
import type { FieldBaseProps } from "./Field.svelte";

/** The native attributes go to its `<select>`. */
export type FieldSelectProps = FieldBaseProps &
  Omit<SelectProps, keyof FieldBaseProps | "invalid">;
</script>

<script lang="ts">
  import Select from "../atoms/Select.svelte";
  import Field from "./Field.svelte";

  let {
    label,
    hideLabel,
    hint,
    error,
    required,
    orientation,
    id,
    class: extraClass,
    value = $bindable(),
    ref = $bindable(),
    "aria-describedby": describedBy,
    ...selectProps
  }: FieldSelectProps = $props();
</script>

<Field
  {label}
  {hideLabel}
  {hint}
  {error}
  {required}
  {orientation}
  {id}
  {describedBy}
  class={extraClass}
>
  {#snippet children(control)}
    <Select {...selectProps} {...control} bind:value bind:ref />
  {/snippet}
</Field>
