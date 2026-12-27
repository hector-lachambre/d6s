import { asset, siteUrl } from '../src/paths.ts';
import './globals.css';

export const metadata = {
  title: { default: 'd6s | Diagrams as code', template: '%s | d6s documentation' },
  icons: { icon: asset('assets/brand/icon.svg') },
  metadataBase: new URL(siteUrl),
};

export const viewport = { themeColor: '#071223', colorScheme: 'dark' };

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return <html lang="en" data-scroll-behavior="smooth"><body>{children}</body></html>;
}
