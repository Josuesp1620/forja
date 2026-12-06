import type { Domain } from '../../core/api/types/domain';
import type { GroupBySpec } from './searchArch';

/** A search saved under Favorites (`ir.filters`): its domain and grouping, for some users or everyone. */
export interface Favorite {
  id: number;
  name: string;
  domain: Domain;
  groupBy: GroupBySpec | null;
  isDefault: boolean;
  shared: boolean;
}
