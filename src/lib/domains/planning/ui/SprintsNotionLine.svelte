<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { createRefreshSprintsMutation } from "../api/mutations";
import { sprintsRefreshQueryOptions } from "../api/queries";
import { describeNotionProblem } from "../model/notionProblems";
import type { NotionDatabaseSetup } from "../model/notionTypes";
import NotionStatusLine from "./NotionStatusLine.svelte";

/**
 * Tells which Notion database the sprints come from, and keeps them up to date with it while it's shown: or tells why
 * they can't be.
 */
type SprintsNotionLineProps = {
  setup: NonNullable<NotionDatabaseSetup["sprints"]>;
  /** Whether the workspace is connected to Notion: a teammate can have set its database otherwise. */
  isConnected: boolean;
  /** To connect it, or to change the database or its columns. */
  onSetup: () => void;
};
const { setup, isConnected, onSetup }: SprintsNotionLineProps = $props();

const refresh = createQuery(() => sprintsRefreshQueryOptions);
const refreshNow = createRefreshSprintsMutation();
/** Of the last check, asked for or not: the former becomes the query's. */
const problem = $derived.by(() => {
  const error = refreshNow.error ?? refresh.error;
  if (error)
    return describeNotionProblem({ kind: "failed", message: String(error) });
  const found = refresh.data?.problem;
  return found ? describeNotionProblem(found) : null;
});
</script>

<NotionStatusLine
  title={setup.database.title}
  {isConnected}
  connectHint="connect Notion to keep the sprints up to date"
  isRefreshing={refresh.isFetching || refreshNow.isPending}
  {problem}
  checkedAt={setup.lastCheck?.checkedAt}
  missing={setup.lastCheck?.hasColumns === false
    ? {
        text: "The dates of the sprints can't be read: select their columns again.",
        fix: "Select the columns",
      }
    : null}
  onRefresh={() => refreshNow.mutate()}
  {onSetup}
/>
