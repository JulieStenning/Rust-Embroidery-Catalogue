// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { describe, expect, it } from "vitest";
import { isReadOnlyWindow, isRouteAllowedInReadOnly } from "../windowMode";

describe("windowMode", () => {
  it("detects ?readonly=1 and ?readonly=true query parameters", () => {
    expect(isReadOnlyWindow("?readonly=1")).toBe(true);
    expect(isReadOnlyWindow("?foo=bar&readonly=true")).toBe(true);
    expect(isReadOnlyWindow("?readonly=0")).toBe(false);
    expect(isReadOnlyWindow("")).toBe(false);
  });

  it("permits only safe read-only route kinds", () => {
    expect(isRouteAllowedInReadOnly("browse")).toBe(true);
    expect(isRouteAllowedInReadOnly("design-detail")).toBe(true);
    expect(isRouteAllowedInReadOnly("design-print")).toBe(true);
    expect(isRouteAllowedInReadOnly("help")).toBe(true);
    expect(isRouteAllowedInReadOnly("about")).toBe(true);
    expect(isRouteAllowedInReadOnly("about-document")).toBe(true);

    expect(isRouteAllowedInReadOnly("import")).toBe(false);
    expect(isRouteAllowedInReadOnly("reference-data")).toBe(false);
    expect(isRouteAllowedInReadOnly("batch-operations")).toBe(false);
    expect(isRouteAllowedInReadOnly("system")).toBe(false);
    expect(isRouteAllowedInReadOnly("projects-list")).toBe(false);
    expect(isRouteAllowedInReadOnly("project-detail")).toBe(false);
  });
});
