<script lang="ts">
import { IS_MAC } from "../../utils/platform.ts";
import Icon from "../atoms/Icon.svelte";
import IconButton from "../atoms/IconButton.svelte";
import Kbd from "../atoms/Kbd.svelte";
import IconMagnifyingGlass from "../icons/IconMagnifyingGlass.svelte";
import IconSpinner from "../icons/IconSpinner.svelte";
import IconXMark from "../icons/IconXMark.svelte";
import FieldText, { type FieldTextProps } from "./FieldText.svelte";

/** The native attributes go to its `<input>`. */
type SearchFieldProps = Omit<
  FieldTextProps,
  "type" | "leading" | "trailing" | "mono" | "label"
> & {
  /** Accessible label, also shown as the placeholder. */
  label: string;
  /** Whether Cmd+F (Ctrl+F outside macOS) focuses it: for the main search of a page only. */
  shortcut?: boolean;
  /** While the results are on their way. */
  pending?: boolean;
  clearLabel?: string;
};
let {
  value = $bindable(""),
  ref = $bindable(),
  label,
  placeholder = label,
  shortcut = false,
  pending = false,
  clearLabel = "Clear the search",
  onkeydown,
  ...fieldProps
}: SearchFieldProps = $props();

const clear = () => {
  value = "";
  ref?.focus();
};

const onInputKeydown: SearchFieldProps["onkeydown"] = (event) => {
  onkeydown?.(event);
  if (event.defaultPrevented) return;
  if (event.key !== "Escape" || event.isComposing) return;
  event.preventDefault();
  // Clears the query first, then leaves the field
  if (value) value = "";
  else ref?.blur();
};

const onWindowKeydown = (event: KeyboardEvent) => {
  if (!shortcut || event.isComposing) return;
  const modifier = IS_MAC ? event.metaKey : event.ctrlKey;
  if (!modifier || event.altKey || event.shiftKey) return;
  if (event.key.toLowerCase() !== "f") return;
  event.preventDefault();
  ref?.focus();
  ref?.select();
};
</script>

<svelte:window onkeydown={onWindowKeydown} />

<FieldText
  autocomplete="off"
  spellcheck={false}
  hideLabel
  {...fieldProps}
  type="search"
  {label}
  {placeholder}
  aria-busy={pending || undefined}
  bind:value
  bind:ref
  onkeydown={onInputKeydown}
>
  {#snippet leading()}
    <Icon icon={pending ? IconSpinner : IconMagnifyingGlass} spin={pending} />
  {/snippet}
  {#snippet trailing()}
    {#if value}
      <IconButton
        icon={IconXMark}
        label={clearLabel}
        size="xs"
        disabled={fieldProps.disabled}
        onclick={clear}
      />
    {:else if shortcut}
      <Kbd keys={IS_MAC ? "⌘F" : "Ctrl+F"} aria-hidden="true" class="mr-1" />
    {/if}
  {/snippet}
</FieldText>
