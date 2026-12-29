<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script lang="ts">
  import {
    deriveBrowseTabLabel,
    MAX_BROWSE_TABS,
    type BrowseTabSnapshot,
  } from "../../stores/browseSessionStore";

  let {
    tabs = [] as BrowseTabSnapshot[],
    activeTabId = "",
    maxTabs = MAX_BROWSE_TABS,
    disabled = false,
    onSelectTab = (_tabId: string) => {},
    onCreateTab = () => {},
    onDuplicateTab = (_tabId: string) => {},
    onCloseTab = (_tabId: string) => {},
  }: {
    tabs: BrowseTabSnapshot[];
    activeTabId: string;
    maxTabs?: number;
    disabled?: boolean;
    onSelectTab: (tabId: string) => void;
    onCreateTab: () => void;
    onDuplicateTab: (tabId: string) => void;
    onCloseTab: (tabId: string) => void;
  } = $props();

  let atCap = $derived(tabs.length >= maxTabs);
  let canClose = $derived(tabs.length > 1);
</script>

<div class="browse-search-tabs no-print" role="tablist" aria-label="Search tabs">
  {#each tabs as tab (tab.id)}
    {@const isActive = tab.id === activeTabId}
    {@const label = deriveBrowseTabLabel(tab.filters)}
    <div
      class="browse-search-tab-item {isActive ? 'is-active' : ''}"
      data-testid="browse-search-tab-item"
      data-tab-id={tab.id}
    >
      <button
        type="button"
        role="tab"
        aria-selected={isActive}
        class="browse-search-tab-button"
        data-testid="browse-search-tab"
        {disabled}
        title={label}
        onclick={() => onSelectTab(tab.id)}
      >
        <span class="browse-search-tab-label">{label}</span>
        {#if tab.hasLoaded}
          <span class="browse-search-tab-count" aria-label="{tab.total} designs">
            ({tab.total})
          </span>
        {/if}
      </button>

      {#if isActive && !atCap}
        <button
          type="button"
          class="browse-search-tab-action"
          data-testid="browse-duplicate-tab-btn"
          aria-label="Duplicate search tab"
          title="Duplicate this search in a new tab"
          {disabled}
          onclick={() => onDuplicateTab(tab.id)}
        >
          ⧉
        </button>
      {/if}

      {#if canClose}
        <button
          type="button"
          class="browse-search-tab-action browse-search-tab-close"
          data-testid="browse-close-tab-btn"
          aria-label="Close {label} tab"
          title="Close search tab (Ctrl+W)"
          {disabled}
          onclick={() => onCloseTab(tab.id)}
        >
          ×
        </button>
      {/if}
    </div>
  {/each}

  <button
    type="button"
    class="browse-search-tab-new"
    data-testid="browse-new-tab-btn"
    disabled={disabled || atCap}
    aria-label="New search tab"
    title={atCap ? `Maximum of ${maxTabs} search tabs reached` : "Open a new search tab (Ctrl+T)"}
    onclick={() => onCreateTab()}
  >
    <span aria-hidden="true">+</span>
    {#if tabs.length === 1}
      <span>New search</span>
    {/if}
  </button>
</div>
