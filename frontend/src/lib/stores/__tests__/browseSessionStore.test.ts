// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { describe, expect, it, beforeEach } from "vitest";
import { get } from "svelte/store";
import {
  browseSessionStore,
  defaultBrowseFilters,
  deriveBrowseTabLabel,
  MAX_BROWSE_TABS,
} from "../browseSessionStore";

describe("deriveBrowseTabLabel", () => {
  it("returns 'All Designs' for default filters", () => {
    expect(deriveBrowseTabLabel(defaultBrowseFilters())).toBe("All Designs");
  });

  it("uses search query and verification/tag filters concisely", () => {
    expect(
      deriveBrowseTabLabel({
        ...defaultBrowseFilters(),
        q: "birds",
        unverifiedOnly: true,
      })
    ).toBe("birds · Unverified");

    expect(
      deriveBrowseTabLabel({
        ...defaultBrowseFilters(),
        imageTagFilters: ["Flowers", "Trees"],
        hoop: "5x7",
      })
    ).toBe("Flowers +1 · 5x7");
  });

  it("truncates very long labels cleanly", () => {
    const label = deriveBrowseTabLabel({
      ...defaultBrowseFilters(),
      q: "extraordinarily long embroidery search phrase",
    });
    expect(label.length).toBeLessThanOrEqual(28);
    expect(label.endsWith("…")).toBe(true);
  });
});

describe("browseSessionStore multi-tab operations", () => {
  beforeEach(() => {
    browseSessionStore.clear();
  });

  it("starts with a single tab mirrored to the root state", () => {
    const state = get(browseSessionStore);
    expect(state.tabs).toHaveLength(1);
    expect(state.activeTabId).toBe(state.tabs[0].id);
    expect(state.filters.q).toBe("");
  });

  it("creates, switches, and isolates per-tab filters and selections", () => {
    const firstId = get(browseSessionStore).activeTabId;
    browseSessionStore.patchSession({
      filters: { ...defaultBrowseFilters(), q: "birds" },
      currentPage: 2,
      selectedIds: [10, 20],
      hasLoaded: true,
    });

    const secondId = browseSessionStore.createTab();
    expect(secondId).not.toBeNull();
    let state = get(browseSessionStore);
    expect(state.tabs).toHaveLength(2);
    expect(state.activeTabId).toBe(secondId);
    expect(state.filters.q).toBe("");
    expect(state.selectedIds).toEqual([]);

    browseSessionStore.patchSession({
      filters: { ...defaultBrowseFilters(), q: "flowers" },
      selectedIds: [30],
      hasLoaded: true,
    });

    expect(browseSessionStore.switchTab(firstId)).toBe(true);
    state = get(browseSessionStore);
    expect(state.activeTabId).toBe(firstId);
    expect(state.filters.q).toBe("birds");
    expect(state.currentPage).toBe(2);
    expect(state.selectedIds).toEqual([10, 20]);
  });

  it("duplicates a tab with filters intact but cleared selections", () => {
    browseSessionStore.patchSession({
      filters: { ...defaultBrowseFilters(), q: "cake", unverifiedOnly: true },
      selectedIds: [1, 2],
      hasLoaded: true,
    });

    const dupId = browseSessionStore.duplicateTab();
    expect(dupId).not.toBeNull();
    const state = get(browseSessionStore);
    expect(state.tabs).toHaveLength(2);
    expect(state.activeTabId).toBe(dupId);
    expect(state.filters.q).toBe("cake");
    expect(state.filters.unverifiedOnly).toBe(true);
    expect(state.selectedIds).toEqual([]);
  });

  it("enforces MAX_BROWSE_TABS cap", () => {
    for (let i = 1; i < MAX_BROWSE_TABS; i++) {
      expect(browseSessionStore.createTab()).not.toBeNull();
    }
    expect(get(browseSessionStore).tabs).toHaveLength(MAX_BROWSE_TABS);
    expect(browseSessionStore.createTab()).toBeNull();
    expect(browseSessionStore.duplicateTab()).toBeNull();
  });

  it("closes tabs and refuses to close the last remaining tab", () => {
    const firstId = get(browseSessionStore).activeTabId;
    expect(browseSessionStore.closeTab(firstId)).toBe(false);

    const secondId = browseSessionStore.createTab()!;
    expect(browseSessionStore.closeTab(secondId)).toBe(true);
    const state = get(browseSessionStore);
    expect(state.tabs).toHaveLength(1);
    expect(state.activeTabId).toBe(firstId);
  });

  it("clearActiveTab only resets the active tab", () => {
    const firstId = get(browseSessionStore).activeTabId;
    browseSessionStore.patchSession({
      filters: { ...defaultBrowseFilters(), q: "keep-me" },
    });

    browseSessionStore.createTab();
    browseSessionStore.patchSession({
      filters: { ...defaultBrowseFilters(), q: "clear-me" },
    });

    browseSessionStore.clearActiveTab();
    expect(get(browseSessionStore).filters.q).toBe("");

    browseSessionStore.switchTab(firstId);
    expect(get(browseSessionStore).filters.q).toBe("keep-me");
  });

  it("markOtherTabsDirty marks inactive tabs stale without affecting the active tab", () => {
    const firstId = get(browseSessionStore).activeTabId;
    browseSessionStore.patchSession({ hasLoaded: true });

    const secondId = browseSessionStore.createTab()!;
    browseSessionStore.patchSession({ hasLoaded: true });

    browseSessionStore.markOtherTabsDirty();
    const state = get(browseSessionStore);
    expect(state.tabs.find((t) => t.id === secondId)?.hasLoaded).toBe(true);
    expect(state.tabs.find((t) => t.id === firstId)?.hasLoaded).toBe(false);
  });

  it("removeDesignId removes the id from all tabs", () => {
    const firstId = get(browseSessionStore).activeTabId;
    browseSessionStore.patchSession({
      designIds: [1, 2, 3],
      selectedIds: [2],
      lastSelectedAnchorId: 2,
    });

    const secondId = browseSessionStore.createTab()!;
    browseSessionStore.patchSession({
      designIds: [2, 4],
      selectedIds: [2],
    });

    browseSessionStore.removeDesignId(2);
    const state = get(browseSessionStore);
    expect(state.tabs.find((t) => t.id === firstId)?.designIds).toEqual([1, 3]);
    expect(state.tabs.find((t) => t.id === firstId)?.selectedIds).toEqual([]);
    expect(state.tabs.find((t) => t.id === firstId)?.lastSelectedAnchorId).toBeNull();
    expect(state.tabs.find((t) => t.id === secondId)?.designIds).toEqual([4]);
  });
});
