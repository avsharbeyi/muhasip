"use client";

import React, { useState } from "react";
import Link from "next/link";
import { AlertCircle, ArrowLeft, ArrowRight, Lock, Mail } from "lucide-react";
import { API_BASE_URL, ApiClientError, login, LoginResponse } from "@/lib/api";
import MerdibanBrand from "@/components/MerdibanBrand";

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
      if (resp.role === "PlatformAdmin") {
        setError(
          "Yönetici hesabıyla /admin adresindeki Kontrol Merkezinden giriş yapın"
        );
        return;
      }
      onLoginSuccess({
        ...resp,
        email: email.trim(),
      });
    } catch (err) {
      if (err instanceof ApiClientError) {
        setError(err.message);
      } else {
        setError(
          `Sunucuya erişilemiyor (${API_BASE_URL || "api"}). Lütfen daha sonra tekrar deneyin`
        );
      }
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="min-h-screen bg-[#09090B] text-[#FAFAFA] flex flex-col justify-between px-6 py-10">
      <div className="max-w-5xl w-full mx-auto flex items-center justify-between">
        <Link href="/">
          <MerdibanBrand subtitle="smmm ofis paneli" />
        </Link>
        <Link
          href="/"
          className="inline-flex items-center gap-1.5 text-xs text-zinc-400 hover:text-white transition-colors"
        >
          <ArrowLeft className="h-3.5 w-3.5" />
          merdiban.com.tr
        </Link>
      </div>

      <div className="w-full max-w-md mx-auto my-auto">
        <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-8 space-y-6">
          <div>
            <h1 className="text-2xl font-semibold tracking-tight text-white">
              Ofis Girişi
            </h1>
            <p className="mt-1.5 text-xs text-zinc-400">
              Onaylı Merdiban ofis hesabınızla giriş yapın
            </p>
          </div>

          {error && (
            <div className="rounded-xl bg-rose-500/10 border border-rose-500/25 px-3.5 py-3 text-xs text-rose-300 flex items-start gap-2">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5" />
              <span>{error}</span>
            </div>
          )}

          <form onSubmit={handleSubmit} className="space-y-4">
            <div>
              <label
                htmlFor="login-email"
                className="block text-xs font-medium text-zinc-400 mb-1.5"
              >
                E-Posta Adresi
              </label>
              <div className="relative">
                <Mail className="h-4 w-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
                <input
                  id="login-email"
                  type="email"
                  required
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  placeholder="smmm@ofisiniz.com.tr"
                  className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] pl-10 pr-4 py-2.5 text-sm text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                />
              </div>
            </div>

            <div>
              <label
                htmlFor="login-password"
                className="block text-xs font-medium text-zinc-400 mb-1.5"
              >
                Şifre
              </label>
              <div className="relative">
                <Lock className="h-4 w-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
                <input
                  id="login-password"
                  type="password"
                  required
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder="••••••••"
                  className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] pl-10 pr-4 py-2.5 text-sm text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                />
              </div>
            </div>

            <button
              type="submit"
              disabled={loading}
              className="w-full mt-2 inline-flex items-center justify-center gap-2 rounded-xl bg-white hover:bg-zinc-200 disabled:opacity-60 text-[#09090B] font-semibold text-sm py-3 px-4 transition-colors"
            >
              {loading ? (
                <span>Oturum Açılıyor...</span>
              ) : (
                <>
                  <span>Panele Giriş Yap</span>
                  <ArrowRight className="h-4 w-4" />
                </>
              )}
            </button>
          </form>

          <div className="pt-5 border-t border-white/[0.07] flex items-center justify-between text-xs text-zinc-500">
            <span>Henüz üye değil misiniz?</span>
            <Link
              href="/basvuru"
              className="font-medium text-white hover:underline"
            >
              Başvuru Yap →
            </Link>
          </div>
        </div>
      </div>

      <div className="text-center text-[11px] text-zinc-600">
        %100 Türkiye İçi • KVKK Uyumlu
      </div>
    </div>
  );
}
