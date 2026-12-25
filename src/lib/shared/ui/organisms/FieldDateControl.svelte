<script lang="ts" module>
import type { FieldBaseProps } from "../molecules/Field.svelte";

/** The props that `FieldDate` and `FieldDateRange` have in common, besides their value. */
export type FieldDateBaseProps = FieldBaseProps & {
  /** Told in place of the value without one. */
  placeholder?: string;
  /** Adds a button that removes the value. */
  clearable?: boolean;
  clearLabel?: string;
  disabled?: boolean;
  onblur?: () => void;
};
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "../atoms/Icon.svelte";
  import IconButton from "../atoms/IconButton.svelte";
  import IconCalendar from "../icons/IconCalendar.svelte";
  import IconXMark from "../icons/IconXMark.svelte";
  import Field from "../molecules/Field.svelte";
  import Popover from "./Popover.svelte";

  /** The part of `FieldDate` and `FieldDateRange` around their calendar: the field, and the panel that it opens. */
  type FieldDateControlProps = FieldDateBaseProps & {
    /** The value in words. */
    text: string | null;
    /** Bindable: whether its panel is shown. */
    open?: boolean;
    onClear: () => void;
    children: Snippet;
    footer?: Snippet;
  };
  let {
    label,
    hideLabel,
    hint,
    error,
    required,
    orientation,
    id,
    class: extraClass,
    placeholder = "Pick a day",
    clearable = false,
    clearLabel = "Clear",
    disabled = false,
    onblur,
    text,
    open = $bindable(false),
    onClear,
    children: panel,
    footer,
  }: FieldDateControlProps = $props();

  const valueId = $props.id();
  let button = $state<HTMLButtonElement>();
</script>

<!-- The label is the name of the button: its value is then a part of its description -->
<Field
  {label}
  {hideLabel}
  {hint}
  {error}
  {required}
  {orientation}
  {id}
  describedBy={valueId}
  class={extraClass}
>
  {#snippet children(control)}
    <span class="control">
      <Popover
        bind:open
        size="content"
        label={typeof label === "string" ? label : placeholder}
        {footer}
        children={panel}
      >
        {#snippet trigger(attributes)}
          <button
            type="button"
            bind:this={button}
            {disabled}
            {onblur}
            id={control.id}
            aria-describedby={control["aria-describedby"]}
            class={{ invalid: !!error }}
            {...attributes}
          >
            <Icon icon={IconCalendar} />
            <span id={valueId} class={["text", !text && "placeholder"]}>
              {text ?? placeholder}
            </span>
          </button>
        {/snippet}
      </Popover>
      {#if clearable && text && !disabled}
        <span class="clear">
          <IconButton
            icon={IconXMark}
            label={clearLabel}
            onclick={() => {
              onClear();
              // This button goes with the value
              button?.focus();
            }}
          />
        </span>
      {/if}
    </span>
  {/snippet}
</Field>

<style lang="postcss">
  @reference "../theme.css";

  .control {
    @apply relative flex w-full min-w-0;
  }

  button {
    @apply flex h-9 w-full min-w-0 cursor-pointer items-center gap-2 rounded-lg border border-line bg-fill px-3 text-left text-control text-content-muted focus-ring-inset;
    @apply transition-colors duration-fast;
    @apply enabled:hover:border-line-strong disabled:cursor-not-allowed disabled:opacity-50;
    &.invalid {
      @apply border-danger;
    }
  }
  .control:has(.clear) > button {
    @apply pr-9;
  }

  .text {
    @apply min-w-0 truncate text-content-strong tabular-nums;
  }
  .placeholder {
    @apply text-content-muted;
  }

  .clear {
    @apply absolute inset-y-0 right-1 flex items-center;
  }
</style>
