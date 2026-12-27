import { pages } from '../../src/docs.mjs';
import ManualPage from '../../components/ManualPage';

export const metadata = {
  title: pages[0].label,
  description: 'Install d6s, write your first architecture diagram and compile it to SVG and PNG from the command line or VS Code.',
};

export default function GettingStarted() {
  return <ManualPage page={pages[0]} />;
}
