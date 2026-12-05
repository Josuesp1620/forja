import type { RecordValues } from '../api/types/recordValues';
import { evaluateModifier, modifierFieldNames } from './expressionEvaluator';

describe('evaluateModifier', () => {
  const record: RecordValues = {
    is_company: true,
    x_industry: 'manufacturing',
    x_employees: 120,
    country_id: [1, 'Peru'],
    tags: [],
  };

  it('reads a field with Python truthiness', () => {
    expect(evaluateModifier('{"field":"is_company"}', record)).toBe(true);
    expect(evaluateModifier('{"field":"tags"}', record)).toBe(false);
    expect(evaluateModifier('{"field":"missing"}', record)).toBe(false);
  });

  it('negates and combines', () => {
    expect(evaluateModifier('{"op":"not","operand":{"field":"is_company"}}', record)).toBe(false);
    const both = '{"op":"and","left":{"field":"is_company"},"right":{"field":"x_employees"}}';
    expect(evaluateModifier(both, record)).toBe(true);
  });

  it('compares many2one values by id', () => {
    expect(evaluateModifier('{"op":"==","left":{"field":"country_id"},"right":{"value":1}}', record)).toBe(true);
  });

  it('checks membership and order', () => {
    const membership = '{"op":"in","left":{"field":"x_industry"},"right":{"list":["retail","manufacturing"]}}';
    expect(evaluateModifier(membership, record)).toBe(true);
    expect(evaluateModifier('{"op":">","left":{"field":"x_employees"},"right":{"value":100}}', record)).toBe(true);
    expect(evaluateModifier('{"op":">","left":{"field":"x_industry"},"right":{"value":1}}', record)).toBe(false);
  });

  it('treats absent or unreadable sources as false', () => {
    expect(evaluateModifier(undefined, record)).toBe(false);
    expect(evaluateModifier('not json', record)).toBe(false);
  });

  it('lists the fields an expression reads', () => {
    const source = '{"op":"or","left":{"field":"a"},"right":{"op":"not","operand":{"field":"b"}}}';
    expect(modifierFieldNames(source)).toEqual(['a', 'b']);
  });
});
