<!-- Only loaded in development: the production build drops it, and all that it imports -->
{#if import.meta.env.DEV}
  {#await import("./DesignSystem.svelte") then { default: DesignSystem }}
    <DesignSystem />
  {/await}
{/if}
