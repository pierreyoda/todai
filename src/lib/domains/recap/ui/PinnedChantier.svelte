<script lang="ts">
import type { Chantier } from "#domains/planning";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import { resolve } from "$app/paths";

/** The chantier that the user picked, with who's on it. */
type PinnedChantierProps = {
  chantier: Chantier;
  /** How they're called. */
  people: readonly string[];
  onClear: () => void;
};
const { chantier, people, onClear }: PinnedChantierProps = $props();
</script>

<div class="pinned" role="status" style:--color={chantier.color}>
  <span class="color"></span>
  <span class="name" title={chantier.name}>{chantier.name}</span>
  <span class="people" title={people.join(", ")}>{people.join(", ")}</span>
  <a
    class="open"
    href={resolve("/(workspace)/chantiers/[id]", { id: chantier.id })}
    aria-label={`Open ${chantier.name}`}
  >
    Open
  </a>
  <button type="button" class="clear" title="Clear (Esc)" onclick={onClear}>
    <IconXMark />
    <span class="sr-only">Clear</span>
  </button>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .pinned {
    @apply flex h-8 max-w-full min-w-0 items-center gap-2 rounded-lg pr-1 pl-2.5 text-[13px]/5;
    box-shadow: inset 0 0 0 1px --alpha(var(--color) / 50%);
    background: --alpha(var(--color) / 10%);
  }

  .color {
    @apply size-2.5 shrink-0 rounded-xs bg-(--color);
  }

  .name {
    @apply max-w-80 min-w-0 truncate font-medium text-white;
  }

  .people {
    @apply min-w-0 truncate text-slate-400;
  }

  .open,
  .clear {
    @apply shrink-0 cursor-pointer rounded-md px-2 py-0.5 font-medium text-white hover:bg-white/10;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .clear {
    @apply p-1 text-slate-300;
  }
</style>
