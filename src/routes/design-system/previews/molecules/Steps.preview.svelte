<script lang="ts">
import Code from "#shared/ui/atoms/Code.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Steps from "#shared/ui/molecules/Steps.svelte";
import Specimen from "../../Specimen.svelte";
</script>

{#snippet install()}
  Install it: <Code>brew install harbor</Code>, or see
  <Link href="#harbor">its page</Link>
{/snippet}
{#snippet signIn()}
  Sign in, in a terminal: <Code>harbor login</Code>
{/snippet}

<Specimen title="Numbered" stacked>
  <Steps items={[install, signIn, "Check again"]} />
</Specimen>

<Specimen title="In any order" stacked>
  <Steps numbered={false} items={["Pick a color", "Pick a name"]} />
</Specimen>
