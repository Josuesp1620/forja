import { Injectable } from '@angular/core';
import type { Translation, TranslocoLoader } from '@jsverse/transloco';
import { of, type Observable } from 'rxjs';
import english from './en.json';
import spanish from './es.json';

/** UI chrome strings are small, so both languages ship in the bundle and load synchronously. */
@Injectable({ providedIn: 'root' })
export class StaticTranslationLoader implements TranslocoLoader {
  getTranslation(language: string): Observable<Translation> {
    return of(language === 'en' ? english : spanish);
  }
}
