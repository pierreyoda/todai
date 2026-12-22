<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { createRefreshChantiersMutation } from "../api/mutations";
import { chantiersRefreshQueryOptions } from "../api/queries";
import { describeNotionProblem } from "../model/notionProblems";
import type { NotionDatabaseSetup } from "../model/notionTypes";
import NotionStatusLine from "./NotionStatusLine.svelte";

/**
 * Tells which Notion database the chantiers come from, and keeps them up to date with it while it's shown: or tells why
 * they can't be.
 */
type NotionLineProps = {
  setup: NotionDatabaseSetup;
  /** Whether the workspace is connected to Notion: a teammate can have set its database otherwise. */
  isConnected: boolean;
  /** To connect it, or to change the database or its columns. */
  onSetup: () => void;
};
const { setup, isConnected, onSetup }: NotionLineProps = $props();

const refresh = createQuery(() => chantiersRefreshQueryOptions);
const refreshNow = createRefreshChantiersMutation();
/** Of the last check, asked for or not: the former becomes the query's. */
const problem = $derived.by(() => {
  const error = refreshNow.error ?? refresh.error;
  if (error)
    return describeNotionProblem({ kind: "failed", message: String(error) });
  const found = refresh.data?.problem;
  return found ? describeNotionProblem(found) : null;
});
const isStatusMissing = $derived(
  !!setup.lastCheck && !setup.lastCheck.statuses,
);
</script>

<NotionStatusLine
  title={setup.database.title}
  {isConnected}
  connectHint="connect Notion to see where they stand"
  isRefreshing={refresh.isFetching || refreshNow.isPending}
  {problem}
  checkedAt={setup.lastCheck?.checkedAt}
  missing={isStatusMissing
    ? {
        text: `The column ${setup.database.statusColumn.name} isn't in this database anymore: the chantiers keep their last status.`,
        fix: "Select a column",
      }
    : null}
  onRefresh={() => refreshNow.mutate()}
  {onSetup}
/>
