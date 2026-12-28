import { sections } from '../../src/docs.ts';
import ManualNavigation from '../../components/ManualNavigation';
import '../../docs.css';

export default function DocsLayout({ children }: { children: React.ReactNode }) {
  return <div className="manual">
    <ManualNavigation sections={sections}>{children}</ManualNavigation>
  </div>;
}
