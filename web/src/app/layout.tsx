import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Merdiban — Yeni Nesil SMMM Ofis ve Muhasebe Otomasyonu | merdiban.com.tr",
  description:
    "500 yıllık Merdiban muhasebe geleneği, deterministik e-Fatura/Banka/KDV-1 motoru ve KVKK uyumlu yerel yapay zekâ OCR teknolojisiyle SMMM ofisleri için tasarlandı.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="tr">
      <body className="min-h-screen bg-[#F8FAFC] text-[#0F1E36] antialiased">
        {children}
      </body>
    </html>
  );
}
