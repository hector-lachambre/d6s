import { ViewTransition } from 'react';

export default function DiagramTransition({ name, children }: { name?: string; children: React.ReactNode }) {
  return <ViewTransition name={name} share="diagram" enter="none" exit="none" update="none">
    {children}
  </ViewTransition>;
}
