<script lang="ts" module>
import type { ClassValue, HTMLInputAttributes } from "svelte/elements";
import type { Option } from "../behaviors/options";
import type { FieldBaseProps } from "../molecules/Field.svelte";

/** The native attributes go to its `<input>`. */
export type FieldTokensProps = Omit<FieldBaseProps, "label"> &
  Omit<
    HTMLInputAttributes,
    keyof FieldBaseProps | "style" | "size" | "value" | "type" | "max" | "list"
  > & {
    label: string;
    options: readonly Option[];
    /** Bindable: the values picked, in their order. */
    values: string[];
    /** Called with what's typed, for the parent to search: `options` are then shown as they are. */
    onSearch?: (typed: string) => void;
    /** While the parent searches. */
    searching?: boolean;
    /** What's typed can be a value itself, even if it isn't an option. */
    creatable?: boolean;
    /** How many values it can have. */
    max?: number;
    createLabel?: (typed: string) => string;
    emptyText?: string;
    searchingText?: string;
    /** In place of the options, once it has as many values as it can. */
    fullText?: string;
    class?: ClassValue;
    /** Bindable: the inner `<input>`. */
    ref?: HTMLInputElement;
  };
</script>

<script lang="ts">
  import { Combobox } from "../behaviors/combobox.svelte";
  import { newValue } from "../behaviors/options";
  import Chip from "../molecules/Chip.svelte";
  import Field from "../molecules/Field.svelte";
  import ComboboxList from "./ComboboxList.svelte";

  /** Some values, each in a chip, with a search to add others. */
  let {
    label,
    hideLabel,
    hint,
    error,
    required = false,
    orientation,
    id,
    class: extraClass,
    options,
    values = $bindable(),
    onSearch,
    searching = false,
    creatable = false,
    max = Number.POSITIVE_INFINITY,
    createLabel = (typed) => `Add “${typed}”`,
    emptyText = "No other option",
    searchingText = "Searching…",
    fullText = `${max} at most`,
    placeholder,
    disabled = false,
    onblur,
    onclick,
    oninput,
    onkeydown,
    ref = $bindable(),
    "aria-describedby": describedBy,
    ...rest
  }: FieldTokensProps = $props();

  const uid = $props.id();
  let typed = $state("");
  let box = $state<HTMLElement>();

  const isFull = $derived(values.length >= max);
  const tokens = $derived(
    values.map(
      (value): Option =>
        options.find((option) => option.value === value) ?? {
          value,
          label: value,
        },
    ),
  );

  const combobox = new Combobox({
    id: uid,
    options: () =>
      isFull ? [] : options.filter(({ value }) => !values.includes(value)),
    typed: () => typed,
    // Neither one that it already has
    creatable: () =>
      creatable && !isFull && newValue(tokens, typed) !== null,
    searched: () => !!onSearch,
    onPick: ({ value }) => {
      values = [...values, value];
      search("");
      // Ready for another one
      combobox.search();
    },
  });

  const search = (text: string) => {
    if (typed !== text) onSearch?.(text);
    typed = text;
  };
  const remove = (value: string) => {
    values = values.filter((it) => it !== value);
    // Its button goes with it
    ref?.focus();
  };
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
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions: only for the pointer, the input has the focus -->
    <div
      bind:this={box}
      role="group"
      aria-label={label}
      aria-disabled={disabled || undefined}
      class={["tokens", tokens.length > 0 && "some"]}
      onmousedown={(event) => {
        // The space around the input is a part of the field
        if (event.target !== event.currentTarget) return;
        event.preventDefault();
        ref?.focus();
        combobox.show();
      }}
    >
      {#each tokens as token (token.value)}
        <Chip
          size="sm"
          label={token.label}
          color={token.color}
          {disabled}
          onRemove={() => remove(token.value)}
        />
      {/each}
      <input
        {...rest}
        {...control}
        {...combobox.input}
        required={required && values.length === 0}
        aria-required={required || undefined}
        placeholder={tokens.length === 0 ? placeholder : undefined}
        {disabled}
        type="text"
        bind:this={ref}
        value={typed}
        oninput={(event) => {
          search(event.currentTarget.value);
          combobox.search();
          oninput?.(event);
        }}
        onclick={(event) => {
          combobox.show();
          onclick?.(event);
        }}
        onblur={(event) => {
          search("");
          combobox.hide();
          onblur?.(event);
        }}
        onkeydown={(event) => {
          const last = tokens.at(-1);
          if (combobox.handleKeydown(event)) {
            if (event.key === "Escape") search("");
          } else if (
            event.key === "Backspace" &&
            !event.isComposing &&
            // Held to erase the text, it stops at the values
            !event.repeat &&
            !typed &&
            last
          )
            remove(last.value);
          onkeydown?.(event);
        }}
      />
    </div>
    <ComboboxList
      {combobox}
      anchor={box}
      {label}
      {searching}
      emptyText={isFull ? fullText : emptyText}
      {searchingText}
      {createLabel}
    />
  {/snippet}
</Field>

<style lang="postcss">
  @reference "../theme.css";

  /* As an `Input`, which grows with its values */
  .tokens {
    @apply flex min-h-9 w-full min-w-0 cursor-text flex-wrap items-center gap-1.5 rounded-lg border border-line bg-fill px-3 py-1 text-control text-content-strong;
    @apply transition-[border-color,background-color] duration-fast;
    &.some {
      @apply px-1.5;
    }
    &:hover {
      @apply border-line-strong;
    }
    &:has(input:focus-visible) {
      outline: 2px solid var(--color-focus);
      outline-offset: -2px;
    }
    &:has(input[aria-invalid="true"]) {
      @apply border-danger;
    }
    &:has(input:disabled) {
      @apply cursor-not-allowed border-line;
    }
  }

  input {
    @apply h-6 min-w-24 flex-1 appearance-none bg-transparent placeholder:text-content-muted placeholder:opacity-100;
    @apply focus:outline-none disabled:cursor-not-allowed disabled:opacity-50;
    .some & {
      @apply px-1;
    }
  }
</style>
