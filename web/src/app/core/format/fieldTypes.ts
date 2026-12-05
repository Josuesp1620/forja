import type { FieldType } from '../api/types/fieldDescription';

export function isNumericFieldType(type: FieldType): boolean {
  return type === 'integer' || type === 'float' || type === 'monetary';
}

export function isGroupableFieldType(type: FieldType): boolean {
  return ['char', 'selection', 'boolean', 'many2one', 'date', 'datetime'].includes(type);
}

export function isTextSearchableFieldType(type: FieldType): boolean {
  return type === 'char' || type === 'text' || type === 'html';
}
