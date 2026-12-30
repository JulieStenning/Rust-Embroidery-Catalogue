<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script lang="ts">
  import {
    pageTipsStore,
    setHideAllTips,
    resetAllPageTips,
    getHiddenTipsSummary,
  } from "../stores/pageTipsStore";
  import { addToast } from "../stores/toastStore.js";

  let showAllTips = $derived(!$pageTipsStore.hideAll);
  let summary = $derived(getHiddenTipsSummary($pageTipsStore));

  function handleToggleShowTips(event: Event) {
    const target = event.currentTarget as HTMLInputElement;
    setHideAllTips(!target.checked);
  }

  function handleResetAllTips() {
    resetAllPageTips();
    addToast("All page tips have been restored.", "success", false, 3000);
  }
</script>

<div
  class="border-b border-[var(--border-default)] pb-6 space-y-3"
  data-testid="settings-page-tips-section"
>
  <div>
    <h2 class="text-sm font-semibold text-[var(--text-primary)] mb-1 flex items-center gap-1.5">
      <span>💡</span>
      <span>Page Tips</span>
    </h2>
    <p class="text-sm text-[var(--text-secondary)]">
      Show short, dismissible tips at the top of pages to highlight helpful shortcuts. Changes take
      effect straight away.
    </p>
  </div>

  <div class="flex flex-wrap items-center justify-between gap-4">
    <label class="flex items-center gap-2 cursor-pointer text-sm text-[var(--text-primary)]">
      <input
        type="checkbox"
        class="accent-[var(--text-brand)] cursor-pointer"
        checked={showAllTips}
        onchange={handleToggleShowTips}
        data-testid="settings-show-page-tips-checkbox"
      />
      <span>Show page tips across the app</span>
    </label>

    <button
      type="button"
      class="menu-button-secondary text-xs px-3 py-1.5 disabled:opacity-50 disabled:cursor-not-allowed"
      disabled={!summary.hasAnyHidden}
      onclick={handleResetAllTips}
      data-testid="settings-reset-page-tips-btn"
    >
      Reset all tips
    </button>
  </div>

  <p class="text-xs text-[var(--text-muted)]" data-testid="settings-page-tips-status">
    {#if summary.hideAll}
      Page tips are currently hidden across the whole app. You can still open a page's tips from its
      <strong>Page tips</strong> button.
    {:else if summary.hasAnyHidden}
      Some tips are currently hidden. Click <strong>Reset all tips</strong> to show every tip again.
    {:else}
      All page tips are currently enabled.
    {/if}
  </p>
</div>
