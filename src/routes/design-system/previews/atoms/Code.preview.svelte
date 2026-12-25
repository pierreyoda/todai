<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Left, Right, Home, End", action: "Scroll a block that's too long" },
];
</script>

<script lang="ts">
import Code from "#shared/ui/atoms/Code.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Specimen from "../../Specimen.svelte";

const PATH =
  "/Users/keeper/Documents/Harbor/Lighthouse/workspaces/harbor-lighthouse.todai";
</script>

<Specimen title="In a text" stacked>
  <Text>Sign in with <Code>gh auth login</Code>, then check again.</Text>
  <div class="w-80">
    <Text>Its database is kept at <Code wrap>{PATH}</Code>.</Text>
  </div>
</Specimen>

<Specimen title="Block" stacked>
  <Code block>{"brew install gh\ngh auth login"}</Code>
  <div class="w-80"><Code block aria-label="Path">{PATH}</Code></div>
  <div class="w-80"><Code block wrap>{PATH}</Code></div>
</Specimen>
