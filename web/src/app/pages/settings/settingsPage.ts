import { ChangeDetectionStrategy, Component } from '@angular/core';
import { SettingsView } from '../../views/settings/settingsView';

@Component({
  selector: 'fj-settings-page',
  imports: [SettingsView],
  template: `<fj-settings-view />`,
  host: { class: 'flex min-h-0 flex-1 flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsPage {}
