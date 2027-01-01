// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { writable } from "svelte/store";
import type {
  BrowseDesignCard,
  BrowseFilterState,
  BrowseTagOption,
  ProjectListItem,
  SearchPayload,
} from "../types/ipc";

// ---------------------------------------------------------------------------
// Browse session state (multi-tab)
// ---------------------------------------------------------------------------
// BrowseView's search/filter/page state is destroyed whenever the route leaves
// "browse" — e.g. when the user opens a design in DesignDetailView. This store
// holds a serialisable snapshot per search tab so the user can compare multiple
// searches and return to the exact active tab, filters, page, and scroll
// position after a detail round-trip.
//
// For backwards compatibility with consumers that read top-level fields (such
// as MainView reading `$browseSessionStore.designIds`), the active tab's fields
// are always mirrored onto the root BrowseSessionState object.
// ---------------------------------------------------------------------------

export const MAX_BROWSE_TABS = 8;

export interface BrowseTabSnapshot {
  id: string;
  filters: BrowseFilterState;
  currentPage: number;
  total: number;
  totalPages: number;
  /** Ordered full filtered design-id list used for Next/Prev in the detail view. */
  designIds: number[];
  /** Filter signature for which `designIds` already holds the full filtered list. */
  designIdsLoadedSignature: string;
  /** Last browse scroll position, restored on return. */
  scrollY: number;
  /** Cached browse page cards so switching tabs or returning from Detail avoids re-querying. */
  items: BrowseDesignCard[];
  /** True once the current page snapshot has been loaded from the backend. */
  hasLoaded: boolean;
  /** Filter signature corresponding to the cached `items`. */
  lastFilterSignature: string;
  /** Last search payload corresponding to the cached `items`. */
  lastPayload: SearchPayload | null;
  /** Selected design IDs preserved across detail-view round-trips and tab switches. */
  selectedIds: number[];
  /** Last single-toggled card ID used as the anchor for Shift-click range selection. */
  lastSelectedAnchorId: number | null;
}

export interface BrowseSessionState {
  // Active tab's mirrored fields (kept at top level for backwards compatibility)
  filters: BrowseFilterState;
  currentPage: number;
  total: number;
  totalPages: number;
  designIds: number[];
  designIdsLoadedSignature: string;
  scrollY: number;
  items: BrowseDesignCard[];
  hasLoaded: boolean;
  lastFilterSignature: string;
  lastPayload: SearchPayload | null;
  selectedIds: number[];
  lastSelectedAnchorId: number | null;

  // Shared caches reused across all search tabs
  previewById: Record<number, string | null>;
  tagOptions: BrowseTagOption[];
  tagsLoaded: boolean;
  projects: ProjectListItem[];
  projectsLoaded: boolean;
  designerFilterOptions: string[];
  sourceFilterOptions: string[];
  hoopFilterOptions: string[];
  filterReferenceLoaded: boolean;

  // Multi-tab metadata
  tabs: BrowseTabSnapshot[];
  activeTabId: string;
}

let nextTabCounter = 1;

function nextTabId(): string {
  const id = `browse-tab-${nextTabCounter}`;
  nextTabCounter += 1;
  return id;
}

export function defaultBrowseFilters(): BrowseFilterState {
  return {
    q: "",
    allWords: "",
    exactPhrase: "",
    anyWords: "",
    noneWords: "",
    filename: "",
    designerFilters: [],
    imageTagFilters: [],
    stitchingTagFilters: [],
    hoop: "",
    minWidth: "",
    maxWidth: "",
    minHeight: "",
    maxHeight: "",
    sourceFilters: [],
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
  };
}

function cloneFilters(f: BrowseFilterState): BrowseFilterState {
  return {
    ...f,
    designerFilters: Array.isArray(f.designerFilters) ? [...f.designerFilters] : [],
    imageTagFilters: Array.isArray(f.imageTagFilters) ? [...f.imageTagFilters] : [],
    stitchingTagFilters: Array.isArray(f.stitchingTagFilters) ? [...f.stitchingTagFilters] : [],
    sourceFilters: Array.isArray(f.sourceFilters) ? [...f.sourceFilters] : [],
  };
}

function createTabSnapshot(
  id: string,
  filters: BrowseFilterState = defaultBrowseFilters()
): BrowseTabSnapshot {
  return {
    id,
    filters: cloneFilters(filters),
    currentPage: 1,
    total: 0,
    totalPages: 1,
    designIds: [],
    designIdsLoadedSignature: "",
    scrollY: 0,
    items: [],
    hasLoaded: false,
    lastFilterSignature: "",
    lastPayload: null,
    selectedIds: [],
    lastSelectedAnchorId: null,
  };
}

/**
 * Derive a concise, human-readable tab label from a tab's active filters.
 */
export function deriveBrowseTabLabel(filters: BrowseFilterState): string {
  const parts: string[] = [];

  const q = String(filters.q || "").trim();
  if (q) {
    parts.push(q);
  } else {
    const exact = String(filters.exactPhrase || "").trim();
    const allW = String(filters.allWords || "").trim();
    const filename = String(filters.filename || "").trim();
    if (exact) parts.push(`"${exact}"`);
    else if (allW) parts.push(allW);
    else if (filename) parts.push(filename);
  }

  const tags = [
    ...(Array.isArray(filters.imageTagFilters) ? filters.imageTagFilters : []),
    ...(Array.isArray(filters.stitchingTagFilters) ? filters.stitchingTagFilters : []),
  ];
  if (tags.length === 1) {
    parts.push(tags[0]);
  } else if (tags.length > 1) {
    parts.push(`${tags[0]} +${tags.length - 1}`);
  }

  if (Array.isArray(filters.designerFilters) && filters.designerFilters.length > 0) {
    parts.push(
      filters.designerFilters.length === 1
        ? filters.designerFilters[0]
        : `${filters.designerFilters.length} designers`
    );
  }

  if (String(filters.hoop || "").trim()) {
    parts.push(String(filters.hoop).trim());
  }

  if (Array.isArray(filters.sourceFilters) && filters.sourceFilters.length > 0) {
    parts.push(
      filters.sourceFilters.length === 1
        ? filters.sourceFilters[0]
        : `${filters.sourceFilters.length} sources`
    );
  }

  if (filters.needsAttention && filters.needsAttention !== "off") {
    parts.push("Needs attention");
  }

  if (filters.unverifiedOnly || filters.verificationStatus === "unverified") {
    parts.push("Unverified");
  } else if (filters.verificationStatus === "verified") {
    parts.push("Verified");
  }

  if (filters.stitched === "yes") {
    parts.push("Stitched");
  } else if (filters.stitched === "no") {
    parts.push("Not stitched");
  }

  if (String(filters.rating || "").trim()) {
    parts.push(`${String(filters.rating).trim()}★`);
  }

  if (parts.length === 0) {
    return "All Designs";
  }

  const label = parts.slice(0, 2).join(" · ");
  return label.length > 28 ? `${label.slice(0, 27)}…` : label;
}

function mirrorActiveTab(
  state: BrowseSessionState,
  tabs: BrowseTabSnapshot[],
  activeTabId: string
): BrowseSessionState {
  const active = tabs.find((t) => t.id === activeTabId) ?? tabs[0];
  return {
    ...state,
    tabs,
    activeTabId: active.id,
    filters: active.filters,
    currentPage: active.currentPage,
    total: active.total,
    totalPages: active.totalPages,
    designIds: active.designIds,
    designIdsLoadedSignature: active.designIdsLoadedSignature,
    scrollY: active.scrollY,
    items: active.items,
    hasLoaded: active.hasLoaded,
    lastFilterSignature: active.lastFilterSignature,
    lastPayload: active.lastPayload,
    selectedIds: active.selectedIds,
    lastSelectedAnchorId: active.lastSelectedAnchorId,
  };
}

function createInitialState(): BrowseSessionState {
  const firstTab = createTabSnapshot(nextTabId());
  return {
    filters: firstTab.filters,
    currentPage: firstTab.currentPage,
    total: firstTab.total,
    totalPages: firstTab.totalPages,
    designIds: firstTab.designIds,
    designIdsLoadedSignature: firstTab.designIdsLoadedSignature,
    scrollY: firstTab.scrollY,
    items: firstTab.items,
    hasLoaded: firstTab.hasLoaded,
    lastFilterSignature: firstTab.lastFilterSignature,
    lastPayload: firstTab.lastPayload,
    selectedIds: firstTab.selectedIds,
    lastSelectedAnchorId: firstTab.lastSelectedAnchorId,
    previewById: {},
    tagOptions: [],
    tagsLoaded: false,
    projects: [],
    projectsLoaded: false,
    designerFilterOptions: [],
    sourceFilterOptions: [],
    hoopFilterOptions: [],
    filterReferenceLoaded: false,
    tabs: [firstTab],
    activeTabId: firstTab.id,
  };
}

function createBrowseSessionStore() {
  const { subscribe, set, update } = writable<BrowseSessionState>(createInitialState());

  return {
    subscribe,

    /**
     * Replace the entire browse snapshot.
     */
    setSession(state: BrowseSessionState) {
      set(state);
    },

    /**
     * Patch the active tab's fields and/or shared caches.
     */
    patchSession(patch: Partial<BrowseSessionState>) {
      update((state) => {
        const nextShared: BrowseSessionState = {
          ...state,
          ...(patch.previewById !== undefined ? { previewById: patch.previewById } : {}),
          ...(patch.tagOptions !== undefined ? { tagOptions: patch.tagOptions } : {}),
          ...(patch.tagsLoaded !== undefined ? { tagsLoaded: patch.tagsLoaded } : {}),
          ...(patch.projects !== undefined ? { projects: patch.projects } : {}),
          ...(patch.projectsLoaded !== undefined ? { projectsLoaded: patch.projectsLoaded } : {}),
          ...(patch.designerFilterOptions !== undefined
            ? { designerFilterOptions: patch.designerFilterOptions }
            : {}),
          ...(patch.sourceFilterOptions !== undefined
            ? { sourceFilterOptions: patch.sourceFilterOptions }
            : {}),
          ...(patch.hoopFilterOptions !== undefined
            ? { hoopFilterOptions: patch.hoopFilterOptions }
            : {}),
          ...(patch.filterReferenceLoaded !== undefined
            ? { filterReferenceLoaded: patch.filterReferenceLoaded }
            : {}),
        };

        const nextTabs = state.tabs.map((tab) => {
          if (tab.id !== state.activeTabId) return tab;
          return {
            ...tab,
            ...(patch.filters !== undefined ? { filters: patch.filters } : {}),
            ...(patch.currentPage !== undefined ? { currentPage: patch.currentPage } : {}),
            ...(patch.total !== undefined ? { total: patch.total } : {}),
            ...(patch.totalPages !== undefined ? { totalPages: patch.totalPages } : {}),
            ...(patch.designIds !== undefined ? { designIds: patch.designIds } : {}),
            ...(patch.designIdsLoadedSignature !== undefined
              ? { designIdsLoadedSignature: patch.designIdsLoadedSignature }
              : {}),
            ...(patch.scrollY !== undefined ? { scrollY: patch.scrollY } : {}),
            ...(patch.items !== undefined ? { items: patch.items } : {}),
            ...(patch.hasLoaded !== undefined ? { hasLoaded: patch.hasLoaded } : {}),
            ...(patch.lastFilterSignature !== undefined
              ? { lastFilterSignature: patch.lastFilterSignature }
              : {}),
            ...(patch.lastPayload !== undefined ? { lastPayload: patch.lastPayload } : {}),
            ...(patch.selectedIds !== undefined ? { selectedIds: patch.selectedIds } : {}),
            ...(patch.lastSelectedAnchorId !== undefined
              ? { lastSelectedAnchorId: patch.lastSelectedAnchorId }
              : {}),
          };
        });

        return mirrorActiveTab(nextShared, nextTabs, state.activeTabId);
      });
    },

    /**
     * Open a new empty search tab and make it active. Returns the new tab id,
     * or `null` if the tab limit (`MAX_BROWSE_TABS`) has been reached.
     */
    createTab(): string | null {
      let createdId: string | null = null;
      update((state) => {
        if (state.tabs.length >= MAX_BROWSE_TABS) {
          return state;
        }
        const tab = createTabSnapshot(nextTabId());
        createdId = tab.id;
        return mirrorActiveTab(state, [...state.tabs, tab], tab.id);
      });
      return createdId;
    },

    /**
     * Duplicate an existing tab (defaulting to the active tab) and make the
     * duplicate active. Checkbox selections are cleared on the duplicate to
     * prevent accidental bulk edits.
     */
    duplicateTab(tabId?: string): string | null {
      let createdId: string | null = null;
      update((state) => {
        if (state.tabs.length >= MAX_BROWSE_TABS) {
          return state;
        }
        const sourceId = tabId ?? state.activeTabId;
        const sourceIndex = state.tabs.findIndex((t) => t.id === sourceId);
        const source = sourceIndex >= 0 ? state.tabs[sourceIndex] : state.tabs[0];
        if (!source) return state;

        const copy: BrowseTabSnapshot = {
          ...source,
          id: nextTabId(),
          filters: cloneFilters(source.filters),
          designIds: [...source.designIds],
          items: [...source.items],
          selectedIds: [],
          lastSelectedAnchorId: null,
        };
        createdId = copy.id;

        const nextTabs = [...state.tabs];
        nextTabs.splice(sourceIndex >= 0 ? sourceIndex + 1 : nextTabs.length, 0, copy);
        return mirrorActiveTab(state, nextTabs, copy.id);
      });
      return createdId;
    },

    /**
     * Switch the active search tab by id.
     */
    switchTab(tabId: string): boolean {
      let switched = false;
      update((state) => {
        if (tabId === state.activeTabId || !state.tabs.some((t) => t.id === tabId)) {
          return state;
        }
        switched = true;
        return mirrorActiveTab(state, state.tabs, tabId);
      });
      return switched;
    },

    /**
     * Close a search tab by id. Does nothing if it is the last remaining tab.
     */
    closeTab(tabId: string): boolean {
      let closed = false;
      update((state) => {
        if (state.tabs.length <= 1) {
          return state;
        }
        const idx = state.tabs.findIndex((t) => t.id === tabId);
        if (idx < 0) {
          return state;
        }
        closed = true;
        const nextTabs = state.tabs.filter((t) => t.id !== tabId);
        const nextActiveId =
          state.activeTabId === tabId ? nextTabs[Math.max(0, idx - 1)].id : state.activeTabId;
        return mirrorActiveTab(state, nextTabs, nextActiveId);
      });
      return closed;
    },

    /**
     * Reset only the active tab's filters, page, and cached items while keeping
     * all other open search tabs intact.
     */
    clearActiveTab() {
      update((state) => {
        const nextTabs = state.tabs.map((tab) =>
          tab.id === state.activeTabId ? createTabSnapshot(tab.id) : tab
        );
        return mirrorActiveTab(state, nextTabs, state.activeTabId);
      });
    },

    /**
     * Remove a single design id across all tabs (used when a design is deleted).
     */
    removeDesignId(designId: number) {
      update((state) => {
        let changed = false;
        const nextTabs = state.tabs.map((tab) => {
          const inDesignIds = tab.designIds.includes(designId);
          const inSelectedIds = tab.selectedIds.includes(designId);
          const isAnchor = tab.lastSelectedAnchorId === designId;
          const inItems = tab.items.some((item) => item.id === designId);
          if (!inDesignIds && !inSelectedIds && !isAnchor && !inItems) return tab;
          changed = true;
          return {
            ...tab,
            designIds: inDesignIds ? tab.designIds.filter((id) => id !== designId) : tab.designIds,
            selectedIds: inSelectedIds
              ? tab.selectedIds.filter((id) => id !== designId)
              : tab.selectedIds,
            lastSelectedAnchorId: isAnchor ? null : tab.lastSelectedAnchorId,
            items: inItems ? tab.items.filter((item) => item.id !== designId) : tab.items,
            hasLoaded: inItems ? false : tab.hasLoaded,
          };
        });
        if (!changed) return state;
        return mirrorActiveTab(state, nextTabs, state.activeTabId);
      });
    },

    /**
     * Mark all tabs other than the currently active tab dirty after a bulk
     * mutation in Browse so switching back re-queries fresh results while
     * preserving their filters, page, and scroll position.
     */
    markOtherTabsDirty(designId?: number) {
      update((state) => {
        let nextPreviews = state.previewById;
        if (designId !== undefined && designId in state.previewById) {
          nextPreviews = { ...state.previewById };
          delete nextPreviews[designId];
        }
        const nextTabs = state.tabs.map((tab) =>
          tab.id === state.activeTabId
            ? tab
            : {
                ...tab,
                hasLoaded: false,
                designIdsLoadedSignature: "",
              }
        );
        return mirrorActiveTab(
          { ...state, previewById: nextPreviews },
          nextTabs,
          state.activeTabId
        );
      });
    },

    /**
     * Mark all tabs dirty after a design mutation (e.g. verifying tags,
     * changing rating/metadata, or regenerating a preview in Design Detail).
     */
    markDesignsDirty(designId?: number) {
      update((state) => {
        let nextPreviews = state.previewById;
        if (designId !== undefined && designId in state.previewById) {
          nextPreviews = { ...state.previewById };
          delete nextPreviews[designId];
        }
        const nextTabs = state.tabs.map((tab) => ({
          ...tab,
          hasLoaded: false,
          designIdsLoadedSignature: "",
        }));
        return mirrorActiveTab(
          { ...state, previewById: nextPreviews },
          nextTabs,
          state.activeTabId
        );
      });
    },

    /**
     * Mark cached browse pages across all tabs (and optionally reference-data
     * dropdowns) dirty while preserving each tab's active filters and page.
     */
    invalidateCache(options?: { includeReferenceData?: boolean }) {
      const includeReferenceData = Boolean(options?.includeReferenceData);
      update((state) => {
        const nextTabs = state.tabs.map((tab) => ({
          ...tab,
          items: [],
          hasLoaded: false,
          lastFilterSignature: "",
          lastPayload: null,
          designIdsLoadedSignature: "",
        }));
        const nextShared: BrowseSessionState = {
          ...state,
          previewById: {},
          ...(includeReferenceData
            ? {
                tagOptions: [],
                tagsLoaded: false,
                projects: [],
                projectsLoaded: false,
                designerFilterOptions: [],
                sourceFilterOptions: [],
                hoopFilterOptions: [],
                filterReferenceLoaded: false,
              }
            : {}),
        };
        return mirrorActiveTab(nextShared, nextTabs, state.activeTabId);
      });
    },

    /**
     * Mark cached reference-data dropdown options dirty without discarding
     * cached browse cards.
     */
    invalidateReferenceData() {
      update((state) => ({
        ...state,
        tagOptions: [],
        tagsLoaded: false,
        projects: [],
        projectsLoaded: false,
        designerFilterOptions: [],
        sourceFilterOptions: [],
        hoopFilterOptions: [],
        filterReferenceLoaded: false,
      }));
    },

    /** Discard all tabs and reset to a single clean tab (e.g. on DB restore). */
    clear() {
      set(createInitialState());
    },

    /**
     * Pre-apply the "Needs attention" filter on the active tab so navigating to
     * Browse opens directly on designs needing attention.
     */
    focusNeedsAttention(
      mode: "all" | "cannot_draw" | "exceeds_hoop" | "master_only" = "cannot_draw"
    ) {
      update((state) => {
        const nextTabs = state.tabs.map((tab) =>
          tab.id === state.activeTabId
            ? createTabSnapshot(tab.id, { ...defaultBrowseFilters(), needsAttention: mode })
            : tab
        );
        return mirrorActiveTab(state, nextTabs, state.activeTabId);
      });
    },
  };
}

/** Singleton session store for preserving browse context across view switches and tabs. */
export const browseSessionStore = createBrowseSessionStore();
