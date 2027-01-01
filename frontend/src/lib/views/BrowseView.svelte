<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script>
  import { tick, untrack, onMount, onDestroy } from "svelte";
  import { get } from "svelte/store";
  import {
    getBrowseDesigns,
    cancelBrowseSearch,
    getDesignIds,
    getBrowseDesignPreviews,
    getBrowseProjects,
    getBrowseTags,
    addDesignToProject,
    removeDesignFromProject,
    listDesigners,
    listSources,
    listHoops,
    bulkVerifyDesigns,
    bulkSetDesignsArchived,
    bulkAddDesignsToProject,
    bulkSetTagsForDesigns,
  } from "../api/commandAdapter";
  import { notifyCatalogueMutated } from "../api/windowAdapter";
  import DeleteDesignsModal from "../components/DeleteDesignsModal.svelte";
  import FirstImportSuccessBanner from "../components/FirstImportSuccessBanner.svelte";
  import Pagination from "../components/Pagination.svelte";
  import SelectionHeader from "../components/SelectionHeader.svelte";
  import BrowseFilterPanel from "../components/browse/BrowseFilterPanel.svelte";
  import BrowseSearchTabs from "../components/browse/BrowseSearchTabs.svelte";
  import BrowseSelectionBar from "../components/browse/BrowseSelectionBar.svelte";
  import BrowseCardGrid from "../components/browse/BrowseCardGrid.svelte";
  import BrowseBulkTagModal from "../components/browse/BrowseBulkTagModal.svelte";
  import { SvelteSet } from "svelte/reactivity";
  import { splitTagsByGroup } from "../utils/tagHelpers.js";
  import { designSessionStore } from "../stores/designSessionStore.js";
  import { browseSessionStore, MAX_BROWSE_TABS } from "../stores/browseSessionStore.js";
  import { tagChangeStore } from "../stores/tagChangeStore.js";
  import { addToast } from "../stores/toastStore.js";
  import { busyState, beginBusy, endBusy } from "../stores/busyStore.js";

  /** @typedef {import("../types/ipc").BrowseDesignCard} BrowseDesignCard */
  /** @typedef {import("../types/ipc").BrowseDesignSummaryWire} BrowseDesignSummaryWire */
  /** @typedef {import("../types/ipc").BrowseTagOption} BrowseTagOption */
  /** @typedef {import("../types/ipc").ProjectListItem} ProjectListItem */
  /** @typedef {import("../types/ipc").SearchPayload} SearchPayload */
  /** @typedef {import("../types/ipc").MutationPatch} MutationPatch */
  /** @typedef {{ persisted: boolean, deleted_count: number, files_trashed: number, errors?: Array<string> }} BulkDeleteResult */
  /** @typedef {import("../types/ipc").BrowseFilterState} BrowseFilterState */
  /** @typedef {Omit<BrowseDesignSummaryWire, "projects" | "tags"> & { projects?: Array<string | { name?: string }> | string, tags?: Array<string | { description?: string }>, project_names?: Array<string> | string, folder?: string, date_added?: string | null, date_updated?: string | null }} BrowseCardInput */
  /** @typedef {{ persisted: boolean, updated_count?: number, updated?: number, error?: string }} BulkSetTagsResult */
  /** @typedef {{ persisted: boolean, added_count?: number, updated?: number, error?: string }} BulkAddToProjectResult */
  /** @typedef {{ persisted: boolean, verified_count?: number, updated?: number, error?: string }} BulkVerifyResult */
  /** @typedef {{ image: Array<BrowseTagOption>, stitching: Array<BrowseTagOption>, unclassified: Array<BrowseTagOption> }} TagOptionBuckets */

  let { navigateTo, browseNeedsRefresh = $bindable(false), readOnly = false } = $props();

  // Browse state
  /** @type {BrowseDesignCard[]} */
  let browseItems = $state([]);
  let browseLoading = $state(false);
  let browseHasLoaded = $state(false);
  let browseError = $state("");
  /** Debounce handle for the live general-search `q` input. */
  /** @type {ReturnType<typeof setTimeout> | null} */
  let browseQTimer = null;
  // Global UI lock: reflects busyState.active so secondary controls can be
  // disabled while a long-running task runs.
  let busyActive = $derived($busyState.active);
  /** @type {ProjectListItem[]} */
  let browseProjects = $state([]);
  let browseProjectsLoaded = $state(false);
  /** @type {BrowseTagOption[]} */
  let browseTagOptions = $state([]);
  let browseTagsLoaded = $state(false);
  let browseImageTagOptions = $derived(
    (() => {
      const grouped = splitTagsByGroup(browseTagOptions);
      return [...(grouped.image || [])].sort((a, b) =>
        String(a?.description || "").localeCompare(String(b?.description || ""), undefined, {
          sensitivity: "base",
        })
      );
    })()
  );
  let browseStitchingTagOptions = $derived(
    (() => {
      const grouped = splitTagsByGroup(browseTagOptions);
      return [...(grouped.stitching || [])].sort((a, b) =>
        String(a?.description || "").localeCompare(String(b?.description || ""), undefined, {
          sensitivity: "base",
        })
      );
    })()
  );
  /** @type {TagOptionBuckets} */
  let browseGroupedTagOptions = $derived(splitTagsByGroup(browseTagOptions));
  /** @type {string[]} */
  let browseDesignerFilterOptions = $state([]);
  /** @type {string[]} */
  let browseSourceFilterOptions = $state([]);
  /** @type {string[]} */
  let browseHoopFilterOptions = $state([]);
  let browseFilterReferenceLoaded = $state(false);
  /** @type {Record<number, string | null>} */
  let browsePreviewById = $state({});
  let browsePreviewsLoading = $state(false);
  let browsePreviewRequestCounter = 0;
  let browseCurrentPage = $state(1);
  let browseTotal = $state(0);
  let browseTotalPages = $state(1);
  let browseAdditionalFiltersOpen = $state(false);
  /** @type {SvelteSet<number>} */
  let browseSelectedIds = $state(new SvelteSet());
  /** @type {number | null} */
  let lastSelectedAnchorId = $state(null);
  /** @type {HTMLDivElement | null} */
  let browseBulkBarNode = $state(null);
  let browseBulkModalOpen = $state(false);
  /** @type {number[]} */
  let browseTagModalTargetIds = $state([]);
  /**
   * Design ID temporarily checked in `browseSelectedIds` when a plain
   * single-click opens the tag chooser for an unchecked card. Unchecked again
   * when the tag chooser closes so existing selections stay untouched.
   * @type {number | null}
   */
  let singleClickTempSelectedId = $state(null);
  let browseApplyingTags = $state(false);
  /** @type {Array<number | string>} */
  let browseBulkTagAddIds = $state([]);
  /** @type {Array<number | string>} */
  let browseBulkTagRemoveIds = $state([]);
  /** @type {Array<number | string>} */
  let browseBulkTagIndeterminateIds = $state([]);
  let browseBulkClearAll = $state(false);
  let browseBulkVerifyImage = $state(true);
  let browseBulkVerifyStitching = $state(true);
  /** @type {number[]} */
  let browseBulkProjectSelection = $state([]);
  let browseBulkProjectDropdownOpen = $state(false);
  /** @type {Record<number, Record<number, boolean>>} */
  let browseCardProjectPendingById = $state({});
  let browseDeleteConfirmOpen = $state(false);
  const BROWSE_BULK_DELETE_MAX = 200;
  const BROWSE_CARD_CLICK_DELAY_MS = 250;
  const BROWSE_PAGE_SIZE_OPTIONS = [50, 100, 150, 200];
  /** @type {ReturnType<typeof setTimeout> | null} */
  let browseCardClickTimer = null;
  const BROWSE_PAGE_SIZE_STORAGE_KEY = "embroidery_catalogue_browse_page_size";
  const BROWSE_PREVIEW_CHUNK_SIZE = 50;

  /** @returns {number} */
  function loadSavedBrowsePageSize() {
    if (typeof window === "undefined" || !window.localStorage) {
      return 50;
    }
    try {
      const parsed = Number(window.localStorage.getItem(BROWSE_PAGE_SIZE_STORAGE_KEY));
      if (BROWSE_PAGE_SIZE_OPTIONS.includes(parsed)) {
        return parsed;
      }
    } catch {
      // Ignore localStorage read errors (e.g. restricted storage contexts)
    }
    return 50;
  }

  /** @type {HTMLDivElement | null} */
  let browseGridContainer = $state(null);
  let browseGridColumns = $state(5);
  let browsePageSize = $state(loadSavedBrowsePageSize());

  const BROWSE_BREAKPOINT_SM = 640;
  const BROWSE_BREAKPOINT_MD = 768;
  const BROWSE_BREAKPOINT_LG = 1024;
  const BROWSE_BREAKPOINT_XL = 1360;
  const BROWSE_BREAKPOINT_2XL = 1600;
  const BROWSE_ROW_SELECTOR_WIDTH = 28;
  /** Debounce delay (ms) before a live `q` keystroke re-queries the backend. */
  const BROWSE_Q_DEBOUNCE_MS = 250;

  /** @returns {BrowseFilterState} */
  const defaultBrowseFilters = () => ({
    q: "",
    allWords: "",
    exactPhrase: "",
    anyWords: "",
    noneWords: "",
    filename: "",
    designerFilters: /** @type {string[]} */ ([]),
    imageTagFilters: /** @type {string[]} */ ([]),
    stitchingTagFilters: /** @type {string[]} */ ([]),
    hoop: "",
    minWidth: "",
    maxWidth: "",
    minHeight: "",
    maxHeight: "",
    sourceFilters: /** @type {string[]} */ ([]),
    rating: "",
    stitched: "",
    unverifiedOnly: false,
    verificationStatus: "all",
    archiveStatus: "active",
    imageTagVerification: "all",
    stitchingTagVerification: "all",
    needsAttention: "off",
    searchFilename: true,
    searchTags: true,
    searchFolder: true,
    sortBy: "name",
    sortDir: "asc",
  });

  let browseFilters = $state(defaultBrowseFilters());

  let browseFiltersAreDefault = $derived(
    browseFilters.q === "" &&
      browseFilters.allWords === "" &&
      browseFilters.exactPhrase === "" &&
      browseFilters.anyWords === "" &&
      browseFilters.noneWords === "" &&
      browseFilters.filename === "" &&
      browseFilters.designerFilters.length === 0 &&
      browseFilters.imageTagFilters.length === 0 &&
      browseFilters.stitchingTagFilters.length === 0 &&
      browseFilters.hoop === "" &&
      browseFilters.minWidth === "" &&
      browseFilters.maxWidth === "" &&
      browseFilters.minHeight === "" &&
      browseFilters.maxHeight === "" &&
      browseFilters.sourceFilters.length === 0 &&
      browseFilters.rating === "" &&
      browseFilters.stitched === "" &&
      !browseFilters.unverifiedOnly &&
      (browseFilters.verificationStatus === "all" || !browseFilters.verificationStatus) &&
      (browseFilters.archiveStatus === "active" || !browseFilters.archiveStatus) &&
      (browseFilters.imageTagVerification === "all" || !browseFilters.imageTagVerification) &&
      (browseFilters.stitchingTagVerification === "all" ||
        !browseFilters.stitchingTagVerification) &&
      (browseFilters.needsAttention === "off" || !browseFilters.needsAttention) &&
      browseFilters.searchFilename &&
      browseFilters.searchTags &&
      browseFilters.searchFolder &&
      browseFilters.sortBy === "name" &&
      browseFilters.sortDir === "asc"
  );

  // --- Browse session persistence -----------------------------------------
  // BrowseView's search/filter/page state is destroyed whenever the route
  // leaves "browse" (e.g. opening a design in DesignDetailView). We restore it
  // from browseSessionStore on mount and mirror every change back so the user
  // returns to their exact search results, filters, page, and (optionally)
  // scroll position after the detail round-trip.
  /** @type {number[]} */
  let browseDesignIds = $state([]);
  let browseLastFilterSignature = "";
  let browseDesignIdsLoadedSignature = "";
  /** @type {SearchPayload | null} */
  let browseLastPayload = null;
  let browseSessionRestored = $state(false);
  let scrollRestorePending = $state(true);

  /** @param {BrowseFilterState} f */
  function cloneBrowseFilters(f) {
    return {
      ...f,
      designerFilters: Array.isArray(f.designerFilters) ? [...f.designerFilters] : [],
      imageTagFilters: Array.isArray(f.imageTagFilters) ? [...f.imageTagFilters] : [],
      stitchingTagFilters: Array.isArray(f.stitchingTagFilters) ? [...f.stitchingTagFilters] : [],
      sourceFilters: Array.isArray(f.sourceFilters) ? [...f.sourceFilters] : [],
    };
  }

  /** Capture the current browse scroll position for restoration on return. */
  function captureBrowseScroll() {
    const y = typeof window !== "undefined" ? Number(window.scrollY || 0) : 0;
    browseSessionStore.patchSession({ scrollY: y });
  }

  /** Restore the saved scroll position once, after the first page has rendered. */
  function restoreBrowseScrollOnce() {
    if (!scrollRestorePending) return;
    scrollRestorePending = false;
    const savedY = Number(get(browseSessionStore).scrollY || 0);
    if (savedY > 0) {
      tick().then(() => {
        if (typeof window !== "undefined") {
          requestAnimationFrame(() => {
            window.scrollTo(0, savedY);
          });
        }
      });
    }
  }

  // Restore the snapshot the first time this instance mounts, then mirror every
  // subsequent state change back into the store so it survives unmount.
  $effect(() => {
    if (!browseSessionRestored) {
      browseSessionRestored = true;
      const snap = get(browseSessionStore);
      if (snap.filters) {
        browseFilters = cloneBrowseFilters(snap.filters);
        browseCurrentPage = Math.max(1, Number(snap.currentPage) || 1);
        browseTotal = Math.max(0, Number(snap.total) || 0);
        browseTotalPages = Math.max(1, Number(snap.totalPages) || 1);
      }
      if (Array.isArray(snap.designIds)) {
        browseDesignIds = [...snap.designIds];
      }
      if (typeof snap.designIdsLoadedSignature === "string") {
        browseDesignIdsLoadedSignature = snap.designIdsLoadedSignature;
      }
      if (snap.previewById && typeof snap.previewById === "object") {
        browsePreviewById = { ...snap.previewById };
      }
      if (snap.hasLoaded) {
        browseItems = Array.isArray(snap.items) ? [...snap.items] : [];
        browseHasLoaded = true;
        browseLastFilterSignature =
          typeof snap.lastFilterSignature === "string" ? snap.lastFilterSignature : "";
        browseLastPayload = snap.lastPayload ?? null;
        if (!untrack(() => browseNeedsRefresh)) {
          untrack(() => restoreBrowseScrollOnce());
        }
      }
      if (snap.tagsLoaded) {
        browseTagOptions = Array.isArray(snap.tagOptions) ? [...snap.tagOptions] : [];
        browseTagsLoaded = true;
      }
      if (snap.projectsLoaded) {
        browseProjects = Array.isArray(snap.projects) ? [...snap.projects] : [];
        browseProjectsLoaded = true;
      }
      if (snap.filterReferenceLoaded) {
        browseDesignerFilterOptions = Array.isArray(snap.designerFilterOptions)
          ? [...snap.designerFilterOptions]
          : [];
        browseSourceFilterOptions = Array.isArray(snap.sourceFilterOptions)
          ? [...snap.sourceFilterOptions]
          : [];
        browseHoopFilterOptions = Array.isArray(snap.hoopFilterOptions)
          ? [...snap.hoopFilterOptions]
          : [];
        browseFilterReferenceLoaded = true;
      }
      if (Array.isArray(snap.selectedIds) && snap.selectedIds.length > 0) {
        browseSelectedIds = new SvelteSet(
          snap.selectedIds.map(Number).filter((id) => Number.isFinite(id) && id > 0)
        );
      }
      if (snap.lastSelectedAnchorId != null && Number.isFinite(Number(snap.lastSelectedAnchorId))) {
        lastSelectedAnchorId = Number(snap.lastSelectedAnchorId);
      }
    }
    browseSessionStore.patchSession({
      filters: cloneBrowseFilters(browseFilters),
      currentPage: browseCurrentPage,
      total: browseTotal,
      totalPages: browseTotalPages,
      designIds: browseDesignIds,
      designIdsLoadedSignature: browseDesignIdsLoadedSignature,
      items: browseItems,
      hasLoaded: browseHasLoaded,
      lastFilterSignature: browseLastFilterSignature,
      lastPayload: browseLastPayload,
      previewById: browsePreviewById,
      tagOptions: browseTagOptions,
      tagsLoaded: browseTagsLoaded,
      projects: browseProjects,
      projectsLoaded: browseProjectsLoaded,
      designerFilterOptions: browseDesignerFilterOptions,
      sourceFilterOptions: browseSourceFilterOptions,
      hoopFilterOptions: browseHoopFilterOptions,
      filterReferenceLoaded: browseFilterReferenceLoaded,
      selectedIds: Array.from(browseSelectedIds),
      lastSelectedAnchorId,
    });
  });

  /** @param {string} filepath */
  function extractFolder(filepath) {
    const path = String(filepath || "")
      .trim()
      .replace(/\\/g, "/");
    if (!path) return "";
    const segments = path.split("/").filter(Boolean);
    if (segments.length <= 1) return "";
    return segments[segments.length - 2];
  }

  /**
   * @param {string} a
   * @param {string} b
   */
  function compareStrings(a, b) {
    return a.localeCompare(b);
  }

  /**
   * @param {string | { description?: string }} t
   * @returns {string}
   */
  function mapTagToString(t) {
    return typeof t === "object" && t !== null ? String(t.description || "") : String(t);
  }

  /** @param {BrowseCardInput | null | undefined} item */
  function normalizeCardItem(item) {
    if (!item || typeof item !== "object") {
      return null;
    }
    const imageTags = Array.isArray(item.image_tags)
      ? item.image_tags.map(String).sort(compareStrings)
      : [];
    const stitchingTags = Array.isArray(item.stitching_tags)
      ? item.stitching_tags.map(String).sort(compareStrings)
      : [];
    const fallbackTags = Array.isArray(item.tags) ? item.tags.map(mapTagToString) : [];
    const flatTags =
      imageTags.length > 0 || stitchingTags.length > 0
        ? Array.from(new Set([...imageTags, ...stitchingTags]))
        : fallbackTags.sort(compareStrings);

    const folder = item.folder || extractFolder(String(item.filepath || ""));
    const id = Number(item.id);
    const dateAdded = item.date_added || (id ? new Date(id * 1000).toISOString() : "");

    const projectsRaw = Array.isArray(item?.projects)
      ? item.projects
      : Array.isArray(item.project_names)
        ? item.project_names
        : typeof item?.projects === "string"
          ? item.projects.split(",")
          : typeof item.project_names === "string"
            ? item.project_names.split(",")
            : [];

    const projects = projectsRaw
      .map(
        /** @param {string | { name?: string }} project */ (project) => {
          if (typeof project === "string") {
            return project.trim();
          }
          return String(project?.name || "").trim();
        }
      )
      .filter(Boolean);

    return {
      id,
      filename: String(item.filename || ""),
      filepath: String(item.filepath || ""),
      designer: String(item.designer || ""),
      source: String(item.source || ""),
      hoop: String(item.hoop || ""),
      rating: item.rating == null ? null : Number(item.rating),
      isStitched: Boolean(item.is_stitched),
      isArchived: Boolean(item.is_archived),
      imageTagsVerified: Boolean(item.image_tags_verified),
      stitchingTagsVerified: Boolean(item.stitching_tags_verified),
      masterFilepath: item.master_filepath ?? null,
      isMasterOnly: Boolean(item.is_master_only),
      previewError: item.preview_error ?? null,
      projects,
      imageTags,
      stitchingTags,
      tags: flatTags,
      folder,
      dateAdded,
      dateUpdated: item.date_updated ?? null,
    };
  }

  /** @param {keyof BrowseFilterState} key @param {BrowseFilterState[keyof BrowseFilterState]} value */
  function updateBrowseFilter(key, value) {
    browseFilters = {
      ...browseFilters,
      [key]: value,
      ...(key === "verificationStatus" ? { unverifiedOnly: value === "unverified" } : {}),
    };
    browseCurrentPage = 1;
    // The backend is authoritative for filtering and sorting, so every filter
    // change must re-query it. The live `q` input is debounced so results
    // appear as the user types without a DB round-trip per keystroke; clearing
    // the query resets immediately.
    if (key === "q") {
      if (browseQTimer) {
        clearTimeout(browseQTimer);
        browseQTimer = null;
      }
      if (value) {
        browseQTimer = setTimeout(() => {
          browseQTimer = null;
          loadBrowseItems(true);
        }, BROWSE_Q_DEBOUNCE_MS);
        return;
      }
      loadBrowseItems(true);
      return;
    }
    loadBrowseItems(true);
  }

  function clearBrowseFilters() {
    browseFilters = defaultBrowseFilters();
    browseCurrentPage = 1;
    browseSelectedIds.clear();
    lastSelectedAnchorId = null;
    // Reset only the active search tab so other open tabs stay intact.
    browseSessionStore.clearActiveTab();
    loadBrowseItems(true);
  }

  /**
   * Synchronise BrowseView's local reactive state from the currently active
   * tab in browseSessionStore after a tab switch, creation, duplication, or close.
   */
  function hydrateActiveTabFromStore() {
    if (browseQTimer) {
      clearTimeout(browseQTimer);
      browseQTimer = null;
    }
    if (browseLoading) {
      cancelBrowseSearch().catch(() => {});
    }
    browseSearchRequestId++;
    browsePreviewRequestCounter++;
    browseLoading = false;
    browseError = "";
    browseBulkModalOpen = false;
    browseBulkProjectDropdownOpen = false;
    browseDeleteConfirmOpen = false;

    const snap = get(browseSessionStore);
    browseFilters = cloneBrowseFilters(snap.filters);
    browseCurrentPage = Math.max(1, Number(snap.currentPage) || 1);
    browseTotal = Math.max(0, Number(snap.total) || 0);
    browseTotalPages = Math.max(1, Number(snap.totalPages) || 1);
    browseDesignIds = Array.isArray(snap.designIds) ? [...snap.designIds] : [];
    browseDesignIdsLoadedSignature =
      typeof snap.designIdsLoadedSignature === "string" ? snap.designIdsLoadedSignature : "";
    browseSelectedIds = new SvelteSet(
      (Array.isArray(snap.selectedIds) ? snap.selectedIds : [])
        .map(Number)
        .filter((id) => Number.isFinite(id) && id > 0)
    );
    lastSelectedAnchorId =
      snap.lastSelectedAnchorId != null && Number.isFinite(Number(snap.lastSelectedAnchorId))
        ? Number(snap.lastSelectedAnchorId)
        : null;

    if (snap.hasLoaded) {
      browseItems = Array.isArray(snap.items) ? [...snap.items] : [];
      browseHasLoaded = true;
      browseLastFilterSignature =
        typeof snap.lastFilterSignature === "string" ? snap.lastFilterSignature : "";
      browseLastPayload = snap.lastPayload ?? null;
      scrollRestorePending = true;
      restoreBrowseScrollOnce();
    } else {
      browseItems = [];
      browseHasLoaded = false;
      browseLastFilterSignature = "";
      browseLastPayload = null;
      scrollRestorePending = true;
      loadBrowseItems(true, true);
    }
  }

  /** @param {string} tabId */
  function handleSelectSearchTab(tabId) {
    if (busyActive || browseApplyingTags) return;
    captureBrowseScroll();
    if (browseSessionStore.switchTab(tabId)) {
      hydrateActiveTabFromStore();
    }
  }

  function handleCreateSearchTab() {
    if (busyActive || browseApplyingTags) return;
    captureBrowseScroll();
    if (browseSessionStore.createTab()) {
      hydrateActiveTabFromStore();
    }
  }

  /** @param {string} tabId */
  function handleDuplicateSearchTab(tabId) {
    if (busyActive || browseApplyingTags) return;
    captureBrowseScroll();
    if (browseSessionStore.duplicateTab(tabId)) {
      hydrateActiveTabFromStore();
    }
  }

  /** @param {string} tabId */
  function handleCloseSearchTab(tabId) {
    if (busyActive || browseApplyingTags) return;
    captureBrowseScroll();
    if (browseSessionStore.closeTab(tabId)) {
      hydrateActiveTabFromStore();
    }
  }

  /** @param {KeyboardEvent} event */
  function handleBrowseTabKeydown(event) {
    if (busyActive || browseApplyingTags || browseBulkModalOpen || browseDeleteConfirmOpen) {
      return;
    }
    if (!(event.ctrlKey || event.metaKey) || event.shiftKey || event.altKey) {
      return;
    }
    const key = event.key.toLowerCase();
    if (key === "t") {
      event.preventDefault();
      handleCreateSearchTab();
    } else if (key === "w" && $browseSessionStore.tabs.length > 1) {
      event.preventDefault();
      handleCloseSearchTab($browseSessionStore.activeTabId);
    }
  }

  function applyBrowseFilters() {
    if (browseQTimer) {
      clearTimeout(browseQTimer);
      browseQTimer = null;
    }
    browseCurrentPage = 1;
    loadBrowseItems(true);
  }

  /**
   * @template T
   * @param {{ items?: T[] } | null | undefined} response
   * @returns {T[]}
   */
  function getResponseItems(response) {
    const items = response?.items;
    return Array.isArray(items) ? items : [];
  }

  let browseSearchRequestId = 0;

  function cancelSearch() {
    if (browseQTimer) {
      clearTimeout(browseQTimer);
      browseQTimer = null;
    }
    clearPendingBrowseCardClick();
    browseSearchRequestId++;
    browseLoading = false;
    void cancelBrowseSearch();
  }

  function clearSearchInput() {
    updateBrowseFilter("q", "");
  }

  /** @param {KeyboardEvent} event */
  function handleSearchKeyDown(event) {
    if (event.key === "Escape") {
      if (browseLoading) {
        event.preventDefault();
        cancelSearch();
      } else if (browseFilters.q) {
        event.preventDefault();
        clearSearchInput();
      }
    }
  }

  async function loadBrowseItems(force = false, forceIdsReload = false) {
    if (browseLoading && !force) return;

    browseLoading = true;
    browseError = "";
    const currentRequestId = ++browseSearchRequestId;
    try {
      const stitchedStatus = /** @type {"all" | "yes" | "no"} */ (
        browseFilters.stitched === "yes" || browseFilters.stitched === "no"
          ? browseFilters.stitched
          : "all"
      );

      /** @type {SearchPayload} */
      const payload = {
        q: browseFilters.q,
        search_file_name: browseFilters.searchFilename,
        search_tags: browseFilters.searchTags,
        search_folder_name: browseFilters.searchFolder,
        unverified_only: browseFilters.unverifiedOnly,
        verification_status:
          browseFilters.verificationStatus && browseFilters.verificationStatus !== "all"
            ? browseFilters.verificationStatus
            : undefined,
        archive_status: browseFilters.archiveStatus || "active",
        page: browseCurrentPage,
        page_size: browsePageSize,
        sort_by: browseFilters.sortBy,
        sort_dir: browseFilters.sortDir,
        additional_filters: {
          designer_filters: Array.isArray(browseFilters.designerFilters)
            ? browseFilters.designerFilters
            : [],
          image_tag_filters: Array.isArray(browseFilters.imageTagFilters)
            ? browseFilters.imageTagFilters
            : [],
          stitching_tag_filters: Array.isArray(browseFilters.stitchingTagFilters)
            ? browseFilters.stitchingTagFilters
            : [],
          source_filters: Array.isArray(browseFilters.sourceFilters)
            ? browseFilters.sourceFilters
            : [],
          hoop_size: browseFilters.hoop || null,
          min_width:
            browseFilters.minWidth.trim() !== "" && !Number.isNaN(Number(browseFilters.minWidth))
              ? Number(browseFilters.minWidth)
              : null,
          max_width:
            browseFilters.maxWidth.trim() !== "" && !Number.isNaN(Number(browseFilters.maxWidth))
              ? Number(browseFilters.maxWidth)
              : null,
          min_height:
            browseFilters.minHeight.trim() !== "" && !Number.isNaN(Number(browseFilters.minHeight))
              ? Number(browseFilters.minHeight)
              : null,
          max_height:
            browseFilters.maxHeight.trim() !== "" && !Number.isNaN(Number(browseFilters.maxHeight))
              ? Number(browseFilters.maxHeight)
              : null,
          min_rating: browseFilters.rating ? Number(browseFilters.rating) : null,
          stitched_status: stitchedStatus,
          needs_attention:
            browseFilters.needsAttention === "off" ? undefined : browseFilters.needsAttention,
          image_tag_verification:
            browseFilters.imageTagVerification && browseFilters.imageTagVerification !== "all"
              ? browseFilters.imageTagVerification
              : undefined,
          stitching_tag_verification:
            browseFilters.stitchingTagVerification &&
            browseFilters.stitchingTagVerification !== "all"
              ? browseFilters.stitchingTagVerification
              : undefined,
        },
      };

      const filterSignature = JSON.stringify({
        q: payload.q,
        search_file_name: payload.search_file_name,
        search_tags: payload.search_tags,
        search_folder_name: payload.search_folder_name,
        unverified_only: payload.unverified_only,
        verification_status: payload.verification_status,
        sort_by: payload.sort_by,
        sort_dir: payload.sort_dir,
        additional_filters: payload.additional_filters,
      });
      const filtersChanged = forceIdsReload || filterSignature !== browseLastFilterSignature;

      // Fetch only the current page while browsing; the full ordered ID list
      // for detail-view Prev/Next navigation is loaded lazily when a design is
      // opened so large catalogues never pay a full-set sort/IPC round-trip on
      // every startup, filter change, or sort change.
      const result = await getBrowseDesigns(payload);
      if (currentRequestId !== browseSearchRequestId) {
        return;
      }
      if (result?.cancelled || result?.source === "cancelled") {
        return;
      }
      if (result?.source === "error" || result?.error) {
        browseError = result.error || "Could not load designs.";
        browseHasLoaded = true;
        browseItems = [];
        browseTotal = 0;
        browseTotalPages = 1;
        return;
      }
      browseError = "";
      browseLastFilterSignature = filterSignature;
      browseLastPayload = payload;
      const rawItems = getResponseItems(result);
      const normalizedItems = rawItems.map(normalizeCardItem).filter((item) => item !== null);
      browseItems = /** @type {BrowseDesignCard[]} */ (normalizedItems);
      browseTotal = Math.max(0, Number(result?.total ?? 0));
      browseTotalPages = Math.max(1, Number(result?.total_pages ?? 1));
      browseCurrentPage = Math.max(1, Number(result?.page ?? browseCurrentPage));
      browseHasLoaded = true;
      const pageIds = normalizedItems.map((item) => item.id).filter((id) => Number.isFinite(id));
      if (filtersChanged || browseDesignIdsLoadedSignature !== filterSignature) {
        browseDesignIds = pageIds;
        // When all matching results fit on a single page, pageIds is already
        // the complete filtered ID list — no separate get_design_ids call needed.
        browseDesignIdsLoadedSignature = browseTotalPages <= 1 ? filterSignature : "";
      }
      restoreBrowseScrollOnce();
    } catch (error) {
      if (currentRequestId !== browseSearchRequestId) {
        return;
      }
      browseError =
        error instanceof Error ? error.message : String(error || "Could not load designs.");
      browseHasLoaded = true;
      browseItems = [];
      browseTotal = 0;
      browseTotalPages = 1;
    } finally {
      if (currentRequestId === browseSearchRequestId) {
        browseLoading = false;
      }
    }
  }

  async function loadBrowseTags() {
    try {
      const result = await getBrowseTags();
      browseTagOptions = getResponseItems(result);
    } catch (error) {
      browseTagOptions = [];
      console.info("Could not load browse tags list", error);
    } finally {
      browseTagsLoaded = true;
    }
  }

  async function loadBrowseProjects() {
    try {
      const result = await getBrowseProjects();
      const items = [...getResponseItems(result)];
      items.sort((a, b) =>
        (a.name || "").localeCompare(b.name || "", undefined, { sensitivity: "base" })
      );
      browseProjects = items;
      browseProjectsLoaded = true;
    } catch (error) {
      browseProjects = [];
      console.info("Could not load projects list", error);
    }
  }

  async function loadBrowseFilterReferenceData() {
    try {
      const [designerResult, sourceResult, hoopResult] = await Promise.all([
        listDesigners(),
        listSources(),
        listHoops(),
      ]);

      const designerItems = getResponseItems(designerResult);
      const sourceItems = getResponseItems(sourceResult);
      const hoopItems = getResponseItems(hoopResult);

      browseDesignerFilterOptions = Array.from(
        new Set(designerItems.map((item) => String(item?.name || "").trim()).filter(Boolean))
      ).sort((a, b) => a.localeCompare(b));

      browseSourceFilterOptions = Array.from(
        new Set(sourceItems.map((item) => String(item?.name || "").trim()).filter(Boolean))
      ).sort((a, b) => a.localeCompare(b));

      browseHoopFilterOptions = Array.from(
        new Set(hoopItems.map((item) => String(item?.name || "").trim()).filter(Boolean))
      ).sort((a, b) => a.localeCompare(b));
    } catch (error) {
      browseDesignerFilterOptions = [];
      browseSourceFilterOptions = [];
      browseHoopFilterOptions = [];
      console.info("Could not load browse filter reference data", error);
    } finally {
      browseFilterReferenceLoaded = true;
    }
  }

  /** @param {number[]} designIds */
  async function loadBrowsePreviews(designIds) {
    const ids = Array.isArray(designIds)
      ? Array.from(
          new Set(designIds.map((id) => Number(id)).filter((id) => Number.isFinite(id) && id > 0))
        )
      : [];

    if (ids.length === 0) {
      browsePreviewsLoading = false;
      return;
    }

    const missingIds = ids.filter((id) => !(id in browsePreviewById));
    if (missingIds.length === 0) {
      browsePreviewsLoading = false;
      return;
    }

    const requestId = browsePreviewRequestCounter + 1;
    browsePreviewRequestCounter = requestId;

    browsePreviewsLoading = true;
    try {
      for (let offset = 0; offset < missingIds.length; offset += BROWSE_PREVIEW_CHUNK_SIZE) {
        if (requestId !== browsePreviewRequestCounter) return;
        const chunkIds = missingIds.slice(offset, offset + BROWSE_PREVIEW_CHUNK_SIZE);
        try {
          const result = await getBrowseDesignPreviews(chunkIds);
          if (requestId !== browsePreviewRequestCounter) return;

          const map = { ...browsePreviewById };
          const returnedIds = new Set();
          for (const item of result.items || []) {
            if (Number.isFinite(Number(item?.id))) {
              returnedIds.add(Number(item.id));
              map[Number(item.id)] = item?.data_url || null;
            }
          }

          for (const id of chunkIds) {
            if (!returnedIds.has(id) && !(id in map)) {
              map[id] = null;
            }
          }

          browsePreviewById = map;
        } catch (error) {
          console.info("Could not load browse previews", error);
          if (requestId !== browsePreviewRequestCounter) return;
          const nextMap = { ...browsePreviewById };
          for (const id of chunkIds) {
            if (!(id in nextMap)) {
              nextMap[id] = null;
            }
          }
          browsePreviewById = nextMap;
        }
      }
    } finally {
      if (requestId === browsePreviewRequestCounter) {
        browsePreviewsLoading = false;
      }
    }
  }

  /**
   * Apply accumulated session patches to the browse item list.
   * Patches individual card data in-place so only affected cards re-render.
   * Also invalidates cached previews for patched designs.
   * @param {Record<number, MutationPatch>} patches
   */
  function applyPatchesToBrowse(patches) {
    let itemsChanged = false;
    const nextItems = [...browseItems];
    let previewsChanged = false;
    const nextPreviews = { ...browsePreviewById };

    for (const [idStr, patch] of Object.entries(patches)) {
      const id = Number(idStr);
      const index = nextItems.findIndex((item) => item.id === id);
      if (index !== -1) {
        const { hoop, ...restPatch } = patch;
        nextItems[index] = {
          ...nextItems[index],
          ...restPatch,
          ...(hoop !== undefined ? { hoop: hoop ?? "" } : {}),
        };
        itemsChanged = true;
      }

      // Invalidate cached preview for this card so it re-fetches if needed
      if (id in nextPreviews) {
        delete nextPreviews[id];
        previewsChanged = true;
      }
    }

    if (itemsChanged) {
      browseItems = nextItems;
    }
    if (previewsChanged) {
      browsePreviewById = nextPreviews;
    }
  }

  // Derived Browse Computations
  // The backend is now the single source of truth for filtering, sorting, and
  // pagination — `browseItems` already holds the fully-filtered current page,
  // and `browseTotal`/`browseTotalPages` come from the backend COUNT query.
  let browsePageItems = $derived(browseItems);

  /** @param {number} nextPageSize */
  function handleBrowsePageSizeChange(nextPageSize) {
    const normalized = Number(nextPageSize);
    if (!BROWSE_PAGE_SIZE_OPTIONS.includes(normalized) || normalized === browsePageSize) {
      return;
    }
    browsePageSize = normalized;
    if (typeof window !== "undefined" && window.localStorage) {
      try {
        window.localStorage.setItem(BROWSE_PAGE_SIZE_STORAGE_KEY, String(normalized));
      } catch {
        // Ignore localStorage write errors
      }
    }
    browseCurrentPage = 1;
    browseSelectedIds.clear();
    lastSelectedAnchorId = null;
    loadBrowseItems(true);
  }

  let browseSelectedCount = $derived(browseSelectedIds.size);
  let browseSelectionLocked = $derived(browseDeleteConfirmOpen);
  let showBrowseBulkBar = $derived(browseSelectedCount > 0);

  let totalFilteredCount = $derived(browseTotal);
  let totalCountOnPage = $derived(browsePageItems.length);
  let selectedCountOnPage = $derived(
    browsePageItems.filter((item) => browseSelectedIds.has(item.id)).length
  );
  let isAllSelectedOnPage = $derived(
    totalCountOnPage > 0 && selectedCountOnPage === totalCountOnPage
  );

  /**
   * @param {number | string} id
   * @param {boolean} checked
   * @param {{ shiftKey?: boolean }} [options]
   */
  function toggleBrowseCardSelection(id, checked, options = {}) {
    const targetId = Number(id);
    if (!Number.isFinite(targetId)) return;

    if (options?.shiftKey && lastSelectedAnchorId !== null) {
      const anchorIndex = browsePageItems.findIndex((item) => item.id === lastSelectedAnchorId);
      const targetIndex = browsePageItems.findIndex((item) => item.id === targetId);
      if (anchorIndex !== -1 && targetIndex !== -1) {
        const start = Math.min(anchorIndex, targetIndex);
        const end = Math.max(anchorIndex, targetIndex);
        for (let i = start; i <= end; i++) {
          const itemId = browsePageItems[i].id;
          if (checked) {
            if (
              browseSelectedIds.size >= BROWSE_BULK_DELETE_MAX &&
              !browseSelectedIds.has(itemId)
            ) {
              break;
            }
            browseSelectedIds.add(itemId);
          } else {
            browseSelectedIds.delete(itemId);
          }
        }
        lastSelectedAnchorId = targetId;
        return;
      }
    }

    if (checked) {
      // Silently ignore if at the selection cap and not already selected
      if (browseSelectedIds.size >= BROWSE_BULK_DELETE_MAX && !browseSelectedIds.has(targetId)) {
        return;
      }
      browseSelectedIds.add(targetId);
    } else {
      browseSelectedIds.delete(targetId);
    }
    lastSelectedAnchorId = targetId;
  }

  /** @param {boolean} checked */
  function toggleSelectAllBrowseOnPage(checked) {
    if (checked) {
      const selected = new Set(browseSelectedIds);
      for (const item of browsePageItems) {
        if (selected.size >= BROWSE_BULK_DELETE_MAX) break;
        if (!selected.has(item.id)) {
          selected.add(item.id);
        }
      }
      browseSelectedIds = new SvelteSet(selected);
    } else {
      for (const item of browsePageItems) {
        browseSelectedIds.delete(item.id);
      }
    }
  }

  function toggleAdditionalFilters() {
    browseAdditionalFiltersOpen = !browseAdditionalFiltersOpen;
  }

  /** @param {number} width */
  function estimateBrowseColumnsFromWidth(width) {
    const normalizedWidth = Number(width) || 0;
    if (normalizedWidth >= BROWSE_BREAKPOINT_2XL) {
      return 7;
    }
    if (normalizedWidth >= BROWSE_BREAKPOINT_XL) {
      return 6;
    }
    if (normalizedWidth >= BROWSE_BREAKPOINT_LG) {
      return 5;
    }
    if (normalizedWidth >= BROWSE_BREAKPOINT_MD) {
      return 4;
    }
    if (normalizedWidth >= BROWSE_BREAKPOINT_SM) {
      return 3;
    }
    return 2;
  }

  function refreshBrowseGridColumns() {
    if (typeof window !== "undefined") {
      browseGridColumns = estimateBrowseColumnsFromWidth(window.innerWidth || 0);
      return;
    }

    if (browseGridContainer) {
      const containerWidth = browseGridContainer.clientWidth;
      if (containerWidth && containerWidth > 0) {
        browseGridColumns = estimateBrowseColumnsFromWidth(
          Math.max(0, containerWidth + BROWSE_ROW_SELECTOR_WIDTH)
        );
        return;
      }
    }

    browseGridColumns = 2;
  }

  /** @param {keyof BrowseFilterState} key @param {string} filterValue */
  function toggleBrowseFilter(key, filterValue) {
    const raw = browseFilters[/** @type {keyof typeof browseFilters} */ (key)];
    const list = /** @type {string[]} */ (Array.isArray(raw) ? [...raw] : []);
    const val = String(filterValue || "").trim();
    if (!val) return;

    let next;
    if (list.includes(val)) {
      next = list.filter((item) => item !== val);
    } else {
      next = [...list, val];
    }

    updateBrowseFilter(key, next);
  }

  // Bulk & Single-Card Tagging Actions
  /** @param {Array<number | string>} targetIds */
  function openTagModalForIds(targetIds) {
    if (readOnly || busyActive || browseApplyingTags) return;

    const normalizedIds = Array.from(
      new Set(targetIds.map(Number).filter((id) => Number.isFinite(id) && id > 0))
    );
    if (normalizedIds.length === 0) return;

    const targetIdSet = new Set(normalizedIds);
    const selectedDesigns = browseItems.filter((item) => targetIdSet.has(item.id));
    const totalSelected = selectedDesigns.length;
    const checkedIds = /** @type {Array<number | string>} */ ([]);
    const indeterminateIds = /** @type {Array<number | string>} */ ([]);

    if (totalSelected > 0 && browseTagOptions.length > 0) {
      for (const tagOption of browseTagOptions) {
        const tagId = Number(tagOption.id);
        if (!Number.isFinite(tagId)) continue;
        const desc = String(tagOption.description || "")
          .trim()
          .toLowerCase();

        let count = 0;
        for (const design of selectedDesigns) {
          if (
            Array.isArray(design.tags) &&
            design.tags.some(
              /** @param {unknown} t */ (t) =>
                String(t || "")
                  .trim()
                  .toLowerCase() === desc
            )
          ) {
            count++;
          }
        }

        if (count === totalSelected) {
          checkedIds.push(tagId);
        } else if (count > 0 && count < totalSelected) {
          indeterminateIds.push(tagId);
        }
      }
    }

    browseTagModalTargetIds = normalizedIds;
    browseBulkVerifyImage = true;
    browseBulkVerifyStitching = true;
    browseBulkTagAddIds = checkedIds;
    browseBulkTagRemoveIds = [];
    browseBulkTagIndeterminateIds = indeterminateIds;
    browseBulkClearAll = false;
    browseApplyingTags = false;
    browseBulkModalOpen = true;
  }

  function openBulkTagModal() {
    if (browseSelectedIds.size === 0) return;
    singleClickTempSelectedId = null;
    openTagModalForIds(Array.from(browseSelectedIds));
  }

  /**
   * Open the tag chooser for a single design triggered by a plain card click
   * (or keyboard Enter/Space). Checks the card's checkbox while the tag
   * chooser is open so the user can see which design is being tagged, then
   * unchecks it on close if it was not already selected beforehand.
   * @param {number} targetId
   */
  function openSingleDesignTagModal(targetId) {
    if (!Number.isFinite(targetId)) return;
    if (!browseSelectedIds.has(targetId)) {
      browseSelectedIds.add(targetId);
      singleClickTempSelectedId = targetId;
    } else {
      singleClickTempSelectedId = null;
    }
    openTagModalForIds([targetId]);
  }

  /**
   * @param {boolean} [force]
   */
  function closeBulkTagModal(force = false) {
    if (browseApplyingTags && !force) return;
    browseBulkModalOpen = false;
    browseTagModalTargetIds = [];
    if (singleClickTempSelectedId !== null) {
      browseSelectedIds.delete(singleClickTempSelectedId);
      singleClickTempSelectedId = null;
    }
  }

  /**
   * Resolve the effective tri-state for a tag:
   * - "add"           → checked [✓] → tag added to all selected designs.
   * - "remove"        → unchecked [ ] → tag removed from all selected designs.
   * - "indeterminate" → mixed [-] → tag left completely untouched.
   * - "none"          → not present on any selected design
   * @param {number | string} tagId
   * @returns {"add" | "remove" | "indeterminate" | "none"}
   */
  function tagChooserState(tagId) {
    const id = Number(tagId);
    if (browseBulkTagAddIds.includes(id)) return "add";
    if (browseBulkTagRemoveIds.includes(id)) return "remove";
    if (browseBulkTagIndeterminateIds.includes(id)) return "indeterminate";
    return "none";
  }

  /**
   * Cycle a tri-state checkbox: [-] → [✓] → [ ] → [✓].
   * This derives the next state from the *current* state, so untouched
   * mixed tags are never silently dropped.
   * @param {number | string} tagId
   */
  function toggleTagChooserSelection(tagId) {
    const id = Number(tagId);
    if (!Number.isFinite(id)) return;

    const current = tagChooserState(id);

    // Remove the tag from every list first, then move it to its target list.
    browseBulkTagAddIds = browseBulkTagAddIds.filter((value) => value !== id);
    browseBulkTagRemoveIds = browseBulkTagRemoveIds.filter((value) => value !== id);
    browseBulkTagIndeterminateIds = browseBulkTagIndeterminateIds.filter((value) => value !== id);

    // [-] (mixed) or [ ] (remove) or unlisted → [✓] (add).
    if (current === "add") {
      // [✓] → [ ] (remove)
      browseBulkTagRemoveIds = [...browseBulkTagRemoveIds, id];
    } else {
      // anything else → [✓] (add)
      browseBulkTagAddIds = [...browseBulkTagAddIds, id];
    }
  }

  /**
   * Visual glyph for a tag's tri-state on the tag chooser buttons.
   * @param {number | string} tagId
   * @returns {string}
   */
  function tagChooserGlyph(tagId) {
    const state = tagChooserState(tagId);
    if (state === "add") return "✓";
    if (state === "indeterminate") return "−";
    return "";
  }

  /**
   * ARIA representation for a tag's tri-state.
   * @param {number | string} tagId
   * @returns {"true" | "false" | "mixed"}
   */
  function tagChooserAria(tagId) {
    const state = tagChooserState(tagId);
    if (state === "add") return "true";
    if (state === "indeterminate") return "mixed";
    return "false";
  }

  async function applyBulkTags() {
    if (browseTagModalTargetIds.length === 0 || browseApplyingTags || busyActive) return;

    const targetIds = [...browseTagModalTargetIds];
    const clearAll = browseBulkClearAll;
    // When 'Untagged' is active, `clear_all_tags` wipes every original tag and
    // any tags the user ticked afterwards become the replacement set, so we must
    // NOT drop browseBulkTagAddIds just because clearAll is true.
    const addIds = browseBulkTagAddIds;

    const imageTagsVerified = browseBulkVerifyImage;
    const stitchingTagsVerified = browseBulkVerifyStitching;

    browseApplyingTags = true;
    browseLoading = true;
    beginBusy("Applying bulk tags");
    try {
      const result = /** @type {BulkSetTagsResult} */ (
        await bulkSetTagsForDesigns(targetIds, addIds, browseBulkTagRemoveIds, clearAll, {
          imageTagsVerified,
          stitchingTagsVerified,
        })
      );
      if (result?.persisted) {
        addToast(
          `Updated tags for ${result.updated_count ?? result.updated} design(s).`,
          "success"
        );
        browseSessionStore.markOtherTabsDirty();
        closeBulkTagModal(true);
        await loadBrowseItems(true, true);
        notifyCatalogueMutated().catch(() => {});
      } else {
        addToast(result?.error || "Could not bulk update tags.", "error");
        closeBulkTagModal(true);
      }
    } catch (e) {
      addToast(`Bulk tagging failed: ${e}`, "error");
      closeBulkTagModal(true);
    } finally {
      browseApplyingTags = false;
      browseLoading = false;
      endBusy();
    }
  }

  async function applySharedTagChooser() {
    if (browseApplyingTags) return;
    await applyBulkTags();
  }

  function openBulkProjectModal() {
    if (browseSelectedIds.size === 0) return;
    browseBulkProjectSelection = [];
    browseBulkProjectDropdownOpen = true;
    if (browseProjects.length === 0 && !browseProjectsLoaded) {
      loadBrowseProjects();
    }
  }

  function closeBulkProjectModal() {
    browseBulkProjectDropdownOpen = false;
  }

  /** @param {number | string} projectId @param {boolean} checked */
  function toggleBrowseBulkProjectSelection(projectId, checked) {
    const id = Number(projectId);
    if (!Number.isFinite(id)) return;
    if (checked) {
      browseBulkProjectSelection = Array.from(new Set([...browseBulkProjectSelection, id]));
    } else {
      browseBulkProjectSelection = browseBulkProjectSelection.filter((v) => v !== id);
    }
  }

  async function addSelectedToProject() {
    if (browseSelectedIds.size === 0 || browseBulkProjectSelection.length === 0) return;

    browseLoading = true;
    let totalAdded = 0;
    let anyFailed = false;
    beginBusy("Adding designs to projects");
    try {
      for (const projectId of browseBulkProjectSelection) {
        const result = /** @type {BulkAddToProjectResult} */ (
          await bulkAddDesignsToProject(projectId, Array.from(browseSelectedIds))
        );
        if (result?.persisted) {
          totalAdded += result.added_count ?? result.updated ?? 0;
        } else {
          anyFailed = true;
        }
      }
      addToast(
        anyFailed
          ? `Some projects could not be updated. ${totalAdded} design(s) added to project(s).`
          : `${totalAdded} design(s) added to project(s).`,
        anyFailed ? "warning" : "success"
      );
      closeBulkProjectModal();
      await loadBrowseItems(true, true);
      if (totalAdded > 0) {
        browseSessionStore.markOtherTabsDirty();
        notifyCatalogueMutated().catch(() => {});
      }
    } catch (e) {
      addToast(`Bulk project add failed: ${e}`, "error");
    } finally {
      browseLoading = false;
      endBusy();
    }
  }

  async function runBulkVerify() {
    if (browseSelectedIds.size === 0) return;

    browseLoading = true;
    beginBusy("Verifying designs");
    try {
      const result = /** @type {BulkVerifyResult} */ (
        await bulkVerifyDesigns(Array.from(browseSelectedIds))
      );
      if (result?.persisted) {
        addToast(
          `${result.verified_count ?? result.updated} design(s) marked verified.`,
          "success"
        );
        browseSessionStore.markOtherTabsDirty();
        await loadBrowseItems(true, true);
        notifyCatalogueMutated().catch(() => {});
      } else {
        addToast(result?.error || "Could not verify designs.", "error");
      }
    } catch (e) {
      addToast(`Verification failed: ${e}`, "error");
    } finally {
      browseLoading = false;
      endBusy();
    }
  }

  let canBulkArchive = $derived(
    browseFilters.archiveStatus === "active" ||
      browseItems.some((item) => browseSelectedIds.has(item.id) && !item.isArchived)
  );
  let canBulkUnarchive = $derived(
    browseFilters.archiveStatus === "archived" ||
      browseItems.some((item) => browseSelectedIds.has(item.id) && Boolean(item.isArchived))
  );

  /** @param {boolean} archived */
  async function runBulkArchive(archived) {
    if (browseSelectedIds.size === 0) return;

    browseLoading = true;
    beginBusy(archived ? "Archiving designs" : "Unarchiving designs");
    try {
      const result = await bulkSetDesignsArchived(Array.from(browseSelectedIds), archived);
      if (result?.persisted) {
        const count = result.updated_count ?? 0;
        const noun = count === 1 ? "design" : "designs";
        addToast(
          archived ? `${count} ${noun} archived.` : `${count} ${noun} unarchived.`,
          "success"
        );
        browseSelectedIds = new SvelteSet();
        lastSelectedAnchorId = null;
        browseSessionStore.markOtherTabsDirty();
        await loadBrowseItems(true, true);
        notifyCatalogueMutated().catch(() => {});
      } else {
        addToast(
          result?.error ||
            (archived ? "Could not archive designs." : "Could not unarchive designs."),
          "error"
        );
      }
    } catch (e) {
      addToast(`${archived ? "Archive" : "Unarchive"} failed: ${e}`, "error");
    } finally {
      browseLoading = false;
      endBusy();
    }
  }

  function openBrowseDeleteConfirm() {
    if (browseSelectedIds.size === 0) return;
    browseDeleteConfirmOpen = true;
  }

  function closeBrowseDeleteConfirm() {
    browseDeleteConfirmOpen = false;
  }

  /** @param {BulkDeleteResult} result */
  function handleBulkDeleteResult(result) {
    if (result.persisted) {
      browseSessionStore.markOtherTabsDirty();
      notifyCatalogueMutated().catch(() => {});
      let notice = `${result.deleted_count} design(s) deleted from catalogue.`;
      if (result.files_trashed > 0) {
        notice += ` ${result.files_trashed} source file(s) moved to recycle bin.`;
      }
      if (result.errors && result.errors.length > 0) {
        notice += ` (${result.errors.length} file warning(s) — see console for details)`;
        console.warn("Bulk delete file warnings:", result.errors);
      }
      addToast(notice, "success");
    } else {
      addToast(result.errors?.[0] || "Bulk delete failed.", "error");
    }
    browseSelectedIds.clear();
    lastSelectedAnchorId = null;
    browseDeleteConfirmOpen = false;
    loadBrowseItems(true, true);
  }

  function clearBrowseSelection() {
    browseSelectedIds.clear();
    lastSelectedAnchorId = null;
  }

  /** @param {BrowseDesignCard} item @param {HTMLElement | null} summaryNode */
  function handleBrowseCardProjectDetailsToggle(item, summaryNode) {
    const detailsNode = /** @type {Element | null} */ (summaryNode?.parentNode);
    if (detailsNode && detailsNode.hasAttribute("open") && browseProjects.length === 0) {
      loadBrowseProjects();
    }
  }

  /** @param {BrowseDesignCard} item @param {number | string} projectId */
  function isBrowseCardProjectChecked(item, projectId) {
    const designId = Number(item.id);
    const prjId = Number(projectId);
    const pendingVal = browseCardProjectPendingById?.[designId]?.[prjId];
    if (pendingVal !== undefined) {
      return pendingVal;
    }
    if (!Array.isArray(item.projects)) return false;

    if (item.projects.includes(String(projectId))) {
      return true;
    }

    const targetProject = browseProjects.find((p) => Number(p.id) === prjId);
    if (targetProject && targetProject.name) {
      const targetName = String(targetProject.name).trim().toLowerCase();
      return item.projects.some((p) => String(p).trim().toLowerCase() === targetName);
    }
    return false;
  }

  /** @param {number | string} designId @param {number | string} projectId @param {boolean} checked */
  function updateBrowseCardProjectPending(designId, projectId, checked) {
    const targetDesignId = Number(designId);
    const targetProjectId = Number(projectId);
    const existing = browseCardProjectPendingById?.[targetDesignId] || {};
    browseCardProjectPendingById = {
      ...browseCardProjectPendingById,
      [targetDesignId]: {
        ...existing,
        [targetProjectId]: Boolean(checked),
      },
    };
    applyBrowseCardProjectPending(targetDesignId);
  }

  /** @param {number | string} designId */
  async function applyBrowseCardProjectPending(designId) {
    const targetDesignId = Number(designId);
    const pending = browseCardProjectPendingById?.[targetDesignId] || {};
    const projectIds = Object.keys(pending)
      .map(Number)
      .filter((id) => pending[id]);

    for (const prjId of projectIds) {
      await addDesignToProject(targetDesignId, prjId);
    }

    const removedProjectIds = Object.keys(pending)
      .map(Number)
      .filter((id) => !pending[id]);

    for (const prjId of removedProjectIds) {
      await removeDesignFromProject(targetDesignId, prjId);
    }

    browseCardProjectPendingById = {
      ...browseCardProjectPendingById,
      [targetDesignId]: {},
    };
    browseSessionStore.markOtherTabsDirty();
    await loadBrowseItems(true, true);
    notifyCatalogueMutated().catch(() => {});
  }

  function getBrowseCardProjectDropdowns() {
    if (typeof document === "undefined") return [];
    return Array.from(document.querySelectorAll(".browse-card-project-details"));
  }

  function closeBrowseCardProjectDropdowns() {
    for (const dropdown of getBrowseCardProjectDropdowns()) {
      dropdown.removeAttribute("open");
    }
  }

  /** @param {{ id: number | string }} item */
  function openDesignDetail(item) {
    const designId = Number(item.id);
    if (!Number.isFinite(designId) || designId <= 0) return;

    // Lazily populate the full filtered ID list for detail-view Prev/Next
    // navigation only when the user actually opens a design and the result set
    // spans multiple pages.
    if (
      browseLastPayload &&
      browseLastFilterSignature &&
      browseDesignIdsLoadedSignature !== browseLastFilterSignature
    ) {
      const targetSignature = browseLastFilterSignature;
      const targetPayload = browseLastPayload;
      Promise.resolve(getDesignIds(targetPayload))
        .then((fullIds) => {
          if (!Array.isArray(fullIds) || fullIds.length === 0) return;
          const normalizedIds = fullIds.map(Number).filter((id) => Number.isFinite(id));
          if (normalizedIds.length === 0) return;
          browseDesignIdsLoadedSignature = targetSignature;
          browseSessionStore.patchSession({
            designIds: normalizedIds,
            designIdsLoadedSignature: targetSignature,
          });
        })
        .catch(() => {
          // Keep page-scoped IDs as fallback if full ID fetch fails.
        });
    }

    // Capture scroll so it can be restored on return.
    captureBrowseScroll();
    navigateTo(`#/designs/${item.id}`);
  }

  function clearPendingBrowseCardClick() {
    if (browseCardClickTimer) {
      clearTimeout(browseCardClickTimer);
      browseCardClickTimer = null;
    }
  }

  /** @param {MouseEvent} event @param {BrowseDesignCard | { id: number | string }} item */
  function handleBrowseCardClick(event, item) {
    const anyProjectDropdownOpen = getBrowseCardProjectDropdowns().some((dropdown) =>
      dropdown.hasAttribute("open")
    );
    if (anyProjectDropdownOpen) {
      clearPendingBrowseCardClick();
      event.preventDefault();
      event.stopPropagation();
      closeBrowseCardProjectDropdowns();
      return;
    }
    if (event.ctrlKey || event.metaKey || event.shiftKey) {
      clearPendingBrowseCardClick();
      event.preventDefault();
      event.stopPropagation();
      if (!browseSelectionLocked) {
        const targetId = Number(item.id);
        toggleBrowseCardSelection(targetId, !browseSelectedIds.has(targetId), {
          shiftKey: event.shiftKey,
        });
      }
      return;
    }
    if (readOnly) {
      clearPendingBrowseCardClick();
      openDesignDetail(item);
      return;
    }
    // Second click of a double-click: cancel the pending single-click tag modal
    // so `ondblclick` can navigate straight to Design Detail.
    if (event.detail >= 2) {
      clearPendingBrowseCardClick();
      return;
    }
    // Keyboard activation (Enter/Space) fires click with detail === 0 and has
    // no double-click counterpart, so open the tag chooser immediately.
    if (event.detail === 0) {
      clearPendingBrowseCardClick();
      openSingleDesignTagModal(Number(item.id));
      return;
    }
    // Delay mouse single-click briefly to distinguish it from a double-click
    // that opens Design Detail.
    clearPendingBrowseCardClick();
    const targetId = Number(item.id);
    browseCardClickTimer = setTimeout(() => {
      browseCardClickTimer = null;
      openSingleDesignTagModal(targetId);
    }, BROWSE_CARD_CLICK_DELAY_MS);
  }

  /** @param {MouseEvent} event @param {BrowseDesignCard | { id: number | string }} item */
  function handleBrowseCardDoubleClick(event, item) {
    clearPendingBrowseCardClick();
    const anyProjectDropdownOpen = getBrowseCardProjectDropdowns().some((dropdown) =>
      dropdown.hasAttribute("open")
    );
    if (anyProjectDropdownOpen) {
      event.preventDefault();
      event.stopPropagation();
      closeBrowseCardProjectDropdowns();
      return;
    }
    if (event.ctrlKey || event.metaKey || event.shiftKey) {
      return;
    }
    openDesignDetail(item);
  }

  // Reactive effects for routing/loading

  $effect(() => {
    // Apply any accumulated session patches from DesignDetails edits
    const patches = designSessionStore.consumePatches();
    if (Object.keys(patches).length > 0) {
      untrack(() => {
        applyPatchesToBrowse(patches);
      });
    }

    // Refresh browse data affected by tag admin mutations.
    // Deleted tags (or renamed tags used by designs) require a full card
    // reload; otherwise only the tag filter options need updating.
    const tagChanges = tagChangeStore.consumeFlags();
    if (tagChanges.designsNeedRefresh) {
      untrack(() => {
        loadBrowseItems(true, true);
        loadBrowseTags();
      });
    } else if (tagChanges.tagsNeedRefresh) {
      untrack(() => {
        loadBrowseTags();
      });
    }

    // Full reload still needed for import/deletion flows
    if (!browseHasLoaded || browseNeedsRefresh) {
      untrack(() => {
        loadBrowseItems(true, browseNeedsRefresh);
        browseNeedsRefresh = false;
      });
    }
  });

  $effect(() => {
    if (!browseTagsLoaded) {
      untrack(() => {
        loadBrowseTags();
      });
    }
  });

  $effect(() => {
    if (!browseFilterReferenceLoaded) {
      untrack(() => {
        loadBrowseFilterReferenceData();
      });
    }
  });

  $effect(() => {
    if (!browseProjectsLoaded) {
      untrack(() => {
        loadBrowseProjects();
      });
    }
  });

  $effect(() => {
    const ids = browsePageItems.map((item) => item.id);
    untrack(() => {
      loadBrowsePreviews(ids);
    });
  });

  $effect(() => {
    void browseTotal;
    tick().then(() => {
      untrack(() => {
        refreshBrowseGridColumns();
      });
    });
  });

  $effect(() => {
    if (browseCurrentPage > browseTotalPages) {
      browseCurrentPage = browseTotalPages;
    }
    if (browseCurrentPage < 1) {
      browseCurrentPage = 1;
    }
  });

  $effect(() => {
    if (!browseHasLoaded || browseLoading) return;
    const validIds = new Set(browseItems.map((item) => item.id));
    for (const id of browseSelectedIds) {
      if (!validIds.has(id)) {
        browseSelectedIds.delete(id);
      }
    }
    if (lastSelectedAnchorId !== null && !validIds.has(lastSelectedAnchorId)) {
      lastSelectedAnchorId = null;
    }
  });

  let browsePageRows = $derived(
    (() => {
      const columns = Math.max(1, browseGridColumns || 1);
      const rows = [];
      for (let index = 0; index < browsePageItems.length; index += columns) {
        rows.push(browsePageItems.slice(index, index + columns));
      }
      return rows;
    })()
  );

  /** @param {BrowseDesignCard[]} rowItems */
  function isBrowseRowFullySelected(rowItems) {
    return rowItems.length > 0 && rowItems.every((item) => browseSelectedIds.has(item.id));
  }

  /** @param {BrowseDesignCard[]} rowItems */
  function toggleBrowseRowSelection(rowItems) {
    const allSelected = isBrowseRowFullySelected(rowItems);
    if (allSelected) {
      for (const item of rowItems) {
        browseSelectedIds.delete(item.id);
      }
    } else {
      for (const item of rowItems) {
        if (browseSelectedIds.size >= BROWSE_BULK_DELETE_MAX && !browseSelectedIds.has(item.id)) {
          break;
        }
        browseSelectedIds.add(item.id);
      }
    }
  }

  // Keep the browse scroll position in sync with the store so it survives the
  // detail round-trip and menu navigation. A passive window scroll listener
  // writes the latest position on every scroll; restoreBrowseScrollOnce()
  // (called from loadBrowseItems after the cards render) reads it back on
  // return. captureBrowseScroll() in openDesignDetail also captures the exact
  // position at click time as a final safety net.
  let stopCatalogueMutatedEvents = () => {};

  onMount(() => {
    if (typeof window !== "undefined") {
      window.addEventListener("scroll", captureBrowseScroll, { passive: true });
    }
    if (readOnly) {
      const hasTauri =
        typeof window !== "undefined" &&
        Boolean(/** @type {any} */ (window).__TAURI_INTERNALS__?.invoke);
      if (hasTauri) {
        import("@tauri-apps/api/event").then(({ listen }) => {
          listen("app:catalogue-mutated", () => {
            browseSessionStore.invalidateCache();
            loadBrowseItems(true, true);
          }).then((unlisten) => {
            stopCatalogueMutatedEvents = unlisten;
          });
        });
      }
    }
  });

  onDestroy(() => {
    stopCatalogueMutatedEvents();
    if (typeof window !== "undefined") {
      window.removeEventListener("scroll", captureBrowseScroll);
    }
    if (browseQTimer) {
      clearTimeout(browseQTimer);
      browseQTimer = null;
    }
    clearPendingBrowseCardClick();
    browseSearchRequestId++;
  });
</script>

<svelte:window onresize={refreshBrowseGridColumns} onkeydown={handleBrowseTabKeydown} />

<section class="browse-section space-y-4">
  <FirstImportSuccessBanner />
  <h1 class="ui-page-title browse-title text-2xl font-bold text-[var(--text-primary)]">
    Browse Designs
  </h1>
  <BrowseSearchTabs
    tabs={$browseSessionStore.tabs}
    activeTabId={$browseSessionStore.activeTabId}
    maxTabs={MAX_BROWSE_TABS}
    disabled={busyActive || browseApplyingTags}
    onSelectTab={handleSelectSearchTab}
    onCreateTab={handleCreateSearchTab}
    onDuplicateTab={handleDuplicateSearchTab}
    onCloseTab={handleCloseSearchTab}
  />
  <BrowseFilterPanel
    {browseFilters}
    {browseLoading}
    {browseAdditionalFiltersOpen}
    {browseFiltersAreDefault}
    {browseDesignerFilterOptions}
    {browseImageTagOptions}
    {browseStitchingTagOptions}
    {browseSourceFilterOptions}
    {browseHoopFilterOptions}
    onUpdateFilter={updateBrowseFilter}
    onToggleFilter={toggleBrowseFilter}
    onToggleAdditionalFilters={toggleAdditionalFilters}
    onClearFilters={clearBrowseFilters}
    onCancelSearch={cancelSearch}
    onClearSearchInput={clearSearchInput}
    onSearchKeyDown={handleSearchKeyDown}
    onApplyFilters={applyBrowseFilters}
  />

  <SelectionHeader
    {totalFilteredCount}
    {selectedCountOnPage}
    {totalCountOnPage}
    {isAllSelectedOnPage}
    onToggleSelectAllPage={toggleSelectAllBrowseOnPage}
    busyActive={busyActive || browseLoading}
    isSearching={browseLoading}
    pageSize={browsePageSize}
    pageSizeOptions={BROWSE_PAGE_SIZE_OPTIONS}
    onPageSizeChange={handleBrowsePageSizeChange}
    {readOnly}
  />

  {#if browseError}
    <div
      class="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-red-300 bg-red-50 px-4 py-3 text-sm text-red-900"
      role="alert"
      data-testid="browse-error-banner"
    >
      <div>
        <strong class="font-semibold">Could not load designs.</strong>
        <span class="ml-1">{browseError}</span>
      </div>
      <button
        type="button"
        class="rounded border border-red-400 bg-white px-3 py-1 text-xs font-medium text-red-900 hover:bg-red-100"
        data-testid="browse-retry-btn"
        onclick={() => loadBrowseItems(true, true)}
      >
        Retry
      </button>
    </div>
  {/if}

  <!-- Browse Results Grid -->
  <BrowseCardGrid
    {browseItems}
    {browseLoading}
    {browsePageRows}
    {browseGridColumns}
    {browseSelectedIds}
    {browseSelectionLocked}
    browseBulkDeleteMax={BROWSE_BULK_DELETE_MAX}
    {browsePreviewById}
    {browsePreviewsLoading}
    {browseProjects}
    bind:browseGridContainer
    onCancelSearch={cancelSearch}
    {isBrowseRowFullySelected}
    onToggleBrowseRowSelection={toggleBrowseRowSelection}
    onToggleBrowseCardSelection={toggleBrowseCardSelection}
    onHandleBrowseCardClick={handleBrowseCardClick}
    onHandleBrowseCardDoubleClick={handleBrowseCardDoubleClick}
    onHandleBrowseCardProjectDetailsToggle={handleBrowseCardProjectDetailsToggle}
    {isBrowseCardProjectChecked}
    onUpdateBrowseCardProjectPending={updateBrowseCardProjectPending}
    {readOnly}
  />

  <!-- Pagination & Bottom Select All -->
  {#if browseTotalPages > 1 || totalCountOnPage > 0}
    <div
      class="browse-bottom-controls flex flex-wrap items-center gap-4 no-print"
      data-testid="browse-bottom-controls"
    >
      <Pagination
        currentPage={browseCurrentPage}
        totalPages={browseTotalPages}
        onPageChange={(/** @type {number} */ page) => {
          browseCurrentPage = page;
          lastSelectedAnchorId = null;
          loadBrowseItems(true);
        }}
        disabled={browseLoading || busyActive}
        showFirstLast={true}
        windowSize={2}
        ariaLabel="Browse pagination"
      />
      {#if !readOnly && totalCountOnPage > 0}
        <label
          class="flex items-center gap-2 mt-2 min-h-[2rem] cursor-pointer select-none text-sm font-medium text-[var(--text-primary)]"
          data-testid="browse-bottom-select-all"
        >
          <input
            type="checkbox"
            class="ui-checkbox rounded cursor-pointer"
            data-testid="browse-bottom-select-all-checkbox"
            checked={isAllSelectedOnPage}
            onchange={(e) => toggleSelectAllBrowseOnPage(e.currentTarget.checked)}
            disabled={totalCountOnPage === 0 || busyActive || browseLoading}
          />
          Select all on page
        </label>
      {/if}
    </div>
  {/if}
</section>

{#if !readOnly}
  <!-- Bulk Actions Bar (Sticky Bottom) -->
  <BrowseSelectionBar
    {showBrowseBulkBar}
    {browseSelectedCount}
    {browseBulkProjectDropdownOpen}
    {browseProjects}
    {browseBulkProjectSelection}
    bind:browseBulkBarNode
    onOpenBulkTagModal={openBulkTagModal}
    onRunBulkVerify={runBulkVerify}
    onOpenBulkProjectModal={openBulkProjectModal}
    onCloseBulkProjectModal={closeBulkProjectModal}
    onToggleBulkProjectSelection={toggleBrowseBulkProjectSelection}
    onAddSelectedToProject={addSelectedToProject}
    {canBulkArchive}
    {canBulkUnarchive}
    onRunBulkArchive={() => runBulkArchive(true)}
    onRunBulkUnarchive={() => runBulkArchive(false)}
    onOpenBrowseDeleteConfirm={openBrowseDeleteConfirm}
    onClearBrowseSelection={clearBrowseSelection}
  />

  <!-- Browse Bulk Tag Modal -->
  <BrowseBulkTagModal
    open={browseBulkModalOpen}
    applying={browseApplyingTags}
    selectedCount={browseTagModalTargetIds.length}
    groupedTagOptions={browseGroupedTagOptions}
    clearAll={browseBulkClearAll}
    verifyImage={browseBulkVerifyImage}
    verifyStitching={browseBulkVerifyStitching}
    {tagChooserAria}
    {tagChooserGlyph}
    onClearAllChange={(checked) => {
      browseBulkClearAll = checked;
      // Untagged = replace mode: wipe every on-screen tag selection so
      // the design will end up empty. Any tag ticked afterwards becomes
      // the new (replacement) tag set, applied only when 'Apply tags'
      // is pressed. Cancel never touches the database.
      browseBulkTagAddIds = [];
      browseBulkTagRemoveIds = [];
      browseBulkTagIndeterminateIds = [];
    }}
    onVerifyImageChange={(checked) => {
      browseBulkVerifyImage = checked;
    }}
    onVerifyStitchingChange={(checked) => {
      browseBulkVerifyStitching = checked;
    }}
    onToggleTag={toggleTagChooserSelection}
    onClose={() => closeBulkTagModal()}
    onApply={applySharedTagChooser}
  />

  <!-- Shared Delete Modal -->
  <DeleteDesignsModal
    designIds={Array.from(browseSelectedIds)}
    previewItems={browseItems
      .filter((item) => browseSelectedIds.has(item.id))
      .map((item) => ({
        id: item.id,
        filename: item.filename,
        filepath: item.filepath,
        dataUrl: browsePreviewById[item.id] ?? null,
      }))}
    open={browseDeleteConfirmOpen}
    onClose={closeBrowseDeleteConfirm}
    onDeleted={handleBulkDeleteResult}
  />
{/if}
