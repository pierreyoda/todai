<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import { createScopeTickets, type TicketScope } from "#domains/tickets";
import ScopeTickets from "#shell/ScopeTickets.svelte";

// Fixed once opened, like the list's: left open past midnight, it's still the board of the day it was opened
const scope: TicketScope = {
  kind: "day",
  day: dateToTodaiDate(new Date()),
};
const scopeTickets = createScopeTickets(scope);
</script>

<ScopeTickets {scope} {scopeTickets} view="board" />
