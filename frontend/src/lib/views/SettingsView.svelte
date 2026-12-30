<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script>
  import { onMount } from "svelte";
  import {
    getSettingsViewModel,
    saveSettings,
    listGeminiModels,
    testGeminiModel,
    browseSettingsDataRoot,
    restartApplication,
    startCatalogueStorageMigration,
    cancelCatalogueStorageMigration,
    listenCatalogueStorageMigrationProgress,
    getDbStats,
    compactDatabase,
    openLogFolder,
  } from "../api/commandAdapter";
  import { runDatabaseBackup } from "../api/backupAdapter";
  import ConfirmCompactDatabaseModal from "../components/ConfirmCompactDatabaseModal.svelte";
  import PageTipsSetting from "../components/PageTipsSetting.svelte";
  import { addToast } from "../stores/toastStore.js";
  import { busyState, beginBusy, endBusy } from "../stores/busyStore.js";
  import { themeStore, setTheme } from "../stores/themeStore";
  /** @typedef {import("../types/ipc").StorageMigrationProgress} StorageMigrationProgress */

  /** @typedef {import("../types/ipc").SettingsViewModel} SettingsViewModel */
  /** @typedef {import("../types/ipc").SaveSettingsRequest} SaveSettingsRequest */
  /** @typedef {import("../types/ipc").DbStats} DbStats */
  /** @typedef {import("../types/ipc").CompactResult} CompactResult */
  /**
   * Subset of SaveSettingsRequest that is both editable in the form and
   * actually persisted by `saveSettings` (deliberately excludes `data_root`,
   * which is only ever changed via the catalogue migration -> restart flow).
   * @typedef {{ google_api_key: string; ai_batch_size: string; ai_delay: string; ai_gemini_model: string; ai_commit_every: string; ai_workers: string; ai_free_tier: boolean; enabled_master_formats: string; preferred_stitch_format: string; zip_alphabets: boolean; db_idle_check_interval_secs: string; }} EditableSettingsValues
   */

  const MASTER_FORMAT_PRESETS = [
    {
      id: "embird",
      name: "Embird Studio & Cross Stitch",
      exts: ["eof", "ecf"],
      desc: ".eof, .ecf",
    },
    {
      id: "wilcom_hatch",
      name: "Wilcom / Hatch",
      exts: ["emb"],
      desc: ".emb",
    },
    {
      id: "bernina",
      name: "Bernina",
      exts: ["art", "art60", "art70", "art80"],
      desc: ".art, .art60, .art70, .art80",
    },
    {
      id: "embrilliance",
      name: "Embrilliance",
      exts: ["be"],
      desc: ".be",
    },
    {
      id: "janome",
      name: "Janome Digitizer",
      exts: ["jan"],
      desc: ".jan",
    },
    {
      id: "mysewnet",
      name: "mySewnet / Premier+",
      exts: ["edo", "vp4"],
      desc: ".edo, .vp4",
    },
  ];

  /**
   * Parse a comma-separated format list into a Set of clean extensions.
   * @param {string} raw
   * @returns {Set<string>}
   */
  function parseMasterFormatsSet(raw) {
    const list = String(raw || "")
      .split(/[,;\s]+/)
      .map((s) => s.trim().replace(/^\./, "").toLowerCase())
      .filter((s) => s.length > 0 && /^[a-z0-9]+$/.test(s));
    return new Set(list);
  }

  /**
   * Normalise a master format string to sorted comma-separated string.
   * @param {string} raw
   * @returns {string}
   */
  function normalizeMasterFormats(raw) {
    const set = parseMasterFormatsSet(raw);
    return Array.from(set).sort().join(",");
  }

  let settingsLoading = $state(false);
  let settingsLoaded = $state(false);
  let settingsSaveState = $state("idle"); // "idle" | "saving" | "saved" | "error"

  let settingsGoogleApiKey = $state("");
  let settingsApiKeyRevealed = $state(false);
  let settingsAiBatchSize = $state("");
  let settingsAiDelay = $state("");
  let settingsAiGeminiModel = $state("");
  let settingsAiCommitEvery = $state("");
  let settingsAiWorkers = $state("");
  let settingsAiFreeTier = $state(false);
  let settingsEnabledMasterFormats = $state("");
  let settingsCustomMasterFormats = $state("");
  let settingsPreferredStitchFormat = $state("pes");
  let settingsZipAlphabets = $state(false);
  /** @type {string[]} */
  let settingsGeminiModels = $state([]);
  let settingsModelsLoading = $state(false);
  let settingsModelTesting = $state(false);
  let settingsModelTestMessage = $state("");
  let settingsDbIdleCheckIntervalSecs = $state("1800");
  let dbStats = $state(/** @type {DbStats | null} */ (null));
  let isCompacting = $state(false);
  let isBackingUpForCompact = $state(false);
  let showCompactConfirm = $state(false);

  // Clean/known-persisted snapshot of the editable values that `saveSettings`
  // actually persists to SQLite. `data_root` is intentionally excluded: it is
  // only ever changed via the catalogue migration -> restart flow (the backend
  // ignores it on a normal save), so moving the catalogue must not leave the
  // Save button permanently "dirty".
  /** @type {EditableSettingsValues | null} */
  let settingsBaseline = $state(null);

  let settingsCanConfigureDataRoot = $state(false);
  let settingsDataRoot = $state("");
  let settingsLibraryRoot = $state("");
  let settingsDatabasePath = $state("");
  let settingsLogFolder = $state("");
  let settingsAppMode = $state("development");
  let settingsHelpUrl = $state("#/help");
  let showRestartConfirm = $state(false);
  let restarting = $state(false);

  let migrating = $state(false);
  let migrationProgress = $state(/** @type {StorageMigrationProgress | null} */ (null));
  let migrationError = $state("");
  /** @type {(() => void) | null} */
  let unlistenMigration = null;

  // Global UI lock: reflects busyState.active so secondary controls can be
  // disabled while a long-running task runs.
  let busyActive = $derived($busyState.active);

  let settingsHasGoogleApiKey = $derived(settingsGoogleApiKey.trim().length > 0);

  // Effective defaults for blank fields: free-tier keys use a conservative
  // workers/delay pair so runs stay under the ~15 requests/minute limit.
  let settingsDefaultWorkers = $derived(settingsAiFreeTier ? 2 : 4);
  let settingsDefaultDelay = $derived(settingsAiFreeTier ? "10" : "0");

  let databaseLocationDrive = $derived.by(() => {
    const target = settingsDatabasePath || settingsDataRoot || "";
    const winDriveMatch = target.match(/^([a-zA-Z]:)/);
    if (winDriveMatch) {
      return winDriveMatch[1].toUpperCase() + "\\";
    }
    const uncMatch = target.match(/^(\\\\[^\\]+\\[^\\]+)/);
    if (uncMatch) {
      return uncMatch[1];
    }
    return target || "the catalogue drive";
  });

  /**
   * Check if all extensions for a given preset are currently enabled.
   * @param {{ exts: string[] }} preset
   * @returns {boolean}
   */
  function isPresetEnabled(preset) {
    const currentSet = parseMasterFormatsSet(settingsEnabledMasterFormats);
    return preset.exts.every((ext) => currentSet.has(ext));
  }

  /**
   * Toggle a preset on or off.
   * @param {{ exts: string[] }} preset
   */
  function togglePreset(preset) {
    const currentSet = parseMasterFormatsSet(settingsEnabledMasterFormats);
    const enabled = preset.exts.every((ext) => currentSet.has(ext));
    if (enabled) {
      for (const ext of preset.exts) {
        currentSet.delete(ext);
      }
    } else {
      for (const ext of preset.exts) {
        currentSet.add(ext);
      }
    }
    settingsEnabledMasterFormats = Array.from(currentSet).sort().join(",");
  }

  /**
   * Update custom master format extensions.
   * @param {string} rawCustom
   */
  function handleCustomFormatsChange(rawCustom) {
    settingsCustomMasterFormats = rawCustom;
    const knownExts = new Set(MASTER_FORMAT_PRESETS.flatMap((p) => p.exts));
    const currentSet = parseMasterFormatsSet(settingsEnabledMasterFormats);

    // Retain only known preset exts from currentSet
    const updatedSet = new Set([...currentSet].filter((ext) => knownExts.has(ext)));

    // Add custom exts
    const customSet = parseMasterFormatsSet(rawCustom);
    for (const ext of customSet) {
      updatedSet.add(ext);
    }
    settingsEnabledMasterFormats = Array.from(updatedSet).sort().join(",");
  }

  /**
   * Normalised current values of the editable, Save-persisted fields. Shared by
   * the dirty check and the save-request builder so they always agree.
   * @returns {EditableSettingsValues}
   */
  function currentEditableValues() {
    return {
      google_api_key: settingsGoogleApiKey,
      ai_batch_size: settingsNumericToString(settingsAiBatchSize),
      ai_delay: settingsNumericToString(settingsAiDelay),
      ai_gemini_model: settingsAiGeminiModel,
      ai_commit_every: settingsNumericToString(settingsAiCommitEvery),
      ai_workers: settingsNumericToString(settingsAiWorkers),
      ai_free_tier: settingsAiFreeTier,
      enabled_master_formats: normalizeMasterFormats(settingsEnabledMasterFormats),
      preferred_stitch_format: settingsPreferredStitchFormat,
      zip_alphabets: settingsZipAlphabets,
      db_idle_check_interval_secs: settingsNumericToString(settingsDbIdleCheckIntervalSecs),
    };
  }

  /** Full save request for the IPC layer (editable values + data_root). */
  function buildSettingsPayload() {
    return { ...currentEditableValues(), data_root: settingsDataRoot };
  }

  /**
   * True once the form differs from the last state loaded from or saved to the
   * database. Reads every editable field so it reacts to the user typing.
   * @returns {boolean}
   */
  function isEditableDirty() {
    const cur = currentEditableValues();
    const base = settingsBaseline;
    if (base === null) return false;
    return (
      cur.google_api_key !== base.google_api_key ||
      cur.ai_batch_size !== base.ai_batch_size ||
      cur.ai_delay !== base.ai_delay ||
      cur.ai_gemini_model !== base.ai_gemini_model ||
      cur.ai_commit_every !== base.ai_commit_every ||
      cur.ai_workers !== base.ai_workers ||
      cur.ai_free_tier !== base.ai_free_tier ||
      cur.enabled_master_formats !== base.enabled_master_formats ||
      cur.preferred_stitch_format !== base.preferred_stitch_format ||
      cur.zip_alphabets !== base.zip_alphabets ||
      cur.db_idle_check_interval_secs !== base.db_idle_check_interval_secs
    );
  }

  let settingsIsDirty = $derived(isEditableDirty());

  function toggleSettingsApiKeyVisibility() {
    settingsApiKeyRevealed = !settingsApiKeyRevealed;
  }

  /** @param {Partial<SettingsViewModel>} [model] */
  function applySettingsModel(model = {}) {
    settingsGoogleApiKey = String(model?.google_api_key || "");
    settingsAiBatchSize = String(model?.ai_batch_size || "");
    settingsAiDelay = String(model?.ai_delay || "");
    settingsAiGeminiModel = String(model?.ai_gemini_model || "");
    settingsAiCommitEvery = String(model?.ai_commit_every || "");
    settingsAiWorkers = String(model?.ai_workers || "");
    settingsAiFreeTier = Boolean(model?.ai_free_tier);
    settingsEnabledMasterFormats = normalizeMasterFormats(
      String(model?.enabled_master_formats ?? "")
    );
    const knownExts = new Set(MASTER_FORMAT_PRESETS.flatMap((p) => p.exts));
    const currentSet = parseMasterFormatsSet(settingsEnabledMasterFormats);
    const customExts = [...currentSet].filter((ext) => !knownExts.has(ext));
    settingsCustomMasterFormats = customExts.join(", ");
    settingsPreferredStitchFormat = String(model?.preferred_stitch_format || "pes").toLowerCase();
    settingsZipAlphabets = Boolean(model?.zip_alphabets);
    settingsDbIdleCheckIntervalSecs = String(model?.db_idle_check_interval_secs || "1800");
    settingsCanConfigureDataRoot = Boolean(model?.can_configure_data_root);
    settingsDataRoot = String(model?.data_root || "");
    settingsLibraryRoot = String(model?.library_root || model?.data_root || "");
    settingsDatabasePath = String(model?.database_path || "");
    settingsLogFolder = String(model?.log_folder || "");
    settingsAppMode = String(model?.app_mode || "development");
    settingsHelpUrl = String(model?.ai_tagging_help_url || "#/help");
  }

  /** Load available Gemini models for the current API key into the dropdown. */
  async function loadGeminiModels() {
    if (!settingsHasGoogleApiKey) {
      settingsGeminiModels = [];
      return;
    }
    settingsModelsLoading = true;
    try {
      const result = await listGeminiModels(settingsGoogleApiKey.trim());
      settingsGeminiModels = sortModelsFlashFirst(
        Array.isArray(result?.models) ? result.models : []
      );
      if (result?.error) {
        addToast(`Could not list Gemini models: ${result.error}`, "error");
      }
    } catch (error) {
      addToast(`Could not list Gemini models: ${error}`, "error");
    } finally {
      settingsModelsLoading = false;
    }
  }

  /**
   * Sort the available Gemini models so flash models come first (preferred
   * `gemini-flash*` aliases, then other `*-flash`, then the rest), matching the
   * backend's auto-selection preference. Flash is recommended for tagging: it is
   * the fastest and cheapest option for the image vision prompts used here.
   * @param {string[]} models
   * @returns {string[]}
   */
  function sortModelsFlashFirst(models) {
    const rank = (/** @type {string} */ name) => {
      const lower = String(name || "").toLowerCase();
      if (lower.startsWith("gemini-flash")) return 0;
      if (lower.includes("flash")) return 1;
      return 2;
    };
    return [...models].sort((a, b) => rank(a) - rank(b) || String(a).localeCompare(String(b)));
  }

  /** Validate the currently selected Gemini model against the API key. */
  async function testSelectedModel() {
    const model = settingsAiGeminiModel.trim();
    if (!model) {
      addToast("Enter or pick a Gemini model to test.", "warning");
      return;
    }
    settingsModelTesting = true;
    settingsModelTestMessage = "";
    try {
      const result = await testGeminiModel(settingsGoogleApiKey.trim(), model);
      settingsModelTestMessage = result.message;
      addToast(result.message, result.ok ? "success" : "error");
    } catch (error) {
      addToast(`Could not test Gemini model: ${error}`, "error");
    } finally {
      settingsModelTesting = false;
    }
  }

  // Refresh the model dropdown whenever a key is present (and when it changes).
  $effect(() => {
    if (settingsHasGoogleApiKey) {
      loadGeminiModels();
    } else {
      settingsGeminiModels = [];
      settingsModelTestMessage = "";
    }
  });

  /** @param {number} bytes */
  function formatBytes(bytes) {
    if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
    const units = ["B", "KB", "MB", "GB", "TB"];
    let value = bytes;
    let unitIndex = 0;
    while (value >= 1024 && unitIndex < units.length - 1) {
      value /= 1024;
      unitIndex += 1;
    }
    return `${value.toFixed(value >= 100 || unitIndex === 0 ? 0 : 1)} ${units[unitIndex]}`;
  }

  async function loadDbStats() {
    try {
      const result = await getDbStats();
      if (result.stats) {
        dbStats = result.stats;
      }
    } catch (error) {
      console.info("Could not load database stats.", error);
    }
  }

  function promptManualCompaction() {
    if (isCompacting || isBackingUpForCompact || busyActive) return;
    showCompactConfirm = true;
  }

  async function handleCompactOnly() {
    showCompactConfirm = false;
    await executeCompaction();
  }

  async function handleBackupAndCompact() {
    if (isCompacting || isBackingUpForCompact || busyActive) return;
    showCompactConfirm = false;
    isBackingUpForCompact = true;
    beginBusy("Backing up database");
    try {
      const backupResult = await runDatabaseBackup();
      if (!backupResult.success) {
        addToast(
          `Backup failed: ${backupResult.error || "Unknown error"}. Compaction aborted.`,
          "error"
        );
        return;
      }
      addToast("Database backup created successfully.", "success");
      await executeCompaction();
    } catch (error) {
      addToast(`Backup failed: ${error}. Compaction aborted.`, "error");
    } finally {
      isBackingUpForCompact = false;
      endBusy();
    }
  }

  async function executeCompaction() {
    if (isCompacting) return;
    isCompacting = true;
    beginBusy("Compacting database");
    try {
      const result = await compactDatabase();
      if (result.result) {
        const { file_size_before, file_size_after, pages_reclaimed } = result.result;
        const before = formatBytes(file_size_before);
        const after = formatBytes(file_size_after);
        addToast(
          `Database compacted — ${pages_reclaimed.toLocaleString()} pages reclaimed (${before} → ${after})`,
          "success"
        );
        await loadDbStats();
      } else {
        addToast(result.error || "Could not compact database.", "error");
      }
    } catch (error) {
      addToast(`Could not compact database: ${error}`, "error");
    } finally {
      isCompacting = false;
      endBusy();
      showCompactConfirm = false;
    }
  }

  async function loadSettingsFromBackend(force = false) {
    if (settingsLoading) return;
    if (settingsLoaded && !force) return;

    settingsLoading = true;
    try {
      const result = await getSettingsViewModel();
      applySettingsModel(result.model);
      // Snapshot the freshly-loaded persisted state as the "clean" baseline so
      // the Save button starts disabled until the user makes a change.
      settingsBaseline = currentEditableValues();
      settingsLoaded = true;
    } catch (error) {
      addToast(`Could not load settings: ${error}`, "error");
    } finally {
      settingsLoading = false;
    }
  }

  /**
   * Normalise a number-input bound value to a string for the Rust IPC layer.
   *
   * Svelte coerces `bind:value` on `<input type="number">` to a number (or
   * `null` when emptied), even though the field state is a string. The Rust
   * `SaveSettingsRequest` expects these as strings, so convert defensively:
   *   - null / undefined / "" -> "" (leave blank)
   *   - 0 / 6 / 0.5 -> "0" / "6" / "0.5"
   * @param {unknown} value
   * @returns {string}
   */
  function settingsNumericToString(value) {
    if (value === null || value === undefined || value === "") return "";
    return String(value);
  }

  /** @param {Event} event */
  async function saveSettingsFromBackend(event) {
    event.preventDefault();
    settingsSaveState = "saving";

    try {
      const request = buildSettingsPayload();

      const result = await saveSettings(request);

      if (result.saved) {
        settingsSaveState = "saved";
        // The newly-persisted state becomes the clean baseline (resets dirty).
        settingsBaseline = currentEditableValues();
        addToast(result.message || "Settings saved successfully.", "success");
      } else {
        settingsSaveState = "error";
        addToast(result.message || "Settings could not be saved.", "error");
      }
    } catch (error) {
      settingsSaveState = "error";
      addToast(`Could not save settings: ${error}`, "error");
    }
  }

  /** @param {StorageMigrationProgress} progress */
  function onMigrationProgress(progress) {
    migrationProgress = progress;
    if (progress.current_phase === "cancelled") {
      migrating = false;
      endBusy();
      addToast("Catalogue migration cancelled.", "info");
    } else if (progress.current_phase === "error") {
      migrating = false;
      endBusy();
      migrationError = progress.error || progress.status_message || "Migration failed.";
      addToast(migrationError, "error");
    } else if (progress.current_phase === "completed") {
      migrating = false;
      endBusy();
      addToast("Catalogue storage migrated successfully.", "success");
    }
  }

  /**
   * Reduce a user-picked catalogue folder to the internal storage data root.
   *
   * The persisted data root is the parent folder that contains `Database/`,
   * `MachineEmbroideryDesigns/` and `logs/`. The Settings field now lets the user
   * point directly at the `MachineEmbroideryDesigns` design library, so when the
   * picked folder's last segment is that library folder we reduce it to its
   * parent — otherwise the migration would double-nest the layout.
   * @param {string} picked
   * @returns {string}
   */
  function normalizePickedDataRoot(picked) {
    const raw = String(picked || "").trim();
    if (!raw) return "";
    const norm = raw.replace(/\\/g, "/").replace(/\/+$/, "");
    const lower = norm.toLowerCase();
    const marker = "/machineembroiderydesigns";
    if (lower === marker || lower.endsWith(marker)) {
      const idx = lower.lastIndexOf(marker);
      const parent = norm.slice(0, idx).replace(/\/+$/, "");
      // Preserve the platform separators used by the rest of the UI.
      return parent ? parent.replace(/\//g, "\\") : "";
    }
    return raw;
  }

  /** @param {string} dataRoot */
  function libraryRootForDataRoot(dataRoot) {
    const trimmed = String(dataRoot || "")
      .trim()
      .replace(/[\\/]+$/, "");
    if (!trimmed) return "";
    const sep = trimmed.includes("/") ? "/" : "\\";
    return `${trimmed}${sep}MachineEmbroideryDesigns`;
  }

  async function browseDataRootFromBackend() {
    if (busyActive || isCompacting) return;
    const result = await browseSettingsDataRoot(settingsLibraryRoot || settingsDataRoot);
    if (!result.path) {
      if (result.error) {
        addToast(result.error, "error");
      }
      return;
    }

    // Normalise the picked folder to the internal data root so the catalogue
    // layout (Database/, MachineEmbroideryDesigns/, logs/) is not double-nested.
    const newDataRoot = normalizePickedDataRoot(result.path);

    // Begin the full catalogue migration to the freshly picked target.
    migrating = true;
    migrationError = "";
    migrationProgress = null;
    beginBusy("Migrating catalogue storage");
    try {
      unlistenMigration = await listenCatalogueStorageMigrationProgress(onMigrationProgress);
    } catch (error) {
      console.info("Could not subscribe to migration progress.", error);
      unlistenMigration = null;
    }

    const started = await startCatalogueStorageMigration(newDataRoot);
    if (started.error) {
      migrating = false;
      endBusy();
      migrationError = started.error;
      addToast(`Could not start catalogue migration: ${started.error}`, "error");
      await stopListeningToMigration();
      return;
    }
    if (started.summary) {
      settingsDataRoot = newDataRoot;
      settingsLibraryRoot = libraryRootForDataRoot(newDataRoot);
      settingsSaveState = "idle";
      showRestartConfirm = true;
      migrating = false;
      endBusy();
      await closeMigrationModal();
    }
  }

  /** Close/dismiss the migration modal and tear down any progress listener. */
  async function closeMigrationModal() {
    migrating = false;
    migrationError = "";
    migrationProgress = null;
    endBusy();
    await stopListeningToMigration();
  }

  /** @return {Promise<void>} */
  async function stopListeningToMigration() {
    if (typeof unlistenMigration === "function") {
      const fn = unlistenMigration;
      unlistenMigration = null;
      try {
        await fn();
      } catch (error) {
        console.info("Could not unlisten migration progress.", error);
      }
    }
  }

  async function handleCancelMigration() {
    const result = await cancelCatalogueStorageMigration();
    if (result.error) {
      addToast(`Could not cancel migration: ${result.error}`, "error");
    }
  }

  /** Launch the application restart after the user confirms. */
  async function handleRestart() {
    if (restarting) return;
    restarting = true;
    try {
      const res = await restartApplication();
      if (!res.restarted) {
        addToast(
          `Could not restart the application: ${res.error || "unknown error"}. Please close and reopen it manually so your new data location takes effect.`,
          "error"
        );
        restarting = false;
        showRestartConfirm = false;
        return;
      }
      // On success the process is relaunching; the window will close shortly.
    } catch (error) {
      addToast(`Failed to restart the application: ${error}`, "error");
      restarting = false;
      showRestartConfirm = false;
    }
  }

  let isOpeningLogFolder = $state(false);

  async function handleOpenLogFolder() {
    if (isOpeningLogFolder || busyActive || isCompacting) return;
    isOpeningLogFolder = true;
    try {
      const result = await openLogFolder();
      if (!result.success && result.error) {
        addToast(result.error, "error");
      }
    } catch (error) {
      addToast(String(error), "error");
    } finally {
      isOpeningLogFolder = false;
    }
  }

  onMount(() => {
    loadSettingsFromBackend();
    loadDbStats();
  });
</script>

<section class="settings-page space-y-6">
  <div class="settings-layout max-w-3xl space-y-6">
    {#if settingsLoading && !settingsLoaded}
      <div
        class="settings-alert settings-alert-info bg-[var(--notice-info-bg)] border border-[var(--notice-info-border)] text-[var(--notice-info-text)] rounded px-4 py-2 text-sm"
      >
        Loading settings...
      </div>
    {/if}

    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <h1 class="ui-page-title text-xl font-bold text-[var(--text-primary)]">
          Application Settings
        </h1>
        <a
          href="#/about/document/settings-guide"
          class="text-xs text-[var(--text-brand)] hover:underline font-medium inline-flex items-center gap-1 bg-[var(--surface-card-subtle)] border border-[var(--border-default)] px-2.5 py-1 rounded transition-colors"
          data-testid="settings-guide-link"
          title="Read the user-facing settings guide"
        >
          <span>📖</span>
          <span>Settings Guide</span>
        </a>
      </div>
    </div>

    <!-- Card 1: Interface Preferences (Immediate) -->
    <div
      class="settings-card bg-[var(--surface-card)] border border-[var(--border-default)] rounded shadow"
      data-testid="settings-interface-card"
    >
      <div
        class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border-default)] px-6 py-3.5"
      >
        <h2 class="text-base font-bold text-[var(--text-primary)]">Interface Preferences</h2>
        <span
          class="text-xs font-medium text-[var(--text-muted)] bg-[var(--surface-card-subtle)] border border-[var(--border-default)] rounded px-2 py-0.5"
        >
          Applies straight away
        </span>
      </div>

      <div class="p-6 space-y-6">
        <!-- 1. Appearance -->
        <div
          class="border-b border-[var(--border-default)] pb-6"
          data-testid="settings-appearance-section"
        >
          <h2
            class="text-sm font-semibold text-[var(--text-primary)] mb-1 flex items-center gap-1.5"
          >
            <span>🎨</span>
            <span>Appearance</span>
          </h2>
          <p class="text-sm text-[var(--text-secondary)] mb-3">
            Choose whether the application should follow your operating system theme, or force a
            light or dark theme.
          </p>
          <div class="flex flex-wrap gap-4">
            <label
              class="flex items-center gap-2 cursor-pointer text-sm text-[var(--text-primary)]"
            >
              <input
                type="radio"
                name="theme-mode"
                value="system"
                class="accent-[var(--text-brand)] cursor-pointer"
                checked={$themeStore === "system"}
                onchange={() => setTheme("system")}
                data-testid="theme-option-system"
              />
              <span>🌓 System Default</span>
            </label>
            <label
              class="flex items-center gap-2 cursor-pointer text-sm text-[var(--text-primary)]"
            >
              <input
                type="radio"
                name="theme-mode"
                value="light"
                class="accent-[var(--text-brand)] cursor-pointer"
                checked={$themeStore === "light"}
                onchange={() => setTheme("light")}
                data-testid="theme-option-light"
              />
              <span>☀️ Light</span>
            </label>
            <label
              class="flex items-center gap-2 cursor-pointer text-sm text-[var(--text-primary)]"
            >
              <input
                type="radio"
                name="theme-mode"
                value="dark"
                class="accent-[var(--text-brand)] cursor-pointer"
                checked={$themeStore === "dark"}
                onchange={() => setTheme("dark")}
                data-testid="theme-option-dark"
              />
              <span>🌙 Dark</span>
            </label>
          </div>
        </div>

        <!-- 1b. Page Tips -->
        <PageTipsSetting />
      </div>
    </div>

    <!-- Card 2: Configuration (Requires Save settings) -->
    <form
      class="settings-card settings-form bg-[var(--surface-card)] border border-[var(--border-default)] rounded shadow"
      onsubmit={saveSettingsFromBackend}
      data-testid="settings-configuration-card"
    >
      <div
        class="sticky top-0 z-20 flex flex-wrap items-center justify-between gap-3 rounded-t border-b border-[var(--border-default)] bg-[var(--surface-card)] px-6 py-3.5 shadow-sm backdrop-blur"
        data-testid="settings-header"
      >
        <div>
          <h2 class="text-base font-bold text-[var(--text-primary)]">Configuration</h2>
          <p class="text-xs text-[var(--text-muted)]">
            Changes in this section are saved when you click Save settings.
          </p>
        </div>
        <div class="flex shrink-0 items-center gap-3">
          {#if settingsIsDirty}
            <span
              class="flex items-center gap-1.5 text-xs font-medium text-[var(--text-brand)]"
              data-testid="settings-dirty-hint"
            >
              <span
                aria-hidden="true"
                class="inline-block h-2 w-2 rounded-full bg-[var(--control-accent)]"
              ></span>
              Unsaved changes
            </span>
          {/if}
          <button
            type="submit"
            class="settings-primary-button menu-button-primary"
            disabled={!settingsIsDirty ||
              settingsSaveState === "saving" ||
              busyActive ||
              (settingsLoading && !settingsLoaded)}
            title={settingsIsDirty ? "Save your changes" : "No unsaved changes"}
          >
            {settingsSaveState === "saving" ? "Saving..." : "Save settings"}
          </button>
        </div>
      </div>

      <div class="p-6 space-y-6">
        <!-- 2. Digitising & Format Rules -->
        <div
          class="border-b border-[var(--border-default)] pb-6 space-y-5"
          data-testid="settings-format-rules-section"
        >
          <div data-testid="settings-master-formats-section">
            <h2
              class="text-sm font-semibold text-[var(--text-primary)] mb-1 flex items-center gap-1.5"
            >
              <span>🧵</span>
              <span>Digitising &amp; Master File Formats</span>
            </h2>
            <p class="text-sm text-[var(--text-secondary)] mb-3">
              Select the digitising software and master working formats you use. When scanning and
              importing, these editable source files will be paired alongside machine stitch files.
              Unchecked formats are ignored.
            </p>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 mb-3">
              {#each MASTER_FORMAT_PRESETS as preset}
                <label
                  class="flex items-start gap-2.5 p-2.5 rounded border border-[var(--border-default)] bg-[var(--surface-card-subtle)] hover:bg-[var(--surface-hover)] cursor-pointer text-sm text-[var(--text-primary)] transition-colors"
                  data-testid={`master-format-preset-${preset.id}`}
                >
                  <input
                    type="checkbox"
                    class="mt-0.5 rounded border-[var(--border-default)] accent-[var(--text-brand)] cursor-pointer"
                    checked={isPresetEnabled(preset)}
                    onchange={() => togglePreset(preset)}
                    disabled={busyActive}
                  />
                  <div>
                    <span class="font-medium text-[var(--text-primary)] block">{preset.name}</span>
                    <span class="text-xs text-[var(--text-muted)] font-mono">{preset.desc}</span>
                  </div>
                </label>
              {/each}
            </div>
            <div>
              <label
                for="settings-custom-master-formats"
                class="block text-xs font-semibold text-[var(--text-secondary)] mb-1"
              >
                Additional / Custom extensions <span class="font-normal text-[var(--text-muted)]"
                  >(comma-separated)</span
                >
              </label>
              <input
                id="settings-custom-master-formats"
                type="text"
                value={settingsCustomMasterFormats}
                oninput={(e) =>
                  handleCustomFormatsChange(/** @type {HTMLInputElement} */ (e.target).value)}
                placeholder="e.g. pxf, pat"
                disabled={busyActive}
                class="settings-input border border-[var(--border-default)] rounded px-3 py-1.5 text-sm font-mono w-full sm:w-80"
                data-testid="settings-custom-master-formats"
              />
              <p class="mt-1 text-xs text-[var(--text-muted)]">
                Active formats: <span class="font-mono text-[var(--text-brand)]"
                  >{settingsEnabledMasterFormats || "none"}</span
                >
              </p>
            </div>
          </div>

          <div
            class="border-t border-[var(--border-default)] pt-5"
            data-testid="settings-preferred-format-section"
          >
            <h2
              class="text-sm font-semibold text-[var(--text-primary)] mb-1 flex items-center gap-1.5"
            >
              <span>🧵</span>
              <span>Preferred Stitch Format</span>
            </h2>
            <p class="text-sm text-[var(--text-secondary)] mb-3">
              Select your primary machine stitch format. When multiple stitch formats exist for a
              design, your preferred format is prioritised for preview rendering and editor launch.
            </p>
            <div class="space-y-2">
              <label
                for="settings-preferred-stitch-format"
                class="block text-xs font-semibold text-[var(--text-muted)] uppercase tracking-wide"
              >
                Primary Stitch Format
              </label>
              <select
                id="settings-preferred-stitch-format"
                bind:value={settingsPreferredStitchFormat}
                disabled={busyActive}
                class="settings-input border border-[var(--border-default)] rounded px-3 py-2 text-sm w-72"
                data-testid="settings-preferred-stitch-format-select"
              >
                <option value="pes">PES (Brother, Baby Lock, Bernina)</option>
                <option value="jef">JEF (Janome, Elna, Kenmore)</option>
                <option value="vp3">VP3 (Husqvarna Viking, Pfaff)</option>
                <option value="dst">DST (Tajima / Commercial)</option>
                <option value="exp">EXP (Melco, Bernina)</option>
                <option value="hus">HUS (Husqvarna)</option>
              </select>
            </div>
          </div>

          <div
            class="border-t border-[var(--border-default)] pt-5"
            data-testid="settings-alphabet-compression-section"
          >
            <h2
              class="text-sm font-semibold text-[var(--text-primary)] mb-1 flex items-center gap-1.5"
            >
              <span>🔤</span>
              <span>Alphabet &amp; Font Compression</span>
            </h2>
            <p class="text-sm text-[var(--text-secondary)] mb-3">
              Choose how digital embroidery font and alphabet packages are catalogued during import.
            </p>
            <label
              class="flex items-start gap-2.5 p-3 rounded border border-[var(--border-default)] bg-[var(--surface-card-subtle)] hover:bg-[var(--surface-hover)] cursor-pointer text-sm text-[var(--text-primary)] transition-colors"
              data-testid="settings-zip-alphabets-label"
            >
              <input
                type="checkbox"
                class="mt-0.5 rounded border-[var(--border-default)] accent-[var(--text-brand)] cursor-pointer"
                checked={settingsZipAlphabets}
                onchange={(e) =>
                  (settingsZipAlphabets = /** @type {HTMLInputElement} */ (e.target).checked)}
                disabled={busyActive}
                data-testid="settings-zip-alphabets-checkbox"
              />
              <div>
                <span class="font-medium text-[var(--text-primary)] block">
                  Compress full alphabet sets and catalogue preview samples only
                </span>
                <span class="text-xs text-[var(--text-secondary)] block mt-0.5">
                  When enabled, imports detect alphabet collections and compress the full font set
                  into a companion .zip archive (or copy an existing companion .zip) in the designs
                  folder. Only representative preview glyphs (Upper A, Lower a, 9, and all
                  punctuation &amp; symbol glyphs) for each size are catalogued in the database.
                </span>
              </div>
            </label>
          </div>
        </div>

        <!-- 3. Google Gemini & AI Tagging -->
        <div
          class="border-b border-[var(--border-default)] pb-6 space-y-4"
          data-testid="settings-gemini-section"
        >
          <div>
            <h2
              class="text-sm font-semibold text-[var(--text-primary)] mb-1 flex items-center gap-1.5"
            >
              <span>✨</span>
              <span>Google Gemini &amp; AI Tagging</span>
            </h2>
            <p class="text-sm text-[var(--text-secondary)]">
              The Google API key is only required if you want your designs to be tagged
              automatically by Google AI in Batch Operations.
              <a href={settingsHelpUrl} class="text-[var(--text-brand)] hover:underline"
                >Press here for more information.</a
              >
            </p>
          </div>

          <div>
            <label
              for="settings-google-api-key"
              class="block text-sm font-semibold text-[var(--text-secondary)] mb-1">API key</label
            >
            <div class="flex items-center gap-2">
              <input
                id="settings-google-api-key"
                type={settingsApiKeyRevealed ? "text" : "password"}
                bind:value={settingsGoogleApiKey}
                placeholder="AIzaSy..."
                autocomplete="off"
                spellcheck="false"
                class="settings-input flex-1 border border-[var(--border-default)] rounded px-3 py-2 text-sm font-mono"
              />
              <button
                type="button"
                class="settings-secondary-button border border-[var(--border-default)] rounded px-3 py-2 text-sm disabled:opacity-50 disabled:cursor-not-allowed"
                aria-label="Show or hide API key"
                aria-pressed={settingsApiKeyRevealed}
                title={settingsApiKeyRevealed ? "Hide API key" : "Show API key"}
                disabled={busyActive || isCompacting}
                onclick={toggleSettingsApiKeyVisibility}
              >
                <span aria-hidden="true" class="settings-eye-icon"
                  >{settingsApiKeyRevealed ? "🙈" : "👁"}</span
                >
              </button>
            </div>
            <p class="mt-2 text-xs text-[var(--text-muted)]">
              {#if settingsHasGoogleApiKey}
                A key is currently saved. You can leave it as-is or replace it here.
              {:else}
                Leave this blank if you only want File &amp; Folder Rules tagging with no Google AI
                calls.
              {/if}
            </p>
          </div>

          <div>
            <label class="flex flex-col gap-1 text-sm text-[var(--text-primary)] cursor-pointer">
              <span class="flex items-center gap-2">
                <input
                  type="checkbox"
                  bind:checked={settingsAiFreeTier}
                  class="rounded border-[var(--border-default)] accent-[var(--text-brand)]"
                />
                My Google API key is on the <strong>free tier</strong>
              </span>
              <span class="text-xs text-[var(--text-muted)]"
                >Tick this only if your key is on the free tier - it has stricter rate limits.</span
              >
            </label>
          </div>

          <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
            <div>
              <label
                for="settings-ai-batch-size"
                class="block text-sm font-semibold text-[var(--text-secondary)] mb-1"
              >
                AI tagging batch size <span class="font-normal text-[var(--text-muted)]"
                  >(optional)</span
                >
              </label>
              <input
                id="settings-ai-batch-size"
                type="number"
                min="1"
                bind:value={settingsAiBatchSize}
                placeholder="e.g. 100"
                class="settings-input border border-[var(--border-default)] rounded px-3 py-2 text-sm w-full"
              />
              <p class="mt-1 text-xs text-[var(--text-muted)]">
                Designs processed per batch (default 100).
              </p>
            </div>
            <div>
              <label
                for="settings-ai-commit-every"
                class="block text-sm font-semibold text-[var(--text-secondary)] mb-1"
              >
                Commit every <span class="font-normal text-[var(--text-muted)]">(optional)</span>
              </label>
              <input
                id="settings-ai-commit-every"
                type="number"
                min="1"
                bind:value={settingsAiCommitEvery}
                placeholder="e.g. 100"
                class="settings-input border border-[var(--border-default)] rounded px-3 py-2 text-sm w-full"
              />
              <p class="mt-1 text-xs text-[var(--text-muted)]">
                Progress/commit cadence during a run (default 100).
              </p>
            </div>
            <div>
              <label
                for="settings-ai-workers"
                class="block text-sm font-semibold text-[var(--text-secondary)] mb-1"
              >
                Workers <span class="font-normal text-[var(--text-muted)]">(optional)</span>
              </label>
              <input
                id="settings-ai-workers"
                type="number"
                min="1"
                max="32"
                bind:value={settingsAiWorkers}
                placeholder={`e.g. ${settingsDefaultWorkers}${settingsAiFreeTier ? " (free tier)" : ""}`}
                class="settings-input border border-[var(--border-default)] rounded px-3 py-2 text-sm w-full"
              />
              <p class="mt-1 text-xs text-[var(--text-muted)]">
                Designs tagged in parallel (default {settingsDefaultWorkers}). Lower to avoid Gemini
                rate-limit (429) errors.
              </p>
            </div>
          </div>

          <div>
            <label
              for="settings-ai-delay"
              class="block text-sm font-semibold text-[var(--text-secondary)] mb-1"
            >
              Delay between Gemini calls (seconds) <span
                class="font-normal text-[var(--text-muted)]">(optional)</span
              >
            </label>
            <input
              id="settings-ai-delay"
              type="number"
              min="0"
              step="0.5"
              bind:value={settingsAiDelay}
              placeholder={`e.g. ${settingsDefaultDelay}`}
              class="settings-input border border-[var(--border-default)] rounded px-3 py-2 text-sm w-56"
            />
            <p class="mt-1 text-xs text-[var(--text-muted)]">
              Seconds to wait between API calls. Increase this if you see <em
                >429 Too Many Requests</em
              >
              errors. Leave blank for the default ({settingsDefaultDelay} s) shown above. Also applies
              to batch operations on the
              <a href="#/admin/batch-operations" class="text-[var(--text-brand)] hover:underline"
                >Batch Operations</a
              > page.
            </p>
          </div>

          <div>
            <label
              for="settings-ai-model"
              class="block text-sm font-semibold text-[var(--text-secondary)] mb-1"
            >
              Gemini model <span class="font-normal text-[var(--text-muted)]">(optional)</span>
            </label>
            <div class="flex flex-wrap items-center gap-2">
              <select
                id="settings-ai-model"
                bind:value={settingsAiGeminiModel}
                disabled={!settingsHasGoogleApiKey || busyActive}
                class="settings-input border border-[var(--border-default)] rounded px-3 py-2 text-sm w-72"
              >
                <option value="">Auto-select (recommended)</option>
                {#each settingsGeminiModels as modelName}
                  <option value={modelName}>{modelName}</option>
                {/each}
              </select>
              <button
                type="button"
                class="menu-button-secondary px-3 py-2 text-sm"
                onclick={loadGeminiModels}
                disabled={!settingsHasGoogleApiKey || settingsModelsLoading || busyActive}
              >
                {settingsModelsLoading ? "Loading…" : "Refresh"}
              </button>
              <button
                type="button"
                class="menu-button-secondary px-3 py-2 text-sm"
                onclick={testSelectedModel}
                disabled={!settingsHasGoogleApiKey || settingsModelTesting || busyActive}
              >
                {settingsModelTesting ? "Testing…" : "Test model"}
              </button>
            </div>
            <p class="mt-1 text-xs text-[var(--text-muted)]">
              Model used for Gemini Vision tagging. Leave blank to let the app auto-select an
              available Gemini model. If a model you pick is later retired, the app falls back to
              auto-selection at run time.
            </p>
            <p class="mt-1 text-xs text-[var(--text-muted)]">
              <strong>Flash models are recommended</strong> — they are the fastest and cheapest for tagging.
              Pro/thinking models cost more and run slower for the same small tag prompt.
            </p>
            {#if settingsModelTestMessage}
              <p class="mt-1 text-xs text-[var(--text-secondary)]">{settingsModelTestMessage}</p>
            {/if}
          </div>
        </div>

        <!-- 4. Database Maintenance & Diagnostics -->
        <div class="space-y-4" data-testid="settings-db-maintenance-section">
          <div>
            <h2
              class="text-sm font-semibold text-[var(--text-primary)] mb-1 flex items-center gap-1.5"
            >
              <span>🗄️</span>
              <span>Database Maintenance</span>
            </h2>
            <p class="text-sm text-[var(--text-secondary)]">
              Monitor SQLite database storage usage, configure automatic background checks, and
              compact unused space to keep the catalogue fast. Your embroidery files are never
              modified.
            </p>
          </div>

          {#if dbStats}
            <div class="grid grid-cols-2 gap-3 text-sm">
              <div
                class="bg-[var(--surface-card-subtle)] border border-[var(--border-default)] rounded p-3"
              >
                <p class="text-xs font-semibold text-[var(--text-muted)] uppercase">
                  Database size
                </p>
                <p class="text-lg font-bold text-[var(--text-primary)]">
                  {formatBytes(dbStats.file_size_bytes)}
                </p>
              </div>
              <div
                class="bg-[var(--surface-card-subtle)] border border-[var(--border-default)] rounded p-3"
              >
                <p class="text-xs font-semibold text-[var(--text-muted)] uppercase">Recoverable</p>
                <p class="text-lg font-bold text-[var(--notice-success-text)]">
                  {formatBytes(dbStats.reclaimable_bytes)}
                </p>
              </div>
            </div>
            {#if dbStats.near_fat32_limit}
              <div
                class="bg-[var(--notice-warn-bg)] border border-[var(--notice-warn-border)] text-[var(--notice-warn-text)] rounded p-3 text-xs space-y-1"
                data-testid="db-fat32-warning"
              >
                <p class="font-semibold text-[var(--notice-warn-text)]">
                  ⚠️ Database Approaching 4 GB FAT32 Limit
                </p>
                <p>
                  Your database is currently {formatBytes(dbStats.file_size_bytes)}. Your catalogue
                  data root maybe on a FAT32-formatted drive (common with SD cards and USB flash
                  drives). FAT32 imposes a strict 4 GB maximum single-file size limit regardless of
                  how much free space remains on the card.
                </p>
                <p class="opacity-90">
                  Consider backing up your catalogue and reformatting the card to <strong
                    >exFAT</strong
                  >
                  or <strong>NTFS</strong>.
                </p>
              </div>
            {/if}
          {:else}
            <p class="text-xs text-[var(--text-muted)] italic">Database statistics unavailable.</p>
          {/if}

          <div>
            <button
              type="button"
              class="settings-primary-button menu-button-primary"
              onclick={promptManualCompaction}
              disabled={isCompacting || isBackingUpForCompact || busyActive}
            >
              {isCompacting
                ? "Compacting…"
                : isBackingUpForCompact
                  ? "Backing up…"
                  : "Optimise & Compact Database"}
            </button>
            <p class="mt-1.5 text-xs text-[var(--text-muted)]">
              Runs a full database optimisation (VACUUM + PRAGMA optimize).
              {#if dbStats && dbStats.file_size_bytes > 0}
                Requires at least {formatBytes(dbStats.file_size_bytes)} of free space on {databaseLocationDrive}.
              {:else}
                Requires free space on {databaseLocationDrive} equal to at least the current database
                size.
              {/if}
            </p>
          </div>

          <div>
            <label
              for="settings-db-idle-check-interval"
              class="block text-sm font-semibold text-[var(--text-secondary)] mb-1"
            >
              Database health check interval (seconds)
            </label>
            <input
              id="settings-db-idle-check-interval"
              type="number"
              min="5"
              bind:value={settingsDbIdleCheckIntervalSecs}
              placeholder="e.g. 1800"
              class="settings-input border border-[var(--border-default)] rounded px-3 py-2 text-sm w-48"
            />
            <p class="mt-1 text-xs text-[var(--text-muted)]">
              How often the app checks for database fragmentation (default 1800 = 30 minutes). When
              free space exceeds 20% and 20&nbsp;MB, a background scan reclaims the space without
              pausing the app. Minimum 5 seconds (for testing).
            </p>
          </div>
        </div>
      </div>
    </form>

    <!-- Card 3: Catalogue Storage & Diagnostics (Immediate) -->
    <div
      class="settings-card bg-[var(--surface-card)] border border-[var(--border-default)] rounded shadow"
      data-testid="settings-storage-card"
    >
      <div
        class="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border-default)] px-6 py-3.5"
      >
        <h2 class="text-base font-bold text-[var(--text-primary)]">
          Catalogue Storage &amp; Diagnostics
        </h2>
        <span
          class="text-xs font-medium text-[var(--text-muted)] bg-[var(--surface-card-subtle)] border border-[var(--border-default)] rounded px-2 py-0.5"
        >
          Applies straight away
        </span>
      </div>

      <div class="p-6 space-y-6">
        <!-- 5. Catalogue Storage -->
        <div class="space-y-4" data-testid="settings-catalogue-storage-section">
          <div>
            <h2
              class="text-sm font-semibold text-[var(--text-primary)] mb-1 flex items-center gap-1.5"
            >
              <span>💾</span>
              <span>Catalogue Storage</span>
            </h2>
            <p class="text-sm text-[var(--text-secondary)]">
              Large catalogue data lives under a single home folder.
              {#if settingsCanConfigureDataRoot}
                You can point this to a different location. Changes apply after restarting the app,
                and any missing managed files are copied into the new location automatically.
              {:else}
                In {settingsAppMode} mode this location follows the application folder automatically.
              {/if}
            </p>
          </div>

          {#if settingsCanConfigureDataRoot}
            <div>
              <label
                for="settings-data-root"
                class="block text-sm font-semibold text-[var(--text-secondary)] mb-1"
                >Catalogue data location</label
              >
              <div class="flex items-center gap-2">
                <input
                  id="settings-data-root"
                  type="text"
                  bind:value={settingsLibraryRoot}
                  placeholder="D:\\EmbroideryCatalogueData\\MachineEmbroideryDesigns"
                  spellcheck="false"
                  disabled={busyActive || isCompacting}
                  class="settings-input flex-1 border border-[var(--border-default)] rounded px-3 py-2 text-sm font-mono"
                />
                <button
                  type="button"
                  class="settings-secondary-button border border-[var(--border-default)] rounded px-3 py-2 text-sm disabled:opacity-50 disabled:cursor-not-allowed"
                  onclick={browseDataRootFromBackend}
                  disabled={busyActive || isCompacting}
                >
                  Browse…
                </button>
              </div>
              <p class="mt-1 text-xs text-[var(--text-muted)]">
                Points to the design library folder (MachineEmbroideryDesigns). Selecting a new
                location safely migrates your database and design files, then restarts the app.
              </p>
            </div>
          {/if}

          <div
            class="bg-[var(--surface-card-subtle)] border border-[var(--border-default)] rounded-lg p-4 space-y-3 text-xs"
          >
            <h3 class="font-semibold text-[var(--text-primary)] uppercase tracking-wide">
              Active Storage Locations
            </h3>
            <div>
              <span class="block text-[var(--text-muted)] font-medium mb-0.5">Data Root</span>
              <code class="block font-mono text-[var(--text-secondary)] break-all"
                >{settingsDataRoot}</code
              >
            </div>
            <div>
              <span class="block text-[var(--text-muted)] font-medium mb-0.5">Database File</span>
              <code class="block font-mono text-[var(--text-secondary)] break-all"
                >{settingsDatabasePath}</code
              >
            </div>
            <div>
              <span class="block text-[var(--text-muted)] font-medium mb-0.5">Log Folder</span>
              <div class="flex items-center gap-2.5 flex-wrap">
                <code class="font-mono text-[var(--text-secondary)] break-all"
                  >{settingsLogFolder}</code
                >
                <button
                  type="button"
                  class="menu-button-secondary text-xs px-2.5 py-1 font-medium whitespace-nowrap shrink-0"
                  onclick={handleOpenLogFolder}
                  disabled={busyActive || isCompacting || isOpeningLogFolder}
                  data-testid="settings-open-log-folder-button"
                >
                  {isOpeningLogFolder ? "Opening…" : "Open Folder"}
                </button>
              </div>
            </div>
          </div>
        </div>

        <!-- Product Licence Navigation Note -->
        <div
          class="border-t border-[var(--border-default)] pt-4 flex items-center justify-between text-xs text-[var(--text-muted)]"
        >
          <p>
            Looking to manage your product licence registration?
            <a href="#/about" class="text-[var(--text-brand)] hover:underline font-medium">
              View About &amp; Licence Registration
            </a>
          </p>
        </div>
      </div>
    </div>
  </div>
</section>

{#if showRestartConfirm}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4"
    role="dialog"
    aria-modal="true"
    aria-label="Restart required"
    data-testid="settings-restart-dialog"
  >
    <div
      class="modal-dialog bg-[var(--surface-card)] border border-[var(--border-default)] rounded-xl shadow-lg max-w-md w-full p-6 space-y-4"
    >
      <h2 class="text-lg font-bold text-[var(--text-primary)]">Restart required</h2>
      <p class="text-sm text-[var(--text-secondary)]">
        Your new data location has been saved. Embroidery Catalogue needs to restart so it can begin
        using <span class="font-medium text-[var(--text-primary)]">{settingsDataRoot}</span>.
      </p>
      <div class="flex items-center justify-end gap-2 pt-2">
        <button
          type="button"
          onclick={handleRestart}
          disabled={restarting || busyActive}
          class="menu-button-primary"
          data-testid="settings-restart-now"
        >
          {#if restarting}
            Restarting…
          {:else}
            Restart now
          {/if}
        </button>
      </div>
    </div>
  </div>
{/if}

{#if migrating || migrationProgress || migrationError}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4"
    role="dialog"
    aria-modal="true"
    aria-label="Catalogue storage migration"
    data-testid="catalogue-migration-dialog"
  >
    <div
      class="modal-dialog bg-[var(--surface-card)] border border-[var(--border-default)] rounded-xl shadow-lg max-w-md w-full p-6 space-y-4"
    >
      <h2 class="text-lg font-bold text-[var(--text-primary)]">Moving your catalogue…</h2>
      <p class="text-sm text-[var(--text-secondary)]">
        Your database and design library are being moved to the new storage location. Your original
        embroidery files remain untouched.
      </p>

      {#if migrationError}
        <div
          class="bg-[var(--notice-error-bg)] border border-[var(--notice-error-border)] text-[var(--notice-error-text)] rounded px-3 py-2 text-sm"
          data-testid="catalogue-migration-error"
        >
          {migrationError}
        </div>
      {/if}

      {#if migrationProgress}
        <div>
          <div class="flex items-center justify-between text-xs text-[var(--text-muted)] mb-1">
            <span data-testid="catalogue-migration-status">{migrationProgress.status_message}</span>
            <span>{Math.round(migrationProgress.percent * 100)}%</span>
          </div>
          <div class="w-full bg-[var(--surface-card-muted)] rounded-full h-2 overflow-hidden">
            <div
              class="h-2 bg-[var(--control-accent)] rounded-full transition-all"
              style="width: {Math.round(migrationProgress.percent * 100)}%"
              data-testid="catalogue-migration-progress-bar"
            ></div>
          </div>
          <p class="mt-2 text-xs text-[var(--text-muted)]" data-testid="catalogue-migration-counts">
            {migrationProgress.items_copied} of {migrationProgress.total_items} files
          </p>
        </div>
      {/if}

      {#if migrating}
        <div class="flex items-center justify-end gap-2 pt-2">
          <button
            type="button"
            onclick={handleCancelMigration}
            class="menu-button-secondary"
            data-testid="cancel-catalogue-migration"
          >
            Cancel
          </button>
        </div>
      {:else if migrationError || migrationProgress}
        <div class="flex items-center justify-end gap-2 pt-2">
          <button
            type="button"
            onclick={closeMigrationModal}
            class="menu-button-primary"
            data-testid="close-catalogue-migration"
          >
            Close
          </button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<ConfirmCompactDatabaseModal
  open={showCompactConfirm}
  dbSizeBytes={dbStats?.file_size_bytes ?? 0}
  reclaimableBytes={dbStats?.reclaimable_bytes ?? 0}
  driveLetter={databaseLocationDrive}
  {isCompacting}
  isBackingUp={isBackingUpForCompact}
  onClose={() => (showCompactConfirm = false)}
  onCompactOnly={handleCompactOnly}
  onBackupAndCompact={handleBackupAndCompact}
/>
