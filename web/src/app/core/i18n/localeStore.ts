import { Injectable, computed, effect, inject, signal } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { SessionApi } from '../api/sessionApi';

export type UiLanguage = 'es' | 'en';

/**
 * Language of the UI chrome and the locale used to format numbers and dates. The user's server language decides
 * both unless this browser picked a UI language in Settings.
 */
@Injectable({ providedIn: 'root' })
export class LocaleStore {
  static readonly storageKey = 'crisol.uiLanguage';
  private readonly transloco = inject(TranslocoService);
  private readonly sessionApi = inject(SessionApi);
  // Reads the session the guard loads; it never fetches it itself, so the login page makes no extra request.
  private readonly session = injectQuery(() => ({ ...this.sessionApi.sessionQuery(), enabled: false }));
  private readonly chosenLanguage = signal(LocaleStore.readStoredLanguage());

  readonly localeTag = computed(() => (this.session.data()?.user.lang ?? 'es_PE').replace('_', '-'));
  readonly uiLanguage = computed<UiLanguage>(
    () => this.chosenLanguage() ?? (this.localeTag().startsWith('en') ? 'en' : 'es'),
  );

  constructor() {
    effect(() => {
      const language = this.uiLanguage();
      this.transloco.setActiveLang(language);
      document.documentElement.lang = language;
    });
  }

  chooseLanguage(language: UiLanguage): void {
    localStorage.setItem(LocaleStore.storageKey, language);
    this.chosenLanguage.set(language);
  }

  private static readStoredLanguage(): UiLanguage | null {
    const stored = localStorage.getItem(LocaleStore.storageKey);
    return stored === 'es' || stored === 'en' ? stored : null;
  }
}
