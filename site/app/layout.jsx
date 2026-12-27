import { asset, siteUrl } from '../src/paths.mjs';
import './globals.css';

export const metadata = {
  title: { default: 'd6s | Diagrams as code', template: '%s | d6s documentation' },
  icons: { icon: asset('assets/brand/icon.svg') },
  metadataBase: new URL(siteUrl),
};

export const viewport = { themeColor: '#071223' };

export default function RootLayout({ children }) {
  return <html lang="en" data-scroll-behavior="smooth"><body>{children}</body></html>;
}
