<script lang="ts">
import { initials } from "../model/members";

type MemberAvatarProps = {
  /** How they're called. */
  name: string;
  /** For when nothing next to it tells who it is, e.g. "Assigned to Mona": also its tooltip. */
  label?: string;
};
const { name, label }: MemberAvatarProps = $props();
</script>

<span class="avatar" title={label}>
  <span aria-hidden="true">{initials(name)}</span>
  {#if label}
    <span class="sr-only">{label}</span>
  {/if}
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .avatar {
    @apply relative inline-grid size-5.5 shrink-0 place-items-center rounded-full;
    @apply bg-indigo-400/20 text-[10px]/none font-semibold text-indigo-200 ring-1 ring-indigo-300/30 ring-inset;
  }
</style>
