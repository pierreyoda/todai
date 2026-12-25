<script lang="ts">
import type { HTMLSelectAttributes } from "svelte/elements";

type FieldSelectProps = Omit<HTMLSelectAttributes, "value" | "class"> & {
  label: string;
  /** Keeps the label for screen readers only. */
  hideLabel?: boolean;
  options: readonly { value: string | null; label: string }[];
  /** Bindable: the value of the option picked. */
  value: string | null;
  class?: string;
};

const selectId = $props.id();
let {
  label,
  hideLabel = false,
  options,
  value = $bindable(),
  class: extraClass = "",
  ...selectProps
}: FieldSelectProps = $props();
</script>

<div class={["field", extraClass]}>
  <label for={selectId} class={["label", hideLabel && "sr-only"]}>{label}</label>
  <span class="control">
    <select {...selectProps} id={selectId} bind:value>
      {#each options as option (option.value)}
        <option value={option.value}>{option.label}</option>
      {/each}
    </select>
    <svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
      <path
        fill-rule="evenodd"
        d="M4.22 6.22a.75.75 0 0 1 1.06 0L8 8.94l2.72-2.72a.75.75 0 1 1 1.06 1.06l-3.25 3.25a.75.75 0 0 1-1.06 0L4.22 7.28a.75.75 0 0 1 0-1.06Z"
        clip-rule="evenodd"
      />
    </svg>
  </span>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  /* As `FieldText` */
  .field {
    @apply flex w-full min-w-0 flex-col gap-1.5;
  }

  .label {
    @apply text-sm font-medium text-slate-300;
  }

  .control {
    @apply relative block w-full;
  }

  select {
    @apply block w-full cursor-pointer appearance-none truncate rounded-lg py-1.5 pr-8 pl-3;
    @apply border border-white/10 bg-white/5 text-base/6 text-white hover:border-white/20 sm:text-sm/6;
    @apply focus:outline-hidden focus-visible:ring-2 focus-visible:ring-blue-500 focus-visible:ring-inset;
    @apply disabled:cursor-not-allowed disabled:opacity-50;
  }

  /* Its list is drawn by the system, on its own background */
  option {
    @apply bg-slate-800 text-white;
  }

  svg {
    @apply pointer-events-none absolute top-1/2 right-2.5 size-4 -translate-y-1/2 text-slate-400;
  }
</style>
