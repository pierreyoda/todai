<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import IconClock from "#shared/ui/icons/IconClock.svelte";
import type { Tone } from "#shared/ui/props.ts";
import type { WorkspaceBackupKind } from "../model/types";

const LABELS: Record<WorkspaceBackupKind, string> = {
  manual: "Manual",
  automatic: "Automatic",
  pre_migration: "Before update",
  pre_restore: "Before restore",
  pre_pull: "Before pull",
  pre_discard: "Before discard",
};

const DESCRIPTIONS: Record<WorkspaceBackupKind, string> = {
  manual: "Made on request",
  automatic: "Made when the workspace was opened, at most once a day",
  pre_migration:
    "Made before an update of todai changed the workspace's database",
  pre_restore: "The workspace's state before restoring another backup",
  pre_pull: "The workspace's state before getting the changes of the team",
  pre_discard:
    "The workspace's state before discarding changes that the team didn't accept",
};

/** Neutral for the routine ones. */
const TONES: Record<WorkspaceBackupKind, Tone> = {
  manual: "accent",
  automatic: "neutral",
  pre_migration: "info",
  pre_restore: "warning",
  pre_pull: "warning",
  pre_discard: "warning",
};

type BackupKindBadgeProps = {
  kind: WorkspaceBackupKind;
};
const { kind }: BackupKindBadgeProps = $props();
</script>

<Badge
  tone={TONES[kind]}
  icon={kind === "automatic" ? IconClock : undefined}
  title={DESCRIPTIONS[kind]}
>
  {LABELS[kind]}
</Badge>
