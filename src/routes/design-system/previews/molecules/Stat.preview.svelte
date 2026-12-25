<script lang="ts">
import Stat from "#shared/ui/molecules/Stat.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Numbers">
  <Stat label="Completed" value={128} />
  <Stat
    label="This week"
    value={24}
    trend={{ value: "12%", direction: "up", tone: "success" }}
    detail="Since last week"
  />
  <Stat
    label="Late"
    value={3}
    trend={{ value: "2", direction: "down", tone: "success" }}
  />
  <Stat label="Waiting" value={5} trend={{ value: "0", direction: "flat" }} />
</Specimen>
