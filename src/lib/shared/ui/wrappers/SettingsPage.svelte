<script lang="ts">
import type { Snippet } from "svelte";
import Text from "../atoms/Text.svelte";
import type { Content } from "../props";
import Page, { type PageProps } from "./Page.svelte";
import PageHeader from "./PageHeader.svelte";

/** A page of the settings: a title, then groups of settings. */
type SettingsPageProps = Omit<
  PageProps,
  "title" | "padding" | "gap" | "scroll"
> & {
  title: Content;
  /** What these settings are for. */
  intro?: Content;
  /** Above the settings: e.g. which workspace they're those of, and what can be done with it. */
  toolbar?: Snippet;
  children: Snippet;
};
const {
  title,
  intro,
  toolbar,
  children,
  width = "md",
  ...rest
}: SettingsPageProps = $props();
</script>

<Page {width} label={typeof title === "string" ? title : undefined} {...rest}>
  <PageHeader {title} />
  {@render toolbar?.()}
  {#if typeof intro === "string"}
    <Text level="muted">{intro}</Text>
  {:else}
    {@render intro?.()}
  {/if}
  {@render children()}
</Page>
