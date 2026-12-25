<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import { PREVIOUS_VERSION } from "../model/previousVersion";
</script>

<!-- On a workspace, or a backup, that can't be opened until its data is transferred -->
<Badge tone="warning" title={PREVIOUS_VERSION.description}>
  {PREVIOUS_VERSION.label}
</Badge>
