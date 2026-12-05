import { Injectable, signal } from '@angular/core';

/** Developer mode is a per-browser preference: it reveals technical menus and field names. */
@Injectable({ providedIn: 'root' })
export class DeveloperModeStore {
  static readonly storageKey = 'crisol.developerMode';
  readonly enabled = signal(localStorage.getItem(DeveloperModeStore.storageKey) === 'true');

  set(enabled: boolean): void {
    localStorage.setItem(DeveloperModeStore.storageKey, String(enabled));
    this.enabled.set(enabled);
  }
}
