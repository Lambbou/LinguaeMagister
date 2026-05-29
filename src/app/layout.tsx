import type { Metadata } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'Linguae Magister',
  description: 'Lectio litterarum antiquarum cum glosis interlinearibus.',
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="la">
      <body>{children}</body>
    </html>
  );
}
