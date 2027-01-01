// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import "@testing-library/jest-dom/vitest";
import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, waitFor } from "@testing-library/svelte";
import BatchOperationsView from "../BatchOperationsView.svelte";

// ---------------------------------------------------------------------------
// Mock the command adapter — prevents real Tauri `invoke` calls.
// ---------------------------------------------------------------------------
const adapterMocks = vi.hoisted(() => ({
  getBatchOperationsViewModel: vi.fn(),
  runUnifiedBackfill: vi.fn(),
  stopUnifiedBackfill: vi.fn(),
  getBackfillLogEntries: vi.fn(),
  runStitchingBackfill: vi.fn(),
  countTaggingCandidates: vi.fn(),
}));

vi.mock("../../api/commandAdapter", () => adapterMocks);

// Mock the toast store — the view calls addToast() on mount.
const toastMock = vi.hoisted(() => ({ addToast: vi.fn() }));
vi.mock("../../stores/toastStore.js", () => toastMock);

// The view installs a backfill-progress listener on mount. Provide a benign
// mock so it resolves cleanly and never touches real Tauri internals in jsdom.
vi.mock("@tauri-apps/api/event", () => ({
  listen: () => Promise.resolve(() => {}),
}));

/** Helper that constructs the tagging actions view model returned by the adapter. */
const viewModel = (overrides = {}) => ({
  source: "rust",
  model: {
    has_google_api_key: false,
    ai_vision_auto: false,
    ai_batch_size: "",
    ai_delay: "",
    import_commit_batch_size: "",
    default_batch_size: 100,
    default_commit_every: 100,
    default_workers: 4,
    ...overrides,
  },
});

function configureMocks(overrides = {}) {
  vi.clearAllMocks();
  adapterMocks.getBatchOperationsViewModel.mockResolvedValue(viewModel(overrides));
  adapterMocks.getBackfillLogEntries.mockResolvedValue({
    source: "rust",
    entries: [],
  });
  adapterMocks.countTaggingCandidates.mockResolvedValue({
    source: "rust",
    action: "tag_untagged",
    counts: { total_count: 12, unverified_count: 10, verified_count: 2 },
  });
}

describe("BatchOperationsView mount behaviour", () => {
  beforeEach(() => configureMocks());

  it("loads the view model, backfill log, and scope counts on mount", async () => {
    render(BatchOperationsView);

    await waitFor(() => {
      expect(adapterMocks.getBatchOperationsViewModel).toHaveBeenCalledTimes(1);
    });
    await waitFor(() => {
      expect(adapterMocks.getBackfillLogEntries).toHaveBeenCalledTimes(1);
    });
    await waitFor(() => {
      expect(adapterMocks.countTaggingCandidates).toHaveBeenCalledTimes(5);
    });
  });

  it("shows the no-API-key notice and info toast when no key is set", async () => {
    render(BatchOperationsView);

    expect(await screen.findByText(/No Google API key is configured in/)).toBeInTheDocument();
    const settingsLinks = screen.getAllByRole("link", { name: "Settings" });
    expect(settingsLinks.some((l) => l.getAttribute("href") === "#/admin/system/settings")).toBe(
      true
    );
    await waitFor(() => {
      expect(toastMock.addToast).toHaveBeenCalledWith(
        "No Google API key set. AI tagging actions will be skipped.",
        "info"
      );
    });
  });

  it("shows the API-key notice and info toast when a key is set", async () => {
    configureMocks({ has_google_api_key: true });
    render(BatchOperationsView);

    expect(
      await screen.findByText(/API key detected — AI tagging actions are available\./)
    ).toBeInTheDocument();
    await waitFor(() => {
      expect(toastMock.addToast).toHaveBeenCalledWith(
        "API key detected. AI tagging actions are available.",
        "info"
      );
    });
  });

  it("shows an error toast when the view model fails to load", async () => {
    adapterMocks.getBatchOperationsViewModel.mockRejectedValue(new Error("no backend"));
    render(BatchOperationsView);

    await waitFor(() => {
      expect(toastMock.addToast).toHaveBeenCalledWith(
        "Could not load tagging action defaults: Error: no backend",
        "error"
      );
    });
  });
});

describe("BatchOperationsView initial render", () => {
  beforeEach(() => configureMocks());

  it("renders the page title and subtitle", () => {
    render(BatchOperationsView);

    expect(screen.getByRole("heading", { name: "Batch Operations" })).toBeInTheDocument();
    expect(
      screen.getByText(
        /Automated AI categorisation, rule-based tagging, and library file maintenance\./
      )
    ).toBeInTheDocument();
  });

  it("renders the Goal / Scope / Merge workflow with sensible defaults", async () => {
    render(BatchOperationsView);

    await waitFor(() => {
      expect(screen.getByRole("radio", { name: /Apply file & folder rules/i })).toBeChecked();
    });
    expect(screen.getByRole("radio", { name: /Untagged designs only/ })).toBeChecked();
    expect(screen.getByRole("radio", { name: /Add new tags only/i })).toBeChecked();
  });

  it("disables Gemini Vision goals when no API key is set", async () => {
    render(BatchOperationsView);

    await waitFor(() => {
      expect(screen.getByRole("radio", { name: /Enrich with Gemini Vision/i })).toBeDisabled();
    });
    expect(screen.getByRole("radio", { name: /Full re-scan/i })).toBeDisabled();
  });

  it("enables the Run button when ready (a default action is always selected)", async () => {
    render(BatchOperationsView);

    await waitFor(() => {
      expect(
        screen.getByRole("button", { name: "Review & Start Image Tagging" })
      ).not.toBeDisabled();
    });
    expect(screen.getByRole("button", { name: "Stop" })).toBeDisabled();
  });
});
