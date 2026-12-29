// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { describe, expect, it, vi } from "vitest";
import { render, fireEvent } from "@testing-library/svelte";
import BrowseSearchTabs from "../BrowseSearchTabs.svelte";
import { defaultBrowseFilters, type BrowseTabSnapshot } from "../../../stores/browseSessionStore";

function makeTab(id: string, q = "", total = 0, hasLoaded = false): BrowseTabSnapshot {
  return {
    id,
    filters: { ...defaultBrowseFilters(), q },
    currentPage: 1,
    total,
    totalPages: 1,
    designIds: [],
    designIdsLoadedSignature: "",
    scrollY: 0,
    items: [],
    hasLoaded,
    lastFilterSignature: "",
    lastPayload: null,
    selectedIds: [],
    lastSelectedAnchorId: null,
  };
}

describe("BrowseSearchTabs", () => {
  it("renders a single tab without close button and shows '+ New search'", () => {
    const onCreateTab = vi.fn();
    const { getByTestId, queryAllByTestId } = render(BrowseSearchTabs, {
      props: {
        tabs: [makeTab("tab-1", "", 42, true)],
        activeTabId: "tab-1",
        onSelectTab: vi.fn(),
        onCreateTab,
        onDuplicateTab: vi.fn(),
        onCloseTab: vi.fn(),
      },
    });

    const tabBtn = getByTestId("browse-search-tab");
    expect(tabBtn.textContent).toContain("All Designs");
    expect(tabBtn.textContent).toContain("(42)");
    expect(tabBtn.getAttribute("aria-selected")).toBe("true");
    expect(queryAllByTestId("browse-close-tab-btn")).toHaveLength(0);

    const newBtn = getByTestId("browse-new-tab-btn");
    expect(newBtn.textContent).toContain("New search");
    fireEvent.click(newBtn);
    expect(onCreateTab).toHaveBeenCalledTimes(1);
  });

  it("renders multiple tabs, triggers select, duplicate, and close callbacks", () => {
    const onSelectTab = vi.fn();
    const onDuplicateTab = vi.fn();
    const onCloseTab = vi.fn();

    const { getAllByTestId, getByTestId } = render(BrowseSearchTabs, {
      props: {
        tabs: [makeTab("tab-1", "birds", 12, true), makeTab("tab-2", "flowers", 8, true)],
        activeTabId: "tab-1",
        onSelectTab,
        onCreateTab: vi.fn(),
        onDuplicateTab,
        onCloseTab,
      },
    });

    const tabs = getAllByTestId("browse-search-tab");
    expect(tabs).toHaveLength(2);
    expect(tabs[0].textContent).toContain("birds");
    expect(tabs[1].textContent).toContain("flowers");

    fireEvent.click(tabs[1]);
    expect(onSelectTab).toHaveBeenCalledWith("tab-2");

    fireEvent.click(getByTestId("browse-duplicate-tab-btn"));
    expect(onDuplicateTab).toHaveBeenCalledWith("tab-1");

    const closeBtns = getAllByTestId("browse-close-tab-btn");
    expect(closeBtns).toHaveLength(2);
    fireEvent.click(closeBtns[1]);
    expect(onCloseTab).toHaveBeenCalledWith("tab-2");
  });

  it("disables '+ New search' and hides duplicate when at maxTabs", () => {
    const tabs = [makeTab("tab-1"), makeTab("tab-2")];
    const { getByTestId, queryByTestId } = render(BrowseSearchTabs, {
      props: {
        tabs,
        activeTabId: "tab-1",
        maxTabs: 2,
        onSelectTab: vi.fn(),
        onCreateTab: vi.fn(),
        onDuplicateTab: vi.fn(),
        onCloseTab: vi.fn(),
      },
    });

    expect((getByTestId("browse-new-tab-btn") as HTMLButtonElement).disabled).toBe(true);
    expect(queryByTestId("browse-duplicate-tab-btn")).toBeNull();
  });
});
