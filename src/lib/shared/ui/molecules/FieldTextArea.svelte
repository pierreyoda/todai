<script lang="ts" module>
import type { TextAreaProps } from "../atoms/TextArea.svelte";
import type { FieldBaseProps } from "./Field.svelte";

/** The native attributes go to its `<textarea>`. */
export type FieldTextAreaProps = FieldBaseProps &
  Omit<TextAreaProps, keyof FieldBaseProps | "invalid">;
</script>

<script lang="ts">
  import TextArea from "../atoms/TextArea.svelte";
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
    fill = false,
    "aria-describedby": describedBy,
    ...textareaProps
  }: FieldTextAreaProps = $props();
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
  {fill}
  class={extraClass}
>
  {#snippet children(control)}
    <TextArea {...textareaProps} {...control} {fill} bind:value bind:ref />
  {/snippet}
</Field>
