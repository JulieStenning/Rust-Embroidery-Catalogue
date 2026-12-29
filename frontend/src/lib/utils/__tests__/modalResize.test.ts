// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { describe, expect, it, vi, beforeEach, afterEach } from "vitest";
import { clampModalSize, loadSavedModalSize, saveModalSize, resizableModal } from "../modalResize";

function dispatchPointer(
  target: EventTarget,
  type: string,
  init: { clientX?: number; clientY?: number; button?: number } = {}
) {
  const event = new MouseEvent(type, {
    bubbles: true,
    cancelable: true,
    clientX: init.clientX ?? 0,
    clientY: init.clientY ?? 0,
    button: init.button ?? 0,
  });
  target.dispatchEvent(event);
}

describe("clampModalSize", () => {
  const viewport = { width: 1280, height: 800 };

  it("keeps sizes within bounds untouched", () => {
    expect(clampModalSize({ width: 820, height: 640 }, viewport)).toEqual({
      width: 820,
      height: 640,
    });
  });

  it("enforces minimum dimensions", () => {
    expect(clampModalSize({ width: 120, height: 100 }, viewport)).toEqual({
      width: 360,
      height: 320,
    });
  });

  it("clamps oversized dimensions to viewport limits", () => {
    expect(clampModalSize({ width: 2000, height: 1500 }, viewport)).toEqual({
      width: 1248, // 1280 - 32
      height: 736, // floor(800 * 0.92)
    });
  });

  it("clamps width-only sizes without inventing a height", () => {
    expect(clampModalSize({ width: 900 }, viewport)).toEqual({ width: 900 });
  });
});

describe("saveModalSize and loadSavedModalSize", () => {
  const key = "test_modal_size_key";

  beforeEach(() => {
    window.localStorage.removeItem(key);
  });

  afterEach(() => {
    window.localStorage.removeItem(key);
  });

  it("round-trips valid dimensions and clears on null", () => {
    expect(loadSavedModalSize(key)).toBeNull();

    saveModalSize(key, { width: 900, height: 680 });
    expect(loadSavedModalSize(key)).toEqual({ width: 900, height: 680 });

    saveModalSize(key, null);
    expect(loadSavedModalSize(key)).toBeNull();
  });

  it("ignores corrupt or non-positive values", () => {
    window.localStorage.setItem(key, "{invalid");
    expect(loadSavedModalSize(key)).toBeNull();

    window.localStorage.setItem(key, JSON.stringify({ width: -10, height: 0 }));
    expect(loadSavedModalSize(key)).toBeNull();
  });
});

describe("resizableModal action", () => {
  const storageKey = "test_resizable_modal_size";
  let dialog: HTMLDivElement;
  let rightEdge: HTMLDivElement;
  let cornerHandle: HTMLDivElement;
  let action: { destroy: () => void };

  beforeEach(() => {
    window.localStorage.removeItem(storageKey);
    vi.spyOn(window, "innerWidth", "get").mockReturnValue(1280);
    vi.spyOn(window, "innerHeight", "get").mockReturnValue(800);

    dialog = document.createElement("div");

    rightEdge = document.createElement("div");
    rightEdge.setAttribute("data-modal-resize-handle", "");
    rightEdge.setAttribute("data-modal-resize-edge", "e");
    dialog.appendChild(rightEdge);

    cornerHandle = document.createElement("div");
    cornerHandle.setAttribute("data-modal-resize-handle", "");
    cornerHandle.setAttribute("data-modal-resize-edge", "se");
    dialog.appendChild(cornerHandle);

    document.body.appendChild(dialog);

    vi.spyOn(dialog, "getBoundingClientRect").mockReturnValue({
      left: 320,
      top: 100,
      width: 640,
      height: 500,
      right: 960,
      bottom: 600,
      x: 320,
      y: 100,
      toJSON: () => ({}),
    });

    action = resizableModal(dialog, { storageKey });
  });

  afterEach(() => {
    action.destroy();
    dialog.remove();
    window.localStorage.removeItem(storageKey);
    vi.restoreAllMocks();
  });

  it("widens the dialog 1:1 from the right edge without locking height", () => {
    dispatchPointer(rightEdge, "pointerdown", { clientX: 960, clientY: 300, button: 0 });
    expect(dialog.classList.contains("is-resizing")).toBe(true);

    // Moving right edge +80px expands symmetric centred width by +160px
    dispatchPointer(window, "pointermove", { clientX: 1040, clientY: 340 });
    expect(dialog.style.width).toBe("800px");
    expect(dialog.style.height).toBe("");

    dispatchPointer(window, "pointerup", { clientX: 1040, clientY: 340 });
    expect(dialog.classList.contains("is-resizing")).toBe(false);
    expect(loadSavedModalSize(storageKey)).toEqual({ width: 800 });
  });

  it("resizes both width and height from the corner handle and persists on pointerup", () => {
    dispatchPointer(cornerHandle, "pointerdown", { clientX: 960, clientY: 600, button: 0 });
    dispatchPointer(window, "pointermove", { clientX: 1040, clientY: 650 });
    expect(dialog.style.width).toBe("800px");
    expect(dialog.style.height).toBe("600px");

    dispatchPointer(window, "pointerup", { clientX: 1040, clientY: 650 });
    expect(loadSavedModalSize(storageKey)).toEqual({ width: 800, height: 600 });
  });

  it("restores saved dimensions on mount clamped to viewport", () => {
    action.destroy();
    saveModalSize(storageKey, { width: 1800, height: 900 });

    action = resizableModal(dialog, { storageKey });
    expect(dialog.style.width).toBe("1248px");
    expect(dialog.style.height).toBe("736px");
  });

  it("resets dimensions and clears storage on double-click of any handle", () => {
    dispatchPointer(rightEdge, "pointerdown", { clientX: 960, clientY: 300, button: 0 });
    dispatchPointer(window, "pointermove", { clientX: 1040, clientY: 300 });
    dispatchPointer(window, "pointerup", { clientX: 1040, clientY: 300 });
    expect(loadSavedModalSize(storageKey)).toEqual({ width: 800 });

    rightEdge.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
    expect(dialog.style.width).toBe("");
    expect(dialog.style.height).toBe("");
    expect(loadSavedModalSize(storageKey)).toBeNull();
  });

  it("ignores non-primary mouse buttons", () => {
    dispatchPointer(cornerHandle, "pointerdown", { clientX: 960, clientY: 600, button: 2 });
    expect(dialog.classList.contains("is-resizing")).toBe(false);
  });
});
