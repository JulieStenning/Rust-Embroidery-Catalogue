// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import "@testing-library/jest-dom/vitest";
import { describe, it, expect, beforeEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/svelte";
import PageTipBanner from "../PageTipBanner.svelte";
import { resetAllPageTips } from "../../stores/pageTipsStore";

describe("PageTipBanner", () => {
  beforeEach(() => {
    window.localStorage.clear();
    resetAllPageTips();
  });

  it("renders Browse tips on #/designs with single-click and double-click guidance", () => {
    render(PageTipBanner, { props: { currentRoute: "#/designs" } });

    expect(screen.getByTestId("page-tip-banner")).toBeInTheDocument();
    expect(screen.getByText("Tips for Browse Designs")).toBeInTheDocument();
    expect(
      screen.getByText(
        "Single-click a design card to open the tag chooser, or double-click to open Design Details."
      )
    ).toBeInTheDocument();
    expect(screen.getByTestId("page-tip-help-link")).toHaveAttribute(
      "href",
      "#/help?section=search"
    );
  });

  it("renders Read-Only-safe tips when readOnly is true", () => {
    render(PageTipBanner, { props: { currentRoute: "#/designs", readOnly: true } });

    expect(
      screen.getByText(
        "Click or double-click any design card to inspect its details. Make edits in the Main Window."
      )
    ).toBeInTheDocument();
    expect(
      screen.queryByText(
        "Single-click a design card to open the tag chooser, or double-click to open Design Details."
      )
    ).not.toBeInTheDocument();
  });

  it("renders nothing for routes without registered tips", () => {
    render(PageTipBanner, { props: { currentRoute: "#/help" } });

    expect(screen.queryByTestId("page-tip-banner")).not.toBeInTheDocument();
    expect(screen.queryByTestId("page-tip-show-btn")).not.toBeInTheDocument();
  });

  it("renders nothing on print routes", () => {
    const { unmount } = render(PageTipBanner, { props: { currentRoute: "#/designs/42/print" } });
    expect(screen.queryByTestId("page-tip-banner")).not.toBeInTheDocument();
    unmount();

    render(PageTipBanner, { props: { currentRoute: "#/projects/7/print" } });
    expect(screen.queryByTestId("page-tip-banner")).not.toBeInTheDocument();
  });

  it("resolves distinct tip banners across primary, reference-data, and system routes", () => {
    const routes: Array<[string, string, string]> = [
      ["#/designs/42", "Tips for Design Details", "#/help?section=design-detail"],
      ["#/import", "Tips for Import Designs", "#/help?section=importing"],
      ["#/projects", "Tips for Projects", "#/help?section=projects"],
      ["#/admin/batch-operations", "Tips for Batch Operations", "#/help?section=batch-operations"],
      ["#/admin/data/designers", "Tips for Designers", "#/help?section=designers-sources"],
      ["#/admin/data/tags", "Tips for Tags", "#/help?section=word-matches"],
      ["#/admin/data/tag-matches", "Tips for Tag Word Matches", "#/help?section=word-matches"],
      ["#/admin/data/sources", "Tips for Sources", "#/help?section=designers-sources"],
      ["#/admin/data/hoops", "Tips for Hoops", "#/help?section=designers-sources"],
      ["#/admin/system/settings", "Tips for Settings", "#/help?section=settings"],
      ["#/admin/system/backup", "Tips for Backup & Restore", "#/help?section=maintenance"],
      [
        "#/admin/system/discrepancies",
        "Tips for Library Discrepancies",
        "#/help?section=maintenance",
      ],
    ];

    for (const [route, expectedTitle, expectedHelpHref] of routes) {
      const { unmount } = render(PageTipBanner, { props: { currentRoute: route } });
      expect(screen.getByTestId("page-tip-banner")).toBeInTheDocument();
      expect(screen.getByText(expectedTitle)).toBeInTheDocument();
      expect(screen.getByTestId("page-tip-help-link")).toHaveAttribute("href", expectedHelpHref);
      unmount();
    }
  });

  it("distinguishes Image Tagging from Maintenance & File Processing in Batch Operations tips", () => {
    render(PageTipBanner, { props: { currentRoute: "#/admin/batch-operations" } });

    expect(
      screen.getByText(
        "Use the Image Tagging tab to run automatic image tagging (from file and folder names or optional AI) across many designs at once."
      )
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        "Use the Maintenance & File Processing tab to detect stitching tags from stitch geometry, regenerate thumbnails, refresh stitch and colour counts, and recalculate hoop matches."
      )
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        "Archived designs are skipped by default in both Image Tagging and Maintenance runs. Tick Include archived designs if you want to include them."
      )
    ).toBeInTheDocument();
  });

  it("allows dismissing an individual tip and restoring it", async () => {
    render(PageTipBanner, { props: { currentRoute: "#/designs" } });

    expect(screen.getAllByTestId("page-tip-item")).toHaveLength(8);

    await fireEvent.click(screen.getByTestId("page-tip-dismiss-browse.single_click_tag.v1"));
    expect(screen.getAllByTestId("page-tip-item")).toHaveLength(7);
    expect(screen.getByTestId("page-tip-restore-page-btn")).toBeInTheDocument();

    await fireEvent.click(screen.getByTestId("page-tip-restore-page-btn"));
    expect(screen.getAllByTestId("page-tip-item")).toHaveLength(8);
  });

  it("hides this page's tips and shows a compact Page tips button to re-open them", async () => {
    render(PageTipBanner, { props: { currentRoute: "#/designs" } });

    await fireEvent.click(screen.getByTestId("page-tip-hide-page-btn"));
    expect(screen.queryByTestId("page-tip-banner")).not.toBeInTheDocument();
    expect(screen.getByTestId("page-tip-show-btn")).toBeInTheDocument();

    await fireEvent.click(screen.getByTestId("page-tip-show-btn"));
    expect(screen.getByTestId("page-tip-banner")).toBeInTheDocument();
  });

  it("hides all tips globally when Hide all tips is clicked", async () => {
    render(PageTipBanner, { props: { currentRoute: "#/designs" } });

    await fireEvent.click(screen.getByTestId("page-tip-hide-all-btn"));
    expect(screen.queryByTestId("page-tip-banner")).not.toBeInTheDocument();
    expect(screen.getByTestId("page-tip-show-btn")).toBeInTheDocument();
  });
});
