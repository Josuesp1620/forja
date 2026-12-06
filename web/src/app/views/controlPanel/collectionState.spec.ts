import { CollectionState } from './collectionState';
import type { Favorite } from './favorite';
import type { SearchArch } from './searchArch';

describe('collection state favorites', () => {
  const arch: SearchArch = {
    fields: [],
    filterGroups: [[{ name: 'companies', label: 'Companies', domain: [['is_company', '=', true]] }]],
    groupBys: [],
  };
  const favorite: Favorite = {
    id: 7,
    name: 'Peruvian companies',
    domain: [['country_id.code', '=', 'PE']],
    groupBy: { groupBy: 'city', label: 'City' },
    isDefault: true,
    shared: false,
  };

  it('replaces the search with the favorite and keeps its grouping', () => {
    const state = new CollectionState();
    state.addFieldSearch({ fieldName: 'name', label: 'Name', text: 'acme' });
    state.applyFavorite(favorite);
    expect(state.fieldSearches()).toEqual([]);
    expect(state.groupBy()).toEqual({ groupBy: 'city', label: 'City' });
    expect(state.facets(arch).map((facet) => facet.key)).toEqual(['favorite:', 'groupBy:']);
  });

  it('adds the favorite domain to the search and saves only the facets', () => {
    const state = new CollectionState();
    state.applyFavorite(favorite);
    state.toggleFilter('companies');
    expect(state.searchDomain(arch)).toEqual([
      ['country_id.code', '=', 'PE'],
      ['is_company', '=', true],
    ]);
    expect(state.domain(arch, [['active', '=', true]])).toEqual([
      ['active', '=', true],
      ['country_id.code', '=', 'PE'],
      ['is_company', '=', true],
    ]);
    state.removeFacet('favorite:', arch);
    expect(state.favorite()).toBeNull();
  });
});
