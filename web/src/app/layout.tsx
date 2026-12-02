import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Muhasip — SMMM Ofis Yönetim ve Ön Muhasebe Otomasyonu",
  description:
    "Türk Vergi Mevzuatı, TDHP ve Luca uyumlu deterministik evrak işleme ve SMMM onay platformu.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="tr">
      <body className="min-h-screen bg-[#F8FAFC] text-[#0F1E36]">
        {children}
      </body>
    </html>
  );
}
