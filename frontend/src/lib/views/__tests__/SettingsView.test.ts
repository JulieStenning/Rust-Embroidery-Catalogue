// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import "@testing-library/jest-dom/vitest";
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/svelte";
import { tick } from "svelte";
import { resetBusy, beginBusy, endBusy } from "../../stores/busyStore.js";
import SettingsView from "../SettingsView.svelte";
import type { SettingsViewModel, DbStats } from "../../types/ipc";

// ---------------------------------------------------------------------------
// Mock the command adapter and toast store so all logic branches can be driven
// from the test.
// ---------------------------------------------------------------------------
const getSettingsViewModelMock = vi.hoisted(() => vi.fn());
const saveSettingsMock = vi.hoisted(() => vi.fn());
const browseSettingsDataRootMock = vi.hoisted(() => vi.fn());
const setConfiguredDataRootMock = vi.hoisted(() => vi.fn());
const restartApplicationMock = vi.hoisted(() => vi.fn());
const startCatalogueStorageMigrationMock = vi.hoisted(() => vi.fn());
const cancelCatalogueStorageMigrationMock = vi.hoisted(() => vi.fn());
const listenCatalogueStorageMigrationProgressMock = vi.hoisted(() => vi.fn());
const getDbStatsMock = vi.hoisted(() => vi.fn());
const compactDatabaseMock = vi.hoisted(() => vi.fn());
const openLogFolderMock = vi.hoisted(() => vi.fn());
const listGeminiModelsMock = vi.hoisted(() => vi.fn());
const testGeminiModelMock = vi.hoisted(() => vi.fn());
const runDatabaseBackupMock = vi.hoisted(() => vi.fn());
const addToastMock = vi.hoisted(() => vi.fn());

vi.mock("../../api/commandAdapter", () => ({
  getSettingsViewModel: getSettingsViewModelMock,
  saveSettings: saveSettingsMock,
  browseSettingsDataRoot: browseSettingsDataRootMock,
  setConfiguredDataRoot: setConfiguredDataRootMock,
  restartApplication: restartApplicationMock,
  startCatalogueStorageMigration: startCatalogueStorageMigrationMock,
  cancelCatalogueStorageMigration: cancelCatalogueStorageMigrationMock,
  listenCatalogueStorageMigrationProgress: listenCatalogueStorageMigrationProgressMock,
  getDbStats: getDbStatsMock,
  compactDatabase: compactDatabaseMock,
  openLogFolder: openLogFolderMock,
  listGeminiModels: listGeminiModelsMock,
  testGeminiModel: testGeminiModelMock,
}));

vi.mock("../../api/backupAdapter", () => ({
  runDatabaseBackup: runDatabaseBackupMock,
}));

vi.mock("../../stores/toastStore.js", () => ({
  addToast: addToastMock,
}));

// ---------------------------------------------------------------------------
// Helpers & Fixtures
// ---------------------------------------------------------------------------
const defaultModel: SettingsViewModel = {
  preview_3d_profile: "balanced",
  google_api_key: "AIza-SY-Key",
  has_google_api_key: true,
  ai_batch_size: "100",
  ai_delay: "6.0",
  ai_gemini_model: "",
  ai_commit_every: "",
  ai_workers: "",
  ai_free_tier: false,
  import_last_browse_folder: "",
  enabled_master_formats: "",
  preferred_stitch_format: "pes",
  zip_alphabets: false,
  can_configure_data_root: true,
  data_root: "D:\\EmbroideryData",
  library_root: "D:\\EmbroideryData\\MachineEmbroideryDesigns",
  database_path: "D:\\EmbroideryData\\catalogue.db",
  log_folder: "D:\\EmbroideryData\\logs",
  app_mode: "development",
  ai_tagging_help_url: "#/help",
  db_idle_check_interval_secs: "1800",
};

const defaultStats: DbStats = {
  file_size_bytes: 5000000,
  page_count: 500,
  freelist_count: 100,
  page_size: 4096,
  free_ratio: 0.2,
  reclaimable_bytes: 1000000,
  near_fat32_limit: false,
};

function mockSettings(model: Partial<SettingsViewModel> = defaultModel) {
  getSettingsViewModelMock.mockResolvedValue({ model, source: "rust" });
}

function mockDbStats(stats: DbStats | null = defaultStats) {
  getDbStatsMock.mockResolvedValue({ stats, source: "rust" });
}

function renderView() {
  return render(SettingsView);
}

async function waitForSettingsLoaded() {
  await waitFor(() => {
    expect(getSettingsViewModelMock).toHaveBeenCalled();
  });
  await tick();
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------
describe("SettingsView.svelte", () => {
  beforeEach(() => {
    // Some earlier cases (e.g. the never-resolving "Compacting…" test) leave the
    // process-global busy store locked, which disables the header Save button for
    // later cases. Reset it so the dirty-state assertions are reliable.
    resetBusy();
    vi.clearAllMocks();
    addToastMock.mockClear();
    mockSettings();
    mockDbStats();
    openLogFolderMock.mockResolvedValue({ success: true });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  // -- Loading -------------------------------------------------------------

  it("renders the loading indicator while settings are still loading", () => {
    getSettingsViewModelMock.mockReturnValue(new Promise(() => {}));

    renderView();

    expect(screen.getByText("Loading settings...")).toBeInTheDocument();
    expect(screen.getByText("Application Settings")).toBeInTheDocument();
    expect(screen.getByTestId("settings-guide-link")).toHaveAttribute(
      "href",
      "#/about/document/settings-guide"
    );
  });

  it("loads settings on mount and renders every model field", async () => {
    renderView();

    await waitForSettingsLoaded();

    expect(screen.queryByText("Loading settings...")).not.toBeInTheDocument();

    expect(screen.getByLabelText("API key")).toHaveValue("AIza-SY-Key");
    // Number inputs report numeric values in jsdom.
    expect(screen.getByLabelText(/AI tagging batch size/)).toHaveValue(100);
    expect(screen.getByLabelText(/Delay between Gemini calls/)).toHaveValue(6.0);
    expect(screen.getByLabelText(/Database health check interval/)).toHaveValue(1800);

    const dataRootInput = screen.getByLabelText("Catalogue data location");
    expect(dataRootInput).toHaveValue("D:\\EmbroideryData\\MachineEmbroideryDesigns");
    expect(screen.getByRole("button", { name: "Browse…" })).toBeInTheDocument();
    expect(screen.getByText("D:\\EmbroideryData\\logs")).toBeInTheDocument();
    expect(screen.getByText("D:\\EmbroideryData\\catalogue.db")).toBeInTheDocument();
    expect(screen.getByText("D:\\EmbroideryData")).toBeInTheDocument();

    // Storage grid rendered from db stats.
    expect(screen.getByText("4.8 MB")).toBeInTheDocument();
    expect(screen.getByText("977 KB")).toBeInTheDocument();
  });

  it("shows an error toast when loading settings fails", async () => {
    getSettingsViewModelMock.mockRejectedValue(new Error("boom"));

    renderView();

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith("Could not load settings: Error: boom", "error");
    });
  });

  it("logs to console when database stats fail to load", async () => {
    const infoSpy = vi.spyOn(console, "info").mockImplementation(() => {});
    getDbStatsMock.mockRejectedValue(new Error("db busy"));

    renderView();

    await waitFor(() => {
      expect(infoSpy).toHaveBeenCalled();
    });

    infoSpy.mockRestore();
  });

  it("renders the Open Folder button for the log directory and calls openLogFolder on click", async () => {
    openLogFolderMock.mockResolvedValue({ success: true });
    renderView();

    await waitForSettingsLoaded();

    const openLogBtn = screen.getByTestId("settings-open-log-folder-button");
    expect(openLogBtn).toBeInTheDocument();
    expect(openLogBtn).toHaveTextContent("Open Folder");

    await fireEvent.click(openLogBtn);

    expect(openLogFolderMock).toHaveBeenCalledTimes(1);
  });

  it("shows an error toast if opening the log folder fails", async () => {
    openLogFolderMock.mockResolvedValue({ success: false, error: "Failed to open Explorer" });
    renderView();

    await waitForSettingsLoaded();

    const openLogBtn = screen.getByTestId("settings-open-log-folder-button");
    await fireEvent.click(openLogBtn);

    expect(openLogFolderMock).toHaveBeenCalledTimes(1);
    expect(addToastMock).toHaveBeenCalledWith("Failed to open Explorer", "error");
  });

  it("applies fallback defaults and hides data-root controls when the model is empty", async () => {
    mockSettings({});
    mockDbStats(null);

    renderView();

    await waitForSettingsLoaded();

    // Fallback defaults applied from the empty model.
    expect(screen.getByLabelText("API key")).toHaveValue("");
    expect(screen.getByLabelText(/Database health check interval/)).toHaveValue(1800);

    // can_configure_data_root is false → browse input hidden, dev-mode note shown.
    expect(screen.queryByRole("button", { name: "Browse…" })).not.toBeInTheDocument();
    expect(screen.getByText(/In development mode this location follows/)).toBeInTheDocument();

    // No API key → "leave blank" hint.
    expect(
      screen.getByText(/Leave this blank if you only want File & Folder Rules tagging/)
    ).toBeInTheDocument();

    // dbStats null → "unavailable" message.
    expect(screen.getByText("Database statistics unavailable.")).toBeInTheDocument();
  });

  // -- API key visibility & notices ----------------------------------------

  it("toggles the API key input between password and text", async () => {
    renderView();

    await waitForSettingsLoaded();

    const toggle = screen.getByRole("button", { name: "Show or hide API key" });
    const input = screen.getByLabelText("API key");

    expect(input).toHaveAttribute("type", "password");
    expect(toggle).toHaveAttribute("aria-pressed", "false");
    expect(toggle).toHaveTextContent("👁");

    await fireEvent.click(toggle);
    await tick();

    expect(input).toHaveAttribute("type", "text");
    expect(toggle).toHaveAttribute("aria-pressed", "true");
    expect(toggle).toHaveTextContent("🙈");

    await fireEvent.click(toggle);
    await tick();

    expect(input).toHaveAttribute("type", "password");
    expect(toggle).toHaveAttribute("aria-pressed", "false");
  });

  it("shows the saved-key hint when an API key is configured", async () => {
    renderView();

    await waitForSettingsLoaded();

    expect(screen.getByText(/A key is currently saved/)).toBeInTheDocument();
    expect(
      screen.queryByText(/Leave this blank if you only want File & Folder Rules tagging/)
    ).not.toBeInTheDocument();
  });

  it("treats a whitespace-only API key as empty", async () => {
    mockSettings({ ...defaultModel, google_api_key: "   " });

    renderView();

    await waitForSettingsLoaded();

    expect(
      screen.getByText(/Leave this blank if you only want File & Folder Rules tagging/)
    ).toBeInTheDocument();
  });

  // -- Save settings -------------------------------------------------------

  it("saves settings successfully with the current form values", async () => {
    saveSettingsMock.mockResolvedValue({
      source: "rust",
      saved: true,
      message: "All good.",
      persisted: true,
    });

    renderView();

    await waitForSettingsLoaded();

    const form = document.querySelector("form");
    if (!form) throw new Error("Settings form not found");
    await fireEvent.submit(form);

    await waitFor(() => {
      expect(saveSettingsMock).toHaveBeenCalledWith({
        google_api_key: "AIza-SY-Key",
        ai_batch_size: "100",
        ai_delay: "6.0",
        ai_gemini_model: "",
        ai_commit_every: "",
        ai_workers: "",
        ai_free_tier: false,
        enabled_master_formats: "",
        preferred_stitch_format: "pes",
        zip_alphabets: false,
        data_root: "D:\\EmbroideryData",
        db_idle_check_interval_secs: "1800",
      });
    });
    expect(addToastMock).toHaveBeenCalledWith("All good.", "success");
  });

  it("sends numeric settings as strings even after the user types a number", async () => {
    // Svelte coerces bind:value on number inputs to a number, so after typing
    // `0` into the delay field the state becomes the number 0. This regression
    // test reproduces the original IPC bug (invalid type: integer 0, expected a
    // string) and asserts the request still carries strings to Rust.
    saveSettingsMock.mockResolvedValue({
      source: "rust",
      saved: true,
      message: "All good.",
      persisted: true,
    });

    renderView();

    await waitForSettingsLoaded();

    const delayInput = screen.getByLabelText(/Delay between Gemini calls/);
    await fireEvent.input(delayInput, { target: { value: "0" } });
    await tick();

    const form = document.querySelector("form");
    if (!form) throw new Error("Settings form not found");
    await fireEvent.submit(form);

    await waitFor(() => {
      expect(saveSettingsMock).toHaveBeenCalledWith({
        google_api_key: "AIza-SY-Key",
        ai_batch_size: "100",
        ai_delay: "0",
        ai_gemini_model: "",
        ai_commit_every: "",
        ai_workers: "",
        ai_free_tier: false,
        enabled_master_formats: "",
        preferred_stitch_format: "pes",
        zip_alphabets: false,
        data_root: "D:\\EmbroideryData",
        db_idle_check_interval_secs: "1800",
      });
    });
  });

  it("sends ai_free_tier true when the free-tier checkbox is ticked", async () => {
    saveSettingsMock.mockResolvedValue({
      source: "rust",
      saved: true,
      message: "All good.",
      persisted: true,
    });

    renderView();
    await waitForSettingsLoaded();

    const freeTier = screen.getByLabelText(/free tier/i);
    await fireEvent.click(freeTier);
    await tick();

    const form = document.querySelector("form");
    if (!form) throw new Error("Settings form not found");
    await fireEvent.submit(form);

    await waitFor(() => {
      expect(saveSettingsMock).toHaveBeenCalledWith(
        expect.objectContaining({ ai_free_tier: true })
      );
    });
  });

  it("saves preferred_stitch_format when changed to jef", async () => {
    saveSettingsMock.mockResolvedValue({
      source: "rust",
      saved: true,
      message: "All good.",
      persisted: true,
    });

    renderView();
    await waitForSettingsLoaded();

    const select = screen.getByTestId("settings-preferred-stitch-format-select");
    expect(select).toHaveValue("pes");

    await fireEvent.change(select, { target: { value: "jef" } });
    await tick();

    const form = document.querySelector("form");
    if (!form) throw new Error("Settings form not found");
    await fireEvent.submit(form);

    await waitFor(() => {
      expect(saveSettingsMock).toHaveBeenCalledWith(
        expect.objectContaining({ preferred_stitch_format: "jef" })
      );
    });
  });

  it("updates the workers placeholder to the free-tier default when free tier is ticked", async () => {
    renderView();
    await waitForSettingsLoaded();

    const workersInput = screen.getByLabelText(/Workers/);
    expect(workersInput.getAttribute("placeholder")).toContain("4");

    const freeTier = screen.getByLabelText(/free tier/i);
    await fireEvent.click(freeTier);
    await tick();

    expect(workersInput.getAttribute("placeholder")).toContain("2 (free tier)");
  });

  it("sorts the Gemini model dropdown flash-first and shows a recommendation hint", async () => {
    listGeminiModelsMock.mockResolvedValue({
      source: "rust",
      models: ["gemini-2.0-pro", "gemini-flash", "gemini-2.5-flash", "gemini-1.5-pro"],
    });

    renderView();
    await waitForSettingsLoaded();

    // The model dropdown populates via $effect once an API key is present.
    await waitFor(() => {
      const opts = Array.from(
        screen.getByRole("combobox", { name: /Gemini model/ }).querySelectorAll("option")
      );
      expect(opts).toHaveLength(5);
    });

    const select = screen.getByRole("combobox", { name: /Gemini model/ });
    const names = Array.from(select.querySelectorAll("option")).map((o) => o.textContent || "");
    expect(names[0]).toContain("Auto-select");
    // Flash-first: preferred aliases, then versioned *-flash, then the rest.
    expect(names.slice(1)).toEqual([
      "gemini-flash",
      "gemini-2.5-flash",
      "gemini-1.5-pro",
      "gemini-2.0-pro",
    ]);
    expect(screen.getByText(/Flash models are recommended/)).toBeInTheDocument();
  });

  it("shows an error toast when save reports failure", async () => {
    saveSettingsMock.mockResolvedValue({
      source: "mock",
      saved: false,
      message: "Nope",
      persisted: false,
    });

    renderView();

    await waitForSettingsLoaded();

    const form = document.querySelector("form");
    if (!form) throw new Error("Settings form not found");
    await fireEvent.submit(form);

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith("Nope", "error");
    });
  });

  it("shows an error toast when save throws", async () => {
    saveSettingsMock.mockRejectedValue(new Error("boom"));

    renderView();

    await waitForSettingsLoaded();

    const form = document.querySelector("form");
    if (!form) throw new Error("Settings form not found");
    await fireEvent.submit(form);

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith("Could not save settings: Error: boom", "error");
    });
  });

  it("disables the submit button and shows 'Saving...' while saving", async () => {
    saveSettingsMock.mockReturnValue(new Promise(() => {}));

    renderView();

    await waitForSettingsLoaded();

    const form = document.querySelector("form");
    if (!form) throw new Error("Settings form not found");
    await fireEvent.submit(form);
    await tick();

    const savingButton = screen.getByRole("button", { name: "Saving..." });
    expect(savingButton).toBeDisabled();
  });

  // -- Data root browsing --------------------------------------------------

  it("starts the catalogue migration for the picked folder and shows the restart dialog on success", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "rust",
      path: "E:\\NewData",
      error: null,
    });
    listenCatalogueStorageMigrationProgressMock.mockResolvedValue(() => {});
    startCatalogueStorageMigrationMock.mockResolvedValue({
      source: "rust",
      summary: {
        success: true,
        source_root: "D:\\EmbroideryData",
        target_root: "E:\\NewData",
        database_bytes: 10,
        asset_items: 3,
        asset_bytes: 40,
        requires_restart: true,
      },
    });
    restartApplicationMock.mockResolvedValue({ source: "rust", restarted: true });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    await waitFor(() => {
      expect(browseSettingsDataRootMock).toHaveBeenCalledWith(
        "D:\\EmbroideryData\\MachineEmbroideryDesigns"
      );
    });
    expect(listenCatalogueStorageMigrationProgressMock).toHaveBeenCalledTimes(1);
    expect(startCatalogueStorageMigrationMock).toHaveBeenCalledWith("E:\\NewData");
    expect(screen.getByLabelText("Catalogue data location")).toHaveValue(
      "E:\\NewData\\MachineEmbroideryDesigns"
    );
    expect(screen.getByTestId("settings-restart-dialog")).toBeInTheDocument();
  });

  it("normalises a picked MachineEmbroideryDesigns folder to its parent data root", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "rust",
      path: "E:\\NewData\\MachineEmbroideryDesigns",
      error: null,
    });
    listenCatalogueStorageMigrationProgressMock.mockResolvedValue(() => {});
    startCatalogueStorageMigrationMock.mockResolvedValue({
      source: "rust",
      summary: {
        success: true,
        source_root: "D:\\EmbroideryData",
        target_root: "E:\\NewData",
        database_bytes: 10,
        asset_items: 3,
        asset_bytes: 40,
        requires_restart: true,
      },
    });
    restartApplicationMock.mockResolvedValue({ source: "rust", restarted: true });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    // The user picked the design library itself, so the migration must target
    // its parent to avoid double-nesting the catalogue layout.
    await waitFor(() => {
      expect(startCatalogueStorageMigrationMock).toHaveBeenCalledWith("E:\\NewData");
    });
    expect(screen.getByLabelText("Catalogue data location")).toHaveValue(
      "E:\\NewData\\MachineEmbroideryDesigns"
    );
  });

  it("shows an error toast and retains the old path when the migration cannot start", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "rust",
      path: "E:\\NewData",
      error: null,
    });
    listenCatalogueStorageMigrationProgressMock.mockResolvedValue(() => {});
    startCatalogueStorageMigrationMock.mockResolvedValue({
      source: "mock",
      summary: null,
      error: "insufficient free space",
    });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith(
        "Could not start catalogue migration: insufficient free space",
        "error"
      );
    });
    expect(screen.getByLabelText("Catalogue data location")).toHaveValue(
      "D:\\EmbroideryData\\MachineEmbroideryDesigns"
    );
    expect(screen.queryByTestId("settings-restart-dialog")).not.toBeInTheDocument();
    // The migration dialog stays visible to surface the error message.
    expect(screen.getByTestId("catalogue-migration-dialog")).toBeInTheDocument();
    expect(screen.getByTestId("catalogue-migration-error")).toHaveTextContent(
      "insufficient free space"
    );
  });

  it("disables the data location input and Browse button when busy", async () => {
    beginBusy("Compacting database");
    try {
      renderView();
      await waitForSettingsLoaded();

      const input = screen.getByLabelText("Catalogue data location");
      const browseButton = screen.getByRole("button", { name: "Browse…" });

      expect(input).toBeDisabled();
      expect(browseButton).toBeDisabled();

      await fireEvent.click(browseButton);
      expect(browseSettingsDataRootMock).not.toHaveBeenCalled();
    } finally {
      endBusy();
    }
  });

  it("provides a Close button that dismisses the terminal-error migration dialog", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "rust",
      path: "E:\\NewData",
      error: null,
    });
    listenCatalogueStorageMigrationProgressMock.mockResolvedValue(() => {});
    startCatalogueStorageMigrationMock.mockResolvedValue({
      source: "mock",
      summary: null,
      error: "disk full",
    });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    await waitFor(() => {
      expect(screen.getByTestId("catalogue-migration-dialog")).toBeInTheDocument();
    });

    // Terminal error state must offer a dismiss control.
    const closeButton = screen.getByTestId("close-catalogue-migration");
    expect(closeButton).toHaveTextContent("Close");

    await fireEvent.click(closeButton);
    await tick();

    expect(screen.queryByTestId("catalogue-migration-dialog")).not.toBeInTheDocument();
    expect(screen.getByLabelText("Catalogue data location")).toHaveValue(
      "D:\\EmbroideryData\\MachineEmbroideryDesigns"
    );
  });

  it("shows an error toast when restarting fails after the migration succeeds", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "rust",
      path: "E:\\NewData",
      error: null,
    });
    listenCatalogueStorageMigrationProgressMock.mockResolvedValue(() => {});
    startCatalogueStorageMigrationMock.mockResolvedValue({
      source: "rust",
      summary: {
        success: true,
        source_root: "D:\\EmbroideryData",
        target_root: "E:\\NewData",
        database_bytes: 10,
        asset_items: 0,
        asset_bytes: 0,
        requires_restart: true,
      },
    });
    restartApplicationMock.mockResolvedValue({
      source: "mock",
      restarted: false,
      error: "restart boom",
    });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    // Restart dialog appears after the migration completes.
    await waitFor(() => {
      expect(screen.getByTestId("settings-restart-dialog")).toBeInTheDocument();
    });

    await fireEvent.click(screen.getByTestId("settings-restart-now"));

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith(
        "Could not restart the application: restart boom. Please close and reopen it manually so your new data location takes effect.",
        "error"
      );
    });
    expect(screen.queryByTestId("settings-restart-dialog")).not.toBeInTheDocument();
  });

  it("renders the migration progress dialog while migrating", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "rust",
      path: "E:\\NewData",
      error: null,
    });
    let capturedCallback: ((progress: unknown) => void) | null = null;
    listenCatalogueStorageMigrationProgressMock.mockImplementation(
      (callback: (progress: unknown) => void) => {
        capturedCallback = callback;
        return Promise.resolve(() => {});
      }
    );
    startCatalogueStorageMigrationMock.mockResolvedValue(new Promise(() => {})); // stay migrating

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    // The picker returns a path; migration starts and the modal appears.
    await waitFor(() => {
      expect(screen.getByTestId("catalogue-migration-dialog")).toBeInTheDocument();
    });

    // Simulate a progress event from the backend.
    (capturedCallback as ((progress: unknown) => void) | null)?.({
      current_phase: "assets",
      items_copied: 2,
      total_items: 10,
      bytes_copied: 50,
      total_bytes: 100,
      status_message: "Copying files…",
      percent: 0.5,
      error: null,
    });
    await tick();

    expect(screen.getByTestId("catalogue-migration-status")).toHaveTextContent("Copying files…");
    expect(screen.getByTestId("catalogue-migration-counts")).toHaveTextContent("2 of 10 files");
  });

  it("cancels the running migration when the Cancel button is clicked", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "rust",
      path: "E:\\NewData",
      error: null,
    });
    listenCatalogueStorageMigrationProgressMock.mockResolvedValue(() => {});
    startCatalogueStorageMigrationMock.mockResolvedValue(new Promise(() => {})); // stay migrating
    cancelCatalogueStorageMigrationMock.mockResolvedValue({ source: "rust", cancelled: true });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    await waitFor(() => {
      expect(screen.getByTestId("catalogue-migration-dialog")).toBeInTheDocument();
    });

    await fireEvent.click(screen.getByTestId("cancel-catalogue-migration"));

    await waitFor(() => {
      expect(cancelCatalogueStorageMigrationMock).toHaveBeenCalledTimes(1);
    });
  });

  it("shows an error toast when the folder picker fails", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "mock",
      path: null,
      error: "Picker exploded",
    });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith("Picker exploded", "error");
    });
  });

  it("does nothing when the folder picker returns no path and no error", async () => {
    browseSettingsDataRootMock.mockResolvedValue({
      source: "mock",
      path: null,
      error: null,
    });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Browse…" }));

    await tick();
    expect(addToastMock).not.toHaveBeenCalled();
    expect(screen.getByLabelText("Catalogue data location")).toHaveValue(
      "D:\\EmbroideryData\\MachineEmbroideryDesigns"
    );
  });

  // -- Database compaction -------------------------------------------------

  it("compacts the database and shows a success toast, then reloads stats", async () => {
    compactDatabaseMock.mockResolvedValue({
      source: "rust",
      result: {
        file_size_before: 2048,
        file_size_after: 1024,
        pages_reclaimed: 42,
        duration_ms: 5,
      },
      message: "ok",
    });

    renderView();

    await waitForSettingsLoaded();
    expect(getDbStatsMock).toHaveBeenCalledTimes(1);

    await fireEvent.click(screen.getByRole("button", { name: "Optimise & Compact Database" }));
    await fireEvent.click(screen.getByTestId("compact-confirm-compact-only"));

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith(
        "Database compacted — 42 pages reclaimed (2.0 KB → 1.0 KB)",
        "success"
      );
    });
    expect(getDbStatsMock).toHaveBeenCalledTimes(2);
  });

  it("shows the compaction error message when no result is returned", async () => {
    compactDatabaseMock.mockResolvedValue({
      source: "mock",
      result: null,
      message: "fail",
      error: "disk full",
    });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Optimise & Compact Database" }));
    await fireEvent.click(screen.getByTestId("compact-confirm-compact-only"));

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith("disk full", "error");
    });
  });

  it("falls back to a generic message when compaction fails without an error", async () => {
    compactDatabaseMock.mockResolvedValue({
      source: "mock",
      result: null,
      message: "fail",
      error: null,
    });

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Optimise & Compact Database" }));
    await fireEvent.click(screen.getByTestId("compact-confirm-compact-only"));

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith("Could not compact database.", "error");
    });
  });

  it("shows an error toast when compaction throws", async () => {
    compactDatabaseMock.mockRejectedValue(new Error("boom"));

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Optimise & Compact Database" }));
    await fireEvent.click(screen.getByTestId("compact-confirm-compact-only"));

    await waitFor(() => {
      expect(addToastMock).toHaveBeenCalledWith("Could not compact database: Error: boom", "error");
    });
  });

  it("disables the compact button and shows 'Compacting…' while running", async () => {
    compactDatabaseMock.mockReturnValue(new Promise(() => {}));

    renderView();

    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Optimise & Compact Database" }));
    await fireEvent.click(screen.getByTestId("compact-confirm-compact-only"));
    await tick();

    const compactingButton = screen.getByRole("button", { name: "Compacting…" });
    expect(compactingButton).toBeDisabled();
  });

  // -- formatBytes branches ------------------------------------------------

  it("formats byte sizes with unit suffixes", async () => {
    mockDbStats({
      ...defaultStats,
      file_size_bytes: 1099511627776, // 1 TB
      reclaimable_bytes: 1024, // 1 KB
    });

    renderView();

    await waitForSettingsLoaded();

    expect(screen.getByText("1.0 TB")).toBeInTheDocument();
    expect(screen.getByText("1.0 KB")).toBeInTheDocument();
  });

  it("renders '0 B' for zero and NaN byte values", async () => {
    mockDbStats({
      ...defaultStats,
      file_size_bytes: 0,
      reclaimable_bytes: NaN,
    });

    renderView();

    await waitForSettingsLoaded();

    expect(screen.getAllByText("0 B")).toHaveLength(2);
  });

  it("renders whole numbers for small byte values and large KB values", async () => {
    mockDbStats({
      ...defaultStats,
      file_size_bytes: 50,
      reclaimable_bytes: 150000, // 146.48 KB → rounds to 146 KB
    });

    renderView();

    await waitForSettingsLoaded();

    expect(screen.getByText("50 B")).toBeInTheDocument();
    expect(screen.getByText("146 KB")).toBeInTheDocument();
  });

  it("renders the 'Database statistics unavailable' message when stats are missing", async () => {
    mockDbStats(null);

    renderView();

    await waitForSettingsLoaded();

    expect(screen.getByText("Database statistics unavailable.")).toBeInTheDocument();
  });

  it("renders the FAT32 4 GB limit warning banner when near_fat32_limit is true", async () => {
    mockDbStats({
      ...defaultStats,
      file_size_bytes: 3800000000,
      near_fat32_limit: true,
    });

    renderView();

    await waitForSettingsLoaded();

    const warning = screen.getByTestId("db-fat32-warning");
    expect(warning).toBeInTheDocument();
    expect(warning).toHaveTextContent("Database Approaching 4 GB FAT32 Limit");
    expect(warning).toHaveTextContent("Your catalogue data root maybe on a FAT32-formatted drive");
  });

  it("does not render the FAT32 warning banner when near_fat32_limit is false (e.g. oversized database)", async () => {
    mockDbStats({
      ...defaultStats,
      file_size_bytes: 7600000000,
      near_fat32_limit: false,
    });

    renderView();

    expect(screen.queryByTestId("db-fat32-warning")).not.toBeInTheDocument();
  });

  it("renders compaction disk space requirements with calculated size and drive letter", async () => {
    mockSettings({ ...defaultModel, database_path: "E:\\EmbroideryCatalogue\\catalogue.db" });
    mockDbStats({
      ...defaultStats,
      file_size_bytes: 104857600, // 100 MB
    });

    renderView();

    await waitForSettingsLoaded();

    expect(screen.getByText(/Requires at least 100 MB of free space on E:\\/i)).toBeInTheDocument();
  });

  it("renders fallback compaction disk space requirements when db stats are missing", async () => {
    mockSettings({ ...defaultModel, database_path: "D:\\EmbroideryData\\catalogue.db" });
    mockDbStats(null);

    renderView();

    await waitForSettingsLoaded();

    expect(
      screen.getByText(/Requires free space on D:\\ equal to at least the current database size/i)
    ).toBeInTheDocument();
  });

  it("opens compaction confirmation modal when Optimise & Compact Database is clicked", async () => {
    renderView();
    await waitForSettingsLoaded();

    expect(screen.queryByTestId("compact-confirm-modal")).not.toBeInTheDocument();

    const compactButton = screen.getByRole("button", { name: "Optimise & Compact Database" });
    await fireEvent.click(compactButton);

    expect(screen.getByTestId("compact-confirm-modal")).toBeInTheDocument();
    expect(screen.getByText(/What it does:/i)).toBeInTheDocument();
    expect(screen.getByText(/Protection:/i)).toBeInTheDocument();
    expect(screen.getByText(/Disk space:/i)).toBeInTheDocument();

    // Cancel closes the modal with no IPC calls
    const cancelButton = screen.getByTestId("compact-confirm-cancel");
    await fireEvent.click(cancelButton);

    expect(screen.queryByTestId("compact-confirm-modal")).not.toBeInTheDocument();
    expect(compactDatabaseMock).not.toHaveBeenCalled();
    expect(runDatabaseBackupMock).not.toHaveBeenCalled();
  });

  it("compacts directly when Compact Only is clicked in confirmation modal", async () => {
    compactDatabaseMock.mockResolvedValue({
      source: "rust",
      result: {
        file_size_before: 5000000,
        file_size_after: 4000000,
        pages_reclaimed: 250,
        freelist_pages_before: 100,
        freelist_pages_after: 0,
        duration_ms: 120,
      },
      error: null,
    });

    renderView();
    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Optimise & Compact Database" }));
    const compactOnlyButton = screen.getByTestId("compact-confirm-compact-only");
    await fireEvent.click(compactOnlyButton);

    await waitFor(() => {
      expect(compactDatabaseMock).toHaveBeenCalledTimes(1);
    });
    expect(runDatabaseBackupMock).not.toHaveBeenCalled();
    expect(addToastMock).toHaveBeenCalledWith(
      expect.stringContaining("Database compacted — 250 pages reclaimed"),
      "success"
    );
  });

  it("backs up database first then compacts when Backup & Compact is clicked", async () => {
    runDatabaseBackupMock.mockResolvedValue({
      source: "rust",
      success: true,
      backup_path: "D:\\Backups\\catalogue_backup.db",
      size_bytes: 5000000,
      completed_at: "2026-10-07T23:55:00Z",
      error: "",
      cancelled: false,
    });
    compactDatabaseMock.mockResolvedValue({
      source: "rust",
      result: {
        file_size_before: 5000000,
        file_size_after: 4000000,
        pages_reclaimed: 250,
        freelist_pages_before: 100,
        freelist_pages_after: 0,
        duration_ms: 120,
      },
      error: null,
    });

    renderView();
    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Optimise & Compact Database" }));
    const backupAndCompactButton = screen.getByTestId("compact-confirm-backup-and-compact");
    await fireEvent.click(backupAndCompactButton);

    await waitFor(() => {
      expect(runDatabaseBackupMock).toHaveBeenCalledTimes(1);
      expect(compactDatabaseMock).toHaveBeenCalledTimes(1);
    });
    expect(addToastMock).toHaveBeenCalledWith("Database backup created successfully.", "success");
    expect(addToastMock).toHaveBeenCalledWith(
      expect.stringContaining("Database compacted — 250 pages reclaimed"),
      "success"
    );
  });

  it("aborts compaction if the pre-compaction backup fails", async () => {
    runDatabaseBackupMock.mockResolvedValue({
      source: "rust",
      success: false,
      backup_path: "",
      size_bytes: 0,
      completed_at: "",
      error: "Backup drive is full",
      cancelled: false,
    });

    renderView();
    await waitForSettingsLoaded();

    await fireEvent.click(screen.getByRole("button", { name: "Optimise & Compact Database" }));
    const backupAndCompactButton = screen.getByTestId("compact-confirm-backup-and-compact");
    await fireEvent.click(backupAndCompactButton);

    await waitFor(() => {
      expect(runDatabaseBackupMock).toHaveBeenCalledTimes(1);
    });
    expect(compactDatabaseMock).not.toHaveBeenCalled();
    expect(addToastMock).toHaveBeenCalledWith(
      "Backup failed: Backup drive is full. Compaction aborted.",
      "error"
    );
  });

  // -- Help link -----------------------------------------------------------

  it("links the help button to the configured help URL", async () => {
    mockSettings({ ...defaultModel, ai_tagging_help_url: "#/help/settings" });

    renderView();

    await waitForSettingsLoaded();

    const link = screen.getByText("Press here for more information.");
    expect(link).toHaveAttribute("href", "#/help/settings");
  });

  // -- Dirty-state Save button (sticky header) ------------------------------

  it("disables Save when the form matches the persisted state", async () => {
    renderView();

    await waitForSettingsLoaded();

    const save = screen.getByRole("button", { name: "Save settings" });
    expect(save).toBeDisabled();
    expect(screen.queryByTestId("settings-dirty-hint")).not.toBeInTheDocument();
  });

  it("enables Save and shows an unsaved-changes hint once a field is edited", async () => {
    renderView();

    await waitForSettingsLoaded();

    const apiKey = screen.getByLabelText("API key");
    await fireEvent.input(apiKey, { target: { value: "AIza-CHANGED" } });
    await tick();

    const save = screen.getByRole("button", { name: "Save settings" });
    expect(save).toBeEnabled();
    expect(screen.getByTestId("settings-dirty-hint")).toBeInTheDocument();
  });

  it("returns Save to a disabled/clean state after a successful save", async () => {
    saveSettingsMock.mockResolvedValue({
      source: "rust",
      saved: true,
      message: "All good.",
      persisted: true,
    });

    renderView();

    await waitForSettingsLoaded();

    const apiKey = screen.getByLabelText("API key");
    await fireEvent.input(apiKey, { target: { value: "AIza-CHANGED" } });
    await tick();
    expect(screen.getByRole("button", { name: "Save settings" })).toBeEnabled();

    await fireEvent.click(screen.getByRole("button", { name: "Save settings" }));

    await waitFor(() => {
      expect(saveSettingsMock).toHaveBeenCalled();
    });
    // Dirty flag resets once the newly-persisted state becomes the baseline.
    await waitFor(() => {
      expect(screen.queryByTestId("settings-dirty-hint")).not.toBeInTheDocument();
    });
    expect(screen.getByRole("button", { name: "Save settings" })).toBeDisabled();
  });

  it("does not mark the form dirty when only the catalogue path changes", async () => {
    renderView();

    await waitForSettingsLoaded();

    // The data-root/library path is relocated via Browse -> migration -> restart,
    // never via the Save button, so editing it must not enable Save.
    const dataRootInput = screen.getByLabelText("Catalogue data location");
    await fireEvent.input(dataRootInput, { target: { value: "E:\\Other" } });
    await tick();

    expect(screen.getByRole("button", { name: "Save settings" })).toBeDisabled();
    expect(screen.queryByTestId("settings-dirty-hint")).not.toBeInTheDocument();
  });

  it("renders master formats presets and toggles them correctly", async () => {
    renderView();
    await waitForSettingsLoaded();

    expect(screen.getByTestId("settings-master-formats-section")).toBeInTheDocument();

    // Default model has "" enabled -> Embird preset is not checked by default
    const embirdPreset = screen.getByTestId("master-format-preset-embird");
    const embirdCheckbox = embirdPreset.querySelector("input[type='checkbox']");
    expect(embirdCheckbox).not.toBeChecked();

    const berninaPreset = screen.getByTestId("master-format-preset-bernina");
    const berninaCheckbox = berninaPreset.querySelector("input[type='checkbox']");
    expect(berninaCheckbox).not.toBeChecked();

    // Toggle Embird on
    if (embirdCheckbox) {
      await fireEvent.click(embirdCheckbox);
      await tick();
    }

    expect(embirdCheckbox).toBeChecked();
    expect(screen.getByRole("button", { name: "Save settings" })).toBeEnabled();
    expect(screen.getByTestId("settings-dirty-hint")).toBeInTheDocument();
  });

  it("handles custom master format extensions", async () => {
    renderView();
    await waitForSettingsLoaded();

    const customInput = screen.getByTestId("settings-custom-master-formats");
    await fireEvent.input(customInput, { target: { value: "pxf, pat" } });
    await tick();

    expect(screen.getByRole("button", { name: "Save settings" })).toBeEnabled();
  });

  it("renders alphabet compression setting and marks dirty on change", async () => {
    renderView();
    await waitForSettingsLoaded();

    expect(screen.getByTestId("settings-alphabet-compression-section")).toBeInTheDocument();
    const checkbox = screen.getByTestId("settings-zip-alphabets-checkbox");
    expect(checkbox).not.toBeChecked();

    await fireEvent.click(checkbox);
    await tick();

    expect(checkbox).toBeChecked();
    expect(screen.getByRole("button", { name: "Save settings" })).toBeEnabled();
    expect(screen.getByTestId("settings-dirty-hint")).toBeInTheDocument();
  });

  describe("Grouped cards and Save header layout", () => {
    it("groups Interface Preferences, Configuration (with sticky Save header), and Catalogue Storage cards in order", async () => {
      renderView();
      await waitForSettingsLoaded();

      const interfaceCard = screen.getByTestId("settings-interface-card");
      const configCard = screen.getByTestId("settings-configuration-card");
      const storageCard = screen.getByTestId("settings-storage-card");

      expect(interfaceCard).toBeInTheDocument();
      expect(configCard).toBeInTheDocument();
      expect(storageCard).toBeInTheDocument();

      // Card order: Interface Preferences -> Configuration -> Catalogue Storage
      expect(
        interfaceCard.compareDocumentPosition(configCard) & Node.DOCUMENT_POSITION_FOLLOWING
      ).toBeTruthy();
      expect(
        configCard.compareDocumentPosition(storageCard) & Node.DOCUMENT_POSITION_FOLLOWING
      ).toBeTruthy();

      // Save settings header is sticky inside the Configuration card
      const header = screen.getByTestId("settings-header");
      expect(configCard.contains(header)).toBe(true);
      expect(header.className).toContain("sticky");
    });
  });

  describe("Product Licence navigation", () => {
    it("renders a link to About & Licence Registration in the footer", async () => {
      renderView();
      await waitForSettingsLoaded();

      const link = screen.getByRole("link", { name: "View About & Licence Registration" });
      expect(link).toHaveAttribute("href", "#/about");
    });
  });
});
