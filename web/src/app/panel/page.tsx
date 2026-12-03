"use client";

import React, { useEffect, useState } from "react";
import LoginView, { AuthSession } from "@/components/LoginView";
import DashboardView from "@/components/DashboardView";

const SESSION_STORAGE_KEY = "merdiban_smmm_session_v1";

export default function PanelPage() {
  const [session, setSession] = useState<AuthSession | null>(null);
  const [hydrated, setHydrated] = useState(false);

  useEffect(() => {
    try {
      const raw = sessionStorage.getItem(SESSION_STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as AuthSession;
        if (parsed?.token && parsed?.email) {
          setSession(parsed);
        }
      }
    } catch {
      // ignore corrupted session storage
    } finally {
      setHydrated(true);
    }
  }, []);

  function handleLoginSuccess(next: AuthSession) {
    setSession(next);
    try {
      sessionStorage.setItem(SESSION_STORAGE_KEY, JSON.stringify(next));
    } catch {
      // ignore storage quota errors
    }
  }

  function handleLogout() {
    setSession(null);
    try {
      sessionStorage.removeItem(SESSION_STORAGE_KEY);
    } catch {
      // ignore
    }
  }

  if (!hydrated) {
    return (
      <div className="min-h-screen bg-[#0A1628] flex items-center justify-center text-white text-sm">
        Merdiban yükleniyor...
      </div>
    );
  }

  if (!session) {
    return <LoginView onLoginSuccess={handleLoginSuccess} />;
  }

  return <DashboardView session={session} onLogout={handleLogout} />;
}
