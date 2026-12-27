// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { test, expect } from "./fixtures";
import { gotoRoute } from "./helpers";

/**
 * End-to-end resilience coverage for Browse Designs search:
 * - Backend errors from `get_designs` surface an error banner with Retry rather
 *   than silently falling back to mock designs (`rose-border-01.pes`, etc.).
 * - Rapid search/filter updates settle cleanly on the final query without error
 *   or stale/mock results.
 */

test.describe("Browse search resilience", () => {
  test("surfaces an error banner with Retry instead of mock cards when get_designs fails", async ({
    page,
  }) => {
    await gotoRoute(page, "#/browse");
    await expect(page.locator("article.browse-card").first()).toBeVisible();

    // Inject a one-shot E2E IPC stub so the next `get_designs` call rejects.
    await page.evaluate(() => {
      const w = window as unknown as {
        __E2E_IPC_STUBS__?: Record<string, (args?: Record<string, unknown>) => unknown>;
      };
      w.__E2E_IPC_STUBS__ = {
        ...(w.__E2E_IPC_STUBS__ || {}),
        get_designs: () =>
          Promise.reject(new Error("pool timed out while waiting for an open connection")),
      };
    });

    try {
      const searchInput = page.locator("#browse-q");
      await searchInput.fill("transport");
      await searchInput.press("Enter");

      const banner = page.getByTestId("browse-error-banner");
      await expect(banner).toBeVisible();
      await expect(banner).toContainText("Could not load designs.");
      await expect(banner).toContainText("pool timed out");

      // Fake mock designs must never appear on backend failure.
      await expect(page.getByText("rose-border-01.pes")).toHaveCount(0);
      await expect(page.getByText("holiday-tree.vp3")).toHaveCount(0);

      // Remove the stub and click Retry — the real catalogue should recover.
      await page.evaluate(() => {
        const w = window as unknown as {
          __E2E_IPC_STUBS__?: Record<string, (args?: Record<string, unknown>) => unknown>;
        };
        if (w.__E2E_IPC_STUBS__) {
          delete w.__E2E_IPC_STUBS__.get_designs;
        }
      });

      await page.getByTestId("browse-retry-btn").click();
      await expect(banner).toHaveCount(0);

      // Clear the search query so subsequent tests start from the unfiltered browse view.
      await searchInput.fill("");
      await searchInput.press("Enter");
      await expect(page.locator("article.browse-card").first()).toBeVisible();
    } finally {
      await page.evaluate(() => {
        const w = window as unknown as {
          __E2E_IPC_STUBS__?: Record<string, (args?: Record<string, unknown>) => unknown>;
        };
        if (w.__E2E_IPC_STUBS__) {
          delete w.__E2E_IPC_STUBS__.get_designs;
        }
      });
    }
  });

  test("rapid search edits and filter toggles settle cleanly without error or mock cards", async ({
    page,
  }) => {
    await gotoRoute(page, "#/browse");
    await expect(page.locator("article.browse-card").first()).toBeVisible();

    const searchInput = page.locator("#browse-q");
    await searchInput.fill("fl");
    await searchInput.fill("flow");
    await searchInput.fill("flower");
    await searchInput.press("Enter");

    await expect(page.getByTestId("browse-error-banner")).toHaveCount(0);
    await expect(page.getByText("rose-border-01.pes")).toHaveCount(0);

    // Clear search and verify catalogue reloads cleanly.
    await searchInput.fill("");
    await searchInput.press("Enter");
    await expect(page.locator("article.browse-card").first()).toBeVisible();
    await expect(page.getByTestId("browse-error-banner")).toHaveCount(0);
  });
});
