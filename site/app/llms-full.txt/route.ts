import { type Page, pages, readPage, reference } from '../../src/docs.ts';
import { doc, siteUrl } from '../../src/paths.ts';

export const dynamic = 'force-static';

function chapter(page: Page) {
  const { file, title, body } = readPage(page);
  const url = siteUrl + doc(page.path).slice(1);
  // Preserve code samples verbatim and resolve each chapter's relative links.
  const text = body.replace(/```[\s\S]*?```|\]\(([^)\s]+)\)/g, (match, href) => {
    if (!href) return match;
    const target = reference(href, file);
    const link = target.startsWith('#') ? url + target : new URL(target.replace(/^\//, ''), siteUrl);
    return '](' + link + ')';
  });
  return '# ' + title + '\n\n' + url + '\n\n' + text;
}

export function GET() {
  // The type gallery is generated from the same reference pages included below.
  const chapters = pages.filter(page => page.path !== 'kinds').map(chapter);
  return new Response('# d6s documentation\n\n' + chapters.join('\n\n') + '\n');
}
