<script lang="ts">
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconInbox from "#shared/ui/icons/IconInbox.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import NavItem from "#shared/ui/molecules/NavItem.svelte";
import Sidebar from "#shared/ui/organisms/Sidebar.svelte";
import SidebarSection from "#shared/ui/organisms/SidebarSection.svelte";
import AppShell from "#shared/ui/wrappers/AppShell.svelte";
import Page from "#shared/ui/wrappers/Page.svelte";
import PageHeader from "#shared/ui/wrappers/PageHeader.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="With a side panel and a banner" stacked>
  <Surface class="h-72 overflow-hidden">
    <AppShell>
      {#snippet banner()}
        <Surface tone="info" radius="none" padding="sm">
          <Text align="center">A message for every page</Text>
        </Surface>
      {/snippet}
      {#snippet sidebar()}
        <Sidebar>
          <SidebarSection as="nav" label="Pages">
            <NavItem label="Today" icon={IconSun} href="#today" current />
            <NavItem label="Backlog" icon={IconInbox} href="#backlog" />
          </SidebarSection>
        </Sidebar>
      {/snippet}
      <Page>
        <PageHeader title="Today" subtitle="The page takes the width left" />
      </Page>
    </AppShell>
  </Surface>
</Specimen>
