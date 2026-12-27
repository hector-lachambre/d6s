import { sections } from '../../src/docs.ts';
import Contours from '../../components/Contours';
import ManualNavigation from '../../components/ManualNavigation';
import '../../docs.css';

export default function DocsLayout({ children }: { children: React.ReactNode }) {
  return <div className="manual">
    <Contours />
    <ManualNavigation sections={sections}>{children}</ManualNavigation>
  </div>;
}
