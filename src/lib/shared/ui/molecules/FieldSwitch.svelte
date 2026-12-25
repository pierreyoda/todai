<script lang="ts">
type FieldSwitchProps = {
  /** Shown after it. */
  label: string;
  checked: boolean;
  disabled?: boolean;
  /** Called when the user asks for a change: `checked` only follows its owner, e.g. once confirmed. */
  onToggle: (checked: boolean) => void;
};
const {
  label,
  checked,
  disabled = false,
  onToggle,
}: FieldSwitchProps = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  {disabled}
  class="switch"
  onclick={() => onToggle(!checked)}
>
  <span class="track" aria-hidden="true"><span class="thumb"></span></span>
  <span class="label">{label}</span>
</button>

<style lang="postcss">
  @reference "tailwindcss";

  .switch {
    @apply inline-flex shrink-0 cursor-pointer items-center gap-2.5 rounded-md disabled:cursor-default disabled:opacity-60;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-blue-500;
  }

  .track {
    @apply flex h-4.5 w-8 rounded-full bg-white/15 p-0.5 ring-1 ring-white/10 transition-colors ring-inset;
    .switch[aria-checked="true"] & {
      @apply bg-pink-500;
    }
  }

  .thumb {
    @apply size-3.5 rounded-full bg-white shadow-sm motion-safe:transition-transform;
    .switch[aria-checked="true"] & {
      @apply translate-x-3.5;
    }
  }

  .label {
    @apply text-sm/5 font-medium text-white;
  }
</style>
