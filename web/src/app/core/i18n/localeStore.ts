import { Injectable, computed, effect, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { SessionApi } from '../api/sessionApi';

export type UiLanguage = 'es' | 'en';

/** Language of the UI chrome and the locale used to format numbers and dates, both from the user's language. */
@Injectable({ providedIn: 'root' })
export class LocaleStore {
  private readonly transloco = inject(TranslocoService);
  private readonly sessionApi = inject(SessionApi);
  // Reads the session the guard loads; it never fetches it itself, so the login page makes no extra request.
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));

  readonly localeTag = computed(() => (this.session.data()?.user.lang ?? 'es_PE').replace('_', '-'));
  readonly uiLanguage = computed<UiLanguage>(() => (this.localeTag().startsWith('en') ? 'en' : 'es'));

  constructor() {
    effect(() => {
      const language = this.uiLanguage();
      this.transloco.setActiveLang(language);
      document.documentElement.lang = language;
    });
  }
}
