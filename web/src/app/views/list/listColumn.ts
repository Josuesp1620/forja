import type { FieldDescription, FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { evaluateModifier } from '../../core/expressions/expressionEvaluator';
import { isNumericFieldType } from '../../core/format/fieldTypes';
import { childElements } from '../shared/archQueries';

export interface ListColumn {
  name: string;
  label: string;
  field: FieldDescription;
  numeric: boolean;
  /** `optional="hide"` or `"show"`: the user can toggle it; null: always shown. */
  optional: 'hide' | 'show' | null;
}

export function buildListColumns(arch: ArchElement, fields: FieldDescriptions): ListColumn[] {
  return childElements(arch).flatMap((element) => {
    const name = element.attrs['name'];
    const field = name ? fields[name] : undefined;
    if (element.tag !== 'field' || !name || !field || evaluateModifier(element.attrs['column_invisible'], {})) {
      return [];
    }
    const optional = element.attrs['optional'];
    return [
      {
        name,
        label: element.attrs['string'] ?? field.string,
        field,
        numeric: isNumericFieldType(field.type),
        optional: optional === 'hide' || optional === 'show' ? optional : null,
      },
    ];
  });
}
