import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { ContentApi } from './contentApi';

describe('ContentApi', () => {
  let sent: { url: string; init: RequestInit }[];

  beforeEach(() => {
    sent = [];
    vi.stubGlobal('fetch', (url: string, init: RequestInit) => {
      sent.push({ url, init });
      const body = url.endsWith('/content')
        ? { checksum: 'c0ffee', name: 'logo.png', mimetype: 'image/png', file_size: 4 }
        : { attachments: [{ id: 3, name: 'a.pdf' }] };
      return Promise.resolve(new Response(JSON.stringify(body), { status: 200 }));
    });
    TestBed.configureTestingModule({ providers: [provideRouter([])] });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('stores a field content as a multipart file', async () => {
    const stored = await TestBed.inject(ContentApi).storeContent(new File(['png!'], 'logo.png'));
    expect(stored.checksum).toBe('c0ffee');
    const request = sent[0];
    expect(request?.url).toBe('/api/v1/content');
    const form = request?.init.body;
    expect(form).toBeInstanceOf(FormData);
    const file = form instanceof FormData ? form.get('file') : null;
    expect(file instanceof File ? file.name : '').toBe('logo.png');
    expect(new Headers(request?.init.headers).has('Content-Type')).toBe(false);
  });

  it('uploads attachments of a record', async () => {
    const created = await TestBed.inject(ContentApi).uploadAttachments(
      [new File(['%PDF'], 'a.pdf'), new File(['b'], 'b.txt')],
      { model: 'res.partner', id: 5 },
    );
    expect(created.map((attachment) => attachment.id)).toEqual([3]);
    const form = sent[0]?.init.body;
    expect(sent[0]?.url).toBe('/api/v1/attachments');
    expect(
      form instanceof FormData ? [form.get('res_model'), form.get('res_id'), form.getAll('file').length] : [],
    ).toEqual(['res.partner', '5', 2]);
  });
});
