import { describe, expect, it } from 'vitest';
import { isClientViewType } from '../../core/api/types/clientViewType';
import { grantCovers, toGrantRecord } from './grantRecord';

describe('grantRecord', () => {
  it('reads a grant from the server values', () => {
    const grant = toGrantRecord({
      id: 4,
      name: 'Sellers',
      model: 'sale.order',
      effect: 'allow',
      group_id: [7, 'Seller'],
      user_id: false,
      operations: 'read, write ,confirm',
      scope: 'own',
      domain: '[["state", "=", "draft"]]',
      date_to: false,
    });
    expect(grant).toEqual({
      id: 4,
      name: 'Sellers',
      model: 'sale.order',
      effect: 'allow',
      groupId: 7,
      userId: null,
      operations: ['read', 'write', 'confirm'],
      scope: 'own',
      hasDomain: true,
      dateTo: null,
    });
    expect(grantCovers(grant, 'confirm')).toBe(true);
    expect(grantCovers(grant, 'unlink')).toBe(false);
  });

  it('treats * as every operation and an empty domain as none', () => {
    const grant = toGrantRecord({ id: 1, operations: '*', domain: '[]', effect: 'deny' });
    expect(grant.hasDomain).toBe(false);
    expect(grant.effect).toBe('deny');
    expect(grantCovers(grant, 'confirm')).toBe(true);
  });

  it('knows the view types the client draws', () => {
    expect(isClientViewType('permission_matrix')).toBe(true);
    expect(isClientViewType('list')).toBe(false);
  });
});
