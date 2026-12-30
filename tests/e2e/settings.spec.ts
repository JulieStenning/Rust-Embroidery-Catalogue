// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { test, expect } from "./fixtures";
import { clickNav, gotoRoute, mainMenu } from "./helpers";

/**
 * End-to-end tests for the "Settings" tab on the Application Settings page
 * (accessed via top navigation "Admin: System" or `#/admin/system/settings`).
 *
 * Exercises the real Tauri WebView2 application, IPC layer, and SQLite database.
 * Uses a mock Gemini API key for safe AI configuration testing.
 */
test.describe.serial("application settings", () => {
  test("navigates to Application Settings from the top menu link and defaults to Settings tab", async ({
    page,
  }) => {
    // Navigate via top menu link
    await clickNav(page, "System");

    // Page title and header are rendered
    await expect(
      page.getByRole("heading", { name: "Application Settings", exact: true }),
    ).toBeVisible();

    // Tablist has Settings selected by default
    const tablist = page.getByTestId("system-maintenance-tablist");
    await expect(tablist).toBeVisible();

    const settingsTab = page.getByTestId("system-tab-settings");
    const backupTab = page.getByTestId("system-tab-backup");
    const discrepanciesTab = page.getByTestId("system-tab-discrepancies");

    await expect(settingsTab).toBeVisible();
    await expect(settingsTab).toHaveAttribute("aria-selected", "true");
    await expect(backupTab).toBeVisible();
    await expect(backupTab).toHaveAttribute("aria-selected", "false");
    await expect(discrepanciesTab).toBeVisible();
    await expect(discrepanciesTab).toHaveAttribute("aria-selected", "false");

    // System admin link in navbar is active
    const systemNavlink = mainMenu(page).getByRole("link", { name: "System" });
    await expect(systemNavlink).toHaveClass(/menu-link-active/);
  });

  test("deep links to #/admin/system and supports tab switching", async ({
    page,
  }) => {
    // Bare hub URL defaults to settings
    await gotoRoute(page, "#/admin/system");
    await expect(
      page.getByRole("heading", { name: "Application Settings", exact: true }),
    ).toBeVisible();

    const tablist = page.getByTestId("system-maintenance-tablist");
    const settingsTab = page.getByTestId("system-tab-settings");
    const backupTab = page.getByTestId("system-tab-backup");
    const discrepanciesTab = page.getByTestId("system-tab-discrepancies");

    // Switch to Backup & Restore tab
    await backupTab.click();
    await expect(backupTab).toHaveAttribute("aria-selected", "true");
    await expect(settingsTab).toHaveAttribute("aria-selected", "false");
    await expect(
      page.getByRole("heading", { name: "Backup & Restore" }),
    ).toBeVisible();

    // Switch to Library Discrepancies tab
    await discrepanciesTab.click();
    await expect(discrepanciesTab).toHaveAttribute("aria-selected", "true");
    await expect(backupTab).toHaveAttribute("aria-selected", "false");
    await expect(
      page.getByRole("heading", { name: "Library Discrepancies" }),
    ).toBeVisible();

    // Switch back to Settings tab
    await settingsTab.click();
    await expect(settingsTab).toHaveAttribute("aria-selected", "true");
    await expect(discrepanciesTab).toHaveAttribute("aria-selected", "false");
    await expect(
      page.getByRole("heading", { name: "Application Settings", exact: true }),
    ).toBeVisible();
  });

  test("renders initial clean form state with Save button disabled", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");
    await expect(
      page.getByRole("heading", { name: "Application Settings", exact: true }),
    ).toBeVisible();

    // Key input controls exist
    await expect(page.locator("#settings-google-api-key")).toBeVisible();
    await expect(page.locator("#settings-ai-batch-size")).toBeVisible();
    await expect(page.locator("#settings-ai-commit-every")).toBeVisible();
    await expect(page.locator("#settings-ai-workers")).toBeVisible();
    await expect(page.locator("#settings-ai-delay")).toBeVisible();
    await expect(page.locator("#settings-ai-model")).toBeVisible();
    await expect(
      page.locator("#settings-db-idle-check-interval"),
    ).toBeVisible();

    // Save button is initially disabled and dirty hint is hidden
    const saveButton = page.getByRole("button", { name: "Save settings" });
    await expect(saveButton).toBeVisible();
    await expect(saveButton).toBeDisabled();
    await expect(page.getByTestId("settings-dirty-hint")).toBeHidden();

    // Database FAT32 limit approaching warning is hidden for normal sized database
    await expect(page.getByTestId("db-fat32-warning")).toBeHidden();

    // AI Model controls are disabled when no API key is present
    await expect(page.locator("#settings-ai-model")).toBeDisabled();
    await expect(
      page.getByRole("button", { name: "Refresh", exact: true }),
    ).toBeDisabled();
    await expect(
      page.getByRole("button", { name: "Test model", exact: true }),
    ).toBeDisabled();

    // Catalogue storage controls are visible and enabled
    const dataRootInput = page.locator("#settings-data-root");
    const browseButton = page.getByRole("button", {
      name: "Browse…",
      exact: true,
    });
    await expect(dataRootInput).toBeVisible();
    await expect(dataRootInput).toBeEnabled();
    await expect(browseButton).toBeVisible();
    await expect(browseButton).toBeEnabled();
  });

  test("toggles API key password visibility", async ({ page }) => {
    await gotoRoute(page, "#/admin/system/settings");
    const apiKeyInput = page.locator("#settings-google-api-key");
    const toggleButton = page.getByRole("button", {
      name: "Show or hide API key",
    });

    // Default: masked password
    await expect(apiKeyInput).toHaveAttribute("type", "password");
    await expect(toggleButton).toHaveAttribute("aria-pressed", "false");

    // Click toggle to reveal
    await toggleButton.click();
    await expect(apiKeyInput).toHaveAttribute("type", "text");
    await expect(toggleButton).toHaveAttribute("aria-pressed", "true");

    // Click toggle to re-mask
    await toggleButton.click();
    await expect(apiKeyInput).toHaveAttribute("type", "password");
    await expect(toggleButton).toHaveAttribute("aria-pressed", "false");
  });

  test("tracks dirty state and reverts when value is restored", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");
    const batchSizeInput = page.locator("#settings-ai-batch-size");
    const saveButton = page.getByRole("button", { name: "Save settings" });
    const dirtyHint = page.getByTestId("settings-dirty-hint");

    const originalValue = await batchSizeInput.inputValue();

    // Modify value -> marks dirty
    await batchSizeInput.fill("123");
    await expect(dirtyHint).toBeVisible();
    await expect(saveButton).toBeEnabled();

    // Revert value -> marks clean
    await batchSizeInput.fill(originalValue);
    await expect(dirtyHint).toBeHidden();
    await expect(saveButton).toBeDisabled();
  });

  test("toggles free-tier checkbox and updates placeholder hints dynamically", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");
    const freeTierCheckbox = page.getByRole("checkbox", { name: /free tier/i });
    const workersInput = page.locator("#settings-ai-workers");
    const delayInput = page.locator("#settings-ai-delay");

    // Initially unchecked (standard tier: workers 4, delay 0)
    if (await freeTierCheckbox.isChecked()) {
      await freeTierCheckbox.uncheck();
      const saveBtn = page.getByRole("button", { name: "Save settings" });
      if (await saveBtn.isEnabled()) await saveBtn.click();
    }

    await expect(workersInput).toHaveAttribute("placeholder", /e\.g\. 4/);
    await expect(delayInput).toHaveAttribute("placeholder", /e\.g\. 0/);

    // Check free tier -> updates placeholders (workers 2 (free tier), delay 10)
    await freeTierCheckbox.check();
    await expect(page.getByTestId("settings-dirty-hint")).toBeVisible();
    await expect(workersInput).toHaveAttribute(
      "placeholder",
      /e\.g\. 2 \(free tier\)/,
    );
    await expect(delayInput).toHaveAttribute("placeholder", /e\.g\. 10/);

    // Uncheck free tier -> restores placeholders
    await freeTierCheckbox.uncheck();
    await expect(workersInput).toHaveAttribute("placeholder", /e\.g\. 4/);
    await expect(delayInput).toHaveAttribute("placeholder", /e\.g\. 0/);
  });

  test("configures mock Gemini API key, tests UI enablement, and persists across reload", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");

    const apiKeyInput = page.locator("#settings-google-api-key");
    const modelSelect = page.locator("#settings-ai-model");
    const refreshButton = page.getByRole("button", {
      name: "Refresh",
      exact: true,
    });
    const testModelButton = page.getByRole("button", {
      name: "Test model",
      exact: true,
    });
    const saveButton = page.getByRole("button", { name: "Save settings" });
    const dirtyHint = page.getByTestId("settings-dirty-hint");

    // Enter mock Gemini API key
    const mockApiKey = "mock-gemini-api-key-playwright-e2e";
    await apiKeyInput.fill(mockApiKey);

    // Form is now dirty
    await expect(dirtyHint).toBeVisible();
    await expect(saveButton).toBeEnabled();

    // Model controls are now dynamically enabled
    await expect(modelSelect).toBeEnabled();
    await expect(refreshButton).toBeEnabled();
    await expect(testModelButton).toBeEnabled();

    // Helper text reflects that a key is now present
    await expect(
      page.getByText(
        "A key is currently saved. You can leave it as-is or replace it here.",
      ),
    ).toBeVisible();

    // Test model button triggers test without crashing
    await testModelButton.click();
    // After clicking Test model with an empty model selection, it warns to select a model
    await expect(
      page.getByText("Enter or pick a Gemini model to test."),
    ).toBeVisible();

    // Set other settings values
    await page.locator("#settings-ai-batch-size").fill("150");
    await page.locator("#settings-ai-commit-every").fill("75");
    await page.locator("#settings-ai-workers").fill("3");
    await page.locator("#settings-ai-delay").fill("1.5");
    await page.locator("#settings-db-idle-check-interval").fill("900");

    // Save settings
    await saveButton.click();

    // Verify save completed and dirty hint cleared
    await expect(dirtyHint).toBeHidden();
    await expect(page.getByText("Settings saved successfully.")).toBeVisible();

    // Reload page to verify SQLite round-trip persistence
    await page.reload();
    await expect(
      page.getByRole("heading", { name: "Application Settings", exact: true }),
    ).toBeVisible();

    await expect(page.locator("#settings-google-api-key")).toHaveValue(
      mockApiKey,
    );
    await expect(page.locator("#settings-ai-batch-size")).toHaveValue("150");
    await expect(page.locator("#settings-ai-commit-every")).toHaveValue("75");
    await expect(page.locator("#settings-ai-workers")).toHaveValue("3");
    await expect(page.locator("#settings-ai-delay")).toHaveValue("1.5");
    await expect(page.locator("#settings-db-idle-check-interval")).toHaveValue(
      "900",
    );

    // Model dropdown remains enabled on re-mount
    await expect(page.locator("#settings-ai-model")).toBeEnabled();
  });

  test("configures enabled digitising and master outline formats", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");

    // Master formats section heading
    await expect(
      page.getByRole("heading", {
        name: /Digitising & Master File Formats/,
      }),
    ).toBeVisible();

    const embirdPreset = page.getByTestId("master-format-preset-embird");
    const hatchPreset = page.getByTestId("master-format-preset-wilcom_hatch");
    const customInput = page.getByTestId("settings-custom-master-formats");
    const saveButton = page.getByRole("button", { name: "Save settings" });
    const dirtyHint = page.getByTestId("settings-dirty-hint");

    // Toggle Embird and Hatch presets
    await embirdPreset.click();
    await hatchPreset.click();

    // Add a custom format (.can)
    await customInput.fill("can");

    await expect(dirtyHint).toBeVisible();
    await saveButton.click();

    await expect(dirtyHint).toBeHidden();
    await expect(page.getByText("Settings saved successfully.")).toBeVisible();

    // Reload page to verify persistence
    await page.reload();
    await expect(
      page
        .getByTestId("master-format-preset-embird")
        .locator('input[type="checkbox"]'),
    ).toBeChecked();
    await expect(
      page
        .getByTestId("master-format-preset-wilcom_hatch")
        .locator('input[type="checkbox"]'),
    ).toBeChecked();
    await expect(customInput).toHaveValue("can");

    // Reset master formats back to clean empty state
    await page.getByTestId("master-format-preset-embird").click();
    await page.getByTestId("master-format-preset-wilcom_hatch").click();
    await customInput.fill("");
    await saveButton.click();
    await expect(page.getByText("Settings saved successfully.")).toBeVisible();
  });

  test("runs manual database compaction and refreshes statistics", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");

    // Maintenance section is present
    await expect(
      page.getByRole("heading", { name: "Database Maintenance" }),
    ).toBeVisible();

    // DB stats badges render
    await expect(page.getByText("Database size")).toBeVisible();
    await expect(page.getByText("Recoverable")).toBeVisible();

    // Click "Optimise & Compact Database"
    const compactButton = page.getByRole("button", {
      name: "Optimise & Compact Database",
    });
    await expect(compactButton).toBeVisible();
    await expect(compactButton).toBeEnabled();

    await compactButton.click();
    await page.getByTestId("compact-confirm-compact-only").click();

    // Assert completion toast with pages reclaimed
    await expect(
      page.getByText(/Database compacted — \d+ pages reclaimed/),
    ).toBeVisible();
  });

  test("renders read-only storage locations and documentation links", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");

    // Storage locations section
    await expect(
      page.getByRole("heading", { name: "Active Storage Locations" }),
    ).toBeVisible();

    // Catalogue data location, database, and log paths
    await expect(page.getByText("Data Root", { exact: true })).toBeVisible();
    await expect(
      page.getByText("Database File", { exact: true }),
    ).toBeVisible();
    await expect(page.getByText("Log Folder", { exact: true })).toBeVisible();
    const openLogBtn = page.getByTestId("settings-open-log-folder-button");
    await expect(openLogBtn).toBeVisible();
    await expect(openLogBtn).toHaveText("Open Folder");
    await openLogBtn.click();

    // Contextual cross-links in the form
    const helpLink = page.getByRole("link", {
      name: "Press here for more information.",
    });
    await expect(helpLink).toHaveAttribute("href", "#/help");

    const batchOpsLink = page
      .getByTestId("settings-gemini-section")
      .getByRole("link", {
        name: "Batch Operations",
      });
    await expect(batchOpsLink).toHaveAttribute(
      "href",
      "#/admin/batch-operations",
    );
  });

  test("cleans up mock API key and restores original settings", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");

    const apiKeyInput = page.locator("#settings-google-api-key");
    await apiKeyInput.fill("");

    // Restore numeric defaults
    await page.locator("#settings-ai-batch-size").fill("");
    await page.locator("#settings-ai-commit-every").fill("");
    await page.locator("#settings-ai-workers").fill("");
    await page.locator("#settings-ai-delay").fill("");
    await page.locator("#settings-db-idle-check-interval").fill("1800");

    const saveButton = page.getByRole("button", { name: "Save settings" });
    await expect(saveButton).toBeEnabled();
    await saveButton.click();

    await expect(page.getByTestId("settings-dirty-hint")).toBeHidden();
    await expect(
      page.getByText("Settings saved successfully.").last(),
    ).toBeVisible();

    // Verify clean state on reload
    await page.reload();
    await expect(page.locator("#settings-google-api-key")).toHaveValue("");
    await expect(page.locator("#settings-ai-model")).toBeDisabled();
  });

  test("opens database compaction confirmation modal and allows cancellation", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");

    const compactButton = page.getByRole("button", {
      name: "Optimise & Compact Database",
    });
    await expect(compactButton).toBeVisible();
    await expect(compactButton).toBeEnabled();

    // Click to open confirmation modal
    await compactButton.click();

    const modal = page.getByTestId("compact-confirm-modal");
    await expect(modal).toBeVisible();
    await expect(
      modal.getByRole("heading", { name: "Optimise & Compact Database" }),
    ).toBeVisible();
    await expect(page.getByText(/What it does:/i)).toBeVisible();
    await expect(page.getByText(/Protection:/i)).toBeVisible();
    await expect(page.getByText(/Disk space:/i)).toBeVisible();

    const cancelButton = page.getByTestId("compact-confirm-cancel");
    const compactOnlyButton = page.getByTestId("compact-confirm-compact-only");
    const backupAndCompactButton = page.getByTestId(
      "compact-confirm-backup-and-compact",
    );

    await expect(cancelButton).toBeVisible();
    await expect(compactOnlyButton).toBeVisible();
    await expect(backupAndCompactButton).toBeVisible();

    await cancelButton.click();
    await expect(modal).toBeHidden();
  });

  test("keeps Save settings visible in the sticky Configuration header when scrolled down", async ({
    page,
  }) => {
    await gotoRoute(page, "#/admin/system/settings");

    await expect(page.getByTestId("settings-interface-card")).toBeVisible();
    await expect(page.getByTestId("settings-configuration-card")).toBeVisible();
    await expect(page.getByTestId("settings-storage-card")).toBeVisible();

    // Scroll down to Database Maintenance at the bottom of the Configuration card
    await page
      .locator("#settings-db-idle-check-interval")
      .scrollIntoViewIfNeeded();

    const saveButton = page.getByRole("button", { name: "Save settings" });
    await expect(saveButton).toBeInViewport();
  });
});
