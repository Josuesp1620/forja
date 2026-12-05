import type { ArchElement, FieldDescriptions } from '../../api/types'
import { isTextSearchableFieldType } from '../format/fieldTypes'
import { collectFieldNames } from './archQueries'

/** Text fields of the search view that `ilike` can match; `name` when the view offers none. */
export function searchFieldNames(searchArch: ArchElement | undefined, fields: FieldDescriptions | undefined): string[] {
  if (!fields) {
    return []
  }
  const names = searchArch
    ? collectFieldNames(searchArch).filter((name) => {
        const field = fields[name]
        return field !== undefined && isTextSearchableFieldType(field.type)
      })
    : []
  if (names.length > 0) {
    return names
  }
  return 'name' in fields ? ['name'] : []
}
