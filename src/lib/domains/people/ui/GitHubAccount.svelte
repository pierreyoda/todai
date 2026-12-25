<script lang="ts">
import Icon from "#shared/ui/atoms/Icon.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconGitHub from "#shared/ui/icons/IconGitHub.svelte";
import DropdownButton from "#shared/ui/molecules/DropdownButton.svelte";
import DropdownDivider from "#shared/ui/molecules/DropdownDivider.svelte";
import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
import DropdownSection from "#shared/ui/molecules/DropdownSection.svelte";
import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
import SplitButton from "#shared/ui/organisms/SplitButton.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { GitHubLink } from "../model/github";

/** Which member of the GitHub team someone is, if any: they don't need to be one. */
type GitHubAccountProps = {
  name: string;
  link: GitHubLink;
  /** The members that they can be. */
  logins: readonly string[];
  onPick: (login: string | null) => void;
};
const { name, link, logins, onPick }: GitHubAccountProps = $props();

const login = $derived(link.kind === "linked" ? link.login : null);
</script>

{#snippet items()}
  <DropdownSection label={`${name} on GitHub`}>
    {#each logins as other (other)}
      <DropdownItem selected={other === login} onclick={() => onPick(other)}>
        {other}
      </DropdownItem>
    {/each}
  </DropdownSection>
  {#if logins.length > 0}
    <DropdownDivider />
  {/if}
  <DropdownItem
    selected={link.kind === "none"}
    onclick={() => onPick(null)}
  >
    No GitHub account
  </DropdownItem>
{/snippet}

{#if link.kind === "me"}
  <Inline as="span" gap="xs" class="mx-2" title="Your GitHub account">
    <Icon icon={IconGitHub} />
    <Text as="span" size="small" truncate>{link.login}</Text>
  </Inline>
{:else if link.kind === "suggested"}
  <SplitButton
    variant="secondary"
    size="xs"
    icon={IconGitHub}
    title={`${name} has the name of this member of your team`}
    menu={items}
    menuLabel={`Pick who ${name} is on GitHub`}
    onclick={() => onPick(link.login)}
  >
    Link {link.login}?
  </SplitButton>
{:else}
  <Dropdown>
    <DropdownButton
      variant="ghost"
      icon={IconGitHub}
      title={`Pick who ${name} is on GitHub`}
    >
      {#if login}
        {login}
      {:else}
        <Text as="span" size="small" level="muted">No GitHub account</Text>
      {/if}
    </DropdownButton>
    <DropdownMenu placement="bottom-end" keepOpenOnClick={false}>
      {@render items()}
    </DropdownMenu>
  </Dropdown>
{/if}
