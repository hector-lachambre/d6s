import { notFound } from 'next/navigation';
import { pages, readPage } from '../../../src/docs.ts';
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
  const { title, text } = readPage(await resolvePage(params));
  return { title, description: text.slice(0, 160) };
}

export default async function Reference({ params }: { params: Params }) {
  return <ManualPage page={await resolvePage(params)} />;
}
