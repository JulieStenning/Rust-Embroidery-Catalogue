// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import "@testing-library/jest-dom/vitest";
import { describe, it, expect, beforeEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/svelte";
import { get } from "svelte/store";
import PageTipsSetting from "../PageTipsSetting.svelte";
import { pageTipsStore, dismissTip, resetAllPageTips } from "../../stores/pageTipsStore";

describe("PageTipsSetting", () => {
  beforeEach(() => {
    window.localStorage.clear();
    resetAllPageTips();
  });

  it("renders enabled by default with Reset all tips disabled", () => {
    render(PageTipsSetting);

    const checkbox = screen.getByTestId("settings-show-page-tips-checkbox") as HTMLInputElement;
    const resetBtn = screen.getByTestId("settings-reset-page-tips-btn");

    expect(checkbox.checked).toBe(true);
    expect(resetBtn).toBeDisabled();
    expect(screen.getByTestId("settings-page-tips-status")).toHaveTextContent(
      "All page tips are currently enabled."
    );
  });

  it("toggles global page tips off and enables Reset all tips", async () => {
    render(PageTipsSetting);

    const checkbox = screen.getByTestId("settings-show-page-tips-checkbox") as HTMLInputElement;
    await fireEvent.click(checkbox);

    expect(checkbox.checked).toBe(false);
    expect(get(pageTipsStore).hideAll).toBe(true);
    expect(screen.getByTestId("settings-reset-page-tips-btn")).toBeEnabled();
    expect(screen.getByTestId("settings-page-tips-status")).toHaveTextContent(
      "Page tips are currently hidden across the whole app."
    );
  });

  it("resets dismissed tips and re-enables global tips when Reset all tips is clicked", async () => {
    dismissTip("browse.single_click_tag.v1");
    render(PageTipsSetting);

    const resetBtn = screen.getByTestId("settings-reset-page-tips-btn");
    expect(resetBtn).toBeEnabled();

    await fireEvent.click(resetBtn);

    expect(get(pageTipsStore).hideAll).toBe(false);
    expect(get(pageTipsStore).dismissedTipIds).toEqual([]);
    expect(resetBtn).toBeDisabled();
  });
});
