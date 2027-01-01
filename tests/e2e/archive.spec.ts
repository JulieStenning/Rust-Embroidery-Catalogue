// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import fs from "node:fs";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";
import { test, expect } from "./fixtures";
import type { Locator, Page } from "@playwright/test";
import { gotoRoute } from "./helpers";
import { DATA_ROOT_PATH, DATABASE_FILENAME } from "./paths";

function resetArchivedFlags(): void {
  const dbPath = path.join(DATA_ROOT_PATH, "Database", DATABASE_FILENAME);
  if (!fs.existsSync(dbPath)) return;
  const db = new DatabaseSync(dbPath);
  try {
    const cols = db.prepare("PRAGMA table_info(designs)").all() as Array<{
      name?: string;
    }>;
    if (cols.some((c) => c.name === "is_archived")) {
      db.exec("UPDATE designs SET is_archived = 0");
    }
  } finally {
    db.close();
  }
}

test.beforeAll(() => {
  resetArchivedFlags();
});

test.afterAll(() => {
  resetArchivedFlags();
});

const browseCards = (page: Page): Locator =>
  page.locator("article.browse-card");
const archiveSelect = (page: Page): Locator =>
  page.getByTestId("filter-archive-status");
const selectionHeader = (page: Page): Locator =>
  page.locator(".selection-header");

async function getTotalDesignsFound(page: Page): Promise<number> {
  const text = (await selectionHeader(page).textContent()) ?? "";
  const match = text.match(/(\d+)\s+designs?\s+found/i);
  return match ? Number(match[1]) : -1;
}

async function openBrowse(page: Page): Promise<void> {
  await gotoRoute(page, "#/designs");
  await page.reload();
  await expect(
    page.getByRole("heading", { name: "Browse Designs" }),
  ).toBeVisible();
  await expect
    .poll(() => browseCards(page).count(), { timeout: 30_000 })
    .toBeGreaterThan(1);
}

test.describe("Design archiving", () => {
  test("bulk archives designs, filters Active/Archived/All, and unarchives via detail and bulk bar", async ({
    page,
  }) => {
    await openBrowse(page);

    const initialTotal = await getTotalDesignsFound(page);
    expect(initialTotal).toBeGreaterThan(1);
    await expect(archiveSelect(page)).toHaveValue("active");

    // Select the first two cards and archive them in bulk (no confirmation modal)
    const firstCard = browseCards(page).nth(0);
    const secondCard = browseCards(page).nth(1);
    const firstFilename = (
      await firstCard.locator("p.browse-card-title").textContent()
    )?.trim()!;
    const secondFilename = (
      await secondCard.locator("p.browse-card-title").textContent()
    )?.trim()!;

    await firstCard.locator("input.browse-design-checkbox").check();
    await secondCard.locator("input.browse-design-checkbox").check();

    const archiveBtn = page.getByTestId("browse-bulk-archive-btn");
    await expect(archiveBtn).toBeVisible();
    await archiveBtn.click();

    // Active-only total count drops by 2
    await expect
      .poll(() => getTotalDesignsFound(page), { timeout: 15_000 })
      .toBe(initialTotal - 2);

    // Switch to Archived only
    await archiveSelect(page).selectOption("archived");
    await expect(
      page.getByTestId("active-filter-chip-archive-status"),
    ).toContainText("Archived: Archived only");
    await expect
      .poll(() => browseCards(page).count(), { timeout: 15_000 })
      .toBe(2);

    // Both archived cards display the Archived badge
    await expect(page.getByTestId("design-card-archived-badge")).toHaveCount(2);

    // Switch to All -> total count restored, both archived designs show Archived badge on page 1
    await archiveSelect(page).selectOption("all");
    await expect
      .poll(() => getTotalDesignsFound(page), { timeout: 15_000 })
      .toBe(initialTotal);
    await expect(page.getByTestId("design-card-archived-badge")).toHaveCount(2);

    // Open the first archived design in Design Detail and unarchive it
    const targetCard = browseCards(page).filter({
      has: page.locator("p.browse-card-title", { hasText: firstFilename }),
    });
    await targetCard.locator("button.browse-card-link").dblclick();

    await expect(page.getByTestId("detail-archived-badge")).toBeVisible();
    const detailArchiveBtn = page.getByTestId("detail-archive-btn");
    await expect(detailArchiveBtn).toHaveText("Unarchive design");
    await detailArchiveBtn.click();

    await expect(page.getByTestId("detail-archived-badge")).toBeHidden({
      timeout: 15_000,
    });
    await expect(detailArchiveBtn).toHaveText("Archive design");

    // Return to Browse -> Archived only should now show only the second design
    await page.getByRole("button", { name: /Back to Browse/i }).click();
    await expect(
      page.getByRole("heading", { name: "Browse Designs" }),
    ).toBeVisible();
    await archiveSelect(page).selectOption("archived");
    await expect
      .poll(() => browseCards(page).count(), { timeout: 15_000 })
      .toBe(1);
    await expect(
      browseCards(page).first().locator("p.browse-card-title"),
    ).toHaveText(secondFilename);

    // Unarchive the remaining design in bulk
    await browseCards(page)
      .first()
      .locator("input.browse-design-checkbox")
      .check();
    const unarchiveBtn = page.getByTestId("browse-bulk-unarchive-btn");
    await expect(unarchiveBtn).toBeVisible();
    await unarchiveBtn.click();

    await expect
      .poll(() => browseCards(page).count(), { timeout: 15_000 })
      .toBe(0);

    // Switch back to Active only -> full total restored
    await archiveSelect(page).selectOption("active");
    await expect
      .poll(() => getTotalDesignsFound(page), { timeout: 15_000 })
      .toBe(initialTotal);
  });
});
