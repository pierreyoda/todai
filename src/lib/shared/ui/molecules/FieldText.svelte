<script lang="ts" module>
import type { InputProps } from "../atoms/Input.svelte";
import type { FieldBaseProps } from "./Field.svelte";

/** The native attributes go to its `<input>`. */
export type FieldTextProps = FieldBaseProps &
  Omit<InputProps, keyof FieldBaseProps | "invalid">;
</script>

<script lang="ts">
  import Input from "../atoms/Input.svelte";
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
    value = $bindable(""),
    ref = $bindable(),
    "aria-describedby": describedBy,
    ...inputProps
  }: FieldTextProps = $props();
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
    <Input {...inputProps} {...control} bind:value bind:ref />
  {/snippet}
</Field>
