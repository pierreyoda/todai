<script lang="ts">
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Code from "#shared/ui/atoms/Code.svelte";
import Divider from "#shared/ui/atoms/Divider.svelte";
import Heading from "#shared/ui/atoms/Heading.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import IconQuestionMarkCircle from "#shared/ui/icons/IconQuestionMarkCircle.svelte";
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import ShortcutHint from "#shared/ui/molecules/ShortcutHint.svelte";
import Popover from "#shared/ui/organisms/Popover.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { IS_MAC } from "#shared/utils/platform.ts";

const NAME = "Markdown cheatsheet";
const modifier = IS_MAC ? "⌘" : "Ctrl+";
</script>

{#snippet typed(texts: readonly string[])}
  <Inline gap="xs" wrap>
    {#each texts as text (text)}<Code>{text}</Code>{/each}
  </Inline>
{/snippet}
{#snippet note(text: string)}
  <Text as="span" size="small" level="muted">{text}</Text>
{/snippet}

{#snippet titles()}{@render typed(["# Title", "## Section"])}{/snippet}
{#snippet shownTitles()}
  <Inline align="baseline">
    <Text as="span" size="control" level="strong" weight="semibold">Title</Text>
    <Text as="span" size="small" level="strong" weight="semibold">Section</Text>
  </Inline>
{/snippet}

{#snippet emphasis()}{@render typed(["**bold**", "_italic_"])}{/snippet}
{#snippet shownEmphasis()}
  <Text as="strong" level="strong">bold</Text> <Text as="em">italic</Text>
{/snippet}

{#snippet struck()}{@render typed(["~~struck~~"])}{/snippet}
{#snippet shownStruck()}
  <Text as="span" level="muted" struck>struck</Text>
{/snippet}

{#snippet lists()}{@render typed(["- item", "1. item"])}{/snippet}
{#snippet shownLists()}
  <Inline gap="md">
    <Text as="span">• item</Text>
    <Text as="span">1. item</Text>
  </Inline>
{/snippet}

{#snippet tasks()}{@render typed(["- [ ] task", "- [x] done"])}{/snippet}
{#snippet shownTasks()}
  <Inline>
    <Checkbox disabled aria-hidden="true" />
    <Text as="span">task</Text>
    {@render note("click to check")}
  </Inline>
{/snippet}

{#snippet link()}{@render typed(["[text](https://…)"])}{/snippet}
{#snippet shownLink()}
  <Inline align="baseline">
    <Text as="span" tone="accent" weight="medium">text</Text>
    {@render note("opens in your browser")}
  </Inline>
{/snippet}

{#snippet code()}{@render typed(["`code`", "```block```"])}{/snippet}
{#snippet shownCode()}<Code>code</Code>{/snippet}

{#snippet quote()}{@render typed(["> quote"])}{/snippet}
{#snippet shownQuote()}
  <Inline>
    <Divider orientation="vertical" aria-hidden="true" />
    <Text as="em" level="muted">quote</Text>
  </Inline>
{/snippet}

{#snippet table()}
  {@render typed(["| a | b |"])}
  {@render typed(["| - | - |"])}
{/snippet}
{#snippet shownTable()}{@render note("a table")}{/snippet}

{#snippet divider()}{@render typed(["---"])}{/snippet}
{#snippet shownDivider()}
  <Divider aria-hidden="true" class="my-2" />
  <VisuallyHidden>a divider</VisuallyHidden>
{/snippet}

<Popover label={NAME} placement="bottom-end" size="lg" padding="none">
  {#snippet trigger(attributes)}
    <IconButton icon={IconQuestionMarkCircle} label={NAME} {...attributes} />
  {/snippet}
  {#snippet header()}
    <Inline align="baseline" justify="between">
      <Heading level={2} size="caption">Markdown</Heading>
      {@render note("You type → you get")}
    </Inline>
  {/snippet}
  <DescriptionList
    divided
    items={[
      { key: "titles", label: titles, value: shownTitles },
      { key: "emphasis", label: emphasis, value: shownEmphasis },
      { key: "struck", label: struck, value: shownStruck },
      { key: "lists", label: lists, value: shownLists },
      { key: "tasks", label: tasks, value: shownTasks },
      { key: "link", label: link, value: shownLink },
      { key: "code", label: code, value: shownCode },
      { key: "quote", label: quote, value: shownQuote },
      { key: "table", label: table, value: shownTable },
      { key: "divider", label: divider, value: shownDivider },
    ]}
  />
  {#snippet footer()}
    <Inline gap="md" wrap>
      <ShortcutHint keys="{modifier}B" label="bold" />
      <ShortcutHint keys="{modifier}I" label="italic" />
      <ShortcutHint keys="Tab" label="indent" />
      <ShortcutHint keys="Enter" label="continues a list" />
      <ShortcutHint keys="Esc" label="leaves the editor" />
    </Inline>
  {/snippet}
</Popover>
