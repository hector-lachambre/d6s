import type { MetadataRoute } from 'next';
import { pages } from '../src/docs.ts';
import { doc, siteUrl } from '../src/paths.ts';

export const dynamic = 'force-static';

export default function sitemap(): MetadataRoute.Sitemap {
  const paths = ['/', '/playground/', ...pages.map(page => doc(page.path))];
  return paths.map(path => ({ url: siteUrl + path.slice(1) }));
}
