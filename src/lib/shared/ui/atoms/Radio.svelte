<script lang="ts" module>
/** What a radio button can stand for. */
export type RadioValue = string | number | boolean | null;
</script>

<script lang="ts" generics="Value extends RadioValue">
  import type { ClassValue, HTMLInputAttributes } from "svelte/elements";

  /**
   * One choice of a group, without a label: prefer `FieldRadio`. Those of a group have the same `name`, for the arrows
   * to move between them. The native attributes go to its `<input>`.
   */
  type RadioProps = Omit<
    HTMLInputAttributes,
    "class" | "style" | "size" | "type" | "name" | "value" | "checked"
  > & {
    name: string;
    /** Bindable: the value picked in its group. */
    group: Value;
    value: Value;
    invalid?: boolean;
    /** For its placement only. */
    class?: ClassValue;
    /** Bindable: the inner `<input>`. */
    ref?: HTMLInputElement;
  };
  let {
    name,
    group = $bindable(),
    value,
    invalid = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: RadioProps = $props();
</script>

<span class={["radio", invalid && "invalid", extraClass]}>
  <input {...rest} bind:this={ref} type="radio" {name} {value} bind:group />
  <span class="box" aria-hidden="true"><span class="dot"></span></span>
</span>

<style lang="postcss">
  @reference "../theme.css";

  .radio {
    @apply relative inline-flex size-4 shrink-0;
  }

  /* As `Checkbox`: the native input sits invisibly on top of the box */
  input {
    @apply absolute -inset-1 z-raised m-0 size-6 cursor-pointer appearance-none opacity-0 disabled:cursor-not-allowed;
  }

  .box {
    @apply flex size-4 items-center justify-center rounded-full border border-content-muted bg-fill;
    @apply transition-[border-color,background-color] duration-fast;
  }

  .dot {
    @apply size-1.5 rounded-full bg-content-on-solid opacity-0;
  }

  input:enabled:hover + .box {
    @apply border-content-strong;
  }

  .invalid .box {
    @apply border-danger;
  }

  input:checked + .box {
    @apply border-accent-solid bg-accent-solid;
    .dot {
      @apply opacity-100;
    }
    @media (forced-colors: active) {
      background-color: Highlight;
      .dot {
        background-color: HighlightText;
      }
    }
  }

  input:focus-visible + .box {
    outline: 2px solid var(--color-focus);
    outline-offset: 2px;
  }

  input:disabled + .box {
    @apply opacity-50;
  }
</style>
