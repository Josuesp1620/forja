export interface SessionUser {
  id: number;
  name: string;
  login: string;
  lang: string;
}

export interface SessionCompany {
  id: number;
  name: string;
}

export interface SessionInfo {
  user: SessionUser;
  company: SessionCompany;
  companies: SessionCompany[];
  groups: string[];
}
