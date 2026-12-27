import { notFound } from 'next/navigation';
import { pages, readPage } from '../../../src/docs.mjs';
import ManualPage from '../../../components/ManualPage';

export const dynamicParams = false;

export function generateStaticParams() {
  return pages.filter(page => page.path).map(({ path }) => ({ slug: path.split('/') }));
}

async function resolvePage(params) {
  const { slug } = await params;
  return pages.find(page => page.path === slug.join('/')) ?? notFound();
}

export async function generateMetadata({ params }) {
  const { title, text } = readPage(await resolvePage(params));
  return { title, description: text.slice(0, 160) };
}

export default async function Reference({ params }) {
  return <ManualPage page={await resolvePage(params)} />;
}
