<script lang="ts">
  // The functional dependencies of an entity type, relationship type or object type: each as text
  // (`Zip -> City`), names that mean nothing here marked; a field to add one; those that follow from the
  // keys, greyed (never written).  An emptied FD is removed.
  import type { Outcome } from "../../lib/app.svelte";
  import { changed, orig, selectOnFocus, type FdRow } from "../../lib/panel";

  let {
    rows,
    implied,
    names,
    set,
  }: {
    rows: FdRow[];
    implied: string[];
    names: string[];
    set: (id: string, value: string) => Promise<Outcome>;
  } = $props();

  const problem = (r: FdRow) =>
    r.malformed ? `This FD means nothing: ${r.malformed}.` : r.bad.length ? `Not attributes that can be used here: ${r.bad.join(", ")}` : "";
  const help = $derived(names.length ? `Names: ${names.join(", ")}. Write A, B -> C.` : "Write A, B -> C.");

  async function add(el: HTMLInputElement) {
    const v = el.value.trim();
    if (!v) return;
    await set("fd.add", v);
    el.value = "";
  }
</script>

<div class="fds" data-testid="fds">
  {#each rows as r (r.key)}
    <div class="fd" class:bad={!!problem(r)} title={problem(r) || help}>
      <input
        type="text"
        spellcheck="false"
        value={r.text}
        use:orig={r.text}
        use:selectOnFocus
        data-fd={r.key}
        onchange={(e) => changed(e.currentTarget) && set(`fd.${r.key}`, e.currentTarget.value)}
        onkeydown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            if (changed(e.currentTarget)) void set(`fd.${r.key}`, e.currentTarget.value);
          }
        }}
      />
      <button title="Remove this functional dependency" aria-label="Remove" data-remove-fd={r.key} onclick={() => set(`fd.remove.${r.key}`, "")}>×</button>
    </div>
  {/each}
  <input
    class="new"
    type="text"
    spellcheck="false"
    placeholder="Add: Zip -> City"
    title={help}
    data-testid="fd-add"
    onchange={(e) => add(e.currentTarget)}
    onkeydown={(e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        void add(e.currentTarget);
      }
    }}
  />
  {#each implied as t, k (k)}
    <div class="implied" title="Follows from a key: never written into the file">{t.replace(" -> ", " → ")} <i>(key)</i></div>
  {/each}
</div>

<style>
  .fds {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .fd {
    display: flex;
    gap: 3px;
  }
  .fd input,
  .new {
    flex: 1;
    min-width: 0;
    font-family: var(--mono, monospace);
  }
  .fd.bad input {
    border-color: #c0392b;
    text-decoration: wavy underline #c0392b;
  }
  .fd button {
    padding: 0 6px;
  }
  .implied {
    opacity: 0.6;
    font-family: var(--mono, monospace);
    font-size: 0.92em;
    padding-left: 3px;
  }
</style>
