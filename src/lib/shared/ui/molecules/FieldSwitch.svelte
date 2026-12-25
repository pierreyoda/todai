<script lang="ts" module>
import type { SwitchProps } from "../atoms/Switch.svelte";
import type { FieldBaseProps } from "./Field.svelte";

/** The native attributes go to its button. */
export type FieldSwitchProps = Omit<
  FieldBaseProps,
  "hint" | "orientation" | "required"
> &
  Omit<SwitchProps, keyof FieldBaseProps> & {
    /** Under the label. */
    description?: FieldBaseProps["hint"];
  };
</script>

<script lang="ts">
  import Switch from "../atoms/Switch.svelte";
  import FieldOption from "./FieldOption.svelte";

  /** A setting that applies at once. */
  let {
    label,
    hideLabel,
    description,
    error,
    id,
    class: extraClass,
    ref = $bindable(),
    "aria-describedby": describedBy,
    ...switchProps
  }: FieldSwitchProps = $props();
</script>

<FieldOption
  {label}
  {hideLabel}
  {description}
  {error}
  {id}
  {describedBy}
  disabled={switchProps.disabled}
  class={extraClass}
>
  {#snippet children({ required: _, ...control })}
    <Switch {...switchProps} {...control} bind:ref />
  {/snippet}
</FieldOption>
