<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script>
  import { onMount, tick } from "svelte";
  import { listTags, createTag } from "../api/commandAdapter";
  import { splitTagsByGroup, validateTagDescription } from "../utils/tagHelpers.js";
  import { addToast } from "../stores/toastStore.js";
  import { beginBusy, endBusy, busyState } from "../stores/busyStore.js";
  import { browseSessionStore } from "../stores/browseSessionStore.js";
  import TagTable from "../components/TagTable.svelte";
  import TagWordMatchModal from "../components/TagWordMatchModal.svelte";

  /** @typedef {import("../types/ipc").AdminTagSummary} AdminTagSummary */
  /** @typedef {{ id: number, description: string, tag_group: string, design_count: number, is_system?: boolean }} TagRow */

  /** @type {TagRow[]} */
  let imageTags = $state([]);
  /** @type {TagRow[]} */
  let stitchingTags = $state([]);
  let newTagDescription = $state("");
  let newTagGroup = $state("image");
  /** @type {HTMLInputElement | null} */
  let tagDescriptionInput = $state(null);
  let adminImageTagsOpen = $state(true);
  let adminStitchingTagsOpen = $state(true);
  let tagsLoading = $state(false);
  let addingTag = $state(false);

  let busyActive = $derived($busyState.active);

  // Modal State
  let modalOpen = $state(false);
  /** @type {number | null} */
  let modalTagId = $state(null);
  let modalTagDescription = $state("");
  let modalTagGroup = $state("");

  /** @type {{ id: number, description: string, tag_group: string } | null} */
  let recentlyCreatedTag = $state(null);

  const allTags = $derived([...imageTags, ...stitchingTags]);

  let canAddTag = $derived(!busyActive && !addingTag && newTagDescription.trim().length > 0);
  let canClearTagForm = $derived(!busyActive && !addingTag && newTagDescription.length > 0);

  /**
   * @template T
   * @param {{ items?: T[] } | null | undefined} response
   * @returns {T[]}
   */
  function getResponseItems(response) {
    const items = response?.items;
    return Array.isArray(items) ? items : [];
  }

  async function loadTags(force = false) {
    if (tagsLoading && !force) return;

    tagsLoading = true;
    try {
      const result = await listTags();
      if (result?.error) {
        addToast(`Failed to load tags: ${result.error}`, "error");
        imageTags = [];
        stitchingTags = [];
        return;
      }
      const rawTags = /** @type {AdminTagSummary[]} */ (getResponseItems(result));
      const mappedTags = rawTags.map((t) => ({
        id: Number(t.id),
        description: String(t.description || ""),
        tag_group: String(t.tag_group || ""),
        design_count: Number(t.design_count ?? 0),
        is_system: Boolean(t.is_system ?? false),
      }));

      const groups = splitTagsByGroup(mappedTags);
      imageTags = groups.image;
      stitchingTags = groups.stitching;
    } catch (e) {
      addToast(`Failed to load tags: ${e}`, "error");
    } finally {
      tagsLoading = false;
    }
  }

  /** @param {SubmitEvent} event */
  async function addTag(event) {
    event.preventDefault();
    if (addingTag || busyActive) return;
    const desc = newTagDescription.trim();
    if (!desc) return;
    const validationError = validateTagDescription(desc);
    if (validationError) {
      addToast(validationError, "error");
      return;
    }

    addingTag = true;
    beginBusy(`Adding tag '${desc}'`);
    try {
      const result = await createTag(desc, newTagGroup);
      if (!result?.persisted) {
        addToast(`Could not add tag: ${result?.error || "Unknown error"}`, "error");
        return;
      }

      if (result.item) {
        recentlyCreatedTag = {
          id: result.item.id,
          description: result.item.description,
          tag_group: result.item.tag_group || newTagGroup,
        };
      }

      newTagDescription = "";
      browseSessionStore.invalidateReferenceData();
      addToast("Tag added.", "success");
      await loadTags(true);
    } finally {
      addingTag = false;
      endBusy();
    }
    await tick();
    tagDescriptionInput?.focus();
  }

  async function clearNewTagForm() {
    newTagDescription = "";
    recentlyCreatedTag = null;
    await tick();
    tagDescriptionInput?.focus();
  }

  /** @param {{ id: number, description: string, tag_group?: string | null }} tag */
  function handleOpenMatches(tag) {
    modalTagId = tag.id;
    modalTagDescription = tag.description;
    modalTagGroup = tag.tag_group || "";
    modalOpen = true;
  }

  /** @param {string} panel @param {Event} event */
  function handleAdminTagPanelToggle(panel, event) {
    const detailsNode = /** @type {HTMLDetailsElement | null} */ (event?.currentTarget);
    const isOpen = Boolean(detailsNode?.open);
    if (panel === "image") {
      adminImageTagsOpen = isOpen;
      if (typeof window !== "undefined") {
        window.localStorage.setItem("admin.tags.collapsible.image", isOpen ? "open" : "closed");
      }
    }
    if (panel === "stitching") {
      adminStitchingTagsOpen = isOpen;
      if (typeof window !== "undefined") {
        window.localStorage.setItem("admin.tags.collapsible.stitching", isOpen ? "open" : "closed");
      }
    }
  }

  onMount(() => {
    // Hydrate saved collapsible panel states from localStorage (same logic as before)
    if (typeof window !== "undefined") {
      const imageSavedState = window.localStorage.getItem("admin.tags.collapsible.image");
      const stitchingSavedState = window.localStorage.getItem("admin.tags.collapsible.stitching");
      if (imageSavedState === "open" || imageSavedState === "closed") {
        adminImageTagsOpen = imageSavedState === "open";
      }
      if (stitchingSavedState === "open" || stitchingSavedState === "closed") {
        adminStitchingTagsOpen = stitchingSavedState === "open";
      }
    }
    loadTags();
    tagDescriptionInput?.focus();
  });
</script>

<section class="admin-page space-y-4">
  <div class="flex items-center justify-between flex-wrap gap-2">
    <div>
      <h1 class="ui-page-title admin-title text-2xl font-bold">Manage Tags</h1>
      <p class="text-sm text-[var(--text-muted)]">
        Use Image tags for subject categories and Stitching tags for technique or style.
      </p>
    </div>
    <a
      href="#/admin/data/tag-matches"
      class="text-xs font-semibold px-3 py-1.5 rounded-lg border border-[var(--border-default)] bg-[var(--surface-card)] hover:bg-[var(--surface-hover)] text-[var(--text-brand)] transition-colors inline-flex items-center gap-1.5 {busyActive
        ? 'pointer-events-none opacity-50'
        : ''}"
      aria-disabled={busyActive}
      onclick={(e) => {
        if (busyActive) e.preventDefault();
      }}
    >
      <span>🔤 Tag Word Matches Hub</span>
    </a>
  </div>

  <div class="admin-card rounded shadow p-5 max-w-3xl border space-y-3">
    <h2 class="text-sm font-semibold text-[var(--text-primary)]">Add New Tag</h2>
    <form class="flex flex-wrap gap-3 items-end" onsubmit={addTag}>
      <div>
        <label
          for="admin-tag-description"
          class="block text-xs font-semibold text-[var(--text-secondary)] mb-1">Description</label
        >
        <input
          id="admin-tag-description"
          bind:this={tagDescriptionInput}
          type="text"
          bind:value={newTagDescription}
          required
          disabled={addingTag || busyActive}
          placeholder="e.g. Animals, Cross stitch..."
          class="admin-input border rounded px-3 py-2 text-sm w-56 font-sans disabled:opacity-50"
        />
      </div>
      <div>
        <label
          for="admin-tag-group"
          class="block text-xs font-semibold text-[var(--text-secondary)] mb-1">Group</label
        >
        <select
          id="admin-tag-group"
          bind:value={newTagGroup}
          disabled={addingTag || busyActive}
          class="admin-input border rounded px-3 py-2 text-sm font-sans disabled:opacity-50"
        >
          <option value="image">Image</option>
          <option value="stitching">Stitching</option>
        </select>
      </div>
      <button type="submit" class="menu-button-primary text-sm py-2" disabled={!canAddTag}>
        {addingTag ? "Adding..." : "Add"}
      </button>
      <button
        type="button"
        class="menu-button-secondary text-sm py-2"
        onclick={clearNewTagForm}
        disabled={!canClearTagForm}>Clear</button
      >
    </form>

    {#if recentlyCreatedTag}
      <div
        class="flex items-center justify-between bg-[var(--notice-info-bg)] border border-[var(--notice-info-border)] rounded-lg p-3 text-xs text-[var(--notice-info-text)]"
      >
        <span>Tag <strong>"{recentlyCreatedTag.description}"</strong> added successfully.</span>
        <button
          type="button"
          class="font-semibold underline text-[var(--text-brand)] hover:text-[var(--text-brand-hover)]"
          onclick={() => {
            if (recentlyCreatedTag) {
              modalTagId = recentlyCreatedTag.id;
              modalTagDescription = recentlyCreatedTag.description;
              modalTagGroup = recentlyCreatedTag.tag_group;
              modalOpen = true;
            }
          }}
        >
          + Add Word Matches for this tag
        </button>
      </div>
    {/if}
  </div>

  <details
    class="admin-card rounded shadow overflow-hidden max-w-3xl border border-[var(--border-default)] bg-[var(--surface-card)]"
    open={adminImageTagsOpen}
    ontoggle={(event) => handleAdminTagPanelToggle("image", event)}
  >
    <summary
      class="bg-[var(--notice-success-bg)] border-b border-[var(--notice-success-border)] px-4 py-2.5 flex items-center gap-2 cursor-pointer select-none"
    >
      <svg
        class={`h-4 w-4 text-[var(--notice-success-text)] transition-transform duration-200 ${adminImageTagsOpen ? "rotate-0" : "-rotate-90"}`}
        viewBox="0 0 20 20"
        fill="currentColor"
        aria-hidden="true"
      >
        <path
          fill-rule="evenodd"
          d="M5.23 7.21a.75.75 0 011.06.02L10 11.176l3.71-3.946a.75.75 0 111.08 1.04l-4.25 4.52a.75.75 0 01-1.08 0l-4.25-4.52a.75.75 0 01.02-1.06z"
          clip-rule="evenodd"
        ></path>
      </svg>
      <h2 class="text-sm font-bold text-[var(--notice-success-text)] tracking-wide">Image Tags</h2>
    </summary>
    <TagTable
      tags={imageTags}
      group="image"
      onRefresh={loadTags}
      onOpenMatches={handleOpenMatches}
    />
  </details>

  <details
    class="admin-card rounded shadow overflow-hidden max-w-3xl border border-[var(--border-default)] bg-[var(--surface-card)]"
    open={adminStitchingTagsOpen}
    ontoggle={(event) => handleAdminTagPanelToggle("stitching", event)}
  >
    <summary
      class="bg-[var(--notice-info-bg)] border-b border-[var(--notice-info-border)] px-4 py-2.5 flex items-center gap-2 cursor-pointer select-none"
    >
      <svg
        class={`h-4 w-4 text-[var(--notice-info-text)] transition-transform duration-200 ${adminStitchingTagsOpen ? "rotate-0" : "-rotate-90"}`}
        viewBox="0 0 20 20"
        fill="currentColor"
        aria-hidden="true"
      >
        <path
          fill-rule="evenodd"
          d="M5.23 7.21a.75.75 0 011.06.02L10 11.176l3.71-3.946a.75.75 0 111.08 1.04l-4.25 4.52a.75.75 0 01-1.08 0l-4.25-4.52a.75.75 0 01.02-1.06z"
          clip-rule="evenodd"
        ></path>
      </svg>
      <h2 class="text-sm font-bold text-[var(--notice-info-text)] tracking-wide">Stitching Tags</h2>
    </summary>
    <TagTable
      tags={stitchingTags}
      group="stitching"
      onRefresh={loadTags}
      onOpenMatches={handleOpenMatches}
    />
  </details>
</section>

<!-- Word Matches Modal -->
<TagWordMatchModal
  open={modalOpen}
  tagId={modalTagId}
  tagDescription={modalTagDescription}
  tagGroup={modalTagGroup}
  {allTags}
  onClose={() => (modalOpen = false)}
  onMatchesChanged={() => loadTags()}
/>
