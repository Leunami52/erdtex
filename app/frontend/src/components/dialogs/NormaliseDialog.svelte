<script lang="ts">
  // Normalise… (ROADMAP_FD.md, F10, F11): what curing a functional dependency changes, before it
  // changes anything: the explanation, the names of new elements, the relations before and after and
  // the diagram afterwards.  Apply is one undoable step; where no cure applies, only the relation split
  // in two is shown.
  import { untrack } from "svelte";
  import type { App } from "../../lib/app.svelte";
  import { Diagram } from "../../lib/core";
  import { fit, zoomOf, zoomTo, type View } from "../../lib/view";

  interface Plan {
    cure: "split" | "move" | "cardinality" | "none";
    title: string;
    explanation: string;
    text: string | null;
    before: string[];
    after: string[];
    entity: string;
    relationship: string;
    error: string | null;
  }

  let { app, fd, close }: { app: App; fd: number; close: () => void } = $props();
  const tab = untrack(() => app.current);
  let entity = $state<string | null>(null);
  let relationship = $state<string | null>(null);
  let box: HTMLDivElement | undefined = $state();
  let pane: HTMLDivElement | undefined = $state();
  let size = $state({ w: 500, h: 400 });
  let view = $state<View | null>(null);
  $effect(() => box?.focus());

  const plan: Plan = $derived.by(() => {
    void tab.version;
    return JSON.parse(tab.diagram.normalise_plan(fd, entity ?? undefined, relationship ?? undefined)) as Plan;
  });

  // the diagram afterwards, drawn as on the canvas
  const preview = $derived.by(() => {
    if (!plan.text) return null;
    const d = new Diagram(plan.text, "er");
    d.set_language(app.language);
    const b = d.bounds();
    const svg = d.drawing(false, 2);
    d.free();
    return { svg: `<defs>${svg[0]}</defs>${svg[1]}`, bounds: b.length === 4 ? ([b[0], b[1], b[2], b[3]] as [number, number, number, number]) : null };
  });
  const shown = $derived(view ?? fit(preview?.bounds ?? null, size.w, size.h));

  $effect(() => {
    if (!pane) return;
    const ro = new ResizeObserver(() => {
      if (pane) size = { w: pane.clientWidth, h: pane.clientHeight };
    });
    ro.observe(pane);
    return () => ro.disconnect();
  });

  function apply() {
    if (!plan.text || plan.error) return;
    const done = app.edit((d) => d.normalise_apply(fd, entity ?? undefined, relationship ?? undefined));
    if (done) app.message(`${plan.title}. Undo takes it back.`, 5000);
    close();
  }

  function onKey(e: KeyboardEvent) {
    e.stopPropagation();
    if (e.key === "Escape") {
      e.preventDefault();
      close();
    }
  }

  function wheel(e: WheelEvent) {
    e.preventDefault();
    const r = pane!.getBoundingClientRect();
    view = zoomTo(shown, zoomOf(shown) * 1.15 ** (-e.deltaY / 100), e.clientX - r.left, e.clientY - r.top);
  }

  let drag: { x: number; y: number } | null = null;
  function down(e: PointerEvent) {
    drag = { x: e.clientX, y: e.clientY };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!drag) return;
    view = { ...shown, tx: shown.tx + e.clientX - drag.x, ty: shown.ty + e.clientY - drag.y };
    drag = { x: e.clientX, y: e.clientY };
  }
</script>

<div class="backdrop" role="presentation">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="dialog" role="dialog" aria-modal="true" aria-label="Normalise" tabindex="-1" bind:this={box} onkeydown={onKey} data-testid="normalise">
    <div class="title">Normalise</div>
    <div class="main">
      <div class="left">
        <p data-testid="normalise-explanation" data-cure={plan.cure}>{plan.explanation}</p>
        {#if plan.cure === "split"}
          <div class="form">
            <label for="nf-entity">New entity type</label>
            <input id="nf-entity" value={plan.entity} oninput={(e) => (entity = e.currentTarget.value)} data-testid="normalise-entity" />
            <label for="nf-rel">Relationship type</label>
            <input id="nf-rel" value={plan.relationship} oninput={(e) => (relationship = e.currentTarget.value)} data-testid="normalise-relationship" />
          </div>
        {/if}
        {#if plan.error}<p class="bad" data-testid="normalise-error">{plan.error}</p>{/if}
        <div class="relations">
          <div>
            <h4>Relations now</h4>
            <ul data-testid="normalise-before">
              {#each plan.before as l}<li class:gone={plan.after.length > 0 && !plan.after.includes(l)}>{l}</li>{/each}
            </ul>
          </div>
          <div>
            <h4>{plan.text ? "Afterwards" : "Split (not applied to the diagram)"}</h4>
            <ul data-testid="normalise-after">
              {#each plan.after as l}<li class:new={!plan.before.includes(l)}>{l}</li>{/each}
            </ul>
          </div>
        </div>
      </div>
      <div
        class="preview"
        bind:this={pane}
        role="img"
        aria-label="The diagram afterwards"
        title="The diagram afterwards — wheel: zoom, drag: move, double-click: fit"
        onwheel={wheel}
        onpointerdown={down}
        onpointermove={move}
        onpointerup={() => (drag = null)}
        ondblclick={() => (view = null)}
      >
        {#if preview}
          <svg width={size.w} height={size.h}>
            <g transform="matrix({shown.k} 0 0 {-shown.k} {shown.tx} {shown.ty})">{@html preview.svg}</g>
          </svg>
        {:else}
          <p class="none">No change to the diagram.</p>
        {/if}
      </div>
    </div>
    <div class="buttons">
      <button class="rule" title="The cures in the rule books" onclick={() => app.openRule("NF-9")}>NF-9</button>
      <span class="grow"></span>
      <button onclick={apply} disabled={!plan.text || !!plan.error} data-testid="normalise-apply">Apply</button>
      <button onclick={close}>{plan.text ? "Cancel" : "Close"}</button>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 30%);
    display: grid;
    place-items: center;
    z-index: 40;
  }
  .dialog {
    display: flex;
    flex-direction: column;
    width: min(1150px, 96vw);
    height: min(720px, 94vh);
    background: var(--window);
    color: var(--text);
    border: 1px solid var(--mid);
    border-radius: 6px;
    box-shadow: 0 8px 30px rgb(0 0 0 / 35%);
    outline: none;
  }
  .title {
    padding: 8px 12px;
    font-weight: 600;
    border-bottom: 1px solid var(--mid);
  }
  .main {
    display: flex;
    flex: 1;
    min-height: 0;
    gap: 8px;
    padding: 8px;
  }
  .left {
    width: 45%;
    display: flex;
    flex-direction: column;
    min-height: 0;
    overflow: auto;
  }
  .form {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: 6px 10px;
    align-items: center;
    margin-bottom: 6px;
  }
  input {
    font: inherit;
    color: var(--text);
    background: var(--base);
    border: 1px solid var(--mid);
  }
  .relations {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  h4 {
    margin: 10px 0 4px;
    font-size: 13px;
  }
  ul {
    margin: 0;
    padding: 4px;
    list-style: none;
    border: 1px solid var(--mid);
    background: var(--base);
    font: 12px monospace;
    min-height: 3em;
    user-select: text;
  }
  li {
    padding: 1px 2px;
    overflow-wrap: anywhere;
  }
  .gone {
    text-decoration: line-through;
    opacity: 0.7;
  }
  .new {
    color: var(--highlight);
  }
  .preview {
    flex: 1;
    min-width: 0;
    background: #fff;
    border: 1px solid var(--mid);
    overflow: hidden;
    cursor: grab;
  }
  .none {
    color: #666;
    margin: 12px;
  }
  .bad {
    color: #c00;
  }
  .buttons {
    display: flex;
    gap: 8px;
    padding: 8px 12px;
  }
  .grow {
    flex: 1;
  }
  button {
    font: inherit;
    color: var(--text);
    background: var(--button);
    border: 1px solid var(--mid);
    border-radius: 4px;
    padding: 4px 14px;
  }
  .rule {
    font-family: monospace;
    color: var(--highlight);
    text-decoration: underline;
    background: none;
    border: 0;
    padding: 0 4px;
    cursor: pointer;
  }
</style>
