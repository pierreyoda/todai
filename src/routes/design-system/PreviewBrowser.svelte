<script lang="ts">
import type { Attachment } from "svelte/attachments";
import Heading from "#shared/ui/atoms/Heading.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import IconSwatch from "#shared/ui/icons/IconSwatch.svelte";
import NavItem from "#shared/ui/molecules/NavItem.svelte";
import SearchField from "#shared/ui/molecules/SearchField.svelte";
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import Sidebar from "#shared/ui/organisms/Sidebar.svelte";
import SidebarSection from "#shared/ui/organisms/SidebarSection.svelte";
import AppShell from "#shared/ui/wrappers/AppShell.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { page } from "$app/state";
import { browsePreviews } from "./browse";
import PreviewCard from "./PreviewCard.svelte";
import { loadParts, previews } from "./previews";
import Tokens from "./Tokens.svelte";

/** Finds a component by its level or its name, and shows it alone, at an address of its own. */

const ALL = "all";
const names = Object.keys(previews);
const addressOf = (name?: string) =>
  `${resolve("/design-system")}${name ? `?component=${name}` : ""}` as const;

/** `null` for the tokens. */
const shown = $derived(page.url.searchParams.get("component"));
const load = $derived(shown ? previews[shown] : undefined);
const title = $derived(
  shown === ALL ? "All components" : (shown?.split("/").at(-1) ?? "Tokens"),
);

let search = $state("");
const isSearching = $derived(search.trim() !== "");
let parts = $state.raw<Awaited<ReturnType<typeof loadParts>>>();
$effect(() => {
  // Reads all the previews: only once they're searched
  if (isSearching && !parts) void loadParts().then((found) => (parts = found));
});
const groups = $derived(browsePreviews(names, search, parts));
const openFirst = (event: KeyboardEvent) => {
  const first = groups[0]?.items[0];
  if (event.key !== "Enter" || event.isComposing || !isSearching || !first)
    return;
  event.preventDefault();
  void goto(addressOf(first.name), { reset: false });
};

/** In view in the panel, e.g. once opened by its address. */
const followShown: Attachment<HTMLElement> = (panel) => {
  void shown;
  panel
    .querySelector('[aria-current="page"]')
    ?.scrollIntoView({ block: "nearest" });
};

const THEMES = [
  { value: "dark", label: "Dark" },
  { value: "light", label: "Light" },
] as const;
let theme = $state<(typeof THEMES)[number]["value"]>("dark");
$effect(() => {
  document.documentElement.dataset.theme = theme;
});
</script>

<svelte:head><title>{title} · Design system</title></svelte:head>

<!-- The focus stays on the link that was followed, to go on from it -->
<AppShell data-sveltekit-reset="false">
  {#snippet sidebar()}
    <Sidebar label="Components" {@attach followShown}>
      {#snippet header()}
        <Stack gap="md">
          <Heading level={1} size="title" class="mx-2.5 mt-1">
            Design system
          </Heading>
          <SearchField
            bind:value={search}
            label="Search components"
            shortcut
            onkeydown={openFirst}
          />
        </Stack>
      {/snippet}
      {#snippet scrollable()}
        {#if !isSearching}
          <SidebarSection as="nav" label="Overview">
            <NavItem
              label="Tokens"
              icon={IconSwatch}
              href={addressOf()}
              current={!shown}
            />
            <NavItem
              label="All components"
              icon={IconRectangleStack}
              href={addressOf(ALL)}
              count={names.length}
              current={shown === ALL}
            />
          </SidebarSection>
        {/if}
        {#each groups as { title, items } (title)}
          <SidebarSection as="nav" {title}>
            {#each items as { name, label, part } (name)}
              <NavItem
                {label}
                hint={part}
                href={addressOf(name)}
                current={name === shown}
              />
            {/each}
          </SidebarSection>
        {:else}
          <Text level="muted" role="status" class="mx-2.5">
            No component has this name.
          </Text>
        {/each}
      {/snippet}
      {#snippet footer()}
        <SegmentedControl
          label="Theme"
          class="self-start"
          options={THEMES}
          value={theme}
          onPick={(value) => (theme = value)}
        />
      {/snippet}
    </Sidebar>
  {/snippet}

  <!-- From its top each time -->
  {#key shown}
    <ScrollArea label={title} class="flex-1">
      <Stack gap="xl" class="m-6">
        {#if !shown}
          <Tokens />
        {:else if shown === ALL}
          {#each Object.entries(previews) as [name, load] (name)}
            <PreviewCard {name} {load} href={addressOf(name)} />
          {/each}
        {:else if load}
          <PreviewCard name={shown} {load} />
        {:else}
          <EmptyState
            title="No such component"
            hint={`${shown} has no preview.`}
          />
        {/if}
      </Stack>
    </ScrollArea>
  {/key}
</AppShell>
