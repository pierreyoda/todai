<script lang="ts">
import { taskProgress } from "#core/markdown";
import Badge from "#shared/ui/atoms/Badge.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";

/** How many tasks of a ticket's description are done, as a chip like its links: nothing without any. */
type TicketTasksProps = {
  description: string | null;
};
const { description }: TicketTasksProps = $props();

const tasks = $derived(taskProgress(description ?? ""));
const words = $derived(`${tasks.done} of ${tasks.total} tasks done`);
</script>

{#if tasks.total > 0}
  <Badge size="sm" icon={IconCheckCircle} title={words}>
    <span aria-hidden="true">{tasks.done}/{tasks.total}</span>
    <VisuallyHidden>{words}</VisuallyHidden>
  </Badge>
{/if}
