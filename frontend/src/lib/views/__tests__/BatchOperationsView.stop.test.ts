// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import "@testing-library/jest-dom/vitest";
import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, waitFor } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import BatchOperationsView from "../BatchOperationsView.svelte";
import { resetBusy } from "../../stores/busyStore.js";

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

// Mock the toast store — the view calls addToast() on every run.
const toastMock = vi.hoisted(() => ({ addToast: vi.fn() }));
vi.mock("../../stores/toastStore.js", () => toastMock);

// The view installs a backfill-progress listener on mount. Provide a benign
// mock so it resolves cleanly and never touches real Tauri internals in jsdom.
vi.mock("@tauri-apps/api/event", () => ({
  listen: () => Promise.resolve(() => {}),
}));

const viewModel = () => ({
  source: "rust",
  model: {
    has_google_api_key: true,
    ai_vision_auto: false,
    ai_batch_size: "",
    ai_delay: "",
    import_commit_batch_size: "",
    default_batch_size: 100,
    default_commit_every: 100,
    default_workers: 4,
  },
});

describe("BatchOperationsView stop behaviour", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    resetBusy();
    adapterMocks.getBatchOperationsViewModel.mockResolvedValue(viewModel());
    adapterMocks.getBackfillLogEntries.mockResolvedValue({
      source: "rust",
      entries: [],
    });
    adapterMocks.countTaggingCandidates.mockResolvedValue({
      source: "rust",
      action: "tag_untagged",
      counts: { total_count: 12, unverified_count: 10, verified_count: 2 },
    });
    adapterMocks.stopUnifiedBackfill.mockResolvedValue({
      source: "rust",
      status: "stopping",
    });
  });

  /**
   * Renders the view and starts a never-resolving backfill so the Run button
   * enters its in-flight state.
   */
  async function startInFlightRun() {
    adapterMocks.runUnifiedBackfill.mockReturnValue(new Promise(() => {}));
    render(BatchOperationsView);

    const user = userEvent.setup();
    await screen.findByRole("radio", { name: /Apply file & folder rules/i });
    await user.click(screen.getByRole("button", { name: "Review & Start Image Tagging" }));
    await user.click(screen.getByRole("button", { name: "Start Tagging" }));

    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Getting ready for tagging" })).toBeDisabled();
    });
  }

  it("disables Run and enables Stop while a backfill is in flight", async () => {
    await startInFlightRun();

    expect(screen.getByRole("button", { name: "Getting ready for tagging" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Stop" })).not.toBeDisabled();
  });

  it("requests a stop via stopUnifiedBackfill, changes label to Stopping..., and disables button", async () => {
    await startInFlightRun();

    const user = userEvent.setup();
    const stopButton = screen.getByRole("button", { name: "Stop" });
    await user.click(stopButton);

    await waitFor(() => {
      expect(adapterMocks.stopUnifiedBackfill).toHaveBeenCalledTimes(1);
    });
    expect(toastMock.addToast).toHaveBeenCalledWith("Stop requested.", "info");

    const stoppingButton = screen.getByRole("button", { name: "Stopping..." });
    expect(stoppingButton).toBeInTheDocument();
    expect(stoppingButton).toBeDisabled();
  });

  it("shows an error toast when the stop request fails and re-enables the Stop button", async () => {
    adapterMocks.stopUnifiedBackfill.mockRejectedValue(new Error("stop failed"));
    await startInFlightRun();

    const user = userEvent.setup();
    await user.click(screen.getByRole("button", { name: "Stop" }));

    await waitFor(() => {
      expect(toastMock.addToast).toHaveBeenCalledWith(
        "Stop request failed: Error: stop failed",
        "error"
      );
    });

    const stopButton = screen.getByRole("button", { name: "Stop" });
    expect(stopButton).toBeInTheDocument();
    expect(stopButton).not.toBeDisabled();
  });
});
