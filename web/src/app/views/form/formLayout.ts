import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/viewArch';
import { modifierFieldNames } from '../../core/expressions/expressionEvaluator';
import { childElements, fieldElements } from '../shared/archQueries';

/** Where each part of a form arch renders: header buttons and statusbar, the sheet, the stat button box. */
export interface FormLayout {
  headerButtons: ArchElement[];
  statusbarFields: ArchElement[];
  sheetNodes: ArchElement[];
  buttonBox: ArchElement | null;
}

export function describeFormLayout(arch: ArchElement | null): FormLayout {
  if (!arch) {
    return { headerButtons: [], statusbarFields: [], sheetNodes: [], buttonBox: null };
  }
  const header = childElements(arch).find((element) => element.tag === 'header');
  return {
    headerButtons: header ? childElements(header).filter((element) => element.attrs['widget'] !== 'statusbar') : [],
    statusbarFields: header ? fieldElements(header).filter((element) => element.attrs['widget'] === 'statusbar') : [],
    sheetNodes: childElements(arch).filter((element) => element.tag !== 'header'),
    buttonBox: findButtonBox(arch),
  };
}

/** Every field the arch shows or its modifiers read, plus `name` and `active` when the model has them. */
export function formFieldNames(arch: ArchElement | null, fields: FieldDescriptions): string[] {
  if (!arch) {
    return [];
  }
  const names = new Set<string>(['name', 'active']);
  collectFieldNames(arch, names);
  return [...names].filter((name) => fields[name] !== undefined);
}

function collectFieldNames(element: ArchElement, names: Set<string>): void {
  const fieldName = element.attrs['name'];
  if (element.tag === 'field' && fieldName) {
    names.add(fieldName);
  }
  for (const attribute of ['invisible', 'readonly', 'required']) {
    for (const name of modifierFieldNames(element.attrs[attribute])) {
      names.add(name);
    }
  }
  for (const child of childElements(element)) {
    collectFieldNames(child, names);
  }
}

function findButtonBox(element: ArchElement): ArchElement | null {
  if (element.attrs['name'] === 'button_box') {
    return element;
  }
  for (const child of childElements(element)) {
    const found = findButtonBox(child);
    if (found) {
      return found;
    }
  }
  return null;
}
