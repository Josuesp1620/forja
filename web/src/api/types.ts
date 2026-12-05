export interface SessionUser {
  id: number
  name: string
  login: string
  lang: string
}

export interface SessionCompany {
  id: number
  name: string
}

export interface SessionInfo {
  user: SessionUser
  company: SessionCompany
  companies: SessionCompany[]
  groups: string[]
}

export type DomainLeaf = [string, string, unknown]
export type DomainTerm = DomainLeaf | '&' | '|' | '!'
export type Domain = DomainTerm[]

export interface WindowAction {
  id: number
  name: string
  model: string
  view_modes: string[]
  domain: Domain
  context: Record<string, unknown>
}

export interface MenuItem {
  id: number
  name: string
  sequence: number
  action: WindowAction | null
  children: MenuItem[]
}

export type SelectionOption = [string, string]

export interface FieldDescription {
  type: string
  string: string
  help?: string
  required?: boolean
  readonly?: boolean
  selection?: SelectionOption[]
  relation?: string
}

export type FieldDescriptions = Record<string, FieldDescription>

export interface ArchElement {
  tag: string
  attrs: Record<string, string>
  children: ArchNode[]
}

export interface ArchText {
  text: string
}

export type ArchNode = ArchElement | ArchText

export type ViewType = 'list' | 'form' | 'kanban' | 'search'

export interface ViewDescription {
  xml_id: string | null
  arch: ArchElement
}

export type Many2oneValue = [number, string]

export type FieldValue = string | number | boolean | null | number[] | Many2oneValue

export type RecordValues = Record<string, FieldValue>

export interface ServerRecord extends RecordValues {
  id: number
}

export interface SearchReadParameters {
  domain: Domain
  fields: string[]
  order?: string
  limit: number
  offset: number
}

export interface SearchReadResult {
  records: ServerRecord[]
  total: number
}

export type NameSearchResult = [number, string]
