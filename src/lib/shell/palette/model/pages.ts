import IconArchiveBox from "#shared/ui/icons/IconArchiveBox.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconClipboardDocumentCheck from "#shared/ui/icons/IconClipboardDocumentCheck.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import IconFolderOpen from "#shared/ui/icons/IconFolderOpen.svelte";
import IconInbox from "#shared/ui/icons/IconInbox.svelte";
import IconLink from "#shared/ui/icons/IconLink.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import IconSwatch from "#shared/ui/icons/IconSwatch.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import IconViewColumns from "#shared/ui/icons/IconViewColumns.svelte";
import type { IconComponent } from "#shared/ui/props.ts";

export type PalettePage = {
  name: string;
  icon: IconComponent;
  path: string;
  /** Usable without a workspace that can be opened. */
  isSetting?: boolean;
};

/** The pages of the side panel, in its order. */
export const PAGES: readonly PalettePage[] = [
  { name: "Today", icon: IconSun, path: "/" },
  { name: "Notes of today", icon: IconDocumentText, path: "/today/notes" },
  {
    name: "Kanban of today",
    icon: IconClipboardDocumentCheck,
    path: "/today/kanban",
  },
  { name: "Backlog", icon: IconInbox, path: "/backlog" },
  { name: "Sprints", icon: IconFlag, path: "/sprints" },
  { name: "Chantiers", icon: IconRectangleStack, path: "/chantiers" },
  { name: "Team View", icon: IconViewColumns, path: "/recap" },
  { name: "Calendar", icon: IconCalendar, path: "/calendar" },
  ...[
    { name: "Workspaces", icon: IconFolderOpen, path: "/settings/workspace" },
    { name: "Backups", icon: IconArchiveBox, path: "/settings/backups" },
    { name: "Integrations", icon: IconLink, path: "/settings/integrations" },
    { name: "Team", icon: IconUsers, path: "/settings/team" },
    { name: "Appearance", icon: IconSwatch, path: "/settings/appearance" },
  ].map((page) => ({ ...page, isSetting: true })),
];
