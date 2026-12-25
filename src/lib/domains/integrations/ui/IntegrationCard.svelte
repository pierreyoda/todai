<script lang="ts">
import type { Snippet } from "svelte";
import Badge from "#shared/ui/atoms/Badge.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import IconTile from "#shared/ui/atoms/IconTile.svelte";
import type { IconComponent } from "#shared/ui/props.ts";
import SettingsGroup from "#shared/ui/wrappers/SettingsGroup.svelte";

/**
 * A provider's card, in the integrations settings: its name, then how the workspace is connected to it. What's
 * particular to the provider comes from its own card (e.g. `GitHubCard`).
 */
type IntegrationCardProps = {
  /** E.g. "GitHub". */
  name: string;
  /** What it shows of the links' items, e.g. "Pull requests and issues: state, checks and reviews". */
  subtitle: string;
  logo: IconComponent;
  /**
   * How the workspace is connected to it:
   * - `connected`;
   * - `attention`: connected, but its connection needs the user;
   * - `checking`: not known yet;
   * - `not_connected`: offers to connect it.
   */
  state: "connected" | "attention" | "checking" | "not_connected";
  /** Starts connecting the workspace, e.g. by opening a modal. */
  onConnect: () => void;
  children: Snippet;
};
const {
  name,
  subtitle,
  logo,
  state,
  onConnect,
  children,
}: IntegrationCardProps = $props();
</script>

<SettingsGroup title={name} hint={subtitle} level={3} gap="md">
  {#snippet leading()}
    <IconTile icon={logo} />
  {/snippet}
  {#snippet actions()}
    {#if state === "connected"}
      <Badge tone="success" dot>Connected</Badge>
    {:else if state === "attention"}
      <Badge tone="warning" dot>Needs attention</Badge>
    {:else if state === "checking"}
      <Badge dot role="status">Checking…</Badge>
    {:else}
      <Button onclick={onConnect}>Connect {name}</Button>
    {/if}
  {/snippet}
  {@render children()}
</SettingsGroup>
