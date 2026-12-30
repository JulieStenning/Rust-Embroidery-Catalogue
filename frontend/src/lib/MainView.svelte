<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script>
  import { onMount, onDestroy, tick } from "svelte";
  import HelpView from "./views/HelpView.svelte";
  import AboutView from "./views/AboutView.svelte";
  import AboutDocumentView from "./views/AboutDocumentView.svelte";
  import ReferenceDataView from "./views/ReferenceDataView.svelte";
  import SystemMaintenanceView from "./views/SystemMaintenanceView.svelte";
  import BatchOperationsView from "./views/BatchOperationsView.svelte";
  import ProjectsView from "./views/ProjectsView.svelte";
  import DesignDetailView from "./views/DesignDetailView.svelte";
  import DesignPrintView from "./views/DesignPrintView.svelte";
  import ImportView from "./views/ImportView.svelte";
  import BrowseView from "./views/BrowseView.svelte";
  import PageTipBanner from "./components/PageTipBanner.svelte";
  import { busyState } from "./stores/busyStore.js";
  import { browseSessionStore } from "./stores/browseSessionStore.js";
  import { addToast } from "./stores/toastStore.js";
  import { openReadOnlyWindow, getReadOnlyWindowCount, focusMainWindow } from "./api/windowAdapter";
  import { isReadOnlyWindow, isRouteAllowedInReadOnly } from "./utils/windowMode";
  import {
    normalizeHash,
    parseDesignDetailId,
    parseDesignPrintId,
    parseProjectDetailId,
    parseProjectPrintId,
    parseAboutDocumentSlug,
    resolveCurrentUiKind,
    shouldShowBackButton,
    ORDERED_ROUTE_HINTS,
    HELP_SECTION_IDS,
  } from "./utils/routing.js";

  const readOnlyWindow = isReadOnlyWindow();
  let readonlyWindowCount = $state(0);
  let openingReadOnlyWindow = $state(false);
  let stopReadOnlyCountEvents = () => {};

  let currentRoute = $state("");
  let previousRoute = $state("");
  let currentUiKind = $derived(resolveCurrentUiKind(currentRoute));
  let shellWidthClass = $derived(currentUiKind === "browse" ? "max-w-[1800px]" : "max-w-7xl");

  // Global UI lock: while any long-running task (import, backup/restore,
  // bulk tagging, storage migration, …) is active, navigation and the footer
  // links are disabled so the user cannot route away mid-task.
  let busyActive = $derived($busyState.active);

  /** Prevent a nav/footer link from routing away while a task is running. */
  /** @param {MouseEvent} event */
  function guardNavClick(event) {
    if (busyActive) {
      event.preventDefault();
    }
  }

  // Context-aware "Back" button. Shows on the content pages (About and its
  // documents such as the Licence, and Help) when the user arrived from a
  // different route. It is hidden everywhere else: the Admin hubs (Manage Data,
  // Batch Operations, System) are self-contained destinations with their own
  // tab bars, Browse is the home page, Import / Projects are top-level
  // destinations, and the design detail / print views own their own domain Back
  // links ("Back to Browse" restores the browse search results, "Back to
  // Detail").
  let showBackButton = $derived(shouldShowBackButton(currentRoute, previousRoute));

  /** Return to the page the user came from. */
  function goBack() {
    if (previousRoute) {
      navigateTo(previousRoute);
    }
  }
  let detailDesignId = $derived(parseDesignDetailId(currentRoute));
  let printDesignId = $derived(parseDesignPrintId(currentRoute));
  let projectDetailId = $derived(parseProjectDetailId(currentRoute));
  let projectPrintId = $derived(parseProjectPrintId(currentRoute));
  let aboutDocumentSlug = $derived(parseAboutDocumentSlug(currentRoute));

  let browseNeedsRefresh = $state(false);

  // Detail navigation browse context. `detailBrowseIds` is the ordered list of
  // design IDs matching the active browse filters (kept in the browse session
  // store and refreshed by BrowseView via `get_design_ids`); the current
  // position is DERIVED from the live route's design id rather than stored
  // separately. The store survives the browse→detail→browse round-trip, so
  // Prev/Next walk the whole filtered result set and the counter tracks the
  // current position.
  let detailBrowseIds = $derived(
    Array.isArray($browseSessionStore.designIds) ? $browseSessionStore.designIds : []
  );
  let detailBrowseIndex = $derived(
    detailDesignId == null ? -1 : detailBrowseIds.indexOf(detailDesignId)
  );

  /**
   * `ImportView` callback prop — invoked when the import wizard finishes.
   * Marks the browse list dirty so it refreshes once the user navigates back.
   *
   * @param {number} importedCount Number of designs successfully imported.
   */
  function handleImportCompleted(importedCount) {
    if (importedCount >= 1) {
      browseNeedsRefresh = true;
      browseSessionStore.invalidateCache({ includeReferenceData: true });
    }
  }

  function syncRouteFromHash() {
    const newHash = window.location.hash || "#/designs";
    const nextRoute = normalizeHash(newHash);
    if (readOnlyWindow && !isRouteAllowedInReadOnly(resolveCurrentUiKind(nextRoute))) {
      window.location.hash = "#/designs";
      currentRoute = "#/designs";
      return;
    }
    if (nextRoute !== currentRoute) {
      // Navigation is allowed to proceed even while a long-running task is
      // active — this includes the active view's own step-advance / completion
      // transitions (e.g. import scan → step 2), which must NOT be blocked.
      // User-facing routing is disabled at the control layer instead, via
      // `aria-disabled` + `guardNavClick` + the disabled Back button.
      previousRoute = currentRoute;
      currentRoute = nextRoute;
    }

    const questionIndex = newHash.indexOf("?");
    if (nextRoute === "#/help" && questionIndex !== -1) {
      const queryParams = new URLSearchParams(newHash.slice(questionIndex));
      const section = queryParams.get("section");
      if (section && HELP_SECTION_IDS.has(section)) {
        tick().then(() => {
          setTimeout(() => {
            const el = document.getElementById(section);
            if (el) {
              el.scrollIntoView({ behavior: "smooth", block: "start" });
            }
          }, 150);
        });
      }
    }
  }

  /** @param {string} target */
  function navigateTo(target) {
    // Do NOT block routing while a task is busy: this function is shared with
    // the active view's own step-advance / completion navigation (e.g. the
    // import wizard calling navigateTo("#/import/step2") at the end of a scan).
    // User-facing navigation is disabled at the control layer instead, via
    // `aria-disabled` + `guardNavClick` + the disabled Back button.
    window.location.hash = target;
  }

  /** @param {string} target */
  function linkClass(target) {
    const isActive =
      currentRoute === target || (target === "#/import" && currentUiKind === "import");
    const disabled = busyActive ? " menu-link-disabled" : "";
    return `menu-link menu-link-primary ${isActive ? "menu-link-active" : ""}${disabled}`;
  }

  /**
   * Active-highlight class for a consolidated Admin hub link. A hub link is
   * active when the current route is anywhere inside the hub's URL space, so
   * the correct hub stays highlighted as the user moves across its sub-tabs.
   * @param {string[]} hubRoots Hub URL prefixes (e.g. "#/admin/data").
   */
  function hubLinkClass(hubRoots) {
    const isActive = hubRoots.some(
      (root) => currentRoute === root || currentRoute.startsWith(`${root}/`)
    );
    const disabled = busyActive ? " menu-link-disabled" : "";
    return `menu-link menu-link-admin ${isActive ? "menu-link-active" : ""}${disabled}`;
  }

  function footerLinkClass() {
    const disabled = busyActive
      ? " menu-link-disabled footer-link-disabled opacity-50 cursor-not-allowed"
      : " hover:underline";
    return `text-[var(--text-brand)] font-medium${disabled}`;
  }

  async function handleOpenReadOnlyWindow() {
    if (busyActive || openingReadOnlyWindow) return;
    openingReadOnlyWindow = true;
    try {
      const result = await openReadOnlyWindow();
      if (result?.atLimit) {
        addToast("Maximum of 4 Read-Only windows are already open.", "info", false, 3500);
      }
      if (typeof result?.count === "number") {
        readonlyWindowCount = result.count;
      }
    } catch (err) {
      addToast(`Could not open Read-Only window: ${err}`, "error");
    } finally {
      openingReadOnlyWindow = false;
    }
  }

  async function handleFocusMainWindow() {
    try {
      await focusMainWindow();
    } catch {
      // Ignore in browser-only test contexts
    }
  }

  onMount(() => {
    if (readOnlyWindow) return;
    const hasTauri =
      typeof window !== "undefined" &&
      Boolean(/** @type {any} */ (window).__TAURI_INTERNALS__?.invoke);
    if (!hasTauri) return;

    getReadOnlyWindowCount()
      .then((count) => {
        if (typeof count === "number") {
          readonlyWindowCount = count;
        }
      })
      .catch(() => {});

    import("@tauri-apps/api/event").then(({ listen }) => {
      listen("app:readonly-window-count", (event) => {
        if (typeof event.payload === "number") {
          readonlyWindowCount = event.payload;
        }
      }).then((unlisten) => {
        stopReadOnlyCountEvents = unlisten;
      });
    });
  });

  onDestroy(() => {
    stopReadOnlyCountEvents();
  });

  syncRouteFromHash();
</script>

<!-- Window event — fires on every hash change and drives route state. -->
<svelte:window onhashchange={syncRouteFromHash} />

{#if readOnlyWindow}
  <div
    class="window-mode-banner window-mode-banner-readonly no-print"
    role="status"
    data-testid="readonly-window-banner"
  >
    <div class={`window-mode-banner-inner ${shellWidthClass} mx-auto px-4 py-1.5`}>
      <span class="window-mode-banner-text">
        <strong class="font-semibold">Read-Only Window</strong> — Browse and inspect designs here. Make
        edits in the main Embroidery Catalogue window.
      </span>
      <button
        type="button"
        class="window-mode-banner-btn"
        data-testid="switch-to-main-window-btn"
        onclick={handleFocusMainWindow}
      >
        Switch to Main Window
      </button>
    </div>
  </div>
{:else if readonlyWindowCount > 0}
  <div
    class="window-mode-banner window-mode-banner-editing no-print"
    role="status"
    data-testid="main-editing-window-banner"
  >
    <div class={`window-mode-banner-inner ${shellWidthClass} mx-auto px-4 py-1`}>
      <span class="window-mode-banner-text">
        <strong class="font-semibold">Main Window (Editing)</strong> — {readonlyWindowCount}
        Read-Only window{readonlyWindowCount === 1 ? "" : "s"} open. Edits here refresh Read-Only windows
        automatically.
      </span>
    </div>
  </div>
{/if}

<nav class="menu-shell text-white shadow font-sans">
  <div
    class={`menu-shell-inner ${shellWidthClass} mx-auto flex items-center justify-between px-4 py-3`}
  >
    <div class="menu-primary-group flex items-center gap-4">
      <a
        href="#/designs"
        class={`menu-brand flex items-center gap-1.5 font-bold text-lg text-white${busyActive ? " menu-link-disabled" : ""}`}
        aria-disabled={busyActive}
        onclick={guardNavClick}
      >
        <span aria-hidden="true">🧵</span>
        <span>Embroidery Catalogue</span>
      </a>
      <a
        href="#/designs"
        class={linkClass("#/designs")}
        aria-disabled={busyActive}
        onclick={guardNavClick}>Browse</a
      >
      {#if !readOnlyWindow}
        <a
          href="#/import"
          class={linkClass("#/import")}
          aria-disabled={busyActive}
          onclick={guardNavClick}>Import</a
        >
        <a
          href="#/projects"
          class={linkClass("#/projects")}
          aria-disabled={busyActive}
          onclick={guardNavClick}>Projects</a
        >
      {/if}
      <a
        href="#/help"
        class={linkClass("#/help")}
        aria-disabled={busyActive}
        onclick={guardNavClick}>Help</a
      >
    </div>

    <div class="menu-admin-group flex items-center gap-3 text-xs opacity-90">
      {#if !readOnlyWindow}
        <button
          type="button"
          class="menu-readonly-btn"
          data-testid="open-readonly-window-btn"
          disabled={busyActive || openingReadOnlyWindow}
          title="Open a second Read-Only window for comparing searches side by side"
          onclick={handleOpenReadOnlyWindow}
        >
          ⧉ Read-Only Window
        </button>
        <span class="menu-admin-label opacity-70" aria-hidden="true">Admin:</span>
        <a
          href="#/admin/data/designers"
          class={hubLinkClass(["#/admin/data"])}
          aria-disabled={busyActive}
          onclick={guardNavClick}>Manage Data</a
        >
        <a
          href="#/admin/batch-operations"
          class={hubLinkClass(["#/admin/batch-operations"])}
          aria-disabled={busyActive}
          onclick={guardNavClick}>Batch Operations</a
        >
        <a
          href="#/admin/system/settings"
          class={hubLinkClass(["#/admin/system"])}
          aria-disabled={busyActive}
          onclick={guardNavClick}>System</a
        >
      {:else}
        <span class="menu-readonly-pill" data-testid="readonly-nav-badge">Read-Only</span>
      {/if}
    </div>
  </div>
</nav>

<main class={`${shellWidthClass} mx-auto px-4 py-6 font-sans`}>
  {#if showBackButton}
    <div class="ui-action-button-group flex flex-wrap gap-2 mb-4 no-print">
      <button
        type="button"
        class="menu-button-secondary ui-action-button"
        onclick={goBack}
        disabled={busyActive}>&larr; Back</button
      >
    </div>
  {/if}
  <PageTipBanner {currentRoute} readOnly={readOnlyWindow} {busyActive} />
  {#if currentUiKind === "browse"}
    <BrowseView {navigateTo} bind:browseNeedsRefresh readOnly={readOnlyWindow} />
  {:else if currentUiKind === "reference-data"}
    <ReferenceDataView />
  {:else if currentUiKind === "batch-operations"}
    <BatchOperationsView />
  {:else if currentUiKind === "system"}
    <SystemMaintenanceView />
  {:else if currentUiKind === "projects-list" || currentUiKind === "project-new" || currentUiKind === "project-detail" || currentUiKind === "project-print"}
    <ProjectsView {currentUiKind} {projectDetailId} {projectPrintId} {navigateTo} />
  {:else if currentUiKind === "design-detail"}
    <!-- Event callback prop — marks the browse list dirty when a design is deleted from the detail view. -->
    <DesignDetailView
      {detailDesignId}
      {detailBrowseIds}
      {detailBrowseIndex}
      {navigateTo}
      readOnly={readOnlyWindow}
      onDesignDeleted={() => {
        browseNeedsRefresh = true;
      }}
    />
  {:else if currentUiKind === "design-print"}
    <DesignPrintView {printDesignId} {navigateTo} />
  {:else if currentUiKind === "import"}
    <ImportView {currentRoute} {navigateTo} onImportCompleted={handleImportCompleted} />
  {:else if currentUiKind === "about"}
    <AboutView />
  {:else if currentUiKind === "about-document"}
    <AboutDocumentView slug={aboutDocumentSlug} />
  {:else if currentUiKind === "help"}
    <HelpView />
  {:else}
    <div class="route-card rounded-xl shadow p-6 space-y-4">
      <h1 class="ui-page-title text-2xl font-bold text-[var(--text-primary)]">Route Not Found</h1>
      <p class="text-[var(--text-secondary)]">
        The requested route does not exist. Use one of the known placeholders below.
      </p>

      <div class="flex flex-wrap gap-2 pt-2">
        <button class="menu-button-primary" onclick={() => navigateTo("#/designs")}
          >Go to Browse</button
        >
      </div>

      <div
        class="border border-[var(--border-default)] rounded-lg p-4 bg-[var(--surface-card-subtle)] text-sm text-[var(--text-secondary)] shadow-inner"
      >
        <p class="font-semibold mb-2">Known routes</p>
        <ul class="space-y-1">
          {#each ORDERED_ROUTE_HINTS as route}
            <li>{route}</li>
          {/each}
        </ul>
      </div>
    </div>
  {/if}
</main>

<footer class={`${shellWidthClass} mx-auto px-4 pb-6 text-xs text-[var(--text-muted)]`}>
  <div
    class="border-t border-[var(--border-default)] pt-4 flex flex-wrap items-center gap-x-3 gap-y-1"
  >
    <span>Embroidery Catalogue</span>
    <span aria-hidden="true">•</span>
    <a href="#/about" class={footerLinkClass()} aria-disabled={busyActive} onclick={guardNavClick}
      >About</a
    >
    <span aria-hidden="true">•</span>
    <a
      href="#/about/licence"
      class={footerLinkClass()}
      aria-disabled={busyActive}
      onclick={guardNavClick}>Licence</a
    >
  </div>
</footer>
