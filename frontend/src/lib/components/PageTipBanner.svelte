<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script lang="ts">
  import { getPageTipGroup, resolvePageTipKey } from "../data/pageTips";
  import {
    pageTipsStore,
    dismissTip,
    dismissPageTips,
    showPageTips,
    setHideAllTips,
    getVisibleTipsForPage,
    hasHiddenTipsForPage,
  } from "../stores/pageTipsStore";

  interface PageTipBannerProps {
    currentRoute: string;
    readOnly?: boolean;
    busyActive?: boolean;
  }

  let { currentRoute, readOnly = false, busyActive = false }: PageTipBannerProps = $props();

  let pageKey = $derived(resolvePageTipKey(currentRoute));
  let group = $derived(pageKey ? getPageTipGroup(pageKey) : null);
  let visibleTips = $derived(
    pageKey ? getVisibleTipsForPage($pageTipsStore, pageKey, readOnly) : []
  );
  let hasHiddenTips = $derived(
    pageKey ? hasHiddenTipsForPage($pageTipsStore, pageKey, readOnly) : false
  );
  let helpHref = $derived(group?.helpSection ? `#/help?section=${group.helpSection}` : "#/help");

  function handleHelpClick(event: MouseEvent) {
    if (busyActive) {
      event.preventDefault();
    }
  }
</script>

{#if group && pageKey}
  {#if visibleTips.length > 0}
    <aside
      class="no-print rounded-xl px-4 py-3 mb-4 border shadow-sm text-sm"
      style="background-color: var(--notice-info-bg); border-color: var(--notice-info-border); color: var(--notice-info-text);"
      role="region"
      aria-label={group.title}
      data-testid="page-tip-banner"
      data-page-key={group.pageKey}
    >
      <div class="flex flex-wrap items-center justify-between gap-2 mb-2">
        <div class="flex items-center gap-2">
          <span class="select-none" aria-hidden="true">💡</span>
          <span class="font-semibold text-[var(--notice-info-text)]">{group.title}</span>
          {#if hasHiddenTips}
            <button
              type="button"
              class="text-xs underline underline-offset-2 opacity-80 hover:opacity-100 focus:outline-none focus:ring-2 focus:ring-[var(--border-focus)] rounded px-1"
              onclick={() => showPageTips(pageKey)}
              data-testid="page-tip-restore-page-btn"
            >
              Show dismissed tips
            </button>
          {/if}
        </div>

        <div class="flex flex-wrap items-center gap-3 text-xs">
          {#if group.helpSection}
            <a
              href={helpHref}
              class={`font-medium text-[var(--notice-info-text)] underline-offset-2${
                busyActive ? " opacity-50 cursor-not-allowed" : " hover:underline"
              }`}
              aria-disabled={busyActive}
              onclick={handleHelpClick}
              data-testid="page-tip-help-link"
            >
              More in Help &rarr;
            </a>
          {/if}
          <button
            type="button"
            class="text-[var(--notice-info-text)] hover:underline underline-offset-2 focus:outline-none focus:ring-2 focus:ring-[var(--border-focus)] rounded px-1"
            onclick={() => dismissPageTips(pageKey)}
            data-testid="page-tip-hide-page-btn"
          >
            Hide this page's tips
          </button>
          <button
            type="button"
            class="text-[var(--notice-info-text)] opacity-85 hover:opacity-100 hover:underline underline-offset-2 focus:outline-none focus:ring-2 focus:ring-[var(--border-focus)] rounded px-1"
            onclick={() => setHideAllTips(true)}
            data-testid="page-tip-hide-all-btn"
          >
            Hide all tips
          </button>
        </div>
      </div>

      <ul class="space-y-1.5">
        {#each visibleTips as tip (tip.id)}
          <li
            class="flex items-start justify-between gap-3 rounded-lg px-2.5 py-1.5 bg-[var(--surface-card)]/40"
            data-testid="page-tip-item"
            data-tip-id={tip.id}
          >
            <span class="leading-snug text-[var(--notice-info-text)]">{tip.text}</span>
            <button
              type="button"
              class="shrink-0 text-xs text-[var(--notice-info-text)] opacity-75 hover:opacity-100 hover:bg-[var(--surface-hover)] rounded px-1.5 py-0.5 transition-colors focus:outline-none focus:ring-2 focus:ring-[var(--border-focus)]"
              onclick={() => dismissTip(tip.id)}
              aria-label={`Dismiss tip: ${tip.text}`}
              title="Don't show this tip again"
              data-testid={`page-tip-dismiss-${tip.id}`}
            >
              &times;
            </button>
          </li>
        {/each}
      </ul>
    </aside>
  {:else}
    <div class="no-print flex justify-end mb-2" data-testid="page-tip-collapsed-bar">
      <button
        type="button"
        class="inline-flex items-center gap-1.5 text-xs px-2.5 py-1 rounded-lg border border-[var(--border-default)] bg-[var(--surface-card-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--surface-hover)] transition-colors focus:outline-none focus:ring-2 focus:ring-[var(--border-focus)]"
        onclick={() => showPageTips(pageKey)}
        title={`Show ${group.title.toLowerCase()}`}
        data-testid="page-tip-show-btn"
      >
        <span aria-hidden="true">💡</span>
        <span>Page tips</span>
      </button>
    </div>
  {/if}
{/if}
