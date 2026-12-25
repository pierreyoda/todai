<script lang="ts" module>
/** Read from the tokens themselves, so that a new one shows up on its own. */
const namesOf = (prefix: string): string[] =>
  [...document.styleSheets]
    .flatMap((sheet) => {
      try {
        return [...sheet.cssRules];
      } catch {
        return [];
      }
    })
    .flatMap((rule) =>
      "cssRules" in rule ? [...(rule as CSSGroupingRule).cssRules] : [rule],
    )
    .flatMap((rule) =>
      rule instanceof CSSStyleRule && rule.selectorText.includes(":root")
        ? [...rule.style].filter((name) => name.startsWith(prefix))
        : [],
    )
    .filter(
      (name, i, all) =>
        all.indexOf(name) === i && !/-\d+$|-(white|black)$/.test(name),
    );
</script>

<script lang="ts">
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import Heading from "#shared/ui/atoms/Heading.svelte";
  import Surface from "#shared/ui/atoms/Surface.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";

  const colors = namesOf("--color-");
  const SIZES = ["caption", "small", "body", "control"] as const;
</script>

<Surface as="section" padding="lg">
  <Stack gap="lg">
    <Heading level={2} size="title">Tokens</Heading>
    <Inline as="ul" gap="lg" wrap aria-label="Colors">
      {#each colors as name (name)}
        <li>
          <Inline gap="xs">
            <Dot size="md" color={`var(${name})`} />
            <Text as="span" size="small">{name.replace("--color-", "")}</Text>
          </Inline>
        </li>
      {/each}
    </Inline>
    <Stack gap="xs">
      {#each SIZES as size (size)}
        <Text {size}>text-{size}: Plan the day, then write a note</Text>
      {/each}
    </Stack>
  </Stack>
</Surface>
