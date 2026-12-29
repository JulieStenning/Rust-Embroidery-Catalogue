// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

/**
 * Helpers for detecting whether the current window is an in-process
 * Read-Only secondary window (`?readonly=1`) and validating allowed routes.
 */

const READONLY_ALLOWED_UI_KINDS = new Set([
  "browse",
  "design-detail",
  "design-print",
  "help",
  "about",
  "about-document",
]);

/**
 * Return true if the current window is a Read-Only secondary window — either
 * marked by Tauri's `initialization_script` (`window.__EMBROIDERY_READONLY_WINDOW__`)
 * or opened with `?readonly=1` / `?readonly=true` (used in tests).
 */
export function isReadOnlyWindow(search?: string): boolean {
  if (
    search === undefined &&
    typeof window !== "undefined" &&
    Boolean(
      (window as unknown as { __EMBROIDERY_READONLY_WINDOW__?: boolean })
        .__EMBROIDERY_READONLY_WINDOW__
    )
  ) {
    return true;
  }
  const raw =
    search !== undefined
      ? search
      : typeof window !== "undefined"
        ? window.location.search || ""
        : "";
  if (!raw) return false;
  try {
    const params = new URLSearchParams(raw);
    const value = (params.get("readonly") || "").trim().toLowerCase();
    return value === "1" || value === "true";
  } catch {
    return false;
  }
}

/**
 * Return true if a UI route kind is permitted inside a Read-Only window.
 */
export function isRouteAllowedInReadOnly(uiKind: string): boolean {
  return READONLY_ALLOWED_UI_KINDS.has(uiKind);
}
