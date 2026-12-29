import { asset, siteUrl } from '../src/paths.ts';
import './globals.css';

export const metadata = {
  title: { default: 'd6s | Diagrams as code', template: '%s | d6s documentation' },
  icons: { icon: asset('assets/brand/icon.svg') },
  metadataBase: new URL(siteUrl),
  // Each page resolves "./" to its own address, and gives its title and description to the preview of a shared link.
  alternates: { canonical: './' },
  openGraph: {
    siteName: 'd6s',
    type: 'website',
    url: './',
    images: [{ url: 'assets/brand/social-preview.png', width: 1280, height: 640, alt: 'd6s, diagrams as code' }],
  },
  twitter: { card: 'summary_large_image' },
};

export const viewport = { themeColor: '#071223', colorScheme: 'dark' };

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return <html lang="en" data-scroll-behavior="smooth"><body>{children}</body></html>;
}
