import { Injectable, signal } from '@angular/core';

/**
 * Developer mode is a per-browser preference: it reveals the menus and view elements of Technical Features
 * (`base.group_no_one`) and the technical names of fields. While enabled, every API request carries
 * `X-Crisol-Debug: 1`, and the queries whose answer depends on it (menus, views) key on it, so switching it
 * fetches them again.
 */
@Injectable({ providedIn: 'root' })
export class DeveloperModeStore {
  static readonly storageKey = 'crisol.developerMode';
  static readonly header = 'X-Crisol-Debug';
  static readonly headerValue = '1';
  readonly enabled = signal(localStorage.getItem(DeveloperModeStore.storageKey) === 'true');

  set(enabled: boolean): void {
    localStorage.setItem(DeveloperModeStore.storageKey, String(enabled));
    this.enabled.set(enabled);
  }
}
