import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe, TranslocoService, translateSignal } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import { LocaleStore } from '../../core/i18n/localeStore';
import { pluralKey } from '../../core/i18n/pluralKey';
import { matchesSearch } from '../../core/format/searchText';
import { Viewport } from '../../core/layout/viewport';
import { DeveloperModeStore } from '../../core/preferences/developerModeStore';
import { SessionStore } from '../../core/session/sessionStore';
import { AppTile } from '../../design/appTile/appTile';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { Icon } from '../../design/icon/icon';
import { Input } from '../../design/input/input';
import { Select } from '../../design/select/select';
import { Toggle } from '../../design/toggle/toggle';
import { Tooltip } from '../../design/tooltip/tooltip';
import { MenuStore } from '../../shell/menuStore';
import { Breadcrumbs } from '../controlPanel/breadcrumbs';
import { ControlPanel } from '../controlPanel/controlPanel';
import { SettingsBlock } from './settingsBlock';
import type { SettingsSection } from './settingsSection';

/** General settings: apps on the left, sections of two-column blocks on the right, filtered by the search box. */
@Component({
  selector: 'crisol-settings-view',
  imports: [
    AppTile,
    Breadcrumbs,
    Button,
    ControlPanel,
    EmptyState,
    Icon,
    Input,
    RouterLink,
    Select,
    SettingsBlock,
    Toggle,
    Tooltip,
    TranslocoPipe,
  ],
  templateUrl: './settingsView.html',
  host: { class: 'flex min-h-0 flex-1 flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsView {
  protected readonly generalKey = 0;
  protected readonly languageOptions = [
    { value: 'es', label: 'Español' },
    { value: 'en', label: 'English' },
  ];

  protected readonly viewport = inject(Viewport);
  protected readonly localeStore = inject(LocaleStore);
  protected readonly developerMode = inject(DeveloperModeStore);
  private readonly menuStore = inject(MenuStore);
  private readonly sessionStore = inject(SessionStore);
  private readonly recordApi = inject(RecordApi);
  private readonly transloco = inject(TranslocoService);

  protected readonly query = signal('');
  protected readonly selectedAppId = signal(this.generalKey);

  private readonly activeUsers = injectQuery(() => this.recordApi.countQuery('res.users', [['active', '=', true]]));
  private readonly companyCount = injectQuery(() => this.recordApi.countQuery('res.company', []));
  private readonly company = injectQuery(() => ({
    ...this.recordApi.readQuery('res.company', [this.sessionStore.company()?.id ?? 0], ['name', 'vat', 'country_id']),
    enabled: this.sessionStore.company() !== null,
  }));

  private readonly generalLabel = translateSignal('settings.general');
  protected readonly apps = computed(() => [
    {
      id: this.generalKey,
      label: this.generalLabel(),
      icon: 'sliders-horizontal',
      color: this.menuStore.apps().find((app) => this.menuStore.isSettingsApp(app))?.color ?? null,
    },
    ...this.menuStore
      .apps()
      .filter((app) => !this.menuStore.isSettingsApp(app))
      .map((app) => ({ id: app.id, label: app.name, icon: app.icon ?? null, color: app.color ?? null })),
  ]);

  protected readonly usersUrl = computed(() => this.menuStore.findActionUrl('res.users'));
  protected readonly companiesUrl = computed(() => this.menuStore.findActionUrl('res.company'));
  protected readonly auditUrl = computed(() => this.menuStore.findActionUrl('audit.log'));
  protected readonly companyUrl = computed(() => {
    const url = this.companiesUrl();
    const company = this.sessionStore.company();
    return url && company ? `${url}/${company.id}` : null;
  });

  private readonly sections = computed<SettingsSection[]>(() => {
    // Read so the texts below are translated again when the UI language changes.
    this.localeStore.uiLanguage();
    const text = (key: string, params?: Record<string, unknown>) => this.transloco.translate(key, params);
    const companyRecord = this.company.data()?.[0];
    const vat = typeof companyRecord?.['vat'] === 'string' ? companyRecord['vat'] : '';
    const country = Array.isArray(companyRecord?.['country_id']) ? String(companyRecord['country_id'][1]) : '';
    return [
      {
        key: 'users',
        title: text('settings.sections.users'),
        blocks: [
          { key: 'invite', title: text('settings.inviteTitle'), description: text('settings.inviteDescription') },
          {
            key: 'users',
            title: text(pluralKey('settings.activeUsers', this.activeUsers.data() ?? 0), {
              count: this.activeUsers.data() ?? 0,
            }),
            description: text('settings.usersDescription'),
          },
        ],
      },
      {
        key: 'languages',
        title: text('settings.sections.languages'),
        blocks: [
          {
            key: 'languages',
            title: text('settings.languagesTitle'),
            description: text('settings.languagesDescription'),
          },
          { key: 'formats', title: text('settings.formatsTitle'), description: this.formatsDescription() },
        ],
      },
      {
        key: 'companies',
        title: text('settings.sections.companies'),
        blocks: [
          {
            key: 'company',
            title: this.sessionStore.company()?.name ?? '',
            description:
              [vat && text('settings.vat', { vat }), country].filter(Boolean).join(' · ') ||
              text('settings.companyDescription'),
          },
          {
            key: 'companies',
            title: text(pluralKey('settings.companyCount', this.companyCount.data() ?? 0), {
              count: this.companyCount.data() ?? 0,
            }),
            description: text('settings.companiesDescription'),
          },
        ],
      },
      {
        key: 'developers',
        title: text('settings.sections.developers'),
        blocks: [
          {
            key: 'developer',
            title: text('settings.developerTitle'),
            description: text('settings.developerDescription'),
          },
          { key: 'audit', title: text('settings.auditTitle'), description: text('settings.auditDescription') },
        ],
      },
    ];
  });

  protected readonly visibleSections = computed(() =>
    this.sections()
      .map((section) => ({
        ...section,
        blocks: section.blocks.filter((block) =>
          matchesSearch(`${section.title} ${block.title} ${block.description}`, this.query()),
        ),
      }))
      .filter((section) => section.blocks.length > 0),
  );

  protected updateQuery(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.query.set(event.target.value);
    }
  }

  protected chooseLanguage(language: string): void {
    if (language === 'es' || language === 'en') {
      this.localeStore.chooseLanguage(language);
    }
  }

  private formatsDescription(): string {
    const locale = this.localeStore.localeTag();
    const sampleDate = new Date(2026, 11, 5).toLocaleDateString(locale);
    const sampleNumber = (1234.5).toLocaleString(locale, { minimumFractionDigits: 2 });
    return this.transloco.translate('settings.formatsDescription', { locale, date: sampleDate, number: sampleNumber });
  }
}
