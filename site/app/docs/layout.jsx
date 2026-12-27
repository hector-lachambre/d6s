import { sections } from '../../src/docs.mjs';
import ManualNavigation from '../../components/ManualNavigation';
import '../../docs.css';

export default function DocsLayout({ children }) {
  return <div className="manual">
    <ManualNavigation sections={sections}>{children}</ManualNavigation>
  </div>;
}
