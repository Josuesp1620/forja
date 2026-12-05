export type DomainLeaf = [string, string, unknown];
export type DomainOperator = '&' | '|' | '!';
export type DomainTerm = DomainLeaf | DomainOperator;
export type Domain = DomainTerm[];
