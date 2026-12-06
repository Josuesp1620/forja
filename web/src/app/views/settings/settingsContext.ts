import { Injectable, signal } from '@angular/core';

/** Shared by the nodes of one settings screen; provided by `SettingsFormView`, which sets the handlers. */
@Injectable()
export class SettingsContext {
  /** The search box: settings and blocks that do not match it hide, matches are highlighted. */
  readonly query = signal('');
  /** `<button type="action" name="<action id>">`: opens the window action. */
  openAction: (actionId: number) => Promise<void> = () => Promise.resolve();
  /** `<button type="object" name="<method>">`: calls the method and opens the action it answers. */
  runObject: (methodName: string) => Promise<void> = () => Promise.resolve();
}
