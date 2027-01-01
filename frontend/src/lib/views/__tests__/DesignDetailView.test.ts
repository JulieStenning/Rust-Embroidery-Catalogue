// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import "@testing-library/jest-dom/vitest";
import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, waitFor, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import DesignDetailView from "../DesignDetailView.svelte";

// Mock the command adapter module — this prevents real Tauri `invoke` calls
// from being executed during tests. All functions used by the component are
// stubbed so they can be asserted against.
const adapterMocks = vi.hoisted(() => ({
  getDesignDetail: vi.fn(),
  getDesignImageDataUrl: vi.fn(),
  updateDesignMetadata: vi.fn(),
  setDesignRating: vi.fn(),
  setDesignStitched: vi.fn(),
  setDesignArchived: vi.fn(),
  setDesignVerification: vi.fn(),
  setDesignTags: vi.fn(),
  removeDesignTag: vi.fn(),
  addDesignToProject: vi.fn(),
  removeDesignFromProject: vi.fn(),
  bulkDeleteDesigns: vi.fn(),
  openDesignInEditor: vi.fn(),
  openDesignFileInEditor: vi.fn(),
  openDesignMasterInEditor: vi.fn(),
  openDesignInExplorer: vi.fn(),
  renderDesign3dPreview: vi.fn(),
  reparseDesignFile: vi.fn(),
  scanFolderForStitchFiles: vi.fn(),
}));

vi.mock("../../api/commandAdapter", () => adapterMocks);

// Mock the toast store — every interaction handler calls addToast().
const toastMock = vi.hoisted(() => ({ addToast: vi.fn() }));
vi.mock("../../stores/toastStore", () => toastMock);

// Mock the design session store — mutation handlers call trackMutation().
const sessionMock = vi.hoisted(() => ({
  designSessionStore: {
    trackMutation: vi.fn(),
  },
}));
vi.mock("../../stores/designSessionStore", () => sessionMock);

// Mock the browse session store — delete calls removeDesignId(), folder scan calls invalidateCache().
const browseSessionMock = vi.hoisted(() => ({
  browseSessionStore: {
    removeDesignId: vi.fn(),
    invalidateCache: vi.fn(),
  },
}));
vi.mock("../../stores/browseSessionStore", () => browseSessionMock);

// ---------------------------------------------------------------------------
// Fixture: a fully-populated DesignDetail returned by the mocked adapter
// ---------------------------------------------------------------------------
const baseDetail = {
  id: 42,
  filename: "rose-border-01.pes",
  filepath: "C:/designs/rose-border-01.pes",
  imageType: null,
  imageDataUrl: null,
  widthMm: 120,
  heightMm: 80,
  stitchCount: 10000,
  colorCount: 5,
  colorChangeCount: 12,
  designer: "Rose Studio",
  designerId: 7,
  source: "Imported",
  sourceId: 3,
  hoop: "Hoop A",
  hoopId: 1,
  notes: "Pretty floral border with satin stitches.",
  rating: 4,
  isStitched: true,
  imageTagsVerified: false,
  stitchingTagsVerified: false,
  dateAdded: "2026-05-01",
  dateUpdated: "2026-05-02",
  tags: [
    { id: 11, description: "Floral", tag_group: "image" },
    { id: 12, description: "Satin Stitch", tag_group: "stitching" },
    { id: 13, description: "Blue", tag_group: null },
  ],
  projects: [{ id: 1, name: "Wedding Collection" }],
  availableProjects: [
    { id: 1, name: "Wedding Collection" },
    { id: 2, name: "Autumn 2026" },
  ],
  allTags: [
    { id: 11, description: "Floral", tag_group: "image" },
    { id: 12, description: "Satin Stitch", tag_group: "stitching" },
    { id: 13, description: "Blue", tag_group: null },
  ],
  designers: [{ id: 7, name: "Rose Studio" }],
  sources: [{ id: 3, name: "Imported" }],
  hoops: [{ id: 1, name: "Hoop A" }],
};

/** Helper that constructs an AdapterItemResponse for getDesignDetail. */
const detailResponse = (overrides = {}) => ({
  source: "rust",
  item: { ...baseDetail, ...overrides },
});

/** Helper to render the component with sensible defaults. */
const renderDetail = (props = {}) =>
  render(DesignDetailView, {
    props: {
      detailDesignId: 42,
      detailBrowseIds: [41, 42, 43],
      detailBrowseIndex: 1,
      navigateTo: () => {},
      onDesignDeleted: () => {},
      ...props,
    },
  });

/** Type-guard helper so querySelector results can be passed to user-event/within. */
function element(value: Element | null | undefined, message?: string): HTMLElement {
  if (!value) {
    throw new Error(message ?? "Expected element to exist.");
  }
  return value as HTMLElement;
}

describe("DesignDetailView", () => {
  beforeEach(() => {
    vi.clearAllMocks();

    adapterMocks.getDesignDetail.mockResolvedValue(detailResponse());
    adapterMocks.getDesignImageDataUrl.mockResolvedValue({
      source: "rust",
      item: { data_url: "data:image/png;base64,refreshed3d", image_type: "3d" },
    });
    adapterMocks.updateDesignMetadata.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      message: "Metadata updated.",
    });
    adapterMocks.setDesignRating.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      message: "Rating updated.",
    });
    adapterMocks.setDesignStitched.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      message: "Stitched state updated.",
    });
    adapterMocks.setDesignArchived.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      is_archived: true,
      message: "Design archived.",
    });
    adapterMocks.setDesignVerification.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      message: "Verification state updated.",
    });
    adapterMocks.setDesignTags.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      message: "Tags updated.",
    });
    adapterMocks.removeDesignTag.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      message: "Tag removed.",
    });
    adapterMocks.addDesignToProject.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      message: "Added to project.",
    });
    adapterMocks.removeDesignFromProject.mockResolvedValue({
      source: "rust",
      persisted: true,
      design_id: 42,
      message: "Removed from project.",
    });
    adapterMocks.bulkDeleteDesigns.mockResolvedValue({
      source: "rust",
      persisted: true,
      deleted_count: 1,
      files_trashed: 0,
      errors: [],
    });
    adapterMocks.openDesignInEditor.mockResolvedValue({
      source: "rust",
      persisted: true,
      result: { success: true },
      message: "Opened in editor.",
    });
    adapterMocks.openDesignInExplorer.mockResolvedValue({
      source: "rust",
      persisted: true,
      result: { success: true },
      message: "Opened in explorer.",
    });
    adapterMocks.renderDesign3dPreview.mockResolvedValue({
      source: "rust",
      persisted: true,
      result: { success: true },
      message: "3D preview rendered.",
    });
    adapterMocks.reparseDesignFile.mockResolvedValue({
      source: "rust",
      persisted: true,
      result: {
        designId: 42,
        widthMm: 150,
        heightMm: 100,
        stitchCount: 12345,
        colorCount: 6,
        colorChangeCount: 15,
        hoopId: 2,
        hoop: "Hoop B",
        message: "Design metadata recalculated from file.",
      },
      message: "Design metadata recalculated from file.",
    });
  });

  describe("loading state", () => {
    it("shows the loading message while getDesignDetail is pending", async () => {
      // Never resolve — the loader stays visible.
      adapterMocks.getDesignDetail.mockReturnValue(new Promise(() => {}));

      renderDetail();

      expect(screen.getByText("Loading design detail...")).toBeInTheDocument();
      // Wait one tick so any synchronous flush doesn't leave stray pending state.
      await Promise.resolve();
    });
  });

  describe("error state", () => {
    it("renders the backend error message when item is null and error is present", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue({
        source: "rust",
        item: null,
        error: "Design 999 was deleted or is missing.",
      });

      renderDetail({ detailDesignId: 999 });
      expect(screen.getByText("Loading design detail...")).toBeInTheDocument();

      await waitFor(() => {
        expect(
          screen.getByText(/Could not load design detail from Rust backend/)
        ).toBeInTheDocument();
      });
      expect(
        screen.getByText(
          /Could not load design detail from Rust backend: Design 999 was deleted or is missing\./
        )
      ).toBeInTheDocument();
    });

    it("renders a generic error when the adapter throws", async () => {
      adapterMocks.getDesignDetail.mockRejectedValue(new Error("network down"));

      renderDetail();

      await waitFor(() => {
        expect(
          screen.getByText(/Could not load design detail: Error: network down/)
        ).toBeInTheDocument();
      });
      expect(screen.queryByText("Loading design detail...")).not.toBeInTheDocument();
    });
  });

  describe("empty / null design", () => {
    it("shows 'No design found for id X' when the adapter returns null without error", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue({
        source: "rust",
        item: null,
        error: undefined,
      });

      renderDetail({ detailDesignId: 123 });

      await waitFor(() => {
        expect(screen.getByText("No design found for id 123.")).toBeInTheDocument();
      });
    });
  });

  describe("successful metadata rendering", () => {
    it("renders the filename in the left column", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });
    });

    it("renders the technical data grid with hoop, date, dimensions, stitches, colours, and colour changes", async () => {
      renderDetail();

      await waitFor(() => {
        expect(screen.getByText("Hoop")).toBeInTheDocument();
      });

      // Hoop
      expect(screen.getByText("Hoop A")).toBeInTheDocument();
      // Date Added
      expect(screen.getByText("2026-05-01")).toBeInTheDocument();
      // Date Updated
      expect(screen.getByText("2026-05-02")).toBeInTheDocument();
      // Dimensions — rendered as "120 × 80 mm"
      expect(screen.getByText("120 × 80 mm")).toBeInTheDocument();
      // Stitches
      expect(screen.getByText("10000")).toBeInTheDocument();
      // Colours
      expect(screen.getByText("5")).toBeInTheDocument();
      // Colour Changes
      expect(screen.getByText("12")).toBeInTheDocument();
    });

    it("renders unrated designs with the 'Unrated' badge", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(detailResponse({ rating: null }));

      renderDetail();

      await waitFor(() => {
        expect(screen.getByText("Rating: Unrated")).toBeInTheDocument();
      });
    });

    it("renders the rating stars and badge for a rated design", async () => {
      renderDetail();

      await waitFor(() => {
        expect(screen.getByText(/Rating: ★ 4 \/ 5/)).toBeInTheDocument();
      });
    });

    it("renders tag pills with the correct group-specific styles", async () => {
      renderDetail();

      await waitFor(() => {
        expect(screen.getByText("Floral")).toBeInTheDocument();
      });
      expect(screen.getByText("Satin Stitch")).toBeInTheDocument();
      expect(screen.getByText("Blue")).toBeInTheDocument();

      // Tag pills are <span> elements; find the nearest parent pill.
      const floralPill = screen.getByText("Floral").closest("span.group");
      const satinPill = screen.getByText("Satin Stitch").closest("span.group");
      const bluePill = screen.getByText("Blue").closest("span.group");

      expect(floralPill).not.toBeNull();
      expect(satinPill).not.toBeNull();
      expect(bluePill).not.toBeNull();

      // Tag types:
      //  - "image" group  → bg-[var(--notice-success-bg)] text-[var(--notice-success-text)]
      //  - "stitching"    → bg-[var(--notice-info-bg)] text-[var(--notice-info-text)]
      //  - null / other   → bg-[var(--surface-card-subtle)] text-[var(--text-secondary)]
      expect(floralPill).toHaveClass(
        "bg-[var(--notice-success-bg)]",
        "text-[var(--notice-success-text)]"
      );
      expect(satinPill).toHaveClass("bg-[var(--notice-info-bg)]", "text-[var(--notice-info-text)]");
      expect(bluePill).toHaveClass(
        "bg-[var(--surface-card-subtle)]",
        "text-[var(--text-secondary)]"
      );
    });

    it("renders the projects list", async () => {
      renderDetail();

      // "Wedding Collection" appears both as a project pill AND as an
      // option in the Add-to-project dropdown, hence getAllByText.
      await waitFor(() => {
        expect(screen.getAllByText("Wedding Collection").length).toBeGreaterThan(0);
      });
      expect(screen.queryByText("Not assigned to any projects.")).not.toBeInTheDocument();
      // The "Add" dropdown should list available projects.
      expect(screen.getByText("Autumn 2026")).toBeInTheDocument();
    });

    it("renders the Open in Editor and Show in Explorer buttons", async () => {
      renderDetail();

      await waitFor(() => {
        expect(screen.getByText("Open in Editor")).toBeInTheDocument();
      });
      expect(screen.getByText("Show in Explorer")).toBeInTheDocument();
    });
  });

  describe("navigation buttons", () => {
    it("disables Previous at the first browse index", async () => {
      renderDetail({ detailBrowseIndex: 0 });

      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const prevButton = screen.getByTitle("Previous design");
      expect(prevButton).toBeDisabled();
    });

    it("disables Next at the last browse index", async () => {
      renderDetail({ detailBrowseIndex: 2 });

      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const nextButton = screen.getByTitle("Next design");
      expect(nextButton).toBeDisabled();
    });

    it("navigates to the next design in the browse list", async () => {
      const navigateTo = vi.fn();
      renderDetail({ detailBrowseIndex: 1, navigateTo });

      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByTitle("Next design"));

      expect(navigateTo).toHaveBeenCalledWith("#/designs/43");
    });

    it("navigates to the previous design in the browse list", async () => {
      const navigateTo = vi.fn();
      renderDetail({ detailBrowseIndex: 1, navigateTo });

      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByTitle("Previous design"));

      expect(navigateTo).toHaveBeenCalledWith("#/designs/41");
    });
  });

  describe("star rating interactions", () => {
    it("calls setDesignRating with the clicked score", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "3 stars" }));

      await waitFor(() => {
        expect(adapterMocks.setDesignRating).toHaveBeenCalledWith(42, 3);
      });
      expect(toastMock.addToast).toHaveBeenCalledWith("Rating updated.", "success");
    });

    it("clears the rating when the active star is clicked", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "4 stars" }));

      await waitFor(() => {
        expect(adapterMocks.setDesignRating).toHaveBeenCalledWith(42, null);
      });
    });

    it("clears the rating via the Clear button", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Clear" }));

      await waitFor(() => {
        expect(adapterMocks.setDesignRating).toHaveBeenCalledWith(42, null);
      });
    });
  });

  describe("status toggle interactions", () => {
    it("toggles the stitched state off", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Stitched/ }));

      await waitFor(() => {
        expect(adapterMocks.setDesignStitched).toHaveBeenCalledWith(42, false);
      });
    });

    it("marks image tags as verified", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Image Unverified/ }));

      await waitFor(() => {
        expect(adapterMocks.setDesignVerification).toHaveBeenCalledWith(42, {
          imageTagsVerified: true,
        });
      });
    });

    it("marks image tags as unverified when clicked while verified", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({ imageTagsVerified: true, stitchingTagsVerified: true })
      );
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Image Verified/ }));

      await waitFor(() => {
        expect(adapterMocks.setDesignVerification).toHaveBeenCalledWith(42, {
          imageTagsVerified: false,
        });
      });
    });

    it("marks stitching tags as verified", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Stitching Unverified/ }));

      await waitFor(() => {
        expect(adapterMocks.setDesignVerification).toHaveBeenCalledWith(42, {
          stitchingTagsVerified: true,
        });
      });
    });

    it("marks stitching tags as unverified when clicked while verified", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({ imageTagsVerified: true, stitchingTagsVerified: true })
      );
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Stitching Verified/ }));

      await waitFor(() => {
        expect(adapterMocks.setDesignVerification).toHaveBeenCalledWith(42, {
          stitchingTagsVerified: false,
        });
      });
    });

    it("renders verification buttons and allows toggling even when design has no tags", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({ tags: [], imageTagsVerified: false, stitchingTagsVerified: false })
      );
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      expect(screen.getByRole("button", { name: /Image Unverified/ })).toBeInTheDocument();
      expect(screen.getByRole("button", { name: /Stitching Unverified/ })).toBeInTheDocument();

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Image Unverified/ }));

      await waitFor(() => {
        expect(adapterMocks.setDesignVerification).toHaveBeenCalledWith(42, {
          imageTagsVerified: true,
        });
      });
    });
  });

  describe("tag interactions", () => {
    it("opens the tag selection modal via Choose tags...", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Choose tags/ }));

      await waitFor(() => {
        expect(
          screen.getByRole("dialog", { name: "Choose Tags for This Design" })
        ).toBeInTheDocument();
      });
    });

    it("removes a tag via its × button and tracks the mutation", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("Floral")).toBeInTheDocument();
      });

      const floralPill = element(
        screen.getByText("Floral").closest("span.group"),
        "Expected the Floral pill to exist."
      );
      const user = userEvent.setup();
      await user.click(within(floralPill).getByTitle("Remove tag"));

      await waitFor(() => {
        expect(adapterMocks.removeDesignTag).toHaveBeenCalledWith(42, 11);
      });
      expect(toastMock.addToast).toHaveBeenCalledWith("Tag removed.", "success");
      expect(sessionMock.designSessionStore.trackMutation).toHaveBeenCalledWith(
        42,
        expect.objectContaining({ tags: expect.any(Array) })
      );
      // Optimistic UI removes the tag pill from the DOM immediately.
      await waitFor(() => {
        expect(screen.queryByText("Floral")).not.toBeInTheDocument();
      });
    });

    it("rolls back the optimistic tag removal when the backend rejects", async () => {
      adapterMocks.removeDesignTag.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Tag is in use by another design.",
      });

      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("Floral")).toBeInTheDocument();
      });

      const floralPill = element(
        screen.getByText("Floral").closest("span.group"),
        "Expected the Floral pill to exist."
      );
      const user = userEvent.setup();
      await user.click(within(floralPill).getByTitle("Remove tag"));

      // Error toast surfaced.
      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith(
          "Tag is in use by another design.",
          "error"
        );
      });

      // The tag is restored after refreshDetailAfterAction re-fetches.
      await waitFor(() => {
        expect(screen.getByText("Floral")).toBeInTheDocument();
      });
    });
  });

  describe("designer & source auto-save", () => {
    it("auto-saves when the designer is cleared to None", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.selectOptions(screen.getByLabelText("Designer"), "");

      await waitFor(() => {
        expect(adapterMocks.updateDesignMetadata).toHaveBeenCalledWith(42, {
          designer_id: null,
          source_id: 3,
          notes: "Pretty floral border with satin stitches.",
          hoop_id: 1,
        });
      });
      expect(toastMock.addToast).toHaveBeenCalledWith("Designer updated", "success");
    });

    it("switches to a second designer from the dropdown", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          designers: [
            { id: 7, name: "Rose Studio" },
            { id: 8, name: "Lily Studio" },
          ],
        })
      );

      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("Lily Studio")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.selectOptions(screen.getByLabelText("Designer"), "8");

      await waitFor(() => {
        expect(adapterMocks.updateDesignMetadata).toHaveBeenCalledWith(42, {
          designer_id: 8,
          source_id: 3,
          notes: "Pretty floral border with satin stitches.",
          hoop_id: 1,
        });
      });
    });

    it("reverts the designer dropdown when the save fails", async () => {
      adapterMocks.updateDesignMetadata.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Failed to update designer",
      });

      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const designerSelect = screen.getByLabelText("Designer") as HTMLSelectElement;
      const user = userEvent.setup();
      await user.selectOptions(designerSelect, "");

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Failed to update designer", "error");
      });
      // The dropdown must revert to the previously known-good value.
      expect(designerSelect.value).toBe("7");
    });

    it("auto-saves when the source is cleared to None", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.selectOptions(screen.getByLabelText("Source"), "");

      await waitFor(() => {
        expect(adapterMocks.updateDesignMetadata).toHaveBeenCalledWith(42, {
          designer_id: 7,
          source_id: null,
          notes: "Pretty floral border with satin stitches.",
          hoop_id: 1,
        });
      });
      expect(toastMock.addToast).toHaveBeenCalledWith("Source updated", "success");
    });

    it("reverts the source dropdown when the save fails", async () => {
      adapterMocks.updateDesignMetadata.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Failed to update source",
      });

      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const sourceSelect = screen.getByLabelText("Source") as HTMLSelectElement;
      const user = userEvent.setup();
      await user.selectOptions(sourceSelect, "");

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Failed to update source", "error");
      });
      // The dropdown must revert to the previously known-good value.
      expect(sourceSelect.value).toBe("3");
    });
  });

  describe("notes editing", () => {
    it("saves updated notes via the Save Notes button", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const notesTextarea = screen.getByPlaceholderText("Add notes about this design...");
      const user = userEvent.setup();
      await user.clear(notesTextarea);
      await user.type(notesTextarea, "New notes added in test.");

      await user.click(screen.getByRole("button", { name: "Save Notes" }));

      await waitFor(() => {
        expect(adapterMocks.updateDesignMetadata).toHaveBeenCalledWith(42, {
          notes: "New notes added in test.",
          designer_id: 7,
          source_id: 3,
          hoop_id: 1,
        });
      });
    });

    it("disables Save Notes when the notes are unchanged", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      expect(screen.getByRole("button", { name: "Save Notes" })).toBeDisabled();
    });
  });

  describe("project management", () => {
    it("adds the design to a selected project", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const projectsSection = element(
        screen.getByText("Projects").closest(".route-card"),
        "Expected the Projects card to exist."
      );
      const projectSelect = within(projectsSection).getByRole("combobox");

      const user = userEvent.setup();
      await user.selectOptions(projectSelect, "2");
      await user.click(within(projectsSection).getByRole("button", { name: "Add" }));

      await waitFor(() => {
        expect(adapterMocks.addDesignToProject).toHaveBeenCalledWith(42, 2);
      });
    });

    it("removes the design from a project via its × button", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getAllByText("Wedding Collection").length).toBeGreaterThan(0);
      });

      const projectsSection = element(
        screen.getByText("Projects").closest(".route-card"),
        "Expected the Projects card to exist."
      );
      const user = userEvent.setup();
      await user.click(within(projectsSection).getByTitle("Remove from project"));

      await waitFor(() => {
        expect(adapterMocks.removeDesignFromProject).toHaveBeenCalledWith(42, 1);
      });
    });

    it("disables the Add button while no project is selected", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const projectsSection = element(
        screen.getByText("Projects").closest(".route-card"),
        "Expected the Projects card to exist."
      );
      expect(within(projectsSection).getByRole("button", { name: "Add" })).toBeDisabled();
    });
  });

  describe("action buttons", () => {
    it("opens the design in the platform editor", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("Open in Editor")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Open in Editor/ }));

      await waitFor(() => {
        expect(adapterMocks.openDesignInEditor).toHaveBeenCalledWith(42);
      });
    });

    it("shows the design in the file explorer", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("Show in Explorer")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Show in Explorer/ }));

      await waitFor(() => {
        expect(adapterMocks.openDesignInExplorer).toHaveBeenCalledWith(42);
      });
    });

    it("generates a 3D preview for a design with no existing image", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Generate 3D Preview" })).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Generate 3D Preview" }));

      await waitFor(() => {
        expect(adapterMocks.renderDesign3dPreview).toHaveBeenCalledWith(42, true);
      });
      await waitFor(() => {
        expect(adapterMocks.getDesignImageDataUrl).toHaveBeenCalledWith(42);
      });
    });

    it("labels the button as Generate 2D Preview when the image is already 3D", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          imageDataUrl: "data:image/png;base64,abc",
          imageType: "3d",
        })
      );

      renderDetail();
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Generate 2D Preview" })).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Generate 2D Preview" }));

      await waitFor(() => {
        expect(adapterMocks.renderDesign3dPreview).toHaveBeenCalledWith(42, false);
      });
    });

    it("labels the button as Generate 3D Preview when the image is already 2D", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          imageDataUrl: "data:image/png;base64,abc",
          imageType: "2d",
        })
      );

      renderDetail();
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Generate 3D Preview" })).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Generate 3D Preview" }));

      await waitFor(() => {
        expect(adapterMocks.renderDesign3dPreview).toHaveBeenCalledWith(42, true);
      });
    });

    it("shows an error toast when the file explorer launch fails", async () => {
      adapterMocks.openDesignInExplorer.mockResolvedValue({
        source: "rust",
        persisted: false,
        result: { success: false },
        message: "Explorer unavailable.",
      });

      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("Show in Explorer")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Show in Explorer/ }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Explorer unavailable.", "error");
      });
    });

    it("shows an error toast when the 3D preview generation fails", async () => {
      adapterMocks.renderDesign3dPreview.mockResolvedValue({
        source: "rust",
        persisted: false,
        result: { success: false },
        message: "3D renderer failed.",
      });

      renderDetail();
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Generate 3D Preview" })).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Generate 3D Preview" }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("3D renderer failed.", "error");
      });
      // The image refresh must NOT be triggered on failure.
      expect(adapterMocks.getDesignImageDataUrl).not.toHaveBeenCalled();
    });
  });

  describe("recalculate from file", () => {
    it("calls reparseDesignFile and updates the technical data grid", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      // Initial values from the fixture
      expect(screen.getByText("120 × 80 mm")).toBeInTheDocument();
      expect(screen.getByText("10000")).toBeInTheDocument();
      expect(screen.getByText("5")).toBeInTheDocument();
      expect(screen.getByText("12")).toBeInTheDocument();

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Recalculate From File/ }));

      await waitFor(() => {
        expect(adapterMocks.reparseDesignFile).toHaveBeenCalledWith(42);
      });

      // The reactive technical grid updates instantly with fresh values
      await waitFor(() => {
        expect(screen.getByText("150 × 100 mm")).toBeInTheDocument();
      });
      expect(screen.getByText("12345")).toBeInTheDocument();
      expect(screen.getByText("6")).toBeInTheDocument();
      expect(screen.getByText("15")).toBeInTheDocument();
      expect(screen.getByText("Hoop B")).toBeInTheDocument();

      // The toast surfaced the success message
      expect(toastMock.addToast).toHaveBeenCalledWith(
        "Design metadata recalculated from file.",
        "success"
      );
    });

    it("tracks the hoop mutation for browse card sync", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Recalculate From File/ }));

      await waitFor(() => {
        expect(sessionMock.designSessionStore.trackMutation).toHaveBeenCalledWith(42, {
          hoop: "Hoop B",
        });
      });
    });

    it("shows an error toast when recalculation fails and keeps old values", async () => {
      adapterMocks.reparseDesignFile.mockResolvedValue({
        source: "rust",
        persisted: false,
        result: null,
        message: "Could not recalculate metadata: Design file not found on disk.",
      });

      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Recalculate From File/ }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith(
          "Could not recalculate metadata: Design file not found on disk.",
          "error"
        );
      });

      // The original technical values remain untouched
      expect(screen.getByText("120 × 80 mm")).toBeInTheDocument();
      expect(screen.getByText("10000")).toBeInTheDocument();
      expect(screen.getByText("5")).toBeInTheDocument();
      expect(screen.getByText("12")).toBeInTheDocument();
      expect(screen.getByText("Hoop A")).toBeInTheDocument();
    });

    it("disables the button while a recalculation is in flight", async () => {
      // Never resolve — the button stays disabled and shows Recalculating…
      adapterMocks.reparseDesignFile.mockReturnValue(new Promise(() => {}));

      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const button = screen.getByRole("button", { name: /Recalculate From File/ });
      const user = userEvent.setup();
      await user.click(button);

      await waitFor(() => {
        expect(screen.getByRole("button", { name: /Recalculating/ })).toBeDisabled();
      });
      expect(adapterMocks.reparseDesignFile).toHaveBeenCalledWith(42);
    });
  });

  describe("navigation interactions", () => {
    it("navigates back to the browse view", async () => {
      const navigateTo = vi.fn();
      renderDetail({ navigateTo });
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Back to Browse/ }));

      expect(navigateTo).toHaveBeenCalledWith("#/designs");
    });

    it("navigates to the previous browse design", async () => {
      const navigateTo = vi.fn();
      renderDetail({ detailBrowseIndex: 1, navigateTo });
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByTitle("Previous design"));

      expect(navigateTo).toHaveBeenCalledWith("#/designs/41");
    });

    it("navigates to the next browse design", async () => {
      const navigateTo = vi.fn();
      renderDetail({ detailBrowseIndex: 1, navigateTo });
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByTitle("Next design"));

      expect(navigateTo).toHaveBeenCalledWith("#/designs/43");
    });

    it("opens the print view for the current design", async () => {
      const navigateTo = vi.fn();
      renderDetail({ navigateTo });
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Print" }));

      expect(navigateTo).toHaveBeenCalledWith("#/designs/42/print");
    });
  });

  describe("delete flow", () => {
    it("opens the delete confirmation modal", async () => {
      renderDetail();
      await waitFor(() => {
        expect(screen.getByText("Delete design")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Delete design" }));

      await waitFor(() => {
        expect(
          screen.getByRole("heading", { name: "Delete selected design?" })
        ).toBeInTheDocument();
      });
    });

    it("confirms deletion, notifies the parent and navigates to the previous design", async () => {
      const navigateTo = vi.fn();
      const onDesignDeleted = vi.fn();
      renderDetail({ navigateTo, onDesignDeleted });
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Delete design" }));
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete 1 design" })).toBeInTheDocument();
      });
      await user.click(screen.getByRole("button", { name: "Delete 1 design" }));

      await waitFor(() => {
        expect(adapterMocks.bulkDeleteDesigns).toHaveBeenCalledWith([42], false);
      });
      expect(onDesignDeleted).toHaveBeenCalled();
      // Default fixture is detailBrowseIds [41,42,43], index 1 (design 42), so the
      // deleted design's previous neighbour is 41.
      expect(navigateTo).toHaveBeenCalledWith("#/designs/41");
      expect(browseSessionMock.browseSessionStore.removeDesignId).toHaveBeenCalledWith(42);
    });

    it("navigates to the next design when deleting the first design", async () => {
      const navigateTo = vi.fn();
      renderDetail({ detailBrowseIds: [42, 43], detailBrowseIndex: 0, navigateTo });
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Delete design" }));
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete 1 design" })).toBeInTheDocument();
      });
      await user.click(screen.getByRole("button", { name: "Delete 1 design" }));

      await waitFor(() => {
        expect(adapterMocks.bulkDeleteDesigns).toHaveBeenCalledWith([42], false);
      });
      // Design 42 is at index 0 with no previous neighbour, so navigate to 43.
      expect(navigateTo).toHaveBeenCalledWith("#/designs/43");
      expect(browseSessionMock.browseSessionStore.removeDesignId).toHaveBeenCalledWith(42);
    });

    it("navigates to the browse page when deleting the only design", async () => {
      const navigateTo = vi.fn();
      renderDetail({ detailBrowseIds: [42], detailBrowseIndex: 0, navigateTo });
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Delete design" }));
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete 1 design" })).toBeInTheDocument();
      });
      await user.click(screen.getByRole("button", { name: "Delete 1 design" }));

      await waitFor(() => {
        expect(adapterMocks.bulkDeleteDesigns).toHaveBeenCalledWith([42], false);
      });
      // No previous or next neighbour, so fall back to the browse page.
      expect(navigateTo).toHaveBeenCalledWith("#/designs");
      expect(browseSessionMock.browseSessionStore.removeDesignId).toHaveBeenCalledWith(42);
    });

    it("shows an error toast and does not navigate when deletion fails", async () => {
      const navigateTo = vi.fn();
      adapterMocks.bulkDeleteDesigns.mockResolvedValue({
        source: "rust",
        persisted: false,
        deleted_count: 0,
        files_trashed: 0,
        errors: ["Permission denied"],
      });

      renderDetail({ navigateTo });
      await waitFor(() => {
        expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Delete design" }));
      await waitFor(() => {
        expect(screen.getByRole("button", { name: "Delete 1 design" })).toBeInTheDocument();
      });
      await user.click(screen.getByRole("button", { name: "Delete 1 design" }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Permission denied", "error");
      });
      expect(navigateTo).not.toHaveBeenCalled();
      expect(browseSessionMock.browseSessionStore.removeDesignId).not.toHaveBeenCalled();
    });
  });

  describe("filepath and preview rendering", () => {
    it("shows the 'Preview could not be generated' banner when no data URL exists", async () => {
      renderDetail();

      await waitFor(() => {
        expect(screen.getByText(/Preview could not be generated/)).toBeInTheDocument();
      });
    });

    it("renders the preview image from the data URL", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({ imageDataUrl: "data:image/png;base64,abc" })
      );

      renderDetail();

      await waitFor(() => {
        expect(screen.getByAltText("rose-border-01.pes")).toBeInTheDocument();
      });
      expect(screen.getByAltText("rose-border-01.pes").getAttribute("src")).toBe(
        "data:image/png;base64,abc"
      );
    });

    it("toggles between Fit and Actual Size (1:1) preview modes when dimensions are present", async () => {
      const user = userEvent.setup();
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          imageDataUrl: "data:image/png;base64,abc",
          widthMm: 120,
          heightMm: 80,
        })
      );

      renderDetail();

      await waitFor(() => {
        expect(screen.getByTestId("preview-mode-toggle")).toBeInTheDocument();
      });

      const toggleBtn = screen.getByTestId("preview-mode-toggle");
      expect(toggleBtn).toHaveTextContent("Actual Size (1:1)");
      expect(screen.getByTestId("design-preview-image-fit")).toBeInTheDocument();
      expect(screen.queryByTestId("preview-actual-size-badge")).not.toBeInTheDocument();

      // Click to switch to Actual Size
      await user.click(toggleBtn);

      expect(toggleBtn).toHaveTextContent("Fit to Frame");
      expect(screen.getByTestId("preview-actual-size-badge")).toHaveTextContent(
        "120 × 80 mm (1:1)"
      );
      const actualImg = screen.getByTestId("design-preview-image-actual");
      expect(actualImg).toBeInTheDocument();
      expect(actualImg.getAttribute("style")).toContain("width: 120mm");
      expect(actualImg.getAttribute("style")).toContain("height: 80mm");
      expect(screen.getByTestId("design-preview-actual-container")).toBeInTheDocument();

      // Click again to toggle back to Fit
      await user.click(toggleBtn);
      expect(toggleBtn).toHaveTextContent("Actual Size (1:1)");
      expect(screen.queryByTestId("preview-actual-size-badge")).not.toBeInTheDocument();
      expect(screen.getByTestId("design-preview-image-fit")).toBeInTheDocument();
    });

    it("does not render preview mode toggle when design dimensions are zero or missing", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          imageDataUrl: "data:image/png;base64,abc",
          widthMm: null,
          heightMm: 0,
        })
      );

      renderDetail();

      await waitFor(() => {
        expect(screen.getByTestId("design-preview-image-fit")).toBeInTheDocument();
      });

      expect(screen.queryByTestId("preview-mode-toggle")).not.toBeInTheDocument();
    });

    it("renders the file path permanently", async () => {
      renderDetail();

      await waitFor(() => {
        expect(screen.getByText("C:/designs/rose-border-01.pes")).toBeInTheDocument();
      });
      expect(screen.getByText("File Path")).toBeInTheDocument();
      expect(screen.queryByText("Show file path")).not.toBeInTheDocument();
    });
  });

  describe("mutation failure paths", () => {
    it("shows an error toast when the rating update fails to persist", async () => {
      adapterMocks.setDesignRating.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Rating update failed.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "3 stars" }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Rating update failed.", "error");
      });
      expect(sessionMock.designSessionStore.trackMutation).not.toHaveBeenCalled();
    });

    it("shows an error toast when the stitched toggle fails to persist", async () => {
      adapterMocks.setDesignStitched.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Could not update stitched status.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Stitched/ }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith(
          "Could not update stitched status.",
          "error"
        );
      });
      expect(sessionMock.designSessionStore.trackMutation).not.toHaveBeenCalled();
    });

    it("shows an error toast when the image verification toggle fails to persist", async () => {
      adapterMocks.setDesignVerification.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Could not update verification.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Image Unverified/ }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Could not update verification.", "error");
      });
      expect(sessionMock.designSessionStore.trackMutation).not.toHaveBeenCalled();
    });

    it("shows an error toast when the stitching verification toggle fails to persist", async () => {
      adapterMocks.setDesignVerification.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Could not update verification.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Stitching Unverified/ }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Could not update verification.", "error");
      });
      expect(sessionMock.designSessionStore.trackMutation).not.toHaveBeenCalled();
    });

    it("shows an error toast when adding to a project fails to persist", async () => {
      adapterMocks.addDesignToProject.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Could not add to project.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      const projectsSection = element(
        screen.getByText("Projects").closest(".route-card"),
        "Expected the Projects card to exist."
      );
      const user = userEvent.setup();
      await user.selectOptions(within(projectsSection).getByRole("combobox"), "2");
      await user.click(within(projectsSection).getByRole("button", { name: "Add" }));

      await waitFor(() => {
        expect(adapterMocks.addDesignToProject).toHaveBeenCalledWith(42, 2);
        expect(toastMock.addToast).toHaveBeenCalledWith("Could not add to project.", "error");
      });
      expect(sessionMock.designSessionStore.trackMutation).not.toHaveBeenCalled();
    });

    it("shows an error toast when removing from a project fails to persist", async () => {
      adapterMocks.removeDesignFromProject.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Could not remove from project.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      const projectsSection = element(
        screen.getByText("Projects").closest(".route-card"),
        "Expected the Projects card to exist."
      );
      const user = userEvent.setup();
      await user.click(within(projectsSection).getByTitle("Remove from project"));

      await waitFor(() => {
        expect(adapterMocks.removeDesignFromProject).toHaveBeenCalledWith(42, 1);
        expect(toastMock.addToast).toHaveBeenCalledWith("Could not remove from project.", "error");
      });
      expect(sessionMock.designSessionStore.trackMutation).not.toHaveBeenCalled();
    });

    it("shows an error toast when opening the editor fails", async () => {
      adapterMocks.openDesignInEditor.mockResolvedValue({
        source: "rust",
        persisted: true,
        result: { success: false },
        message: "Could not open editor.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("Open in Editor")).toBeInTheDocument());

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: /Open in Editor/ }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Could not open editor.", "error");
      });
    });

    it("shows an error toast when the verification update after tag removal fails", async () => {
      adapterMocks.setDesignVerification.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Verification update failed.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("Floral")).toBeInTheDocument());

      const floralPill = element(
        screen.getByText("Floral").closest("span.group"),
        "Expected the Floral pill to exist."
      );
      const user = userEvent.setup();
      await user.click(within(floralPill).getByTitle("Remove tag"));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Verification update failed.", "error");
      });
    });

    it("shows an error toast when saving notes fails", async () => {
      adapterMocks.updateDesignMetadata.mockResolvedValue({
        source: "rust",
        persisted: false,
        design_id: 42,
        message: "Could not save notes.",
      });
      renderDetail();
      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      const notes = screen.getByPlaceholderText("Add notes about this design...");
      const user = userEvent.setup();
      await user.type(notes, "Updated notes.");
      await user.click(screen.getByRole("button", { name: "Save Notes" }));

      await waitFor(() => {
        expect(toastMock.addToast).toHaveBeenCalledWith("Could not save notes.", "error");
      });
      expect(sessionMock.designSessionStore.trackMutation).not.toHaveBeenCalled();
    });
  });

  describe("missing optional fields", () => {
    it("renders fallback values for missing technical fields", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          hoop: null,
          dateAdded: null,
          widthMm: null,
          heightMm: null,
          stitchCount: null,
          colorCount: null,
          colorChangeCount: null,
          designer: null,
          designerId: null,
          source: null,
          sourceId: null,
          rating: null,
          isStitched: false,
          tags: [],
          projects: [],
          availableProjects: [],
          allTags: [],
        })
      );

      renderDetail();

      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      // Hoop and Date Added fall back to "Unknown"; Dimensions/Stitches/Colours to "?".
      expect(screen.getAllByText("Unknown").length).toBeGreaterThan(0);
      expect(screen.getAllByText("?").length).toBeGreaterThan(0);

      // Empty tags/projects/available-projects show their empty-state placeholders.
      expect(screen.getByText("No tags assigned.")).toBeInTheDocument();
      expect(screen.getByText("Not assigned to any projects.")).toBeInTheDocument();
      expect(screen.queryByRole("button", { name: "Add" })).not.toBeInTheDocument();
    });

    it("saves with null designer/source when cleared and no option lists present", async () => {
      adapterMocks.updateDesignMetadata.mockResolvedValue({
        source: "rust",
        persisted: true,
        design_id: 42,
        message: "Design updated.",
      });
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          designer: null,
          designerId: null,
          source: null,
          sourceId: null,
          designers: undefined,
          sources: undefined,
        })
      );
      renderDetail();
      await waitFor(() => expect(screen.getByText("rose-border-01.pes")).toBeInTheDocument());

      const notes = screen.getByPlaceholderText("Add notes about this design...");
      const user = userEvent.setup();
      await user.clear(notes);
      await user.type(notes, "Updated notes.");
      await user.click(screen.getByRole("button", { name: "Save Notes" }));

      await waitFor(() => {
        expect(adapterMocks.updateDesignMetadata).toHaveBeenCalledWith(42, {
          notes: "Updated notes.",
          designer_id: null,
          source_id: null,
          hoop_id: 1,
        });
      });
    });

    it("renders an inline preview and Unknown fallbacks when the design has an image but no filename", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          filename: null,
          filepath: null,
          imageDataUrl: "data:image/png;base64,AAAA",
        })
      );
      renderDetail();
      await waitFor(() => expect(screen.getByAltText("Design preview")).toBeInTheDocument());
      // Filename and filepath both fall back to "Unknown".
      expect(screen.getAllByText("Unknown").length).toBeGreaterThanOrEqual(2);
    });
  });

  describe("master files and paired designs", () => {
    it("renders master-only banner and Open in Editor button for standalone master design", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          filename: "solo.eof",
          filepath: "solo.eof",
          isMasterOnly: true,
          imageDataUrl: null,
        })
      );
      renderDetail();

      await waitFor(() => expect(screen.getAllByText("solo.eof").length).toBeGreaterThanOrEqual(1));
      expect(screen.getByTestId("design-master-only-banner")).toBeInTheDocument();
      expect(
        screen.getByText("Export to a machine stitch format to generate preview and stitch data.")
      ).toBeInTheDocument();
      expect(screen.getByText("Open in Editor")).toBeInTheDocument();
    });

    it("renders paired master outline path and both Open Master File and Open Stitch File action buttons in priority order", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          filename: "flower.pes",
          filepath: "flower.pes",
          masterFilepath: "flower.eof",
          isMasterOnly: false,
          imageDataUrl: "data:image/png;base64,AAAA",
        })
      );
      renderDetail();

      await waitFor(() =>
        expect(screen.getAllByText("flower.pes").length).toBeGreaterThanOrEqual(1)
      );
      expect(screen.getByText("Master File Path")).toBeInTheDocument();
      expect(screen.getByText("flower.eof")).toBeInTheDocument();
      expect(screen.getByText("Open Master File")).toBeInTheDocument();
      expect(screen.getByText("Open Stitch File")).toBeInTheDocument();
    });

    it("renders design exceeds hoop banner when previewError is design_exceeds_hoop", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          filename: "27-25.pes",
          filepath: "27-25.pes",
          isMasterOnly: false,
          previewError: "design_exceeds_hoop",
          imageDataUrl: null,
        })
      );
      renderDetail();

      await waitFor(() =>
        expect(screen.getAllByText("27-25.pes").length).toBeGreaterThanOrEqual(1)
      );
      expect(screen.getByTestId("design-exceeds-hoop-banner")).toBeInTheDocument();
      expect(screen.getByText("Design Exceeds Hoop Area")).toBeInTheDocument();
      expect(
        screen.getByText(/This design exceeds the hoop size saved in your embroidery software/i)
      ).toBeInTheDocument();
    });

    it("calls openDesignMasterInEditor when clicking Open Master File", async () => {
      adapterMocks.openDesignMasterInEditor.mockResolvedValue({
        source: "rust",
        persisted: true,
        result: { success: true },
        message: "Opened master file in editor.",
      });
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          id: 42,
          filename: "flower.pes",
          filepath: "flower.pes",
          masterFilepath: "flower.eof",
          isMasterOnly: false,
        })
      );
      renderDetail();

      await waitFor(() => expect(screen.getByText("Open Master File")).toBeInTheDocument());

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Open Master File" }));

      await waitFor(() => {
        expect(adapterMocks.openDesignMasterInEditor).toHaveBeenCalledWith(42);
        expect(toastMock.addToast).toHaveBeenCalledWith("Opened master file in editor.", "success");
      });
    });

    it("calls openDesignInEditor when clicking Open Stitch File on paired design", async () => {
      adapterMocks.openDesignInEditor.mockResolvedValue({
        source: "rust",
        persisted: true,
        result: { success: true },
        message: "Opened stitch file in editor.",
      });
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          id: 42,
          filename: "flower.pes",
          filepath: "flower.pes",
          masterFilepath: "flower.eof",
          isMasterOnly: false,
        })
      );
      renderDetail();

      await waitFor(() => expect(screen.getByText("Open Stitch File")).toBeInTheDocument());

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Open Stitch File" }));

      await waitFor(() => {
        expect(adapterMocks.openDesignInEditor).toHaveBeenCalledWith(42);
        expect(toastMock.addToast).toHaveBeenCalledWith("Opened stitch file in editor.", "success");
      });
    });

    it("renders Check Folder for Stitch Files button on master-only design", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          id: 55,
          filename: "daisy.eof",
          filepath: "daisy.eof",
          masterFilepath: "daisy.eof",
          isMasterOnly: true,
        })
      );
      renderDetail();

      await waitFor(() => {
        expect(screen.getByTestId("check-folder-stitch-files-action-btn")).toBeInTheDocument();
        expect(
          screen.queryByTestId("check-folder-stitch-files-banner-btn")
        ).not.toBeInTheDocument();
      });
    });

    it("renders prioritized format badges and opens specific file in editor", async () => {
      adapterMocks.openDesignFileInEditor.mockResolvedValue({
        source: "rust",
        persisted: true,
        result: { success: true },
        message: "Opened rose-border-01.jef in editor.",
      });

      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          id: 42,
          filename: "rose-border-01.pes",
          filepath: "C:/designs/rose-border-01.pes",
          masterFilepath: "C:/designs/rose-border-01.eof",
          isMasterOnly: false,
          files: [
            {
              id: 101,
              designId: 42,
              fileType: "master",
              extension: "eof",
              filename: "rose-border-01.eof",
              filepath: "C:/designs/rose-border-01.eof",
              isPrimary: false,
              stitchCount: null,
            },
            {
              id: 102,
              designId: 42,
              fileType: "stitch",
              extension: "pes",
              filename: "rose-border-01.pes",
              filepath: "C:/designs/rose-border-01.pes",
              isPrimary: true,
              stitchCount: 10000,
            },
            {
              id: 103,
              designId: 42,
              fileType: "stitch",
              extension: "jef",
              filename: "rose-border-01.jef",
              filepath: "C:/designs/rose-border-01.jef",
              isPrimary: false,
              stitchCount: 9950,
            },
          ],
        })
      );
      renderDetail();

      await waitFor(() => {
        expect(screen.getByTestId("open-format-eof-btn")).toBeInTheDocument();
        expect(screen.getByTestId("open-format-pes-btn")).toBeInTheDocument();
        expect(screen.getByTestId("open-format-jef-btn")).toBeInTheDocument();
      });

      expect(screen.getByTestId("open-format-eof-btn")).toHaveTextContent("Master (EOF)");
      expect(screen.getByTestId("open-format-pes-btn")).toHaveTextContent("PES");
      expect(screen.getByTestId("open-format-jef-btn")).toHaveTextContent("JEF");
      expect(screen.getByTestId("open-format-jef-btn")).toHaveAttribute(
        "title",
        expect.stringContaining("9,950 stitches")
      );

      const user = userEvent.setup();
      await user.click(screen.getByTestId("open-format-jef-btn"));

      await waitFor(() => {
        expect(adapterMocks.openDesignFileInEditor).toHaveBeenCalledWith(103);
        expect(toastMock.addToast).toHaveBeenCalledWith(
          "Opened rose-border-01.jef in editor.",
          "success"
        );
      });

      // Verify single Show in Explorer button is present
      expect(screen.getByTestId("show-in-explorer-btn")).toBeInTheDocument();
    });

    it("calls scanFolderForStitchFiles and refreshes design when files are paired", async () => {
      adapterMocks.scanFolderForStitchFiles.mockResolvedValue({
        source: "rust",
        persisted: true,
        result: {
          folder: "Flowers",
          scannedCount: 2,
          pairedCount: 1,
          currentDesignPaired: true,
          message: "Linked 1 master design with its stitch file in 'Flowers'.",
        },
        message: "Linked 1 master design with its stitch file in 'Flowers'.",
      });

      adapterMocks.getDesignDetail
        .mockResolvedValueOnce(
          detailResponse({
            id: 55,
            filename: "daisy.eof",
            filepath: "daisy.eof",
            masterFilepath: "daisy.eof",
            isMasterOnly: true,
          })
        )
        .mockResolvedValueOnce(
          detailResponse({
            id: 55,
            filename: "daisy.pes",
            filepath: "daisy.pes",
            masterFilepath: "daisy.eof",
            isMasterOnly: false,
          })
        );

      renderDetail();

      await waitFor(() => {
        expect(screen.getByTestId("check-folder-stitch-files-action-btn")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByTestId("check-folder-stitch-files-action-btn"));

      await waitFor(() => {
        expect(adapterMocks.scanFolderForStitchFiles).toHaveBeenCalledWith(55);
        expect(toastMock.addToast).toHaveBeenCalledWith(
          "Linked 1 master design with its stitch file in 'Flowers'.",
          "success"
        );
      });
    });

    it("displays info toast when no matching stitch files are found", async () => {
      adapterMocks.scanFolderForStitchFiles.mockResolvedValue({
        source: "rust",
        persisted: true,
        result: {
          folder: "Flowers",
          scannedCount: 0,
          pairedCount: 0,
          currentDesignPaired: false,
          message: "No matching stitch files found in 'Flowers' for unlinked master designs.",
        },
        message: "No matching stitch files found in 'Flowers' for unlinked master designs.",
      });

      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          id: 55,
          filename: "daisy.eof",
          filepath: "daisy.eof",
          masterFilepath: "daisy.eof",
          isMasterOnly: true,
        })
      );

      renderDetail();

      await waitFor(() => {
        expect(screen.getByTestId("check-folder-stitch-files-action-btn")).toBeInTheDocument();
      });

      const user = userEvent.setup();
      await user.click(screen.getByTestId("check-folder-stitch-files-action-btn"));

      await waitFor(() => {
        expect(adapterMocks.scanFolderForStitchFiles).toHaveBeenCalledWith(55);
        expect(toastMock.addToast).toHaveBeenCalledWith(
          "No matching stitch files found in 'Flowers' for unlinked master designs.",
          "info"
        );
      });
    });
  });

  describe("design archiving", () => {
    it("renders Archived badge and unarchive button for archived designs and toggles archive status", async () => {
      adapterMocks.getDesignDetail.mockResolvedValue(
        detailResponse({
          id: 42,
          filename: "vintage.pes",
          isArchived: true,
        })
      );
      adapterMocks.setDesignArchived.mockResolvedValue({
        source: "rust",
        persisted: true,
        design_id: 42,
        is_archived: false,
        message: "Design unarchived.",
      });

      renderDetail();

      await waitFor(() => {
        expect(screen.getByTestId("detail-archived-badge")).toHaveTextContent("Archived");
      });

      const archiveBtn = screen.getByTestId("detail-archive-btn");
      expect(archiveBtn).toHaveTextContent("Unarchive design");

      const user = userEvent.setup();
      await user.click(archiveBtn);

      await waitFor(() => {
        expect(adapterMocks.setDesignArchived).toHaveBeenCalledWith(42, false);
        expect(toastMock.addToast).toHaveBeenCalledWith("Design unarchived.", "success");
      });
    });
  });
});
