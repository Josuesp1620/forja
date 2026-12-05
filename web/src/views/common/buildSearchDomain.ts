import type { Domain, DomainTerm } from '../../api/types'

/** Action domain AND (field_1 ilike text OR field_2 ilike text ...), in Odoo prefix notation. */
export function buildSearchDomain(actionDomain: Domain, searchFieldNames: string[], searchText: string): Domain {
  const text = searchText.trim()
  if (text === '' || searchFieldNames.length === 0) {
    return actionDomain
  }
  const orOperators: DomainTerm[] = Array.from({ length: searchFieldNames.length - 1 }, () => '|')
  const leaves: DomainTerm[] = searchFieldNames.map((fieldName) => [fieldName, 'ilike', text])
  return [...actionDomain, ...orOperators, ...leaves]
}
