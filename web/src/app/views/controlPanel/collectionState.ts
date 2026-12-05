import { signal } from '@angular/core';
import type { Domain } from '../../core/api/types/domain';
import { domainAnd, domainOr } from '../shared/domainAlgebra';
import type { GroupBySpec, SearchArch } from './searchArch';
import type { FieldSearch, SearchFacet } from './searchFacet';

import { isClientViewType, type ClientViewType } from '../../core/api/types/clientViewType';

/** How an action shows its records: from a list or kanban arch, or a screen the client draws. */
export type CollectionViewType = 'list' | 'kanban' | ClientViewType;

export function isCollectionViewType(mode: string): mode is CollectionViewType {
  return mode === 'list' || mode === 'kanban' || isClientViewType(mode);
}

/**
 * What the user did on one action: view type, search facets, grouping, order, page and the ids last shown
 * (the form pager walks them). It outlives the screen so going back from a record restores it.
 */
export class CollectionState {
  static readonly pageSize = 80;

  /** null until the user switches views: the action's first view mode applies. */
  readonly viewType = signal<CollectionViewType | null>(null);

  /** The view type shown for an action: the one chosen, else the action's first. */
  activeViewType(viewModes: readonly string[]): CollectionViewType {
    const available = viewModes.filter(isCollectionViewType);
    const chosen = this.viewType();
    return chosen && available.includes(chosen) ? chosen : (available[0] ?? 'list');
  }
  readonly fieldSearches = signal<FieldSearch[]>([]);
  readonly activeFilters = signal<string[]>([]);
  readonly groupBy = signal<GroupBySpec | null>(null);
  readonly order = signal('');
  readonly offset = signal(0);
  readonly shownOptionalColumns = signal<string[]>([]);
  readonly recordIds = signal<number[]>([]);

  addFieldSearch(search: FieldSearch): void {
    this.fieldSearches.update((searches) => [...searches, search]);
    this.offset.set(0);
  }

  toggleFilter(filterName: string): void {
    this.activeFilters.update((names) =>
      names.includes(filterName) ? names.filter((name) => name !== filterName) : [...names, filterName],
    );
    this.offset.set(0);
  }

  toggleGroupBy(spec: GroupBySpec): void {
    this.groupBy.update((current) => (current?.groupBy === spec.groupBy ? null : spec));
    this.offset.set(0);
  }

  removeFacet(key: string, arch: SearchArch): void {
    const [kind, value] = key.split(':', 2);
    if (kind === 'field') {
      this.fieldSearches.update((searches) => searches.filter((search) => search.fieldName !== value));
    } else if (kind === 'filters') {
      const groupIndex = Number(value);
      const groupNames = new Set(arch.filterGroups[groupIndex]?.map((filter) => filter.name));
      this.activeFilters.update((names) => names.filter((name) => !groupNames.has(name)));
    } else if (kind === 'groupBy') {
      this.groupBy.set(null);
    }
    this.offset.set(0);
  }

  clearSearch(): void {
    this.fieldSearches.set([]);
    this.activeFilters.set([]);
    this.groupBy.set(null);
    this.offset.set(0);
  }

  removeLastFacet(arch: SearchArch): void {
    const last = this.facets(arch).at(-1);
    if (last) {
      this.removeFacet(last.key, arch);
    }
  }

  facets(arch: SearchArch): SearchFacet[] {
    const facets: SearchFacet[] = [];
    for (const [fieldName, searches] of this.searchesByField()) {
      facets.push({
        key: `field:${fieldName}`,
        icon: null,
        label: searches[0]?.label ?? fieldName,
        values: searches.map((search) => search.text),
      });
    }
    arch.filterGroups.forEach((group, groupIndex) => {
      const active = group.filter((filter) => this.activeFilters().includes(filter.name));
      if (active.length > 0) {
        facets.push({
          key: `filters:${groupIndex}`,
          icon: 'filter',
          label: null,
          values: active.map((filter) => filter.label),
        });
      }
    });
    const groupBy = this.groupBy();
    if (groupBy) {
      facets.push({ key: 'groupBy:', icon: 'groupBy', label: null, values: [groupBy.label] });
    }
    return facets;
  }

  /** Action domain AND each field facet (its values OR-ed) AND each filter group (its filters OR-ed). */
  domain(arch: SearchArch, actionDomain: Domain): Domain {
    const fieldDomains = [...this.searchesByField()].map(([fieldName, searches]) =>
      domainOr(searches.map((search): Domain => [[fieldName, 'ilike', search.text]])),
    );
    const filterDomains = arch.filterGroups
      .map((group) => group.filter((filter) => this.activeFilters().includes(filter.name)))
      .filter((active) => active.length > 0)
      .map((active) => domainOr(active.map((filter) => filter.domain)));
    return domainAnd([actionDomain, ...fieldDomains, ...filterDomains]);
  }

  private searchesByField(): Map<string, FieldSearch[]> {
    const grouped = new Map<string, FieldSearch[]>();
    for (const search of this.fieldSearches()) {
      grouped.set(search.fieldName, [...(grouped.get(search.fieldName) ?? []), search]);
    }
    return grouped;
  }
}
