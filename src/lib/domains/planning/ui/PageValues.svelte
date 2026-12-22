<script lang="ts">
import { NotionColorDot } from "#core/integrations";
import type { PageValue } from "../model/notionPages";

/** What the page of a chantier tells in Notion, under the names of its columns. */
type PageValuesProps = {
  values: readonly PageValue[];
};
const { values }: PageValuesProps = $props();
</script>

<dl class="values">
  {#each values as { label, value, color, isLate } (label)}
    <div class="value">
      <dt class="label">{label}</dt>
      <dd class={["what", isLate && "late"]}>
        {#if color}
          <NotionColorDot {color} />
        {/if}
        {value}{#if isLate}<span class="sr-only">(late)</span>{/if}
      </dd>
    </div>
  {/each}
</dl>

<style lang="postcss">
  @reference "tailwindcss";

  .values {
    @apply flex flex-wrap gap-x-6 gap-y-1 text-sm/6;
  }

  .value {
    @apply flex min-w-0 items-baseline gap-2;
  }

  .label {
    @apply shrink-0 text-xs/6 text-slate-400;
  }

  .what {
    @apply flex min-w-0 items-center gap-1.5 text-slate-200;
  }

  .late {
    @apply text-red-400;
  }
</style>
