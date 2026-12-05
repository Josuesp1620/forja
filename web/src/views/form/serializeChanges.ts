import type { FieldDescriptions, RecordValues } from '../../api/types'

/** Request encoding: a many2one goes as its id, an empty value as false. */
export function serializeChanges(changes: RecordValues, fields: FieldDescriptions): RecordValues {
  const serialized: RecordValues = {}
  for (const [name, value] of Object.entries(changes)) {
    if (fields[name]?.type === 'many2one' && Array.isArray(value)) {
      serialized[name] = value[0] ?? false
    } else {
      serialized[name] = value ?? false
    }
  }
  return serialized
}
