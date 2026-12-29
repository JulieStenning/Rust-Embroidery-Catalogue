// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

import { invokeLoose } from "./ipcClient";

export interface OpenReadOnlyWindowResult {
  opened: boolean;
  label: string;
  count: number;
  atLimit: boolean;
}

function canInvokeWindowCommand(): boolean {
  if (typeof window === "undefined") return false;
  const win = window as unknown as {
    __TAURI_INTERNALS__?: { invoke?: unknown };
    __E2E_IPC_STUBS__?: Record<string, unknown>;
  };
  return Boolean(win.__TAURI_INTERNALS__?.invoke || win.__E2E_IPC_STUBS__);
}

export function openReadOnlyWindow(): Promise<OpenReadOnlyWindowResult> {
  return invokeLoose<OpenReadOnlyWindowResult>("open_readonly_window");
}

export function getReadOnlyWindowCount(): Promise<number> {
  if (!canInvokeWindowCommand()) {
    return Promise.resolve(0);
  }
  return invokeLoose<number>("get_readonly_window_count");
}

export function focusMainWindow(): Promise<void> {
  if (!canInvokeWindowCommand()) {
    return Promise.resolve();
  }
  return invokeLoose<void>("focus_main_window");
}

export function notifyCatalogueMutated(): Promise<void> {
  if (!canInvokeWindowCommand()) {
    return Promise.resolve();
  }
  return invokeLoose<void>("notify_catalogue_mutated");
}
