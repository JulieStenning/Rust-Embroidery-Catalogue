<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script>
  import { deleteTag as removeTag, updateTag } from "../api/commandAdapter";
  import { validateTagDescription } from "../utils/tagHelpers.js";
  import { addToast } from "../stores/toastStore.js";
  import { tagChangeStore } from "../stores/tagChangeStore.js";
  import { beginBusy, endBusy } from "../stores/busyStore.js";

  /**
   * @typedef {import("../types/ipc").AdminTagSummary} AdminTagSummary
   * @typedef {{ id: number, description: string, tag_group?: string | null, design_count: number, is_system?: boolean }} TagRow
   */

  /** @type {{ tags: TagRow[], group: string, onRefresh: (force?: boolean) => Promise<void>, onOpenMatches?: (tag: TagRow) => void }} */
  let { tags = [], group = "", onRefresh = async () => {}, onOpenMatches = () => {} } = $props();

  /** @type {number | null} */
  let editingTagId = $state(null);
  let editingTagDescription = $state("");
  /** @type {number | null} */
  let pendingDeleteTagId = $state(null);
  /** @type {number | null} */
  let deletingTagId = $state(null);
  /** @type {number | null} */
  let savingTagId = $state(null);

  const anyRowBusy = $derived(deletingTagId !== null || savingTagId !== null);

  /** Whether this row represents a protected system-defined tag. */
  const isSystemTag = $derived((/** @type {TagRow} */ tag) => Boolean(tag?.is_system));

  /**
   * @param {TagRow} tag
   */
  function beginEdit(tag) {
    if (!tag || isSystemTag(tag) || anyRowBusy) return;
    pendingDeleteTagId = null;
    editingTagId = Number(tag.id);
    editingTagDescription = String(tag.description || "");
  }

  function cancelEdit() {
    editingTagId = null;
    editingTagDescription = "";
  }

  /**
   * @param {KeyboardEvent} event
   * @param {TagRow} tag
   */
  function handleEditKeydown(event, tag) {
    if (event.key === "Enter") {
      event.preventDefault();
      saveEdit(tag);
    } else if (event.key === "Escape") {
      event.preventDefault();
      cancelEdit();
    }
  }

  /** @param {TagRow} tag */
  async function saveEdit(tag) {
    if (anyRowBusy) return;
    if (isSystemTag(tag)) {
      addToast("System tags cannot be modified.", "error");
      return;
    }
    const id = Number(tag?.id);
    const description = editingTagDescription.trim();
    const validationError = validateTagDescription(description);
    if (validationError) {
      addToast(validationError, "error");
      return;
    }

    savingTagId = id;
    beginBusy(`Updating tag '${description}'`);
    try {
      const result = await updateTag(id, description);
      if (!result?.persisted) {
        addToast(`Could not update tag: ${result?.error || "Unknown error"}`, "error");
        return;
      }

      cancelEdit();
      addToast("Tag updated.", "success");
      await onRefresh(true);
      tagChangeStore.flagTagRenamed(Number(tag?.design_count) > 0);
    } finally {
      savingTagId = null;
      endBusy();
    }
  }

  /**
   * @param {TagRow} tag
   */
  function requestDelete(tag) {
    if (!tag || isSystemTag(tag) || anyRowBusy) return;
    cancelEdit();
    pendingDeleteTagId = Number(tag.id);
    if (Number(tag.design_count) > 0) {
      addToast(
        `Deleting '${tag.description}' will remove it from ${tag.design_count} design(s).`,
        "info"
      );
      return;
    }
    addToast(`Delete '${tag.description}'? Click confirm delete to continue.`, "info");
  }

  function cancelDelete() {
    pendingDeleteTagId = null;
  }

  /** @param {TagRow} tag */
  async function confirmDelete(tag) {
    const id = Number(tag?.id);
    if (!id || anyRowBusy) return;

    deletingTagId = id;
    beginBusy(`Deleting tag '${tag?.description || id}'`);
    try {
      const result = await removeTag(id);
      if (!result?.persisted) {
        addToast(`Could not delete tag: ${result?.error || "Unknown error"}`, "error");
        return;
      }
      pendingDeleteTagId = null;
      addToast("Tag deleted.", "success");
      await onRefresh(true);
      tagChangeStore.flagTagDeleted();
    } finally {
      deletingTagId = null;
      endBusy();
    }
  }

  const sortedTags = $derived(
    [...tags].sort((a, b) =>
      String(a.description).localeCompare(String(b.description), undefined, { sensitivity: "base" })
    )
  );
</script>

<table class="w-full text-sm text-left">
  <thead
    class="bg-[var(--surface-card-subtle)] text-[var(--text-secondary)] font-semibold border-b border-[var(--border-default)] text-xs"
  >
    <tr>
      <th class="px-4 py-2.5">Description</th>
      <th class="px-4 py-2.5 text-right">Used by</th>
      <th class="px-4 py-2.5"></th>
    </tr>
  </thead>
  <tbody class="divide-y divide-[var(--border-subtle)]">
    {#if sortedTags.length === 0}
      <tr>
        <td colspan="3" class="px-4 py-3 text-[var(--text-muted)] italic">No {group} tags yet.</td>
      </tr>
    {:else}
      {#each sortedTags as tag}
        <tr class="hover:bg-[var(--surface-hover)]">
          <td class="px-4 py-2 font-medium text-[var(--text-primary)]">
            {#if editingTagId === tag.id}
              <input
                type="text"
                bind:value={editingTagDescription}
                aria-label="Edit tag description"
                onkeydown={(e) => handleEditKeydown(e, tag)}
                class="admin-input border rounded px-2 py-1 text-sm w-full font-sans"
              />
            {:else}
              {tag.description}
            {/if}
          </td>
          <td class="px-4 py-2 text-right text-[var(--text-muted)] font-mono"
            >{Number(tag.design_count) || 0}</td
          >
          <td class="px-4 py-2 text-right">
            <div class="flex justify-end gap-2.5 flex-wrap">
              {#if editingTagId === tag.id}
                <button
                  type="button"
                  class="text-[var(--text-brand)] hover:underline text-xs font-semibold disabled:opacity-50 disabled:no-underline"
                  disabled={anyRowBusy}
                  onclick={() => saveEdit(tag)}
                >
                  {savingTagId === tag.id ? "Saving..." : "Save"}
                </button>
                <button
                  type="button"
                  class="text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:underline text-xs font-semibold disabled:opacity-50 disabled:no-underline"
                  disabled={anyRowBusy}
                  onclick={cancelEdit}
                >
                  Cancel
                </button>
              {:else if pendingDeleteTagId === tag.id}
                <button
                  type="button"
                  class="text-[var(--notice-error-text)] hover:underline text-xs font-bold disabled:opacity-50 disabled:no-underline"
                  disabled={anyRowBusy}
                  onclick={() => confirmDelete(tag)}
                >
                  {deletingTagId === tag.id ? "Deleting..." : "Confirm delete"}
                </button>
                <button
                  type="button"
                  class="text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:underline text-xs font-semibold disabled:opacity-50 disabled:no-underline"
                  disabled={anyRowBusy}
                  onclick={cancelDelete}
                >
                  Cancel
                </button>
              {:else if isSystemTag(tag)}
                <button
                  type="button"
                  class="text-[var(--text-secondary)] hover:text-[var(--text-brand)] hover:underline text-xs font-semibold disabled:opacity-50 disabled:no-underline"
                  disabled={anyRowBusy}
                  onclick={() => onOpenMatches(tag)}
                >
                  Matches
                </button>
                <span
                  class="text-xs text-[var(--text-dim)] select-none"
                  title="System tags cannot be edited or deleted.">Locked</span
                >
              {:else}
                <button
                  type="button"
                  class="text-[var(--text-secondary)] hover:text-[var(--text-brand)] hover:underline text-xs font-semibold disabled:opacity-50 disabled:no-underline"
                  disabled={anyRowBusy}
                  onclick={() => onOpenMatches(tag)}
                >
                  Matches
                </button>
                <button
                  type="button"
                  class="text-[var(--text-brand)] hover:underline text-xs font-semibold disabled:opacity-50 disabled:no-underline"
                  disabled={anyRowBusy}
                  onclick={() => beginEdit(tag)}
                >
                  Edit
                </button>
                <button
                  type="button"
                  class="text-[var(--notice-error-text)] hover:underline text-xs font-semibold disabled:opacity-50 disabled:no-underline"
                  disabled={anyRowBusy}
                  onclick={() => requestDelete(tag)}
                >
                  Delete
                </button>
              {/if}
            </div>
          </td>
        </tr>
        {#if pendingDeleteTagId === tag.id}
          <tr class="bg-[var(--notice-warn-bg)]">
            <td colspan="3" class="px-4 py-2 text-xs text-[var(--notice-warn-text)]">
              {#if Number(tag.design_count) > 0}
                This tag is used by {tag.design_count} design(s). If you delete it, those designs will
                no longer have the tag assigned.
              {:else}
                Confirm deletion for this tag.
              {/if}
            </td>
          </tr>
        {/if}
      {/each}
    {/if}
  </tbody>
</table>
