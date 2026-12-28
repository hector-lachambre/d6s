import { ViewTransition } from 'react';

// Only the top-level segment changes here. Documentation keeps its navigation mounted.
export default function Template({ children }: { children: React.ReactNode }) {
  return <ViewTransition enter="page" exit="page" update="none">{children}</ViewTransition>;
}
