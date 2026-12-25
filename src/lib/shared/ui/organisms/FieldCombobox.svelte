<script lang="ts" module>
import type { InputProps } from "../atoms/Input.svelte";
import type { Option } from "../behaviors/options";
import type { FieldBaseProps } from "../molecules/Field.svelte";

/** The native attributes go to its `<input>`. */
export type FieldComboboxProps = Omit<FieldBaseProps, "label"> &
  Omit<
    InputProps,
    keyof FieldBaseProps | "invalid" | "trailing" | "type" | "value" | "list"
  > & {
    label: string;
    options: readonly Option[];
    /** Bindable: the value of the option picked. Emptying the field sets it to null, unless it's `required`. */
    value: string | null;
    /**
     * Called with what's typed, for the parent to search: `options` are then shown as they are. They must also have the
     * current one, for its label.
     */
    onSearch?: (typed: string) => void;
    /** While the parent searches. */
    searching?: boolean;
    /** What's typed can be a value itself, even if it isn't an option. */
    creatable?: boolean;
    createLabel?: (typed: string) => string;
    emptyText?: string;
    searchingText?: string;
    /** Of the button that opens its list. */
    openLabel?: string;
  };
</script>

<script lang="ts">
  import IconButton from "../atoms/IconButton.svelte";
  import Input from "../atoms/Input.svelte";
  import { Combobox } from "../behaviors/combobox.svelte";
  import IconChevronDown from "../icons/IconChevronDown.svelte";
  import Field from "../molecules/Field.svelte";
  import ComboboxList from "./ComboboxList.svelte";

  /** One choice in a long list: typing searches it. What's typed without picking anything is dropped. */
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
    value = $bindable(),
    onSearch,
    searching = false,
    creatable = false,
    createLabel = (typed) => `Create “${typed}”`,
    emptyText = "No result",
    searchingText = "Searching…",
    openLabel = "Show the options",
    disabled = false,
    onblur,
    onclick,
    oninput,
    onkeydown,
    ref = $bindable(),
    "aria-describedby": describedBy,
    ...inputProps
  }: FieldComboboxProps = $props();

  const uid = $props.id();
  /** Null as long as the user hasn't changed the text of the current value. */
  let typed = $state<string | null>(null);

  const valueLabel = $derived(
    options.find((option) => option.value === value)?.label ?? value ?? "",
  );

  const combobox = new Combobox({
    id: uid,
    options: () => options,
    typed: () => typed ?? "",
    creatable: () => creatable,
    searched: () => !!onSearch,
    current: () => value,
    onPick: (item) => {
      value = item.value;
      close();
    },
  });

  const close = () => {
    if (typed !== null) onSearch?.("");
    typed = null;
    combobox.hide();
  };
  /** Leaving the field: an empty one no longer has a value. */
  const leave = () => {
    if (typed?.trim() === "" && !required) value = null;
    close();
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
    <Input
      {...inputProps}
      {...control}
      {...combobox.input}
      {disabled}
      bind:ref
      bind:value={() => typed ?? valueLabel, (text) => (typed = text)}
      oninput={(event) => {
        combobox.search();
        onSearch?.(event.currentTarget.value);
        oninput?.(event);
      }}
      onclick={(event) => {
        combobox.show();
        onclick?.(event);
      }}
      onblur={(event) => {
        leave();
        onblur?.(event);
      }}
      onkeydown={(event) => {
        if (event.key === "Enter" && !event.isComposing && typed?.trim() === "")
          leave();
        else if (combobox.handleKeydown(event) && event.key === "Escape")
          close();
        onkeydown?.(event);
      }}
    >
      {#snippet trailing()}
        <!-- Only for the pointer: the keyboard has the arrows -->
        <IconButton
          icon={IconChevronDown}
          label={openLabel}
          size="xs"
          hideTooltip
          tabindex={-1}
          {disabled}
          onmousedown={(event) => event.preventDefault()}
          onclick={() => {
            ref?.focus();
            if (combobox.open) combobox.hide();
            else combobox.show();
          }}
        />
      {/snippet}
    </Input>
    <ComboboxList
      {combobox}
      anchor={ref?.parentElement ?? undefined}
      {label}
      selected={value}
      {searching}
      {emptyText}
      {searchingText}
      {createLabel}
    />
  {/snippet}
</Field>
