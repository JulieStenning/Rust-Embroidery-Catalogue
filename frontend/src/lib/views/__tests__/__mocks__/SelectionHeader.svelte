<!-- SPDX-FileCopyrightText: 2026 Julie Stenning -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script>
  let {
    totalFilteredCount = 0,
    selectedCountOnPage = 0,
    totalCountOnPage = 0,
    isAllSelectedOnPage = false,
    onToggleSelectAllPage = () => {},
    busyActive = false,
    isSearching = false,
    pageSize = 50,
    pageSizeOptions = [50, 100, 150, 200],
    onPageSizeChange = undefined,
  } = $props();
</script>

<div
  data-testid="selection-header-mock"
  data-total-filtered={String(totalFilteredCount)}
  data-selected-count={String(selectedCountOnPage)}
  data-total-count={String(totalCountOnPage)}
  data-all-selected={String(isAllSelectedOnPage)}
  data-is-searching={String(isSearching)}
  data-busy={String(busyActive)}
  data-page-size={String(pageSize)}
>
  {#if isSearching}
    <span data-testid="selection-searching">Searching designs...</span>
  {:else}
    <span data-testid="selection-total-count">{totalFilteredCount} designs found</span>
  {/if}
  <label>
    <input
      type="checkbox"
      data-testid="select-all-page-checkbox"
      checked={isAllSelectedOnPage}
      onchange={(event) => onToggleSelectAllPage(event.currentTarget.checked)}
      disabled={totalCountOnPage === 0}
    />
    Select all on page
  </label>
  {#if onPageSizeChange}
    <label>
      Designs per page
      <select
        data-testid="browse-page-size-select"
        value={String(pageSize)}
        onchange={(event) => onPageSizeChange(Number(event.currentTarget.value))}
        disabled={busyActive || isSearching}
      >
        {#each pageSizeOptions as option (option)}
          <option value={String(option)}>{option}</option>
        {/each}
      </select>
    </label>
  {/if}
</div>
