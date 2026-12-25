<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [{ keys: "Enter", action: "Opens the link" }];
</script>

<script lang="ts">
  import Breadcrumbs from "#shared/ui/molecules/Breadcrumbs.svelte";
  import Specimen from "../../Specimen.svelte";

  const items = [
    { label: "Chantiers", href: "#chantiers" },
    { label: "Harbor", href: "#harbor" },
    { label: "Repaint the lighthouse" },
  ];
</script>

<Specimen title="Position" stacked>
  <Breadcrumbs {items} />
  <Breadcrumbs {items} label="Narrow breadcrumbs" class="w-56" />
</Specimen>
