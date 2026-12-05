export type FieldType =
  | 'char'
  | 'text'
  | 'html'
  | 'boolean'
  | 'integer'
  | 'float'
  | 'monetary'
  | 'date'
  | 'datetime'
  | 'selection'
  | 'many2one'
  | 'one2many'
  | 'many2many'
  | 'json'
  | 'binary'
  | 'image';

export type SelectionOption = [string, string];

export interface FieldDescription {
  type: FieldType;
  string: string;
  help?: string;
  required?: boolean;
  readonly?: boolean;
  selection?: SelectionOption[];
  relation?: string;
}

export type FieldDescriptions = Record<string, FieldDescription | undefined>;
