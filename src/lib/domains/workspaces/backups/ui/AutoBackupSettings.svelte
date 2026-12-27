<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { Workspace } from "../../model/types";
import { createSetAutoBackupMutation } from "../api/mutations";

/** Most automatic backups kept, as enforced by the backend. */
const KEEP_MAX = 100;

type AutoBackupSettingsProps = {
  workspace: Workspace;
};
const { workspace }: AutoBackupSettingsProps = $props();

const update = createSetAutoBackupMutation({
  // The saved ones again: refetched the same, they don't replace what's edited
  onError: () => {
    autoBackup = workspace.autoBackup;
    keepDraft = String(workspace.autoBackupKeep);
  },
});

// Follow the workspace's settings (once saved, or for another workspace), edited here until then
let autoBackup = $derived(workspace.autoBackup);
let keepDraft = $derived(String(workspace.autoBackupKeep));
const keep = $derived(Number(keepDraft.trim()));
const keepValid = $derived(
  Number.isInteger(keep) && keep >= 1 && keep <= KEEP_MAX,
);

const save = () => {
  if (!keepValid) return;
  if (
    autoBackup === workspace.autoBackup &&
    keep === workspace.autoBackupKeep
  ) {
    return;
  }
  update.mutate({ id: workspace.id, autoBackup, autoBackupKeep: keep });
};
</script>

<Card as="section" aria-label="Automatic backups" class="shrink-0">
  {#if update.isError}
    <ErrorBanner
      title="Could not save the automatic backups settings"
      error={update.error}
      onDismiss={() => update.reset()}
    />
  {/if}
  <Inline gap="lg" justify="between" wrap>
    <FieldCheckbox
      label="Back up daily"
      description={`When ${workspace.name} is opened, and every hour while it's open: at most once a day.`}
      bind:checked={autoBackup}
      disabled={update.isPending}
      onchange={save}
      class="min-w-0 flex-1 basis-80"
    />
    <!-- Saved when committed (Enter, or leaving the field), rather than at each keystroke -->
    <Inline>
      <Text as="span">Keep the last</Text>
      <!-- Wide enough for 3 digits -->
      <FieldText
        label="Number of automatic backups kept"
        hideLabel
        inputmode="numeric"
        autocomplete="off"
        bind:value={keepDraft}
        aria-invalid={!keepValid}
        title={`From 1 to ${KEEP_MAX}: older automatic backups are deleted`}
        disabled={update.isPending}
        onchange={save}
        class="w-16"
      />
      <Text as="span">automatic backups</Text>
    </Inline>
  </Inline>
</Card>
