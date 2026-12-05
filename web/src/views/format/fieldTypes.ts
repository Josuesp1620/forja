export function isNumericFieldType(fieldType: string): boolean {
  return fieldType === 'integer' || fieldType === 'float' || fieldType === 'monetary'
}

export function isMultiRelationFieldType(fieldType: string): boolean {
  return fieldType === 'one2many' || fieldType === 'many2many'
}

export function isTextSearchableFieldType(fieldType: string): boolean {
  return fieldType === 'char' || fieldType === 'text' || fieldType === 'html'
}
