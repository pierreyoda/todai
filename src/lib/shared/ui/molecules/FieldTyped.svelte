<script lang="ts" module>
import type { InputProps } from "../atoms/Input.svelte";
import type { FieldBaseProps } from "./Field.svelte";

/** What the fields made of `FieldTyped` have in common, apart from their value. */
export type FieldTypedBaseProps = FieldBaseProps &
  Omit<
    InputProps,
    keyof FieldBaseProps | "invalid" | "type" | "value" | "trailing" | "mono"
  > & {
    /** Shown once a text that can't be read is left: a default one tells what's expected. */
    invalidMessage?: string;
  };

type FieldTypedProps = FieldTypedBaseProps & {
  /** Bindable: `null` while it's empty. As long as the text can't be read, stays as it was. */
  value: number | null;
  min?: number;
  max?: number;
  step: number;
  /** `null` if the text can't be read. */
  parse: (text: string) => number | null;
  format: (value: number) => string;
  invalidMessage: string;
  /** Shown after the text. */
  unit?: string;
};
</script>

<script lang="ts">
  import Input from "../atoms/Input.svelte";
  import Text from "../atoms/Text.svelte";
  import Field from "./Field.svelte";
  import { stepValue } from "./typedValues";

  /**
   * A text that stands for a number, which the arrows change too: the base of `FieldNumber`, `FieldTime` and
   * `FieldDuration`. Typed freely, it takes its usual form once left.
   */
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
    min,
    max,
    step,
    parse,
    format,
    invalidMessage,
    unit,
    onkeydown,
    onblur,
    "aria-describedby": describedBy,
    ...inputProps
  }: FieldTypedProps = $props();

  /** What's typed, and the value it left: no longer relevant once the value changes otherwise. */
  let typed = $state.raw<{ text: string; value: number | null } | null>(null);
  const draft = $derived(typed && typed.value === value ? typed.text : null);
  const text = $derived(draft ?? (value === null ? "" : format(value)));

  /** `undefined` if it's not a value of this field. */
  const read = (text: string): number | null | undefined => {
    if (!text.trim()) return null;
    const parsed = parse(text);
    if (parsed === null) return undefined;
    const inRange = parsed >= (min ?? -Infinity) && parsed <= (max ?? Infinity);
    return inRange ? parsed : undefined;
  };
  const unreadable = $derived(draft !== null && read(draft) === undefined);
  /** Not before the text is complete. */
  let left = $state(false);

  // For its form not to be sent with the former value
  $effect(() => ref?.setCustomValidity(unreadable ? invalidMessage : ""));

  const type = (text: string) => {
    const parsed = read(text);
    if (parsed !== undefined) {
      value = parsed;
      left = false;
    }
    typed = { text, value };
  };

  const onInputBlur: FieldTypedProps["onblur"] = (event) => {
    onblur?.(event);
    if (unreadable) left = true;
    else typed = null;
  };

  const STEPS: Readonly<Record<string, number>> = {
    ArrowUp: 1,
    ArrowDown: -1,
    PageUp: 10,
    PageDown: -10,
  };
  const onInputKeydown: FieldTypedProps["onkeydown"] = (event) => {
    onkeydown?.(event);
    if (event.defaultPrevented || event.isComposing) return;
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey)
      return;
    const by = STEPS[event.key];
    if (!by || event.currentTarget.readOnly) return;
    event.preventDefault();
    value = stepValue(value, by, { min, max, step });
    typed = null;
    left = false;
  };
</script>

<Field
  {label}
  {hideLabel}
  {hint}
  error={error || (left && unreadable ? invalidMessage : null)}
  {required}
  {orientation}
  {id}
  {describedBy}
  class={extraClass}
>
  {#snippet children(control)}
    <Input
      autocomplete="off"
      spellcheck={false}
      {...inputProps}
      {...control}
      role="spinbutton"
      aria-valuenow={value ?? undefined}
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuetext={[text, unit].filter(Boolean).join(" ")}
      bind:value={() => text, type}
      bind:ref
      trailing={unit ? unitText : undefined}
      onkeydown={onInputKeydown}
      onblur={onInputBlur}
    />
  {/snippet}
</Field>

{#snippet unitText()}
  <Text as="span" size="control" level="muted" class="mr-2" aria-hidden="true"
    >{unit}</Text
  >
{/snippet}
