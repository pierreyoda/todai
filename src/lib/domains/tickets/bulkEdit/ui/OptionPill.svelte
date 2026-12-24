<script lang="ts">
import { NotionColorDot } from "#core/integrations";
import type { NotionOption } from "../../links/model/types";

/** An option of a column in Notion, with its color: `null` for none. */
type OptionPillProps = {
  option: NotionOption | null;
};
const { option }: OptionPillProps = $props();
</script>

<span class={["pill", !option && "none"]}>
  {#if option}
    <NotionColorDot color={option.color} />
  {/if}
  <span class="name">{option?.name ?? "Empty"}</span>
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .pill {
    @apply inline-flex min-w-0 items-center gap-1.5 text-slate-200;

    &.none {
      @apply text-slate-400 italic;
    }
  }

  .name {
    @apply truncate;
  }
</style>
