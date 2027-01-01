<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script>
  import { untrack } from "svelte";
  import {
    getDesignDetail,
    getDesignImageDataUrl,
    updateDesignMetadata,
    setDesignRating,
    setDesignStitched,
    setDesignArchived,
    setDesignVerification,
    removeDesignTag,
    addDesignToProject,
    removeDesignFromProject,
    openDesignInEditor,
    openDesignFileInEditor,
    openDesignMasterInEditor,
    openDesignInExplorer,
    renderDesign3dPreview,
    reparseDesignFile,
    scanFolderForStitchFiles,
  } from "../api/commandAdapter";
  import { notifyCatalogueMutated } from "../api/windowAdapter";
  import DeleteDesignsModal from "../components/DeleteDesignsModal.svelte";
  import TagSelectionModal from "../components/TagSelectionModal.svelte";
  import TechnicalDataGrid from "../components/TechnicalDataGrid.svelte";
  import { designSessionStore } from "../stores/designSessionStore.js";
  import { browseSessionStore } from "../stores/browseSessionStore.js";
  import { addToast } from "../stores/toastStore.js";
  import { beginBusy, endBusy } from "../stores/busyStore.js";
  /** @typedef {import("../types/ipc").DesignDetail} DesignDetailItem */
  /** @typedef {import("../types/ipc").DesignTagDetail} DesignTagDetail */

  let {
    detailDesignId,
    detailBrowseIds = [],
    detailBrowseIndex = -1,
    navigateTo,
    readOnly = false,
    onDesignDeleted = () => {},
  } = $props();

  let detailLoading = $state(false);
  let detailError = $state("");
  let detailSaving = $state(false);
  let detailReparsing = $state(false);
  let detailScanningFolder = $state(false);
  /** @type {DesignDetailItem | null} */
  let detailItem = $state(/** @type {DesignDetailItem | null} */ (null));
  let previewScaleMode = $state(/** @type {"fit" | "actual"} */ ("fit"));

  let ratingHover = $state(0);
  function handleStarClick(/** @type {number} */ score) {
    if (!detailItem?.id || detailSaving) return;
    // If clicking the already-active rating, clear it
    if (detailItem.rating === score) {
      submitDetailRating(null);
    } else {
      submitDetailRating(score);
    }
  }
  /** @param {number} score */
  function onStarMouseEnter(score) {
    ratingHover = score;
  }
  function onStarMouseLeave() {
    ratingHover = 0;
  }
  function onStarFocus(/** @type {number} */ score) {
    ratingHover = score;
  }
  function onStarBlur() {
    ratingHover = 0;
  }
  let effectiveRating = $derived(ratingHover > 0 ? ratingHover : Number(detailItem?.rating ?? 0));
  let detailNotes = $state("");
  let detailDesignerId = $state("");
  let detailSourceId = $state("");
  let previousDesignerId = $state("");
  let previousSourceId = $state("");
  let detailProjectToAdd = $state("");
  /** @type {number[]} */
  let detailTagSelection = $state([]);

  let detailDeleteModalOpen = $state(false);
  let browseBulkModalOpen = $state(false);

  /** @type {Array<{label: string, value: string | number | null | undefined}>} */
  let technicalItems = $derived(
    (() => {
      const item = /** @type {DesignDetailItem | null} */ (detailItem);
      if (!item) {
        return [
          { label: "Hoop", value: "?" },
          { label: "Dimensions", value: "?" },
          { label: "Date Added", value: "?" },
          { label: "Date Updated", value: "?" },
          { label: "Stitches", value: "?" },
          { label: "Colours", value: "?" },
          { label: "Colour Changes", value: "?" },
        ];
      }
      return [
        { label: "Hoop", value: item.hoop || "Unknown" },
        {
          label: "Dimensions",
          value:
            item.widthMm != null && item.heightMm != null
              ? `${item.widthMm} × ${item.heightMm} mm`
              : "?",
        },
        { label: "Date Added", value: item.dateAdded || "Unknown" },
        { label: "Date Updated", value: item.dateUpdated || item.dateAdded || "Unknown" },
        { label: "Stitches", value: item.stitchCount ?? "?" },
        { label: "Colours", value: item.colorCount ?? "?" },
        { label: "Colour Changes", value: item.colorChangeCount ?? "?" },
      ];
    })()
  );

  /** @param {number | string} designId @param {boolean} [silent=false] */
  async function loadDesignDetail(designId, silent = false) {
    if (designId == null) return;

    if (!silent) {
      detailLoading = true;
    }
    detailError = "";

    try {
      const result = await getDesignDetail(designId);
      if (designId !== detailDesignId) return;

      detailItem = result.item || null;
      if (!detailItem && result?.error) {
        detailError = `Could not load design detail from Rust backend: ${result.error}`;
      }
      detailNotes = String(detailItem?.notes || "");
      detailDesignerId = detailItem?.designerId == null ? "" : String(detailItem.designerId);
      detailSourceId = detailItem?.sourceId == null ? "" : String(detailItem.sourceId);
      previousDesignerId = detailDesignerId;
      previousSourceId = detailSourceId;
      detailTagSelection = Array.isArray(detailItem?.tags)
        ? detailItem.tags.map((tag) => Number(tag?.id)).filter((id) => Number.isFinite(id))
        : [];
      detailProjectToAdd = "";
    } catch (error) {
      detailError = `Could not load design detail: ${error}`;
      detailItem = null;
      detailProjectToAdd = "";
    } finally {
      if (!silent) {
        detailLoading = false;
      }
    }
  }

  async function refreshDetailAfterAction() {
    if (detailDesignId == null) return;
    await loadDesignDetail(detailDesignId, true);
  }

  async function saveDetailMetadata() {
    if (!detailItem?.id || detailSaving) return;

    detailSaving = true;
    const result = await updateDesignMetadata(detailItem.id, {
      notes: detailNotes,
      designer_id: detailDesignerId ? Number(detailDesignerId) : null,
      source_id: detailSourceId ? Number(detailSourceId) : null,
      hoop_id: detailItem?.hoopId ?? null,
    });
    detailSaving = false;

    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted) {
      // Track the mutation for browse card sync
      const selectedDesigner = (detailItem.designers || []).find(
        /** @param {{id: number, name: string}} d */ (d) => d.id === Number(detailDesignerId)
      );
      const selectedSource = (detailItem.sources || []).find(
        /** @param {{id: number, name: string}} s */ (s) => s.id === Number(detailSourceId)
      );
      designSessionStore.trackMutation(detailItem.id, {
        designer: selectedDesigner?.name || detailItem.designer,
        source: selectedSource?.name || detailItem.source,
      });
      await refreshDetailAfterAction();
    }
  }

  /**
   * Auto-save handler for the Designer dropdown.
   * Uses detailSaving guard to prevent concurrent writes.
   * On failure, reverts the dropdown to its previous value and shows an error toast.
   */
  async function handleDesignerChange() {
    if (!detailItem?.id || detailSaving) return;
    const newValue = detailDesignerId;
    const oldValue = previousDesignerId;

    detailSaving = true;
    const result = await updateDesignMetadata(detailItem.id, {
      designer_id: newValue ? Number(newValue) : null,
      source_id: detailSourceId ? Number(detailSourceId) : null,
      notes: detailNotes,
      hoop_id: detailItem?.hoopId ?? null,
    });
    detailSaving = false;

    if (result.persisted) {
      previousDesignerId = newValue;
      const selectedDesigner = (detailItem.designers || []).find(
        /** @param {{id: number, name: string}} d */ (d) => d.id === Number(newValue)
      );
      designSessionStore.trackMutation(detailItem.id, {
        designer: selectedDesigner?.name || detailItem.designer,
      });
      addToast("Designer updated", "success");
    } else {
      // Revert dropdown to previous known good value
      detailDesignerId = oldValue;
      addToast(result.message || "Failed to update designer", "error");
    }
  }

  /**
   * Auto-save handler for the Source dropdown.
   * Uses detailSaving guard to prevent concurrent writes.
   * On failure, reverts the dropdown to its previous value and shows an error toast.
   */
  async function handleSourceChange() {
    if (!detailItem?.id || detailSaving) return;
    const newValue = detailSourceId;
    const oldValue = previousSourceId;

    detailSaving = true;
    const result = await updateDesignMetadata(detailItem.id, {
      designer_id: detailDesignerId ? Number(detailDesignerId) : null,
      source_id: newValue ? Number(newValue) : null,
      notes: detailNotes,
      hoop_id: detailItem?.hoopId ?? null,
    });
    detailSaving = false;

    if (result.persisted) {
      previousSourceId = newValue;
      const selectedSource = (detailItem.sources || []).find(
        /** @param {{id: number, name: string}} s */ (s) => s.id === Number(newValue)
      );
      designSessionStore.trackMutation(detailItem.id, {
        source: selectedSource?.name || detailItem.source,
      });
      addToast("Source updated", "success");
    } else {
      // Revert dropdown to previous known good value
      detailSourceId = oldValue;
      addToast(result.message || "Failed to update source", "error");
    }
  }

  /** @param {number | null} rating */
  async function submitDetailRating(rating) {
    if (!detailItem?.id || detailSaving) return;

    detailSaving = true;
    const result = await setDesignRating(detailItem.id, rating);
    detailSaving = false;
    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted) {
      designSessionStore.trackMutation(detailItem.id, { rating });
      await refreshDetailAfterAction();
    }
  }

  async function toggleDetailStitched() {
    if (!detailItem?.id || detailSaving) return;

    const newStitched = !detailItem?.isStitched;
    detailSaving = true;
    const result = await setDesignStitched(detailItem.id, newStitched);
    detailSaving = false;
    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted) {
      designSessionStore.trackMutation(detailItem.id, { isStitched: newStitched });
      await refreshDetailAfterAction();
    }
  }

  async function toggleImageTagsVerified() {
    if (!detailItem?.id || detailSaving) return;

    const newValue = !detailItem?.imageTagsVerified;
    detailSaving = true;
    const result = await setDesignVerification(detailItem.id, { imageTagsVerified: newValue });
    detailSaving = false;
    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted) {
      designSessionStore.trackMutation(detailItem.id, { imageTagsVerified: newValue });
      await refreshDetailAfterAction();
    }
  }

  async function toggleStitchingTagsVerified() {
    if (!detailItem?.id || detailSaving) return;

    const newValue = !detailItem?.stitchingTagsVerified;
    detailSaving = true;
    const result = await setDesignVerification(detailItem.id, { stitchingTagsVerified: newValue });
    detailSaving = false;
    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted) {
      designSessionStore.trackMutation(detailItem.id, { stitchingTagsVerified: newValue });
      await refreshDetailAfterAction();
    }
  }

  /** @param {number} projectId */
  async function addDetailToProject(projectId) {
    if (!detailItem?.id || !projectId || detailSaving) return;

    detailSaving = true;
    const result = await addDesignToProject(detailItem.id, projectId);
    detailSaving = false;
    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted) {
      // Build updated project list from existing + the newly added project
      const addedProject = (detailItem?.availableProjects || []).find(
        /** @param {{id: number, name: string}} p */ (p) => p.id === projectId
      );
      const currentProjects = Array.isArray(detailItem?.projects)
        ? detailItem.projects.map(/** @param {{name: string}} p */ (p) => p.name)
        : [];
      const updatedProjects = addedProject
        ? [...currentProjects, addedProject.name]
        : currentProjects;
      designSessionStore.trackMutation(detailItem.id, { projects: updatedProjects });
      detailProjectToAdd = "";
      await refreshDetailAfterAction();
    }
  }

  async function addSelectedDetailProject() {
    if (!detailProjectToAdd) return;
    await addDetailToProject(Number(detailProjectToAdd));
  }

  /** @param {number} projectId */
  async function removeDetailFromProject(projectId) {
    if (!detailItem?.id || !projectId || detailSaving) return;

    detailSaving = true;
    const result = await removeDesignFromProject(detailItem.id, projectId);
    detailSaving = false;
    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted) {
      // Build updated project list excluding the removed project
      const currentProjects = Array.isArray(detailItem?.projects)
        ? detailItem.projects
            .filter(/** @param {{id: number}} p */ (p) => p.id !== projectId)
            .map(/** @param {{name: string}} p */ (p) => p.name)
        : [];
      designSessionStore.trackMutation(detailItem.id, { projects: currentProjects });
      await refreshDetailAfterAction();
    }
  }

  async function launchDetailInEditor() {
    if (!detailItem?.id || detailSaving) return;

    detailSaving = true;
    const result = await openDesignInEditor(detailItem.id);
    detailSaving = false;
    addToast(result.message, !result.persisted || !result?.result?.success ? "error" : "success");
  }

  async function launchFileInEditor(file) {
    if (!file?.id || detailSaving) {
      if (file?.fileType === "master") {
        return launchDetailMasterInEditor();
      }
      return launchDetailInEditor();
    }

    detailSaving = true;
    const result = await openDesignFileInEditor(file.id);
    detailSaving = false;
    addToast(result.message, !result.persisted || !result?.result?.success ? "error" : "success");
  }

  async function launchDetailMasterInEditor() {
    if (!detailItem?.id || detailSaving) return;

    detailSaving = true;
    const result = await openDesignMasterInEditor(detailItem.id);
    detailSaving = false;
    addToast(result.message, !result.persisted || !result?.result?.success ? "error" : "success");
  }

  async function launchDetailInExplorer() {
    if (!detailItem?.id || detailSaving) return;

    detailSaving = true;
    const result = await openDesignInExplorer(detailItem.id);
    detailSaving = false;
    addToast(result.message, !result.persisted || !result?.result?.success ? "error" : "success");
  }

  async function renderDetailPreview() {
    if (!detailItem?.id || detailSaving) return;

    const currentIs3d = detailItem.imageType === "3d";
    detailSaving = true;
    const result = await renderDesign3dPreview(detailItem.id, !currentIs3d);
    detailSaving = false;
    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted) {
      designSessionStore.trackMutation(detailItem.id, {});
      const refreshedImage = await getDesignImageDataUrl(detailItem.id);
      if (refreshedImage?.item?.data_url) {
        detailItem = {
          ...detailItem,
          imageDataUrl: refreshedImage.item.data_url,
          imageType: refreshedImage.item.image_type || detailItem.imageType,
        };
      }
      await refreshDetailAfterAction();
    }
  }

  async function recalculateFromFile() {
    if (!detailItem?.id || detailSaving || detailReparsing) return;

    detailReparsing = true;
    const result = await reparseDesignFile(detailItem.id);
    detailReparsing = false;

    addToast(result.message, result.persisted ? "success" : "error");
    if (result.persisted && result.result) {
      const r = result.result;
      detailItem = {
        ...detailItem,
        widthMm: r.widthMm,
        heightMm: r.heightMm,
        stitchCount: r.stitchCount,
        colorCount: r.colorCount,
        colorChangeCount: r.colorChangeCount,
        hoopId: r.hoopId,
        hoop: r.hoop,
      };
      designSessionStore.trackMutation(detailItem.id, {
        hoop: r.hoop,
      });
    }
  }

  async function checkFolderForStitchFiles() {
    if (!detailItem?.id || detailSaving || detailScanningFolder) return;

    detailScanningFolder = true;
    beginBusy("Scanning folder for stitch files");
    try {
      const result = await scanFolderForStitchFiles(detailItem.id);
      if (result.persisted && result.result) {
        const { pairedCount, currentDesignPaired, message } = result.result;
        addToast(message, pairedCount > 0 ? "success" : "info");
        if (pairedCount > 0) {
          browseSessionStore.invalidateCache();
        }
        if (currentDesignPaired) {
          await refreshDetailAfterAction();
        }
      } else {
        addToast(result.message || "Could not scan folder for stitch files.", "error");
      }
    } finally {
      detailScanningFolder = false;
      endBusy();
    }
  }

  function openDetailPrintView() {
    if (!detailItem?.id) return;
    navigateTo(`#/designs/${detailItem.id}/print`);
  }

  function goToPreviousDetail() {
    if (detailBrowseIndex <= 0) return;
    const prevId = detailBrowseIds[detailBrowseIndex - 1];
    if (Number.isFinite(prevId)) {
      navigateTo(`#/designs/${prevId}`);
    }
  }

  function goToNextDetail() {
    if (detailBrowseIndex < 0 || detailBrowseIndex >= detailBrowseIds.length - 1) return;
    const nextId = detailBrowseIds[detailBrowseIndex + 1];
    if (Number.isFinite(nextId)) {
      navigateTo(`#/designs/${nextId}`);
    }
  }

  function openDeleteModal() {
    if (!detailItem?.id || detailSaving) return;
    detailDeleteModalOpen = true;
  }

  async function toggleDetailArchived() {
    if (!detailItem?.id || detailSaving) return;
    const nextArchived = !detailItem.isArchived;
    detailSaving = true;
    beginBusy(nextArchived ? "Archiving design" : "Unarchiving design");
    try {
      const result = await setDesignArchived(detailItem.id, nextArchived);
      if (result.persisted) {
        addToast(result.message, "success");
        browseSessionStore.invalidateCache();
        notifyCatalogueMutated().catch(() => {});
        await refreshDetailAfterAction();
      } else {
        addToast(result.message || "Could not update archive status.", "error");
      }
    } catch (e) {
      addToast(`Could not update archive status: ${e}`, "error");
    } finally {
      detailSaving = false;
      endBusy();
    }
  }

  function closeDeleteModal() {
    if (detailSaving) return;
    detailDeleteModalOpen = false;
  }

  /** @param {any} result */
  function handleDetailDeleteResult(result) {
    detailDeleteModalOpen = false;
    if (result.persisted) {
      // Prefer the previous neighbour (as if the user pressed "Prev"), else the
      // next neighbour, else fall back to the browse page when it was the only
      // design in the current (filtered) set.
      let target = "#/designs";
      if (detailBrowseIndex >= 0) {
        const prevId = Number(detailBrowseIds[detailBrowseIndex - 1]);
        const nextId = Number(detailBrowseIds[detailBrowseIndex + 1]);
        const neighbour =
          Number.isFinite(prevId) && prevId > 0
            ? prevId
            : Number.isFinite(nextId) && nextId > 0
              ? nextId
              : null;
        if (neighbour != null) {
          target = `#/designs/${neighbour}`;
        }
      }

      onDesignDeleted();
      // Remove the deleted id from the browse session so Prev/Next and the
      // position counter skip it while the user stays in the detail view.
      const deletedId = detailItem?.id ?? detailDesignId;
      if (deletedId != null && Number.isFinite(Number(deletedId))) {
        browseSessionStore.removeDesignId(Number(deletedId));
      }
      notifyCatalogueMutated().catch(() => {});
      navigateTo(target);
    } else {
      addToast(result.errors?.[0] || "Could not delete design.", "error");
    }
  }

  function openDetailTagModal() {
    if (!detailItem?.id || detailSaving) return;
    browseBulkModalOpen = true;
  }

  async function closeDetailTagModal() {
    browseBulkModalOpen = false;
    notifyCatalogueMutated().catch(() => {});
    await refreshDetailAfterAction();
  }

  /** @param {number} tagId @param {MouseEvent} event */
  async function handleRemoveTag(tagId, event) {
    event.stopPropagation();
    if (!detailItem?.id || detailSaving) return;

    // Optimistic UI update: immediately remove the tag from the display
    detailItem = {
      ...detailItem,
      tags: (detailItem.tags || []).filter((t) => t.id !== tagId),
    };
    detailTagSelection = detailTagSelection.filter((id) => id !== tagId);

    // Persist to backend
    detailSaving = true;
    const result = await removeDesignTag(detailItem.id, tagId);
    detailSaving = false;

    if (result.persisted) {
      addToast(result.message, "success");
      // A single-design tag edit marks BOTH categories verified (Rule 1).
      const setVerify = await setDesignVerification(detailItem.id, {
        imageTagsVerified: true,
        stitchingTagsVerified: true,
      });
      if (!setVerify.persisted) {
        addToast(setVerify.message || "Tag removed but verification update failed.", "error");
      }
      // Track mutation for browse card sync; also patch both verified flags.
      const updatedTags = (detailItem.tags || []).map((t) => t.description);
      designSessionStore.trackMutation(detailItem.id, {
        tags: updatedTags,
        imageTags: (detailItem.tags || [])
          .filter((t) => t.tag_group === "image")
          .map((t) => t.description),
        stitchingTags: (detailItem.tags || [])
          .filter((t) => t.tag_group === "stitching")
          .map((t) => t.description),
        imageTagsVerified: true,
        stitchingTagsVerified: true,
      });
      notifyCatalogueMutated().catch(() => {});
    } else {
      addToast(result.message, "error");
      // Rollback optimistic update by re-fetching from backend
      await refreshDetailAfterAction();
    }
  }

  $effect(() => {
    if (detailDesignId !== null) {
      untrack(() => {
        loadDesignDetail(detailDesignId);
      });
    }
  });
</script>

<div class="detail-page font-sans h-screen flex flex-col">
  <!-- Top navigation bar -->
  <div class="flex flex-wrap items-center gap-1.5 px-4 pt-3 pb-2 shrink-0 no-print">
    <button class="menu-button-primary text-xs px-2.5 py-1" onclick={() => navigateTo("#/designs")}
      >&larr; Back to Browse</button
    >
    <span class="flex-1" aria-hidden="true"></span>
    <button
      class="menu-button-nav"
      onclick={goToPreviousDetail}
      disabled={detailBrowseIndex <= 0}
      title="Previous design">&lsaquo; Prev</button
    >
    {#if detailBrowseIndex >= 0 && detailBrowseIds.length > 0}
      <span class="text-sm text-[var(--text-secondary)] font-medium tabular-nums mx-1"
        >{detailBrowseIndex + 1} / {detailBrowseIds.length}</span
      >
    {/if}
    <button
      class="menu-button-nav"
      onclick={goToNextDetail}
      disabled={detailBrowseIndex < 0 || detailBrowseIndex >= detailBrowseIds.length - 1}
      title="Next design">Next &rsaquo;</button
    >
    <span class="text-[var(--border-default)] select-none mx-0.5" aria-hidden="true">|</span>
    <button
      class="menu-button-nav"
      onclick={openDetailPrintView}
      disabled={!detailItem}
      title="Print view">Print</button
    >
  </div>

  <!-- Two-column body -->
  {#if detailLoading}
    <div class="flex-1 flex items-center justify-center text-[var(--text-secondary)] font-medium">
      <p>Loading design detail...</p>
    </div>
  {:else if detailError}
    <div class="flex-1 flex items-center justify-center">
      <p class="text-[var(--notice-error-text)]">{detailError}</p>
    </div>
  {:else if !detailItem}
    <div class="flex-1 flex items-center justify-center">
      <p class="text-[var(--text-secondary)]">No design found for id {detailDesignId}.</p>
    </div>
  {:else}
    <div class="flex-1 flex flex-col lg:flex-row min-h-0">
      <!-- LEFT COLUMN: Preview + Actions (sticky on large screens) -->
      <div
        class="lg:w-5/12 xl:w-2/5 lg:sticky lg:top-0 lg:self-start lg:max-h-full flex flex-col gap-3 p-4 pb-2 lg:pb-4 lg:border-r border-[var(--border-default)] overflow-y-auto"
      >
        <!-- Filename & File Path -->
        <div class="route-card space-y-2">
          <div>
            <span class="text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide"
              >{detailItem.isMasterOnly ? "Master Filename" : "Filename"}</span
            >
            <div class="flex items-center gap-2 mt-0.5">
              <p class="font-medium text-[var(--text-primary)] text-sm">
                {detailItem.filename || "Unknown"}
              </p>
              {#if detailItem.isArchived}
                <span
                  class="px-1.5 py-0.5 rounded text-[10px] font-semibold shrink-0 bg-[var(--surface-card-subtle)] border border-[var(--border-strong)] text-[var(--text-secondary)] leading-none"
                  title="Archived design"
                  data-testid="detail-archived-badge"
                >
                  Archived
                </span>
              {/if}
            </div>
          </div>
          <div>
            <span class="text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide"
              >{detailItem.isMasterOnly ? "Master File Path" : "File Path"}</span
            >
            <p
              class="mt-0.5 break-all font-mono text-xs text-[var(--text-secondary)] bg-[var(--surface-card-subtle)] rounded border border-[var(--border-default)] px-2.5 py-1.5"
            >
              {detailItem.filepath || "Unknown"}
            </p>
          </div>
          {#if detailItem.masterFilepath && !detailItem.isMasterOnly}
            <div>
              <span class="text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide"
                >Master File Path</span
              >
              <p
                class="mt-0.5 break-all font-mono text-xs text-[var(--text-secondary)] bg-[var(--surface-card-subtle)] rounded border border-[var(--border-default)] px-2.5 py-1.5"
              >
                {detailItem.masterFilepath}
              </p>
            </div>
          {/if}
        </div>

        <!-- Preview image & scale mode toggle -->
        {#if detailItem.imageDataUrl && detailItem.widthMm && detailItem.heightMm && detailItem.widthMm > 0 && detailItem.heightMm > 0}
          <div class="flex items-center justify-between pb-1 text-xs">
            <button
              type="button"
              class="menu-button-secondary text-xs px-2.5 py-1 flex items-center gap-1.5 font-medium"
              onclick={() => (previewScaleMode = previewScaleMode === "fit" ? "actual" : "fit")}
              data-testid="preview-mode-toggle"
              aria-label={previewScaleMode === "fit"
                ? "View design at actual size"
                : "Fit design preview to frame"}
            >
              {previewScaleMode === "fit" ? "Actual Size (1:1)" : "Fit to Frame"}
            </button>
            {#if previewScaleMode === "actual"}
              <span
                class="text-[11px] font-medium text-[var(--text-muted)] px-2 py-0.5 rounded bg-[var(--surface-card-subtle)] border border-[var(--border-default)]"
                data-testid="preview-actual-size-badge"
              >
                {detailItem.widthMm} × {detailItem.heightMm} mm (1:1)
              </span>
            {/if}
          </div>
        {/if}

        {#if detailItem.isMasterOnly}
          <div
            class="route-card border border-[var(--notice-warn-border)] bg-[var(--notice-warn-bg)] p-4 text-center space-y-2"
            data-testid="design-master-only-banner"
          >
            <span class="text-3xl" aria-hidden="true">🎨</span>
            <p class="text-sm font-semibold text-[var(--notice-warn-text)]">Outline Master File</p>
            <p class="text-xs text-[var(--notice-warn-text)] leading-snug font-medium">
              Export to a machine stitch format to generate preview and stitch data.
            </p>
            <p class="text-[11px] text-[var(--notice-warn-text)] leading-snug opacity-90">
              This design was catalogued from a digitising master outline file. Open the file in
              your embroidery design software and export a stitch file (e.g. .pes, .jef) to the same
              folder to enable automatic previews, stitch counts, and hoop calculations.
            </p>
          </div>
        {:else if detailItem.previewError === "design_exceeds_hoop"}
          <div
            class="route-card border border-[var(--notice-warn-border)] bg-[var(--notice-warn-bg)] p-4 text-center"
            data-testid="design-exceeds-hoop-banner"
          >
            <span class="text-2xl mb-1 inline-block" aria-hidden="true">⚠️</span>
            <p class="text-sm font-semibold text-[var(--notice-warn-text)]">
              Design Exceeds Hoop Area
            </p>
            <p
              class="text-xs text-[var(--notice-warn-text)] mt-1.5 leading-relaxed max-w-md mx-auto"
            >
              This design exceeds the hoop size saved in your embroidery software. As a result, no
              machine stitches were compiled into the file and a preview cannot be drawn.
            </p>
            <p class="text-xs text-[var(--notice-warn-text)] mt-1 font-medium">
              Use “Open in Editor” below to assign a larger hoop (or scale the design to fit within
              the hoop), re-save, and then click “Generate Preview”.
            </p>
          </div>
        {:else if detailItem.imageDataUrl}
          {#if previewScaleMode === "actual" && detailItem.widthMm && detailItem.heightMm && detailItem.widthMm > 0 && detailItem.heightMm > 0}
            <div
              class="w-full rounded border border-[var(--border-default)] bg-[var(--surface-preview)] p-4 overflow-auto flex items-center justify-center min-h-[14rem] max-h-[28vh] lg:max-h-[20rem] shadow-sm"
              data-testid="design-preview-actual-container"
            >
              <img
                src={detailItem.imageDataUrl}
                alt={detailItem.filename || "Design preview"}
                style="width: {detailItem.widthMm}mm; height: {detailItem.heightMm}mm; max-width: none; max-height: none;"
                class="object-contain shadow-xs shrink-0"
                data-testid="design-preview-image-actual"
              />
            </div>
          {:else}
            <img
              src={detailItem.imageDataUrl}
              alt={detailItem.filename || "Design preview"}
              class="w-full rounded border border-[var(--border-default)] bg-[var(--surface-preview)] p-2 object-contain max-h-[28vh] lg:max-h-[20rem] shadow-sm"
              data-testid="design-preview-image-fit"
            />
          {/if}
        {:else}
          <div
            class="route-card border border-[var(--notice-warn-border)] bg-[var(--notice-warn-bg)] p-4 text-center"
            data-testid="design-no-preview-banner"
          >
            <p class="text-sm font-medium text-[var(--notice-warn-text)]">
              Preview could not be generated — the file may be corrupt or unreadable
            </p>
            <p class="text-xs text-[var(--notice-warn-text)] mt-1 opacity-90">
              Use “Generate Preview” below to retry after checking the file, or replace the file on
              disk and regenerate. “Show in Explorer” reveals where the file lives.
            </p>
          </div>
        {/if}

        <!-- Action buttons -->
        <div class="flex flex-wrap gap-2 pt-1">
          {#if detailItem.files && detailItem.files.length > 0}
            {#each detailItem.files as file}
              <button
                type="button"
                class="menu-button-ghost text-xs px-2.5 py-1.5 flex items-center gap-1.5"
                onclick={() => launchFileInEditor(file)}
                disabled={detailSaving}
                title="{file.filename}{file.stitchCount != null
                  ? ` • ${file.stitchCount.toLocaleString()} stitches`
                  : ''} — Click to open in editor"
                data-testid="open-format-{file.extension}-btn"
              >
                <span aria-hidden="true" class="text-[10px]"
                  >{file.fileType === "master" ? "🎨" : "🧵"}</span
                >
                <span>
                  {file.fileType === "master"
                    ? `Master (${file.extension.toUpperCase()})`
                    : file.extension.toUpperCase()}
                </span>
              </button>
            {/each}
          {:else}
            {#if detailItem.masterFilepath && !detailItem.isMasterOnly}
              <button
                class="menu-button-ghost"
                onclick={launchDetailMasterInEditor}
                disabled={detailSaving}
                data-testid="open-master-file-btn"
              >
                <span aria-hidden="true" class="text-[10px]">🎨</span> Open Master File
              </button>
              <button
                class="menu-button-ghost"
                onclick={launchDetailInEditor}
                disabled={detailSaving}
                data-testid="open-stitch-file-btn"
              >
                <span aria-hidden="true" class="text-[10px]">&#9998;</span> Open Stitch File
              </button>
            {:else}
              <button
                class="menu-button-ghost"
                onclick={launchDetailInEditor}
                disabled={detailSaving}
                data-testid="open-in-editor-btn"
              >
                <span aria-hidden="true" class="text-[10px]">&#9998;</span> Open in Editor
              </button>
            {/if}
          {/if}
          <button
            class="menu-button-ghost"
            onclick={launchDetailInExplorer}
            disabled={detailSaving}
            data-testid="show-in-explorer-btn"
            ><span aria-hidden="true" class="text-[10px]">&#128193;</span> Show in Explorer</button
          >
          {#if !readOnly}
            <button
              class="menu-button-primary text-xs px-2.5 py-1.5"
              data-testid="check-folder-stitch-files-action-btn"
              onclick={checkFolderForStitchFiles}
              disabled={detailSaving || detailScanningFolder}
            >
              <span aria-hidden="true" class="text-[10px]">🧵</span>
              {detailScanningFolder ? "Scanning folder…" : "Check Folder for Stitch Files"}
            </button>
            {#if !detailItem.isMasterOnly}
              <button
                class="menu-button-primary text-xs px-2.5 py-1.5"
                onclick={renderDetailPreview}
                disabled={detailSaving}
              >
                {detailItem.imageType === "3d" ? "Generate 2D Preview" : "Generate 3D Preview"}
              </button>
            {/if}
          {/if}
        </div>
      </div>

      <!-- RIGHT COLUMN: Editable content (scrollable) -->
      <div class="lg:w-7/12 xl:w-3/5 flex-1 overflow-y-auto p-4 pt-2 lg:pt-4 space-y-2.5">
        <!-- ============================================ -->
        <!-- ZONE A: Editable Metadata (Designer + Source) -->
        <!-- ============================================ -->
        <div class="route-card space-y-2">
          <h3 class="text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide">
            Designer & Source
          </h3>
          <div class="grid sm:grid-cols-2 gap-2.5">
            <label class="block text-sm">
              <span class="block mb-0.5 font-medium text-[var(--text-secondary)] text-xs"
                >Designer</span
              >
              <select
                class="ui-select-input w-full px-2 py-1.5 text-sm"
                bind:value={detailDesignerId}
                onchange={handleDesignerChange}
                disabled={readOnly || detailSaving}
              >
                <option value="">None</option>
                {#each detailItem.designers || [] as designer}
                  <option value={String(designer.id)}>{designer.name}</option>
                {/each}
              </select>
            </label>
            <label class="block text-sm">
              <span class="block mb-0.5 font-medium text-[var(--text-secondary)] text-xs"
                >Source</span
              >
              <select
                class="ui-select-input w-full px-2 py-1.5 text-sm"
                bind:value={detailSourceId}
                onchange={handleSourceChange}
                disabled={readOnly || detailSaving}
              >
                <option value="">None</option>
                {#each detailItem.sources || [] as source}
                  <option value={String(source.id)}>{source.name}</option>
                {/each}
              </select>
            </label>
          </div>
        </div>

        <!-- ============================================ -->
        <!-- ZONE B: Read-Only Technical Facts            -->
        <!-- ============================================ -->
        <div class="route-card space-y-1.5">
          <div class="flex items-center justify-between gap-2">
            <h3 class="text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide">
              Technical Data
            </h3>
            {#if !readOnly}
              <button
                class="menu-button-primary text-xs px-2.5 py-1"
                onclick={recalculateFromFile}
                disabled={detailSaving || detailReparsing || detailItem.isMasterOnly}
                title={detailItem.isMasterOnly
                  ? "Recalculation requires an exported machine stitch file"
                  : "Re-read the file on disk and recalculate technical metadata"}
              >
                {#if detailReparsing}
                  <span class="inline-block animate-spin mr-1" aria-hidden="true">&#9696;</span>
                  Recalculating…
                {:else}
                  <span aria-hidden="true" class="mr-1">&#10227;</span> Recalculate From File
                {/if}
              </button>
            {/if}
          </div>
          <TechnicalDataGrid items={technicalItems} />
        </div>

        <!-- ============================================ -->
        <!-- ZONE C: Rating & Status (interactive)        -->
        <!-- ============================================ -->
        <div class="route-card flex flex-wrap items-center gap-x-3 gap-y-1.5">
          <h3
            class="w-full text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide mb-0.5"
          >
            Rating & Status
          </h3>
          <!-- 5 Interactive Stars -->
          <div class="flex items-center gap-0.5" role="radiogroup" aria-label="Rating">
            {#each [1, 2, 3, 4, 5] as score}
              <button
                class="text-lg leading-none px-0.5 transition-colors duration-100
                  {score <= effectiveRating
                  ? 'text-rating-star'
                  : 'text-[var(--text-dim)] hover:text-rating-star'}"
                onclick={() => handleStarClick(score)}
                onmouseenter={() => onStarMouseEnter(score)}
                onmouseleave={onStarMouseLeave}
                onfocus={() => onStarFocus(score)}
                onblur={onStarBlur}
                disabled={readOnly || detailSaving}
                aria-label="{score} star{score !== 1 ? 's' : ''}"
                title="{score} star{score !== 1 ? 's' : ''}">★</button
              >
            {/each}
          </div>

          <!-- Rating badge -->
          <span
            class="text-xs font-medium whitespace-nowrap {detailItem.rating
              ? 'text-[var(--text-brand)]'
              : 'text-[var(--text-muted)]'}"
          >
            {#if detailItem.rating}
              Rating: ★ {detailItem.rating} / 5
            {:else}
              Rating: Unrated
            {/if}
          </span>

          <!-- Clear rating (only shown when rated) -->
          {#if !readOnly && detailItem.rating}
            <button
              class="text-xs text-[var(--notice-error-text)] hover:underline font-medium"
              onclick={() => submitDetailRating(null)}
              disabled={detailSaving}>Clear</button
            >
          {/if}

          <!-- Divider -->
          <span class="text-[var(--border-default)] select-none" aria-hidden="true">|</span>

          <!-- Stitched toggle -->
          <button
            class="menu-button-toggle {detailItem.isStitched
              ? 'bg-[var(--notice-success-bg)] border-[var(--notice-success-border)] text-[var(--notice-success-text)] hover:opacity-90'
              : 'bg-[var(--surface-input)] border-[var(--border-default)] text-[var(--text-secondary)] hover:bg-[var(--surface-hover)]'}"
            onclick={toggleDetailStitched}
            disabled={readOnly || detailSaving}
            title={detailItem.isStitched ? "Mark as not stitched" : "Mark as stitched"}
          >
            {#if detailItem.isStitched}
              <span aria-hidden="true">&#10003;</span> Stitched
            {:else}
              Mark as Stitched
            {/if}
          </button>

          <!-- Image verification toggle -->
          <button
            class="menu-button-toggle {detailItem.imageTagsVerified
              ? 'bg-[var(--notice-success-bg)] border-[var(--notice-success-border)] text-[var(--notice-success-text)] hover:opacity-90'
              : 'bg-[var(--notice-warn-bg)] border-[var(--notice-warn-border)] text-[var(--notice-warn-text)] hover:opacity-90'}"
            onclick={toggleImageTagsVerified}
            disabled={readOnly || detailSaving}
            title={detailItem.imageTagsVerified
              ? "Mark image tags as unverified"
              : "Mark image tags as verified"}
          >
            {#if detailItem.imageTagsVerified}
              <span aria-hidden="true">&#10003;</span> Image Verified
            {:else}
              <span aria-hidden="true">&#9888;</span> Image Unverified
            {/if}
          </button>

          <!-- Stitching verification toggle -->
          <button
            class="menu-button-toggle {detailItem.stitchingTagsVerified
              ? 'bg-[var(--notice-success-bg)] border-[var(--notice-success-border)] text-[var(--notice-success-text)] hover:opacity-90'
              : 'bg-[var(--notice-warn-bg)] border-[var(--notice-warn-border)] text-[var(--notice-warn-text)] hover:opacity-90'}"
            onclick={toggleStitchingTagsVerified}
            disabled={readOnly || detailSaving}
            title={detailItem.stitchingTagsVerified
              ? "Mark stitching tags as unverified"
              : "Mark stitching tags as verified"}
          >
            {#if detailItem.stitchingTagsVerified}
              <span aria-hidden="true">&#10003;</span> Stitching Verified
            {:else}
              <span aria-hidden="true">&#9888;</span> Stitching Unverified
            {/if}
          </button>
        </div>

        <!-- Tags -->
        <div class="route-card space-y-1.5">
          <h3 class="text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide">
            Tags
          </h3>
          {#if Array.isArray(detailItem.tags) && detailItem.tags.length > 0}
            <div class="flex flex-wrap gap-1.5">
              {#each detailItem.tags as tag}
                <span
                  class="group relative inline-flex items-center gap-0.5 text-[11px] px-2 py-0.5 rounded-full font-medium {tag.tag_group ===
                  'stitching'
                    ? 'bg-[var(--notice-info-bg)] text-[var(--notice-info-text)] border border-[var(--notice-info-border)]'
                    : tag.tag_group === 'image'
                      ? 'bg-[var(--notice-success-bg)] text-[var(--notice-success-text)] border border-[var(--notice-success-border)]'
                      : 'bg-[var(--surface-card-subtle)] text-[var(--text-secondary)] border border-[var(--border-default)]'}"
                >
                  {tag.description}
                  {#if !readOnly}
                    <button
                      class="opacity-0 group-hover:opacity-100 transition-opacity ml-0.5 text-xs font-bold hover:text-[var(--notice-error-text)] rounded-full hover:bg-black/10 w-4 h-4 inline-flex items-center justify-center leading-none shrink-0"
                      onclick={(e) => handleRemoveTag(tag.id, e)}
                      disabled={detailSaving}
                      title="Remove tag">&times;</button
                    >
                  {/if}
                </span>
              {/each}
            </div>
          {:else}
            <p class="text-xs text-[var(--text-muted)] italic">No tags assigned.</p>
          {/if}
          {#if !readOnly}
            <button
              class="menu-button-primary text-xs px-2.5 py-1"
              onclick={openDetailTagModal}
              disabled={detailSaving}>Choose tags...</button
            >
          {/if}
        </div>

        <!-- Notes -->
        <div class="route-card space-y-1.5">
          <h3 class="text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide">
            Notes
          </h3>
          <textarea
            class="ui-text-input w-full px-2.5 py-1.5 text-sm"
            rows="2"
            bind:value={detailNotes}
            readonly={readOnly}
            placeholder={readOnly ? "No notes." : "Add notes about this design..."}></textarea>
          {#if !readOnly}
            <div class="flex justify-end">
              <button
                class="menu-button-primary text-xs px-2.5 py-1"
                onclick={saveDetailMetadata}
                disabled={detailSaving || detailNotes === (detailItem?.notes ?? "")}
              >
                {detailSaving ? "Saving..." : "Save Notes"}
              </button>
            </div>
          {/if}
        </div>

        <!-- Projects -->
        <div class="route-card space-y-1.5">
          <h3 class="text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide">
            Projects
          </h3>

          {#if Array.isArray(detailItem.projects) && detailItem.projects.length > 0}
            <div class="flex flex-wrap gap-1.5">
              {#each detailItem.projects as project}
                <span
                  class="group relative inline-flex items-center gap-0.5 text-[11px] px-2 py-0.5 rounded-full font-medium bg-[var(--notice-warn-bg)] text-[var(--notice-warn-text)] border border-[var(--notice-warn-border)]"
                >
                  <span aria-hidden="true">&#128193;</span>
                  {project.name}
                  {#if !readOnly}
                    <button
                      class="opacity-0 group-hover:opacity-100 transition-opacity ml-0.5 text-xs font-bold hover:text-[var(--notice-error-text)] rounded-full hover:bg-black/10 w-4 h-4 inline-flex items-center justify-center leading-none shrink-0"
                      onclick={() => removeDetailFromProject(project.id)}
                      disabled={detailSaving}
                      title="Remove from project">&times;</button
                    >
                  {/if}
                </span>
              {/each}
            </div>
          {:else}
            <p class="text-xs text-[var(--text-muted)] italic">Not assigned to any projects.</p>
          {/if}

          {#if !readOnly && Array.isArray(detailItem.availableProjects) && detailItem.availableProjects.length > 0}
            <div class="flex gap-2 pt-0.5">
              <select
                class="ui-select-input flex-1 px-2.5 py-1.5 text-sm"
                bind:value={detailProjectToAdd}
                disabled={detailSaving}
              >
                <option value="">-- Select project to add --</option>
                {#each detailItem.availableProjects as project}
                  <option value={String(project.id)}>{project.name}</option>
                {/each}
              </select>
              <button
                class="menu-button-primary text-xs px-2.5 py-1"
                onclick={addSelectedDetailProject}
                disabled={detailSaving || !detailProjectToAdd}
              >
                Add
              </button>
            </div>
          {/if}
        </div>

        {#if !readOnly}
          <!-- Archive & Delete -->
          <div class="flex justify-end gap-2 pt-0.5 pb-2">
            <button
              type="button"
              class="menu-button-secondary text-xs px-2.5 py-1.5"
              onclick={toggleDetailArchived}
              disabled={detailSaving}
              data-testid="detail-archive-btn"
            >
              {detailItem.isArchived ? "Unarchive design" : "Archive design"}
            </button>
            <button
              class="menu-button-secondary text-[var(--notice-error-text)] border-[var(--notice-error-border)] hover:bg-[var(--notice-error-bg)] text-xs px-2.5 py-1.5"
              onclick={openDeleteModal}
              disabled={detailSaving}>Delete design</button
            >
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>

{#if !readOnly}
  <!-- Shared Delete Modal -->
  <DeleteDesignsModal
    designIds={detailItem?.id != null ? [detailItem.id] : []}
    previewItems={detailItem
      ? [
          {
            id: detailItem.id,
            filename: detailItem.filename ?? "",
            filepath: detailItem.filepath ?? "",
            dataUrl: detailItem.imageDataUrl ?? null,
          },
        ]
      : []}
    open={detailDeleteModalOpen}
    onClose={closeDeleteModal}
    onDeleted={handleDetailDeleteResult}
  />

  <TagSelectionModal
    designId={detailItem?.id ?? 0}
    designName={detailItem?.filename ?? ""}
    allTags={Array.isArray(detailItem?.allTags) ? detailItem.allTags : []}
    selectedTagIds={detailTagSelection}
    open={browseBulkModalOpen}
    onClose={closeDetailTagModal}
  />
{/if}
