// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { describe, it, expect, beforeEach } from "vitest";
import { get } from "svelte/store";
import {
  PAGE_TIPS_STORAGE_KEY,
  pageTipsStore,
  dismissTip,
  dismissPageTips,
  showPageTips,
  setHideAllTips,
  resetAllPageTips,
  reloadPageTipsState,
  getVisibleTipsForPage,
  hasHiddenTipsForPage,
  getHiddenTipsSummary,
} from "../pageTipsStore";

describe("pageTipsStore", () => {
  beforeEach(() => {
    window.localStorage.clear();
    resetAllPageTips();
  });

  it("shows all Browse tips in Main Window and Read-Only tips in Read-Only Window by default", () => {
    const state = get(pageTipsStore);
    const mainTips = getVisibleTipsForPage(state, "browse", false);
    const readOnlyTips = getVisibleTipsForPage(state, "browse", true);

    expect(mainTips.map((t) => t.id)).toEqual([
      "browse.bulk_actions.v2",
      "browse.search_and_verification.v2",
      "browse.additional_filters.v1",
      "browse.sort_and_page_size.v1",
      "browse.single_click_tag.v1",
      "browse.multi_select.v1",
      "browse.search_tabs.v1",
      "browse.readonly_window.v1",
    ]);
    expect(readOnlyTips.map((t) => t.id)).toEqual([
      "browse.search_and_verification.v2",
      "browse.additional_filters.v1",
      "browse.sort_and_page_size.v1",
      "browse.readonly_click.v1",
      "browse.search_tabs.v1",
    ]);
    expect(hasHiddenTipsForPage(state, "browse", false)).toBe(false);
  });

  it("dismisses an individual tip and persists across reload", () => {
    dismissTip("browse.single_click_tag.v1");

    let state = get(pageTipsStore);
    expect(getVisibleTipsForPage(state, "browse", false).map((t) => t.id)).toEqual([
      "browse.bulk_actions.v2",
      "browse.search_and_verification.v2",
      "browse.additional_filters.v1",
      "browse.sort_and_page_size.v1",
      "browse.multi_select.v1",
      "browse.search_tabs.v1",
      "browse.readonly_window.v1",
    ]);
    expect(hasHiddenTipsForPage(state, "browse", false)).toBe(true);

    // Reload from localStorage
    reloadPageTipsState();
    state = get(pageTipsStore);
    expect(state.dismissedTipIds).toContain("browse.single_click_tag.v1");
    expect(getVisibleTipsForPage(state, "browse", false)).toHaveLength(7);
  });

  it("dismisses and restores all tips for a single page", () => {
    dismissTip("browse.single_click_tag.v1");
    dismissPageTips("browse");

    let state = get(pageTipsStore);
    expect(getVisibleTipsForPage(state, "browse", false)).toEqual([]);
    expect(state.dismissedPages).toContain("browse");

    // Restoring the page brings back both page-level and individually dismissed tips for that page
    showPageTips("browse");
    state = get(pageTipsStore);
    expect(getVisibleTipsForPage(state, "browse", false)).toHaveLength(8);
    expect(state.dismissedPages).not.toContain("browse");
    expect(state.dismissedTipIds).not.toContain("browse.single_click_tag.v1");
  });

  it("keeps page-level dismissal isolated to that page without affecting other pages", () => {
    dismissPageTips("browse");

    const state = get(pageTipsStore);
    expect(getVisibleTipsForPage(state, "browse", false)).toEqual([]);
    expect(getVisibleTipsForPage(state, "import", false).length).toBeGreaterThan(0);
    expect(getVisibleTipsForPage(state, "admin-settings", false).length).toBeGreaterThan(0);
  });

  it("supports global hide-all and per-page temporary re-open without changing global setting", () => {
    setHideAllTips(true);

    let state = get(pageTipsStore);
    expect(state.hideAll).toBe(true);
    expect(getVisibleTipsForPage(state, "browse", false)).toEqual([]);

    // Re-opening Browse while global hideAll is active shows Browse without turning global hideAll off
    showPageTips("browse");
    state = get(pageTipsStore);
    expect(state.hideAll).toBe(true);
    expect(getVisibleTipsForPage(state, "browse", false)).toHaveLength(8);

    // Reloading respects persisted global hideAll
    reloadPageTipsState();
    state = get(pageTipsStore);
    expect(state.hideAll).toBe(true);
    expect(getVisibleTipsForPage(state, "browse", false)).toEqual([]);
  });

  it("resets all preferences and reports summary accurately", () => {
    dismissTip("browse.single_click_tag.v1");
    setHideAllTips(true);

    let summary = getHiddenTipsSummary(get(pageTipsStore));
    expect(summary.hideAll).toBe(true);
    expect(summary.hiddenTipCount).toBe(1);
    expect(summary.hasAnyHidden).toBe(true);

    resetAllPageTips();
    summary = getHiddenTipsSummary(get(pageTipsStore));
    expect(summary.hideAll).toBe(false);
    expect(summary.hiddenTipCount).toBe(0);
    expect(summary.hiddenPageCount).toBe(0);
    expect(summary.hasAnyHidden).toBe(false);
  });

  it("handles malformed localStorage gracefully", () => {
    window.localStorage.setItem(PAGE_TIPS_STORAGE_KEY, "{not-valid-json");
    reloadPageTipsState();
    const state = get(pageTipsStore);
    expect(state.hideAll).toBe(false);
    expect(state.dismissedTipIds).toEqual([]);
    expect(state.dismissedPages).toEqual([]);
  });
});
