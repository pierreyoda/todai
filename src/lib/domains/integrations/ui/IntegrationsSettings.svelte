<script lang="ts">
import type { Workspace } from "#domains/workspaces";
import { WorkspacePicker } from "#domains/workspaces";
import Text from "#shared/ui/atoms/Text.svelte";
import SettingsPage from "#shared/ui/wrappers/SettingsPage.svelte";
import Toolbar from "#shared/ui/wrappers/Toolbar.svelte";
import { goto } from "$app/navigation";
import GitHubCard from "./GitHubCard.svelte";
import LinksBehaviorSettings from "./LinksBehaviorSettings.svelte";
import NotionCard from "./NotionCard.svelte";

type IntegrationsSettingsProps = {
  workspaces: readonly Workspace[];
  /** The one whose integrations are shown, among `workspaces`. */
  workspace: Workspace;
};
const { workspaces, workspace }: IntegrationsSettingsProps = $props();
</script>

<SettingsPage
  title="Integrations"
  intro="todai reads the pull requests, issues and Notion pages linked to this workspace's tickets, to show where they stand. It never writes to them, but for the bulk edits of tickets that you confirm, in Notion. GitHub's token stays with the GitHub CLI; Notion's is kept in your macOS Keychain."
>
  {#snippet toolbar()}
    <Toolbar label="Workspace" gap="md">
      {#snippet start()}
        <WorkspacePicker
          {workspaces}
          selected={workspace}
          onPicked={({ id }) =>
            // Keeps the focus on the picker
            goto(`?workspace=${id}`, { replace: true, reset: false })}
        />
      {/snippet}
      <Text level="muted" class="min-w-0 flex-1">
        Each workspace has its own connections: one can use your own GitHub
        account and Notion workspace, another your company's.
      </Text>
    </Toolbar>
  {/snippet}
  <!-- Recreated for each workspace, so that outcomes (e.g. a failed disconnection) don't carry over -->
  {#key workspace.id}
    <GitHubCard {workspace} />
    <NotionCard {workspace} />
    <LinksBehaviorSettings {workspace} />
  {/key}
</SettingsPage>
