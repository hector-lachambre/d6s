import { notFound } from 'next/navigation';
import { pages, readPage } from '../../../src/docs.ts';
import { references } from '../../../src/metadata.ts';
import ManualPage from '../../../components/ManualPage';

export const dynamicParams = false;

export function generateStaticParams() {
  return pages.filter(page => page.path).map(({ path }) => ({ slug: path.split('/') }));
}

type Params = Promise<{ slug: string[] }>;

async function resolvePage(params: Params) {
  const { slug } = await params;
  return pages.find(page => page.path === slug.join('/')) ?? notFound();
}

export async function generateMetadata({ params }: { params: Params }) {
  const page = await resolvePage(params);
  const entry = references[page.path];
  if (entry) return { title: { absolute: entry.title }, description: entry.description };
  const { title, description } = readPage(page);
  return { title: page.path.startsWith('kinds/') ? { absolute: title + ' as code | d6s' } : title, description };
}

export default async function Reference({ params }: { params: Params }) {
  return <ManualPage page={await resolvePage(params)} />;
}
