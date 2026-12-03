"use client";

import React from "react";

interface MerdibanBrandProps {
  subtitle?: string;
  size?: "sm" | "md" | "lg";
}

/**
 * Clean typographic wordmark (no icon clutter).
 * When a custom `web/public/logo.svg` is supplied later, it can be dropped in here in one place.
 */
export default function MerdibanBrand({
  subtitle,
  size = "md",
}: MerdibanBrandProps) {
  const textClass =
    size === "lg"
      ? "text-2xl font-semibold tracking-[-0.04em]"
      : size === "sm"
        ? "text-[15px] font-semibold tracking-[-0.03em]"
        : "text-lg font-semibold tracking-[-0.035em]";

  return (
    <div className="inline-flex flex-col leading-none select-none">
      <span className={`${textClass} text-[#FAFAFA]`}>merdiban</span>
      {subtitle && (
        <span className="mt-1 text-[10px] font-mono uppercase tracking-[0.16em] text-zinc-500">
          {subtitle}
        </span>
      )}
    </div>
  );
}
