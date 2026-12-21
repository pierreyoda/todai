<script lang="ts">
import { PREVIOUS_VERSION } from "../model/previousVersion";
</script>

<!-- On a workspace, or a backup, that can't be opened until its data is transferred -->
<span class="badge" title={PREVIOUS_VERSION.description}>
  {PREVIOUS_VERSION.label}
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .badge {
    /* Like the backups' kinds, tinted */
    @apply inline-flex shrink-0 items-center rounded-md px-2 py-0.5;
    @apply text-xs/4 font-medium whitespace-nowrap;
    @apply bg-amber-400/10 text-amber-300 ring-1 ring-amber-400/20 ring-inset;
  }
</style>
