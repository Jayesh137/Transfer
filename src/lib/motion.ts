// Motion that explains, never decorates (PRD U3/U4). Every transition collapses
// to a short fade when the system asks for reduced motion.
import { cubicOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

export function reducedMotion(): boolean {
  return typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** New item arriving: rise 10px + fade in, 220ms ease-out. */
export function arrive(_node: Element): TransitionConfig {
  if (reducedMotion()) return { duration: 120, css: (t) => `opacity:${t}` };
  return {
    duration: 240,
    easing: cubicOut,
    css: (t, u) => `opacity:${t}; transform: translateY(${u * 10}px) scale(${0.985 + 0.015 * t})`,
  };
}

/** Leaving: quicker and quieter than arriving. */
export function leave(_node: Element): TransitionConfig {
  return { duration: reducedMotion() ? 80 : 140, css: (t) => `opacity:${t}` };
}

/** Sheets and banners sliding from an edge. */
export function slide(_node: Element, { from = 16 }: { from?: number } = {}): TransitionConfig {
  if (reducedMotion()) return { duration: 120, css: (t) => `opacity:${t}` };
  return { duration: 260, easing: cubicOut, css: (t, u) => `opacity:${t}; transform: translateY(${u * from}px)` };
}
