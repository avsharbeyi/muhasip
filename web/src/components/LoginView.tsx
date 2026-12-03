"use client";

import React, { useState } from "react";
import Link from "next/link";
import {
  AlertCircle,
  ArrowLeft,
  ArrowRight,
  CheckCircle2,
  FileSpreadsheet,
  Landmark,
  Lock,
  Mail,
  ShieldCheck,
} from "lucide-react";
import { API_BASE_URL, ApiClientError, login, LoginResponse } from "@/lib/api";

export interface AuthSession extends LoginResponse {
  email: string;
}

interface LoginViewProps {
  onLoginSuccess: (session: AuthSession) => void;
}

export default function LoginView({ onLoginSuccess }: LoginViewProps) {
  const [email, setEmail] = useState("smmm@ofis.com.tr");
  const [password, setPassword] = useState("muhasip2026");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setLoading(true);

    try {
      const resp = await login({ email: email.trim(), password });
      onLoginSuccess({
        ...resp,
        email: email.trim(),
      });
    } catch (err) {
      if (err instanceof ApiClientError) {
        setError(err.message);
      } else {
        setError(
          `muhasip-api sunucusuna erişilemiyor (${API_BASE_URL}). Backend'in çalıştığından emin olun.`
        );
      }
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="min-h-screen flex flex-col lg:flex-row bg-[#F8FAFC]">
      {/* Left Executive Navy Brand Panel */}
      <div className="lg:w-[46%] bg-[#0A1628] text-white px-8 py-12 lg:px-14 lg:py-16 flex flex-col justify-between relative overflow-hidden">
        <div
          className="pointer-events-none absolute -top-24 -right-24 h-80 w-80 rounded-full opacity-15"
          style={{
            background: "radial-gradient(circle, #C89B3C 0%, transparent 70%)",
          }}
        />
        <div
          className="pointer-events-none absolute -bottom-32 -left-24 h-96 w-96 rounded-full opacity-15"
          style={{
            background: "radial-gradient(circle, #0D9488 0%, transparent 70%)",
          }}
        />

        <div className="relative z-10">
          <Link
            href="/"
            className="inline-flex items-center gap-1.5 text-xs text-slate-400 hover:text-[#E6C77E] mb-8 transition-colors"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            merdiban.com.tr ana sayfasına dön
          </Link>

          <div className="flex items-center gap-3 mb-10">
            <div className="h-11 w-11 rounded-xl bg-gradient-to-br from-[#C89B3C] to-[#9A7222] flex items-center justify-center shadow-lg">
              <Landmark className="h-6 w-6 text-[#0A1628]" />
            </div>
            <div>
              <div className="text-xl font-bold tracking-wide">MERDİBAN</div>
              <div className="text-xs uppercase tracking-[0.18em] text-[#E6C77E]">
                SMMM Ofis Yönetim Platformu
              </div>
            </div>
          </div>

          <h1 className="text-3xl lg:text-4xl font-semibold leading-tight tracking-tight text-white max-w-md">
            500 Yıllık Merdiban Geleneği, Yeni Nesil Muhasebe Motoru
          </h1>
          <p className="mt-4 text-sm lg:text-base text-slate-300 leading-relaxed max-w-md">
            Vergi Levhası ile saniyeler içinde mükellef açın, Luca hesap planını
            içe aktarın, GİB UBL-TR e-Faturaları %70/%30 binek KKEG ve 950/951
            nazım hesaplarıyla hatasız fişe dönüştürün.
          </p>

          <div className="mt-10 space-y-4 max-w-md">
            <div className="flex items-start gap-3">
              <CheckCircle2 className="h-5 w-5 text-[#14B8A6] shrink-0 mt-0.5" />
              <div className="text-sm text-slate-200">
                <span className="font-medium text-white">
                  Katman 1 Sıfır Halüsinasyon:
                </span>{" "}
                UBL-TR XML ve ZIP arşivleri doğrudan Rust TDHP motorunda
                işlenir, OCR kotası harcamaz.
              </div>
            </div>
            <div className="flex items-start gap-3">
              <ShieldCheck className="h-5 w-5 text-[#14B8A6] shrink-0 mt-0.5" />
              <div className="text-sm text-slate-200">
                <span className="font-medium text-white">
                  SMMM Onay &amp; Denetim İzi:
                </span>{" "}
                Her fiş Borç = Alacak ve 950/951 nazım denkliği ile doğrulanır,
                yetkili SMMM onayı olmadan Luca&apos;ya aktarılmaz.
              </div>
            </div>
            <div className="flex items-start gap-3">
              <FileSpreadsheet className="h-5 w-5 text-[#14B8A6] shrink-0 mt-0.5" />
              <div className="text-sm text-slate-200">
                <span className="font-medium text-white">
                  Luca Delta Aktarım:
                </span>{" "}
                Ön kontrol (Pre-Flight) doğrulamasından geçen fişler Excel (.xlsx)
                veya CP1254 CSV (.csv) olarak indirilir.
              </div>
            </div>
          </div>
        </div>

        <div className="relative z-10 mt-12 pt-6 border-t border-white/10 flex items-center justify-between text-xs text-slate-400">
          <span>VUK md. 215 • TDHP • GİB e-Defter Uyumlu</span>
          <span className="font-mono text-slate-300">{API_BASE_URL}</span>
        </div>
      </div>

      {/* Right Login Form Panel */}
      <div className="flex-1 flex items-center justify-center px-6 py-12 lg:px-14">
        <div className="w-full max-w-md">
          <div className="bg-white rounded-2xl border border-slate-200/90 shadow-sm p-8">
            <div className="mb-6">
              <h2 className="text-2xl font-semibold text-[#0F1E36] tracking-tight">
                Ofis Girişi
              </h2>
              <p className="mt-1.5 text-sm text-slate-500">
                SMMM ofis hesabınızla oturum açarak onay kuyruğuna erişin.
              </p>
            </div>

            {/* Demo Credentials Hint */}
            <div className="mb-6 rounded-xl bg-teal-50/80 border border-teal-200/80 px-4 py-3 text-xs text-[#0F1E36]">
              <div className="font-semibold text-[#0F766E] mb-1">
                Hazır Demo Ofis Bilgileri (Önceden Doldurulmuştur)
              </div>
              <div className="flex flex-wrap gap-x-4 gap-y-1 font-mono text-[12px] text-slate-700">
                <span>E-posta: smmm@ofis.com.tr</span>
                <span>Şifre: muhasip2026</span>
              </div>
            </div>

            {error && (
              <div className="mb-5 flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
                <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
                <span>{error}</span>
              </div>
            )}

            <form onSubmit={handleSubmit} className="space-y-4">
              <div>
                <label
                  htmlFor="login-email"
                  className="block text-xs font-semibold uppercase tracking-wider text-slate-600 mb-1.5"
                >
                  E-Posta Adresi
                </label>
                <div className="relative">
                  <Mail className="h-4 w-4 text-slate-400 absolute left-3.5 top-1/2 -translate-y-1/2" />
                  <input
                    id="login-email"
                    type="email"
                    required
                    value={email}
                    onChange={(e) => setEmail(e.target.value)}
                    placeholder="smmm@ofis.com.tr"
                    className="w-full rounded-xl border border-slate-300 bg-white pl-10 pr-4 py-2.5 text-sm text-[#0F1E36] placeholder:text-slate-400 focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                  />
                </div>
              </div>

              <div>
                <label
                  htmlFor="login-password"
                  className="block text-xs font-semibold uppercase tracking-wider text-slate-600 mb-1.5"
                >
                  Şifre
                </label>
                <div className="relative">
                  <Lock className="h-4 w-4 text-slate-400 absolute left-3.5 top-1/2 -translate-y-1/2" />
                  <input
                    id="login-password"
                    type="password"
                    required
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    placeholder="••••••••"
                    className="w-full rounded-xl border border-slate-300 bg-white pl-10 pr-4 py-2.5 text-sm text-[#0F1E36] placeholder:text-slate-400 focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                  />
                </div>
              </div>

              <button
                type="submit"
                disabled={loading}
                className="w-full mt-2 inline-flex items-center justify-center gap-2 rounded-xl bg-[#0A1628] hover:bg-[#142645] disabled:opacity-60 text-white font-medium text-sm py-3 px-4 transition-colors shadow-sm"
              >
                {loading ? (
                  <span>Oturum Açılıyor...</span>
                ) : (
                  <>
                    <span>Merdiban Paneline Giriş Yap</span>
                    <ArrowRight className="h-4 w-4" />
                  </>
                )}
              </button>
            </form>

            <div className="mt-6 pt-5 border-t border-slate-100 flex flex-wrap items-center justify-between gap-2 text-xs text-slate-500">
              <span>Henüz Merdiban üyesi değil misiniz?</span>
              <Link
                href="/basvuru"
                className="font-semibold text-[#0D9488] hover:text-[#0F766E]"
              >
                Üyelik Başvurusu Yap →
              </Link>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
