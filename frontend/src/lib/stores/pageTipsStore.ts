// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

/**
 * Contextual Page Tips Store.
 *
 * Manages per-tip dismissal, per-page dismissal/restore, and global hide-all
 * state persisted in `localStorage`.
 */

import { writable } from "svelte/store";
import { getTipsForPage, PAGE_TIPS_REGISTRY, type PageTipItem } from "../data/pageTips";

export const PAGE_TIPS_STORAGE_KEY = "embroidery_catalogue_page_tips_v1";

interface PersistedPageTipsState {
  hideAll: boolean;
  dismissedTipIds: string[];
  dismissedPages: string[];
}

export interface PageTipsState extends PersistedPageTipsState {
  /**
   * Ephemeral (in-memory) overrides when a user explicitly re-opens a single
   * page's tips while `hideAll` is enabled.
   */
  temporarilyShownPages: string[];
}

function createDefaultState(): PageTipsState {
  return {
    hideAll: false,
    dismissedTipIds: [],
    dismissedPages: [],
    temporarilyShownPages: [],
  };
}

function sanitizeStringArray(value: unknown): string[] {
  if (!Array.isArray(value)) return [];
  const seen = new Set<string>();
  const out: string[] = [];
  for (const item of value) {
    if (typeof item === "string" && item.trim().length > 0 && !seen.has(item)) {
      seen.add(item);
      out.push(item);
    }
  }
  return out;
}

export function loadPageTipsState(): PageTipsState {
  if (typeof window === "undefined" || !window.localStorage) {
    return createDefaultState();
  }
  try {
    const raw = window.localStorage.getItem(PAGE_TIPS_STORAGE_KEY);
    if (!raw) return createDefaultState();
    const parsed = JSON.parse(raw) as Partial<PersistedPageTipsState> | null;
    if (!parsed || typeof parsed !== "object") {
      return createDefaultState();
    }
    return {
      hideAll: Boolean(parsed.hideAll),
      dismissedTipIds: sanitizeStringArray(parsed.dismissedTipIds),
      dismissedPages: sanitizeStringArray(parsed.dismissedPages),
      temporarilyShownPages: [],
    };
  } catch {
    return createDefaultState();
  }
}

function persistState(state: PageTipsState): void {
  if (typeof window === "undefined" || !window.localStorage) return;
  try {
    const payload: PersistedPageTipsState = {
      hideAll: state.hideAll,
      dismissedTipIds: state.dismissedTipIds,
      dismissedPages: state.dismissedPages,
    };
    window.localStorage.setItem(PAGE_TIPS_STORAGE_KEY, JSON.stringify(payload));
  } catch (err) {
    console.warn("Could not save page tips preferences:", err);
  }
}

export const pageTipsStore = writable<PageTipsState>(loadPageTipsState());

function updateAndPersist(updater: (state: PageTipsState) => PageTipsState): void {
  pageTipsStore.update((current) => {
    const next = updater(current);
    persistState(next);
    return next;
  });
}

/** Reload store state from localStorage (useful for tests). */
export function reloadPageTipsState(): void {
  pageTipsStore.set(loadPageTipsState());
}

/** Dismiss a single tip by its unique ID. */
export function dismissTip(tipId: string): void {
  if (!tipId) return;
  updateAndPersist((state) => {
    if (state.dismissedTipIds.includes(tipId)) return state;
    return {
      ...state,
      dismissedTipIds: [...state.dismissedTipIds, tipId],
    };
  });
}

/** Hide all tips for a specific page. */
export function dismissPageTips(pageKey: string): void {
  if (!pageKey) return;
  updateAndPersist((state) => ({
    ...state,
    dismissedPages: state.dismissedPages.includes(pageKey)
      ? state.dismissedPages
      : [...state.dismissedPages, pageKey],
    temporarilyShownPages: state.temporarilyShownPages.filter((p) => p !== pageKey),
  }));
}

/**
 * Restore and display all tips for a specific page.
 * Clears page-level and individual tip dismissals for that page. If global
 * `hideAll` is active, temporarily shows only this page without changing the
 * global setting for other pages.
 */
export function showPageTips(pageKey: string): void {
  if (!pageKey) return;
  const pageTipIds = new Set((PAGE_TIPS_REGISTRY[pageKey]?.tips ?? []).map((tip) => tip.id));
  updateAndPersist((state) => ({
    ...state,
    dismissedPages: state.dismissedPages.filter((p) => p !== pageKey),
    dismissedTipIds: state.dismissedTipIds.filter((id) => !pageTipIds.has(id)),
    temporarilyShownPages:
      state.hideAll && !state.temporarilyShownPages.includes(pageKey)
        ? [...state.temporarilyShownPages, pageKey]
        : state.temporarilyShownPages,
  }));
}

/** Toggle global hide-all for the whole application. */
export function setHideAllTips(hideAll: boolean): void {
  updateAndPersist((state) => ({
    ...state,
    hideAll,
    temporarilyShownPages: [],
  }));
}

/** Reset all tip preferences: re-enable globally and restore every tip and page. */
export function resetAllPageTips(): void {
  updateAndPersist(() => createDefaultState());
}

/** Compute the currently visible tips for a page given store state and window mode. */
export function getVisibleTipsForPage(
  state: PageTipsState,
  pageKey: string,
  readOnly = false
): PageTipItem[] {
  const allTips = getTipsForPage(pageKey, readOnly);
  if (allTips.length === 0) return [];
  if (state.hideAll && !state.temporarilyShownPages.includes(pageKey)) {
    return [];
  }
  if (state.dismissedPages.includes(pageKey)) {
    return [];
  }
  return allTips.filter((tip) => !state.dismissedTipIds.includes(tip.id));
}

/** Return true if a page has tips that are currently hidden (partially or completely). */
export function hasHiddenTipsForPage(
  state: PageTipsState,
  pageKey: string,
  readOnly = false
): boolean {
  const allTips = getTipsForPage(pageKey, readOnly);
  if (allTips.length === 0) return false;
  const visible = getVisibleTipsForPage(state, pageKey, readOnly);
  return visible.length < allTips.length;
}

export interface HiddenTipsSummary {
  hideAll: boolean;
  hiddenTipCount: number;
  hiddenPageCount: number;
  hasAnyHidden: boolean;
}

/** Summarise hidden tip state for the Settings view. */
export function getHiddenTipsSummary(state: PageTipsState): HiddenTipsSummary {
  const hiddenTipCount = state.dismissedTipIds.length;
  const hiddenPageCount = state.dismissedPages.length;
  return {
    hideAll: state.hideAll,
    hiddenTipCount,
    hiddenPageCount,
    hasAnyHidden: state.hideAll || hiddenTipCount > 0 || hiddenPageCount > 0,
  };
}
