// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

export interface ModalSize {
  width?: number;
  height?: number;
}

export interface ViewportSize {
  width: number;
  height: number;
}

export interface ModalResizeLimits {
  minWidth?: number;
  minHeight?: number;
  horizontalMargin?: number;
  maxHeightRatio?: number;
}

export interface ResizableModalOptions extends ModalResizeLimits {
  /** CSS selector inside the dialog node matching all resize handles. */
  handleSelector?: string;
  /** Optional localStorage key used to persist and restore the modal size. */
  storageKey?: string;
}

export type ResizeEdge = "e" | "w" | "s" | "se";

export const TAG_CHOOSER_SIZE_STORAGE_KEY = "embroidery_catalogue_tag_chooser_size";

const DEFAULT_MIN_WIDTH = 360;
const DEFAULT_MIN_HEIGHT = 320;
const DEFAULT_HORIZONTAL_MARGIN = 32;
const DEFAULT_MAX_HEIGHT_RATIO = 0.92;

/**
 * Clamp a modal's width and/or height to stay within safe bounds for the current viewport.
 */
export function clampModalSize(
  rawSize: ModalSize,
  viewport: ViewportSize,
  limits: ModalResizeLimits = {}
): ModalSize {
  const minW = limits.minWidth ?? DEFAULT_MIN_WIDTH;
  const minH = limits.minHeight ?? DEFAULT_MIN_HEIGHT;
  const margin = limits.horizontalMargin ?? DEFAULT_HORIZONTAL_MARGIN;
  const heightRatio = limits.maxHeightRatio ?? DEFAULT_MAX_HEIGHT_RATIO;

  const maxW = Math.max(minW, Math.floor(viewport.width - margin));
  const maxH = Math.max(minH, Math.floor(viewport.height * heightRatio));

  const result: ModalSize = {};
  if (typeof rawSize.width === "number" && Number.isFinite(rawSize.width)) {
    result.width = Math.round(Math.min(Math.max(rawSize.width, minW), maxW));
  }
  if (typeof rawSize.height === "number" && Number.isFinite(rawSize.height)) {
    result.height = Math.round(Math.min(Math.max(rawSize.height, minH), maxH));
  }
  return result;
}

/**
 * Load a previously saved modal size from localStorage.
 */
export function loadSavedModalSize(storageKey: string): ModalSize | null {
  if (typeof window === "undefined" || !window.localStorage) {
    return null;
  }
  try {
    const raw = window.localStorage.getItem(storageKey);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Partial<ModalSize>;
    const size: ModalSize = {};
    if (typeof parsed?.width === "number" && Number.isFinite(parsed.width) && parsed.width > 0) {
      size.width = parsed.width;
    }
    if (typeof parsed?.height === "number" && Number.isFinite(parsed.height) && parsed.height > 0) {
      size.height = parsed.height;
    }
    if (size.width !== undefined || size.height !== undefined) {
      return size;
    }
  } catch {
    // Ignore storage read or JSON parse errors
  }
  return null;
}

/**
 * Persist or clear a modal size in localStorage.
 */
export function saveModalSize(storageKey: string, size: ModalSize | null): void {
  if (typeof window === "undefined" || !window.localStorage) {
    return;
  }
  try {
    if (size === null || (size.width === undefined && size.height === undefined)) {
      window.localStorage.removeItem(storageKey);
    } else {
      window.localStorage.setItem(storageKey, JSON.stringify(size));
    }
  } catch {
    // Ignore storage write errors (e.g. quota or restricted context)
  }
}

function parseEdge(element: HTMLElement): ResizeEdge {
  const value = element.getAttribute("data-modal-resize-edge");
  if (value === "e" || value === "w" || value === "s" || value === "se") {
    return value;
  }
  return "se";
}

/**
 * Svelte action that makes a modal dialog resizable via edge and corner handles
 * (matching `[data-modal-resize-handle]`), clamped to the viewport, with
 * optional localStorage persistence. Double-clicking any handle resets to default size.
 */
export function resizableModal(node: HTMLElement, options: ResizableModalOptions = {}) {
  const selector = options.handleSelector ?? "[data-modal-resize-handle]";
  const storageKey = options.storageKey;
  const limits: ModalResizeLimits = {
    minWidth: options.minWidth,
    minHeight: options.minHeight,
    horizontalMargin: options.horizontalMargin,
    maxHeightRatio: options.maxHeightRatio,
  };

  let currentSize: ModalSize = {};
  let resizing = false;
  let activeEdge: ResizeEdge = "se";
  let activeHandle: HTMLElement | null = null;
  let activePointerId: number | null = null;
  let startPointerX = 0;
  let startPointerY = 0;
  let startWidth = 0;
  let startHeight = 0;
  let previousUserSelect = "";

  function currentViewport(): ViewportSize {
    return {
      width: typeof window !== "undefined" ? window.innerWidth : 1280,
      height: typeof window !== "undefined" ? window.innerHeight : 800,
    };
  }

  function applySize(size: ModalSize | null) {
    if (!size || (size.width === undefined && size.height === undefined)) {
      currentSize = {};
      node.style.width = "";
      node.style.height = "";
      return;
    }
    const clamped = clampModalSize(size, currentViewport(), limits);
    currentSize = clamped;
    node.style.width = clamped.width !== undefined ? `${clamped.width}px` : "";
    node.style.height = clamped.height !== undefined ? `${clamped.height}px` : "";
  }

  function resetSize() {
    applySize(null);
    if (storageKey) {
      saveModalSize(storageKey, null);
    }
  }

  function stopResize(persist: boolean) {
    if (!resizing) return;
    resizing = false;
    if (activeHandle && activePointerId !== null) {
      try {
        activeHandle.releasePointerCapture(activePointerId);
      } catch {
        // Ignore if pointer capture was not active (e.g. synthetic events in tests)
      }
    }
    activeHandle = null;
    activePointerId = null;
    node.classList.remove("is-resizing");
    if (typeof document !== "undefined") {
      document.body.style.userSelect = previousUserSelect;
    }
    window.removeEventListener("pointermove", onPointerMove);
    window.removeEventListener("pointerup", onPointerUp);
    window.removeEventListener("pointercancel", onPointerCancel);
    if (
      persist &&
      storageKey &&
      (currentSize.width !== undefined || currentSize.height !== undefined)
    ) {
      saveModalSize(storageKey, currentSize);
    }
  }

  function onPointerMove(event: PointerEvent) {
    if (!resizing) return;
    const dx = event.clientX - startPointerX;
    const dy = event.clientY - startPointerY;
    const nextSize: ModalSize = { ...currentSize };

    // The dialog is flex-centred inside its overlay, so doubling the delta keeps
    // the dragged edge aligned 1:1 with the pointer.
    if (activeEdge === "e" || activeEdge === "se") {
      nextSize.width = startWidth + dx * 2;
    } else if (activeEdge === "w") {
      nextSize.width = startWidth - dx * 2;
    }

    if (activeEdge === "s" || activeEdge === "se") {
      nextSize.height = startHeight + dy * 2;
    }

    applySize(nextSize);
  }

  function onPointerUp() {
    stopResize(true);
  }

  function onPointerCancel() {
    stopResize(false);
  }

  function onPointerDown(event: PointerEvent) {
    if (event.button !== 0) return;
    const handle = event.currentTarget instanceof HTMLElement ? event.currentTarget : null;
    if (!handle) return;

    event.preventDefault();
    event.stopPropagation();

    const rect = node.getBoundingClientRect();
    startWidth = rect.width;
    startHeight = rect.height;
    startPointerX = event.clientX;
    startPointerY = event.clientY;
    activeEdge = parseEdge(handle);
    activeHandle = handle;
    activePointerId = typeof event.pointerId === "number" ? event.pointerId : null;
    resizing = true;

    if (activePointerId !== null) {
      try {
        handle.setPointerCapture(activePointerId);
      } catch {
        // Ignore in environments without pointer capture support
      }
    }

    node.classList.add("is-resizing");
    if (typeof document !== "undefined") {
      previousUserSelect = document.body.style.userSelect;
      document.body.style.userSelect = "none";
    }

    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerUp);
    window.addEventListener("pointercancel", onPointerCancel);
  }

  function onDoubleClick(event: MouseEvent) {
    event.preventDefault();
    event.stopPropagation();
    resetSize();
  }

  function onWindowResize() {
    if (currentSize.width !== undefined || currentSize.height !== undefined) {
      applySize(currentSize);
    }
  }

  // Restore saved dimensions on mount if present
  if (storageKey) {
    const saved = loadSavedModalSize(storageKey);
    if (saved) {
      applySize(saved);
    }
  }

  const handles = Array.from(node.querySelectorAll<HTMLElement>(selector));
  for (const handle of handles) {
    handle.addEventListener("pointerdown", onPointerDown);
    handle.addEventListener("dblclick", onDoubleClick);
  }
  window.addEventListener("resize", onWindowResize);

  return {
    destroy() {
      stopResize(false);
      for (const handle of handles) {
        handle.removeEventListener("pointerdown", onPointerDown);
        handle.removeEventListener("dblclick", onDoubleClick);
      }
      window.removeEventListener("resize", onWindowResize);
    },
  };
}
