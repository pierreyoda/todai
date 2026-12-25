<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  {
    keys: "Enter, Space, Down arrow",
    action: "Opens the menu on its first item",
  },
  { keys: "Up arrow", action: "Opens the menu on its last item" },
  { keys: "Arrows, Home, End", action: "Move between the items" },
  { keys: "Right arrow, Left arrow", action: "Open and close a submenu" },
  { keys: "A letter", action: "Goes to the next item starting with it" },
  { keys: "Enter", action: "Activates the item" },
  { keys: "Escape, Tab", action: "Close the menu, back to its button" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconArrowRight from "#shared/ui/icons/IconArrowRight.svelte";
  import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
  import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
  import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
  import IconTag from "#shared/ui/icons/IconTag.svelte";
  import IconTrash from "#shared/ui/icons/IconTrash.svelte";
  import DropdownButton from "#shared/ui/molecules/DropdownButton.svelte";
  import DropdownDivider from "#shared/ui/molecules/DropdownDivider.svelte";
  import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
  import DropdownSection from "#shared/ui/molecules/DropdownSection.svelte";
  import DropdownTrigger from "#shared/ui/molecules/DropdownTrigger.svelte";
  import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
  import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
  import DropdownSubmenu from "#shared/ui/organisms/DropdownSubmenu.svelte";
  import Specimen from "../../Specimen.svelte";

  const TAGS = [
    { name: "Harbor", color: "var(--color-hue-blue)" },
    { name: "Lighthouse", color: "var(--color-hue-pink)" },
  ];
  let picked = $state<string[]>(["Harbor"]);
  let last = $state("nothing");
  let open = $state(false);
  let anchor = $state<HTMLButtonElement>();

  const toggle = (name: string) => {
    picked = picked.includes(name)
      ? picked.filter((it) => it !== name)
      : [...picked, name];
  };
</script>

<Specimen title="Icons, submenus, tones">
  <Dropdown>
    <DropdownButton variant="secondary">Actions</DropdownButton>
    <DropdownMenu keepOpenOnClick={false}>
      <DropdownItem icon={IconPencilSquare} onclick={() => (last = "Edit")}>
        Edit…
      </DropdownItem>
      <DropdownSubmenu icon={IconArrowRight} label="Move to">
        <DropdownItem onclick={() => (last = "Today")}>Today</DropdownItem>
        <DropdownItem detail="Tue 6" onclick={() => (last = "Tomorrow")}>
          Tomorrow
        </DropdownItem>
        <DropdownDivider />
        <DropdownItem icon={IconCalendar}>Pick a date…</DropdownItem>
      </DropdownSubmenu>
      <DropdownSubmenu icon={IconTag} label="Tags" keepOpenOnClick>
        {#each TAGS as { name, color } (name)}
          <DropdownItem
            checked={picked.includes(name)}
            onclick={() => toggle(name)}
          >
            {#snippet leading()}<Dot {color} />{/snippet}
            {name}
          </DropdownItem>
        {/each}
      </DropdownSubmenu>
      <DropdownItem disabled>Archive</DropdownItem>
      <DropdownDivider />
      <DropdownItem
        icon={IconTrash}
        tone="danger"
        onclick={() => (last = "Delete")}
      >
        Delete
      </DropdownItem>
    </DropdownMenu>
  </Dropdown>
  <Text as="span" role="status">Last action: {last}</Text>
</Specimen>

<Specimen title="Sections, another trigger">
  <Dropdown>
    <DropdownTrigger>
      {#snippet children(trigger)}
        <IconButton
          icon={IconEllipsisVertical}
          label="Sprints"
          {...trigger}
        />
      {/snippet}
    </DropdownTrigger>
    <DropdownMenu compact>
      <DropdownSection label="Current">
        <DropdownItem selected detail="Oct 5 – 11">Harbor</DropdownItem>
      </DropdownSection>
      <DropdownSection label="Past">
        {#each [3, 2, 1] as count (count)}
          <DropdownItem selected={false}>Lighthouse {count}</DropdownItem>
        {/each}
      </DropdownSection>
    </DropdownMenu>
  </Dropdown>
</Specimen>

<Specimen title="Opened by its parent">
  <Button
    variant="secondary"
    size="xs"
    bind:ref={anchor}
    onclick={() => (open = true)}
  >
    Open it
  </Button>
  <Dropdown bind:open {anchor}>
    <DropdownMenu label="Opened by its parent" placement="bottom-end">
      <DropdownItem>Harbor</DropdownItem>
      <DropdownItem>Lighthouse</DropdownItem>
    </DropdownMenu>
  </Dropdown>
</Specimen>
