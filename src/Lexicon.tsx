import { useEffect, useMemo, useRef } from "react";
import {
  canAnimateLexicon, lexiconSpeed, LEXICON_FRAME_MS, LEXICON_PERIOD, renderLexiconFrame,
  type LexiconMode,
} from "./lexiconView";
import "./lexicon.css";

export { LEXICON_MODES } from "./lexiconView";
export type { LexiconMode } from "./lexiconView";

type Props = {
  mode?: LexiconMode;
  motion?: boolean;
  intensity?: number;
  speed?: number;
  className?: string;
};

export default function Lexicon({
  mode = "infinity", motion = true, intensity = 0, speed = 1, className = "",
}: Props) {
  const viewport = useRef<HTMLDivElement>(null);
  const output = useRef<HTMLPreElement>(null);
  const phase = useRef(0);
  const latestIntensity = useRef(intensity);
  const initialFrame = useMemo(() => renderLexiconFrame(mode, 0), [mode]);
  latestIntensity.current = intensity;

  useEffect(() => {
    const container = viewport.current;
    const text = output.current;
    const pace = lexiconSpeed(speed);
    if (!container || !text || !motion || pace === 0) {
      if (text) text.textContent = initialFrame;
      phase.current = 0;
      return;
    }
    const preference = window.matchMedia("(prefers-reduced-motion: reduce)");
    let inView = typeof IntersectionObserver === "undefined";
    let focused = document.hasFocus();
    let last = 0;
    let timer: number | undefined;
    let previous = text.textContent;

    const refreshMotion = () => {
      const animate = canAnimateLexicon({
        enabled: true, reducedMotion: preference.matches, documentVisible: !document.hidden,
        windowFocused: focused, inView,
      });
      if (!animate) {
        window.clearInterval(timer);
        timer = undefined;
        if (preference.matches && previous !== initialFrame) {
          text.textContent = initialFrame;
          previous = initialFrame;
          phase.current = 0;
        }
      } else if (timer === undefined) {
        last = window.performance.now();
        timer = window.setInterval(() => {
          const now = window.performance.now();
          phase.current = (phase.current + Math.min(100, now - last) * pace / 1000) % LEXICON_PERIOD;
          last = now;
          const frame = renderLexiconFrame(mode, phase.current, latestIntensity.current);
          if (frame !== previous) {
            text.textContent = frame;
            previous = frame;
          }
        }, LEXICON_FRAME_MS);
      }
    };
    const focus = () => { focused = true; refreshMotion(); };
    const blur = () => { focused = false; refreshMotion(); };
    const observer = typeof IntersectionObserver === "undefined" ? null
      : new IntersectionObserver(([entry]) => {
          inView = entry?.isIntersecting ?? false;
          refreshMotion();
        });
    observer?.observe(container);
    preference.addEventListener("change", refreshMotion);
    document.addEventListener("visibilitychange", refreshMotion);
    window.addEventListener("focus", focus);
    window.addEventListener("blur", blur);
    refreshMotion();

    return () => {
      observer?.disconnect();
      preference.removeEventListener("change", refreshMotion);
      document.removeEventListener("visibilitychange", refreshMotion);
      window.removeEventListener("focus", focus);
      window.removeEventListener("blur", blur);
      window.clearInterval(timer);
    };
  }, [initialFrame, mode, motion, speed]);

  return <div ref={viewport} className={`lexicon-viewport ${className}`} aria-hidden="true">
    <pre ref={output} className="lexicon-frame" translate="no">{initialFrame}</pre>
  </div>;
}
