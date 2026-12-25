<script lang="ts" module>
import type { FieldTextProps } from "./FieldText.svelte";

/** The native attributes go to its `<input>`. */
export type FieldSecretProps = Omit<
  FieldTextProps,
  "type" | "trailing" | "mono"
> & {
  /** With a button that shows the value. */
  revealable?: boolean;
  /** Bindable: whether the value is shown, e.g. to hide it again when its modal opens. */
  revealed?: boolean;
  revealLabel?: string;
  concealLabel?: string;
};
</script>

<script lang="ts">
  import Button from "../atoms/Button.svelte";
  import FieldText from "./FieldText.svelte";

  /** A token or a password: hidden, and neither remembered nor corrected by the system. */
  let {
    value = $bindable(""),
    ref = $bindable(),
    revealable = true,
    revealed = $bindable(false),
    revealLabel = "Show",
    concealLabel = "Hide",
    ...fieldProps
  }: FieldSecretProps = $props();
</script>

{#snippet reveal()}
  <Button
    variant="ghost"
    size="xs"
    disabled={fieldProps.disabled}
    onclick={() => (revealed = !revealed)}
  >
    {revealed ? concealLabel : revealLabel}
  </Button>
{/snippet}

<FieldText
  autocomplete="off"
  autocapitalize="off"
  spellcheck={false}
  {...fieldProps}
  type={revealable && revealed ? "text" : "password"}
  mono
  trailing={revealable ? reveal : undefined}
  bind:value
  bind:ref
/>
