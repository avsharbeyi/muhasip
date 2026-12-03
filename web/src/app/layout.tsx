import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "merdiban — SMMM Ofis Otomasyonu | merdiban.com.tr",
  description:
    "Günlerce süren mesai dakikalara iniyor. SMMM ofisleri için yeni nesil muhasebe otomasyonu.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="tr">
      <body className="min-h-screen bg-[#09090B] text-[#FAFAFA] antialiased">
        {children}
      </body>
    </html>
  );
}
