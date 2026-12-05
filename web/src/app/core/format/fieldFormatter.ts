import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import type { FieldDescription } from '../api/types/fieldDescription';
import type { FieldValue } from '../api/types/recordValues';
import { LocaleStore } from '../i18n/localeStore';
import { pluralKey } from '../i18n/pluralKey';

/** Text of a stored value as lists, cards and read-only fields show it. Empty values give "". */
@Injectable({ providedIn: 'root' })
export class FieldFormatter {
  private readonly localeStore = inject(LocaleStore);
  private readonly transloco = inject(TranslocoService);

  format(value: FieldValue | undefined, field: FieldDescription): string {
    if (field.type === 'boolean') {
      return this.transloco.translate(value ? 'common.yes' : 'common.no');
    }
    if (field.type === 'one2many' || field.type === 'many2many') {
      const count = Array.isArray(value) ? value.length : 0;
      return count > 0 ? this.transloco.translate(pluralKey('values.recordCount', count), { count }) : '';
    }
    if (value === undefined || value === null || value === false || value === '') {
      return '';
    }
    const locale = this.localeStore.localeTag();
    switch (field.type) {
      case 'many2one':
        return Array.isArray(value) ? String(value[1]) : String(value);
      case 'binary':
        return this.transloco.translate('values.file');
      case 'image':
        return '';
      case 'selection':
        return field.selection?.find(([key]) => key === value)?.[1] ?? String(value);
      case 'float':
      case 'monetary':
        return this.formatNumber(Number(value), 2);
      case 'integer':
        return this.formatNumber(Number(value), 0);
      case 'date':
        return new Date(`${String(value)}T00:00:00Z`).toLocaleDateString(locale, { timeZone: 'UTC' });
      case 'datetime':
        return new Date(String(value)).toLocaleString(locale, { dateStyle: 'short', timeStyle: 'short' });
      default:
        return String(value);
    }
  }

  formatNumber(value: number, fractionDigits: number): string {
    if (Number.isNaN(value)) {
      return '';
    }
    return value.toLocaleString(this.localeStore.localeTag(), {
      minimumFractionDigits: fractionDigits,
      maximumFractionDigits: fractionDigits,
    });
  }

  formatAggregate(value: number | undefined, field: FieldDescription): string {
    return value === undefined ? '' : this.formatNumber(value, field.type === 'integer' ? 0 : 2);
  }
}
