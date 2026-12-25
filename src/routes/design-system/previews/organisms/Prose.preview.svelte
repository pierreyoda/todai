<script lang="ts">
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Prose from "#shared/ui/organisms/Prose.svelte";
import Specimen from "../../Specimen.svelte";

/** As a Markdown renderer gives it. */
const HTML = `
    <h1>The lighthouse</h1>
    <p>Its lamp turns <strong>every night</strong>, and <em>sometimes</em> <del>never</del> in the fog: see
      <a href="#log">the log</a>, or run <code>lamp --on</code>.</p>
    <h2>Before the storm</h2>
    <ul><li>Close the shutters</li><li>Fill the tank<ul><li>With oil</li></ul></li></ul>
    <ol><li>Climb the stairs</li><li>Light the lamp</li></ol>
    <blockquote><p>The sea is calm tonight.</p></blockquote>
    <h3>Code</h3>
    <pre><code>const lamp = "on";</code></pre>
    <hr>
    <table><thead><tr><th>Boat</th><th>Length</th></tr></thead>
      <tbody><tr><td>Seagull</td><td>12 m</td></tr><tr><td>Heron</td><td>21 m</td></tr></tbody></table>`;
</script>

{#snippet html()}
  <!-- biome-ignore lint/security/noDangerouslySetInnerHtml: written above -->
  {@html HTML}
{/snippet}

<Specimen title="Sizes" stacked>
  <Prose>{@render html()}</Prose>
  <Prose size="sm">{@render html()}</Prose>
</Specimen>

<Specimen title="Muted" stacked>
  <Prose muted size="sm">{@render html()}</Prose>
</Specimen>

<Specimen title="Tasks" stacked>
  <Prose>
    <ul>
      <li data-task="open">
        <Checkbox aria-label="Clean the lens" />
        <div>Clean the lens</div>
      </li>
      <li data-task="done">
        <Checkbox checked aria-label="Buy some oil" />
        <div>Buy some oil</div>
      </li>
      <li data-task="done">
        <Checkbox checked aria-label="Repair the stairs" />
        <div>
          Repair the stairs
          <ul>
            <li data-task="open">
              <Checkbox aria-label="Paint them" />
              <div>Paint them</div>
            </li>
          </ul>
        </div>
      </li>
    </ul>
  </Prose>
</Specimen>
