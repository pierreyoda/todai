<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import { createScopeTickets, type TicketScope } from "#domains/tickets";
import ScopeTickets from "#shell/ScopeTickets.svelte";

const scope: TicketScope = {
  kind: "day",
  day: dateToTodaiDate(new Date()),
};
const scopeTickets = createScopeTickets(scope);
</script>

<ScopeTickets {scope} {scopeTickets} />
