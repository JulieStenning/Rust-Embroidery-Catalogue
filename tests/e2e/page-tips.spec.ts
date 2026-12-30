// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { test, expect } from "./fixtures";
import { expectMainView, gotoRoute } from "./helpers";

/**
 * Contextual Page Tips coverage.
 * Verifies first-visit display on Browse Designs, individual tip dismissal,
 * page-level hide and restore, global hide-all, and Settings controls.
 */
test.describe("contextual page tips", () => {
  test.beforeEach(async ({ page }) => {
    await expectMainView(page);
    await page.evaluate(() => {
      window.localStorage.removeItem("embroidery_catalogue_page_tips_v1");
    });
    await page.reload();
    await expectMainView(page);
  });

  test("shows Browse tips, supports individual tip dismissal, page hide/restore, and Settings reset", async ({
    page,
  }) => {
    await gotoRoute(page, "#/designs");

    const banner = page.getByTestId("page-tip-banner");
    await expect(banner).toBeVisible();
    await expect(banner).toContainText(
      "Single-click a design card to open the tag chooser, or double-click to open Design Details.",
    );
    await expect(page.getByTestId("page-tip-item")).toHaveCount(8);

    // 1. Dismiss an individual tip and verify it persists across reload
    await page
      .getByTestId("page-tip-dismiss-browse.single_click_tag.v1")
      .click();
    await expect(page.getByTestId("page-tip-item")).toHaveCount(7);

    await page.reload();
    await expectMainView(page);
    await gotoRoute(page, "#/designs");
    await expect(page.getByTestId("page-tip-item")).toHaveCount(7);

    // 2. Hide tips for this page, verify other pages still show theirs, then re-open Browse tips
    await page.getByTestId("page-tip-hide-page-btn").click();
    await expect(page.getByTestId("page-tip-banner")).toHaveCount(0);
    await expect(page.getByTestId("page-tip-show-btn")).toBeVisible();

    await gotoRoute(page, "#/import");
    await expect(page.getByTestId("page-tip-banner")).toBeVisible();
    await expect(page.getByTestId("page-tip-banner")).toContainText(
      "Tips for Import Designs",
    );

    await gotoRoute(page, "#/designs");
    await expect(page.getByTestId("page-tip-show-btn")).toBeVisible();
    await page.getByTestId("page-tip-show-btn").click();
    await expect(page.getByTestId("page-tip-banner")).toBeVisible();
    await expect(page.getByTestId("page-tip-item")).toHaveCount(8);

    // 3. Hide all tips globally and verify in Settings, then reset all tips
    await page.getByTestId("page-tip-hide-all-btn").click();
    await expect(page.getByTestId("page-tip-banner")).toHaveCount(0);

    await gotoRoute(page, "#/admin/system/settings");
    const showCheckbox = page.getByTestId("settings-show-page-tips-checkbox");
    await expect(showCheckbox).toBeVisible();
    await expect(showCheckbox).not.toBeChecked();

    await page.getByTestId("settings-reset-page-tips-btn").click();
    await expect(showCheckbox).toBeChecked();

    // 4. Returning to Browse shows all tips again
    await gotoRoute(page, "#/designs");
    await expect(page.getByTestId("page-tip-banner")).toBeVisible();
    await expect(page.getByTestId("page-tip-item")).toHaveCount(8);
  });
});
