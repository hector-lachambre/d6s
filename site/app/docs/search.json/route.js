import { pages, readPage } from '../../../src/docs.mjs';

export const dynamic = 'force-static';

export function GET() {
  return Response.json(pages.map(page => {
    const { title, text, toc } = readPage(page);
    return { ...page, title, text, toc };
  }));
}
