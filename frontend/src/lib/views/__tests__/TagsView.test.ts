// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import "@testing-library/jest-dom/vitest";
import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, waitFor, fireEvent, within } from "@testing-library/svelte";
import TagsView from "../TagsView.svelte";

// ---------------------------------------------------------------------------
// Mock the command adapter — prevents real Tauri `invoke` calls.
// ---------------------------------------------------------------------------
const adapterMocks = vi.hoisted(() => ({
  listTags: vi.fn(),
  createTag: vi.fn(),
  updateTag: vi.fn(),
  deleteTag: vi.fn(),
}));

vi.mock("../../api/commandAdapter", () => adapterMocks);

// Mock the toast store — the view calls addToast().
const toastMock = vi.hoisted(() => ({ addToast: vi.fn() }));
vi.mock("../../stores/toastStore.js", () => toastMock);

// Mock the tag change store — TagTable flags tag mutations here.
const tagChangeMock = vi.hoisted(() => ({
  tagChangeStore: {
    flagTagDeleted: vi.fn(),
    flagTagRenamed: vi.fn(),
    consumeFlags: vi.fn(() => ({ tagsNeedRefresh: false, designsNeedRefresh: false })),
    subscribe: vi.fn(),
  },
}));
vi.mock("../../stores/tagChangeStore.js", () => tagChangeMock);

import { get } from "svelte/store";
import { busyState, resetBusy } from "../../stores/busyStore.js";

/** Wraps items in an AdapterListResponse. */
const listResponse = (items: unknown[] = []) => ({ source: "rust", items });

describe("TagsView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    window.localStorage.clear();
    resetBusy();
    toastMock.addToast.mockResolvedValue(undefined);
    adapterMocks.listTags.mockResolvedValue(listResponse([]));
    adapterMocks.createTag.mockResolvedValue({ persisted: true });
    adapterMocks.updateTag.mockResolvedValue({ persisted: true });
    adapterMocks.deleteTag.mockResolvedValue({ persisted: true });
  });

  it("renders the Manage Tags page title", async () => {
    render(TagsView);

    expect(await screen.findByRole("heading", { name: "Manage Tags" })).toBeInTheDocument();
  });

  it("renders image and stitching tag sections with group-split tags", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([
        { id: 1, description: "Floral", tag_group: "image", design_count: 2 },
        { id: 2, description: "Satin", tag_group: "stitching", design_count: 0 },
      ])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Image Tags" })).toBeInTheDocument();
    });
    expect(screen.getByRole("heading", { name: "Stitching Tags" })).toBeInTheDocument();

    expect(screen.getByText("Floral")).toBeInTheDocument();
    expect(screen.getByText("Satin")).toBeInTheDocument();
  });

  it("does NOT render an Unclassified Tags section", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([
        { id: 1, description: "Floral", tag_group: "image", design_count: 0 },
        { id: 2, description: "Satin", tag_group: "stitching", design_count: 0 },
        { id: 3, description: "Sparkle", tag_group: "", design_count: 0 },
      ])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Image Tags" })).toBeInTheDocument();
    });

    expect(screen.queryByRole("heading", { name: "Unclassified Tags" })).not.toBeInTheDocument();
    expect(screen.queryByText("Sparkle")).not.toBeInTheDocument();
  });

  it("shows empty-state messages when no tags exist", async () => {
    render(TagsView);

    expect(await screen.findByText("No image tags yet.")).toBeInTheDocument();
    expect(screen.getByText("No stitching tags yet.")).toBeInTheDocument();
  });

  it("shows used-by counts for each tag", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([{ id: 1, description: "Floral", tag_group: "image", design_count: 4 }])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByText("4")).toBeInTheDocument();
    });
  });

  it("adds a new tag with the default image group and refocuses description input", async () => {
    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const descInput = screen.getByPlaceholderText("e.g. Animals, Cross stitch...");
    expect(document.activeElement).toBe(descInput);

    await fireEvent.input(descInput, { target: { value: "Bees" } });

    await fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() => {
      expect(adapterMocks.createTag).toHaveBeenCalledWith("Bees", "image");
    });
    expect(descInput).toHaveValue("");
    expect(document.activeElement).toBe(descInput);
  });

  it("adds a new tag with the stitching group when selected", async () => {
    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const descInput = screen.getByPlaceholderText("e.g. Animals, Cross stitch...");
    await fireEvent.input(descInput, { target: { value: "Satin stitch" } });

    const groupSelect = screen.getByLabelText("Group");
    await fireEvent.change(groupSelect, { target: { value: "stitching" } });

    await fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() => {
      expect(adapterMocks.createTag).toHaveBeenCalledWith("Satin stitch", "stitching");
    });
    expect(descInput).toHaveValue("");
    expect(document.activeElement).toBe(descInput);
  });

  it("enables Clear but not Add for whitespace-only input, and clears input on click", async () => {
    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const descInput = screen.getByPlaceholderText("e.g. Animals, Cross stitch...");
    const addButton = screen.getByRole("button", { name: "Add" });
    const clearButton = screen.getByRole("button", { name: "Clear" });

    expect(addButton).toBeDisabled();
    expect(clearButton).toBeDisabled();

    await fireEvent.input(descInput, { target: { value: "   " } });
    expect(addButton).toBeDisabled();
    expect(clearButton).toBeEnabled();

    await fireEvent.input(descInput, { target: { value: "Embroidery" } });
    expect(addButton).toBeEnabled();
    expect(clearButton).toBeEnabled();

    await fireEvent.click(clearButton);
    expect(descInput).toHaveValue("");
    expect(addButton).toBeDisabled();
    expect(clearButton).toBeDisabled();
    expect(document.activeElement).toBe(descInput);
  });

  it("deletes a tag from the table after confirmation", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([{ id: 7, description: "Floral", tag_group: "image", design_count: 0 }])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByText("Floral")).toBeInTheDocument();
    });

    const deleteButton = screen.getAllByRole("button", { name: "Delete" })[0];
    await fireEvent.click(deleteButton);

    // No deletion until the user confirms.
    expect(adapterMocks.deleteTag).not.toHaveBeenCalled();

    const confirmButton = screen.getByRole("button", { name: "Confirm delete" });
    await fireEvent.click(confirmButton);

    await waitFor(() => {
      expect(adapterMocks.deleteTag).toHaveBeenCalledWith(7);
    });

    // The tag-change store must be flagged so the browse page refreshes.
    expect(tagChangeMock.tagChangeStore.flagTagDeleted).toHaveBeenCalledTimes(1);
  });

  it("renames a tag via inline edit", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([{ id: 5, description: "Old", tag_group: "image", design_count: 0 }])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByText("Old")).toBeInTheDocument();
    });

    const editButton = screen.getAllByRole("button", { name: "Edit" })[0];
    await fireEvent.click(editButton);

    const input = screen.getByDisplayValue("Old");
    await fireEvent.input(input, { target: { value: "New Name" } });

    const saveButton = screen.getByRole("button", { name: "Save" });
    await fireEvent.click(saveButton);

    await waitFor(() => {
      expect(adapterMocks.updateTag).toHaveBeenCalledWith(5, "New Name");
    });

    // Tag has no designs, so only the tag filter options need refreshing.
    expect(tagChangeMock.tagChangeStore.flagTagRenamed).toHaveBeenCalledWith(false);
  });

  it("flags the tag-change store with hasDesigns=true when renaming a used tag", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([{ id: 5, description: "Old", tag_group: "image", design_count: 3 }])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByText("Old")).toBeInTheDocument();
    });

    const editButton = screen.getAllByRole("button", { name: "Edit" })[0];
    await fireEvent.click(editButton);

    const input = screen.getByDisplayValue("Old");
    await fireEvent.input(input, { target: { value: "New Name" } });

    const saveButton = screen.getByRole("button", { name: "Save" });
    await fireEvent.click(saveButton);

    await waitFor(() => {
      expect(adapterMocks.updateTag).toHaveBeenCalledWith(5, "New Name");
    });

    // Tag is used by designs, so cards must be refreshed as well.
    expect(tagChangeMock.tagChangeStore.flagTagRenamed).toHaveBeenCalledWith(true);
  });

  it("cancels an inline edit without saving", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([{ id: 5, description: "Old", tag_group: "image", design_count: 0 }])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByText("Old")).toBeInTheDocument();
    });

    const editButton = screen.getAllByRole("button", { name: "Edit" })[0];
    await fireEvent.click(editButton);

    const saveButton = screen.getByRole("button", { name: "Save" });
    expect(saveButton).toBeInTheDocument();

    await fireEvent.click(screen.getByRole("button", { name: "Cancel" }));

    await waitFor(() => {
      expect(adapterMocks.updateTag).not.toHaveBeenCalled();
    });
    expect(screen.queryByRole("button", { name: "Save" })).not.toBeInTheDocument();
  });

  it("locks edit/delete for system stitching tags with no badge", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([
        {
          id: 1,
          description: "Cross Stitch",
          tag_group: "stitching",
          design_count: 2,
          is_system: true,
        },
        {
          id: 2,
          description: "Custom Stitch",
          tag_group: "stitching",
          design_count: 0,
          is_system: false,
        },
        { id: 3, description: "Floral", tag_group: "image", design_count: 1, is_system: false },
      ])
    );

    render(TagsView);

    // No "System" badge is rendered next to the tag name.
    await waitFor(() => {
      expect(screen.getByText("Cross Stitch")).toBeInTheDocument();
    });
    expect(screen.queryByText("System")).not.toBeInTheDocument();

    // The system tag row shows "Locked" instead of Edit/Delete.
    expect(screen.getByText("Locked")).toBeInTheDocument();

    // The custom stitching tag keeps full CRUD actions.
    expect(screen.getAllByRole("button", { name: "Edit" }).length).toBe(2); // image + custom stitching
    expect(screen.getAllByRole("button", { name: "Delete" }).length).toBe(2);

    // No Edit or Delete button should exist within the system tag row.
    const crossStitchRow = screen.getByText("Cross Stitch").closest("tr");
    expect(crossStitchRow).not.toBeNull();
    expect(within(crossStitchRow!).queryByRole("button", { name: "Edit" })).not.toBeInTheDocument();
    expect(
      within(crossStitchRow!).queryByRole("button", { name: "Delete" })
    ).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Confirm delete" })).not.toBeInTheDocument();
  });

  it("locks system image tags from edit and delete while allowing matches", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([
        {
          id: 10,
          description: "Alphabets",
          tag_group: "image",
          design_count: 0,
          is_system: true,
        },
      ])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByText("Alphabets")).toBeInTheDocument();
    });

    // System tags display Locked and do not offer Edit or Delete buttons
    expect(screen.getByText("Locked")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Edit" })).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Delete" })).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Matches" })).toBeInTheDocument();
  });

  it("persists collapsible panel state to localStorage on toggle", async () => {
    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const imageHeading = screen.getByRole("heading", { name: "Image Tags" });
    const imageDetails = imageHeading.closest("details");
    expect(imageDetails).not.toBeNull();

    // jsdom does not implement native <details> toggling, so simulate the
    // toggle by removing the open attribute and dispatching a bubbling event.
    imageDetails!.removeAttribute("open");
    fireEvent(imageDetails!, new Event("toggle", { bubbles: true }));

    await waitFor(() => {
      expect(window.localStorage.getItem("admin.tags.collapsible.image")).toBe("closed");
    });
  });

  it("reloads the tag list after adding a tag", async () => {
    adapterMocks.listTags.mockResolvedValue(listResponse([]));

    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });
    expect(adapterMocks.listTags).toHaveBeenCalledTimes(1);

    const descInput = screen.getByPlaceholderText("e.g. Animals, Cross stitch...");
    await fireEvent.input(descInput, { target: { value: "Bees" } });
    await fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() => {
      expect(adapterMocks.listTags).toHaveBeenCalledTimes(2);
    });
  });

  it("does not call createTag when the description is blank or whitespace", async () => {
    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const descInput = screen.getByPlaceholderText("e.g. Animals, Cross stitch...");
    await fireEvent.input(descInput, { target: { value: "   " } });
    await fireEvent.click(screen.getByRole("button", { name: "Add" }));

    // The whitespace-only description fails the `if (!desc) return;` guard.
    expect(adapterMocks.createTag).not.toHaveBeenCalled();
  });

  it("blocks creating a tag containing a comma or semicolon and shows an error toast", async () => {
    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const descInput = screen.getByPlaceholderText("e.g. Animals, Cross stitch...");
    for (const bad of ["Landscapes, Travel & Weather", "Landscapes; Travel"]) {
      toastMock.addToast.mockClear();
      await fireEvent.input(descInput, { target: { value: bad } });
      await fireEvent.click(screen.getByRole("button", { name: "Add" }));

      expect(adapterMocks.createTag).not.toHaveBeenCalled();
      expect(toastMock.addToast).toHaveBeenCalledWith(
        expect.stringContaining("commas (,) or semicolons (;)"),
        "error"
      );
    }
  });

  it("blocks renaming a tag to contain a comma or semicolon and keeps edit mode open", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([{ id: 5, description: "Landscapes and Travel", tag_group: "image", design_count: 0 }])
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByText("Landscapes and Travel")).toBeInTheDocument();
    });

    await fireEvent.click(screen.getAllByRole("button", { name: "Edit" })[0]);
    const input = screen.getByDisplayValue("Landscapes and Travel");

    for (const bad of ["Landscapes, Travel & Weather", "Landscapes; Travel"]) {
      toastMock.addToast.mockClear();
      await fireEvent.input(input, { target: { value: bad } });
      await fireEvent.click(screen.getByRole("button", { name: "Save" }));

      expect(adapterMocks.updateTag).not.toHaveBeenCalled();
      expect(toastMock.addToast).toHaveBeenCalledWith(
        expect.stringContaining("commas (,) or semicolons (;)"),
        "error"
      );
      expect(screen.getByRole("button", { name: "Save" })).toBeInTheDocument();
    }
  });

  it("shows an error toast when createTag fails to persist", async () => {
    adapterMocks.createTag.mockResolvedValue({ persisted: false, error: "boom" });

    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const descInput = screen.getByPlaceholderText("e.g. Animals, Cross stitch...");
    await fireEvent.input(descInput, { target: { value: "Bees" } });
    await fireEvent.click(screen.getByRole("button", { name: "Add" }));

    await waitFor(() => {
      expect(toastMock.addToast).toHaveBeenCalledWith("Could not add tag: boom", "error");
    });
  });

  it("shows an error toast and clears tags when listTags returns an error", async () => {
    adapterMocks.listTags.mockResolvedValue({ error: "database unavailable" });

    render(TagsView);

    await waitFor(() => {
      expect(toastMock.addToast).toHaveBeenCalledWith(
        "Failed to load tags: database unavailable",
        "error"
      );
    });

    // Both lists are cleared on a failed load.
    expect(screen.queryByText("No image tags yet.")).toBeInTheDocument();
    expect(screen.queryByText("No stitching tags yet.")).toBeInTheDocument();
  });

  it("shows an error toast when listTags throws", async () => {
    adapterMocks.listTags.mockRejectedValue(new Error("network down"));

    render(TagsView);

    await waitFor(() => {
      expect(toastMock.addToast).toHaveBeenCalledWith(
        expect.stringContaining("Failed to load tags"),
        "error"
      );
    });
  });

  it("hydrates saved collapsible panel states from localStorage on mount", async () => {
    window.localStorage.setItem("admin.tags.collapsible.image", "closed");
    window.localStorage.setItem("admin.tags.collapsible.stitching", "open");

    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const imageDetails = screen.getByRole("heading", { name: "Image Tags" }).closest("details");
    const stitchingDetails = screen
      .getByRole("heading", { name: "Stitching Tags" })
      .closest("details");
    expect(imageDetails).not.toBeNull();
    expect(stitchingDetails).not.toBeNull();

    // "closed" removes the open attribute; "open" keeps it.
    expect(imageDetails!.hasAttribute("open")).toBe(false);
    expect(stitchingDetails!.hasAttribute("open")).toBe(true);
  });

  it("persists the stitching panel toggle state to localStorage", async () => {
    render(TagsView);

    await screen.findByRole("heading", { name: "Manage Tags" });

    const stitchingHeading = screen.getByRole("heading", { name: "Stitching Tags" });
    const stitchingDetails = stitchingHeading.closest("details");
    expect(stitchingDetails).not.toBeNull();

    // jsdom does not implement native <details> toggling, so simulate the
    // toggle by removing the open attribute and dispatching a bubbling event.
    stitchingDetails!.removeAttribute("open");
    fireEvent(stitchingDetails!, new Event("toggle", { bubbles: true }));

    await waitFor(() => {
      expect(window.localStorage.getItem("admin.tags.collapsible.stitching")).toBe("closed");
    });
  });

  it("defensively maps tags with missing fields without crashing", async () => {
    adapterMocks.listTags.mockResolvedValue(listResponse([{ id: 9 }]));

    render(TagsView);

    // The minimal tag has no description/group/count/is_system; the defensive
    // ternaries must fall back to safe defaults rather than crash.
    await screen.findByRole("heading", { name: "Manage Tags" });
    expect(adapterMocks.listTags).toHaveBeenCalled();
  });

  it("disables confirm delete button, shows Deleting... label, engages busyStore, and rejects duplicate clicks while deletion is in flight", async () => {
    adapterMocks.listTags.mockResolvedValue(
      listResponse([{ id: 42, description: "Animals", tag_group: "image", design_count: 91000 }])
    );

    let resolveDelete: (val: unknown) => void = () => {};
    adapterMocks.deleteTag.mockImplementation(
      () =>
        new Promise((resolve) => {
          resolveDelete = resolve;
        })
    );

    render(TagsView);

    await waitFor(() => {
      expect(screen.getByText("Animals")).toBeInTheDocument();
    });

    // Initial state: busyStore is idle
    expect(get(busyState).active).toBe(false);

    // Click "Delete" on the tag
    const deleteBtn = screen.getByRole("button", { name: "Delete" });
    await fireEvent.click(deleteBtn);

    // Shows "Confirm delete" and "Cancel"
    const confirmBtn = await screen.findByRole("button", { name: "Confirm delete" });
    const cancelBtn = screen.getByRole("button", { name: "Cancel" });
    expect(confirmBtn).toBeInTheDocument();
    expect(confirmBtn).not.toBeDisabled();
    expect(cancelBtn).not.toBeDisabled();

    // Click "Confirm delete"
    await fireEvent.click(confirmBtn);

    // While deletion is in flight:
    // 1. busyStore must be active with operation label
    expect(get(busyState).active).toBe(true);
    expect(get(busyState).label).toContain("Deleting tag 'Animals'");

    // 2. Button changes label to "Deleting..." and is disabled
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Deleting..." })).toBeDisabled();
    });
    expect(cancelBtn).toBeDisabled();

    // 3. Duplicate clicks on the disabled button must NOT invoke deleteTag a second time
    await fireEvent.click(screen.getByRole("button", { name: "Deleting..." }));
    expect(adapterMocks.deleteTag).toHaveBeenCalledTimes(1);
    expect(adapterMocks.deleteTag).toHaveBeenCalledWith(42);

    // Resolve deletion
    resolveDelete({ persisted: true });

    // After resolution:
    // 1. busyStore returns to idle
    await waitFor(() => {
      expect(get(busyState).active).toBe(false);
    });

    // 2. Tag deletion toast is shown
    expect(toastMock.addToast).toHaveBeenCalledWith("Tag deleted.", "success");
  });

  it("disables add tag button and inputs while tag creation is in flight", async () => {
    let resolveCreate: (val: unknown) => void = () => {};
    adapterMocks.createTag.mockImplementation(
      () =>
        new Promise((resolve) => {
          resolveCreate = resolve;
        })
    );

    render(TagsView);
    await screen.findByRole("heading", { name: "Manage Tags" });

    const input = screen.getByPlaceholderText(/e\.g\. Animals/i);
    await fireEvent.input(input, { target: { value: "New Category" } });

    const addBtn = screen.getByRole("button", { name: "Add" });
    expect(addBtn).not.toBeDisabled();

    // Submit form
    await fireEvent.click(addBtn);

    // While creation is in flight:
    expect(get(busyState).active).toBe(true);
    expect(get(busyState).label).toContain("Adding tag 'New Category'");
    expect(screen.getByRole("button", { name: "Adding..." })).toBeDisabled();
    expect(input).toBeDisabled();

    // Duplicate clicks do not fire createTag again
    await fireEvent.click(screen.getByRole("button", { name: "Adding..." }));
    expect(adapterMocks.createTag).toHaveBeenCalledTimes(1);

    // Resolve creation
    resolveCreate({ persisted: true, item: { id: 100, description: "New Category" } });

    await waitFor(() => {
      expect(get(busyState).active).toBe(false);
    });
    expect(toastMock.addToast).toHaveBeenCalledWith("Tag added.", "success");
  });
});
