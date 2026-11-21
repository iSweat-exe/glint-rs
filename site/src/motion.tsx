/**
 * Motion for the landing page, in the spirit of Apple's product pages:
 * critically damped springs (no overshoot: nothing here was flicked), only
 * transform and opacity, content that settles into place as it scrolls in,
 * and a few scroll-linked moments. <MotionConfig reducedMotion="user"> (in
 * real/Real.tsx) turns every movement into a plain fade for Reduce Motion.
 */
import { animate, motion, useInView, useReducedMotion, useScroll, useTransform, type MotionValue } from "motion/react";
import { useEffect, useRef, type CSSProperties, type ReactNode, type RefObject } from "react";

/** Apple's default: damping 1.0, response ~0.6 s for large content. */
export const SETTLE = { type: "spring", bounce: 0, visualDuration: 0.75 } as const;

/** Rises and fades in once, when a third of it is on screen. */
export function Reveal({
  children,
  delay = 0,
  y = 32,
  className,
  style,
  amount = 0.3,
}: {
  children: ReactNode;
  delay?: number;
  y?: number;
  className?: string;
  style?: CSSProperties;
  amount?: number;
}) {
  return (
    <motion.div
      className={className}
      style={style}
      initial={{ opacity: 0, y }}
      whileInView={{ opacity: 1, y: 0 }}
      viewport={{ once: true, amount }}
      transition={{ ...SETTLE, delay }}
    >
      {children}
    </motion.div>
  );
}

/** Children rise one after another (each child must be a <RevealItem>). */
export function RevealGroup({ children, className, style, stagger = 0.08, amount = 0.2 }: { children: ReactNode; className?: string; style?: CSSProperties; stagger?: number; amount?: number }) {
  return (
    <motion.div
      className={className}
      style={style}
      initial="hidden"
      whileInView="shown"
      viewport={{ once: true, amount }}
      variants={{ hidden: {}, shown: { transition: { staggerChildren: stagger } } }}
    >
      {children}
    </motion.div>
  );
}

export function RevealItem({ children, className, style, y = 28, as = "div" }: { children: ReactNode; className?: string; style?: CSSProperties; y?: number; as?: "div" | "li" }) {
  const Comp = as === "li" ? motion.li : motion.div;
  return (
    <Comp
      className={className}
      style={style}
      variants={{ hidden: { opacity: 0, y }, shown: { opacity: 1, y: 0, transition: SETTLE } }}
    >
      {children}
    </Comp>
  );
}

/* ───────── Scroll-linked text: words light up as you read ───────── */

function Word({ word, progress, range }: { word: string; progress: MotionValue<number>; range: [number, number] }) {
  // Dim words stay at 50 %: still about 4.8:1 against the navy, so readable (WCAG AA).
  const opacity = useTransform(progress, range, [0.5, 1]);
  return <motion.span style={{ opacity }}>{word} </motion.span>;
}

export function ScrollWords({ text, className, style }: { text: string; className?: string; style?: CSSProperties }) {
  const ref = useRef<HTMLParagraphElement>(null);
  const { scrollYProgress } = useScroll({ target: ref, offset: ["start 0.85", "end 0.5"] });
  const words = text.split(" ");
  return (
    <p ref={ref} className={className} style={style}>
      {words.map((w, i) => (
        <Word key={i} word={w} progress={scrollYProgress} range={[i / words.length, (i + 1) / words.length]} />
      ))}
    </p>
  );
}

/* ───────── Hero stage: grows to full size as you scroll into it ───────── */

export function HeroStage({ children, className, label }: { children: ReactNode; className: string; label: string }) {
  const ref = useRef<HTMLDivElement>(null);
  const { scrollYProgress } = useScroll({ target: ref, offset: ["start end", "start 0.25"] });
  // Scroll-linked values bypass MotionConfig, so Reduce Motion is checked here.
  const still = useReducedMotion();
  const scale = useTransform(scrollYProgress, [0, 1], still ? [1, 1] : [0.88, 1]);
  return (
    <motion.div ref={ref} className={className} role="img" aria-label={label} style={{ scale, transformOrigin: "50% 0%" }}>
      {children}
    </motion.div>
  );
}

/** The dock rises from below the edge, like the app when it arrives on a screen. */
export function DockArrival({ children }: { children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const inView = useInView(ref, { once: true, amount: 0.5 });
  return (
    <motion.div
      ref={ref}
      style={{ position: "absolute", inset: 0 }}
      initial={{ y: 160, opacity: 0 }}
      animate={inView ? { y: 0, opacity: 1 } : undefined}
      transition={{ type: "spring", bounce: 0, visualDuration: 0.9, delay: 0.15 }}
    >
      {children}
    </motion.div>
  );
}

/* ───────── Widget rows slide in from both sides with the scroll ───────── */

export function useSlideIn(): { ref: RefObject<HTMLDivElement | null>; left: MotionValue<number>; right: MotionValue<number>; fade: MotionValue<number> } {
  const ref = useRef<HTMLDivElement>(null);
  const { scrollYProgress } = useScroll({ target: ref, offset: ["start end", "center 0.6"] });
  const still = useReducedMotion();
  const left = useTransform(scrollYProgress, [0, 1], still ? [0, 0] : [-120, 0]);
  const right = useTransform(scrollYProgress, [0, 1], still ? [0, 0] : [120, 0]);
  const fade = useTransform(scrollYProgress, [0, 0.6], [0, 1]);
  return { ref, left, right, fade };
}

/* ───────── Alt + Space: the keys press themselves once ───────── */

export function usePressKeys(): RefObject<HTMLDivElement | null> {
  const ref = useRef<HTMLDivElement>(null);
  const inView = useInView(ref, { once: true, amount: 0.8 });
  const still = useReducedMotion();
  useEffect(() => {
    const root = ref.current;
    if (!inView || still || !root) return;
    const alt = root.querySelector<HTMLElement>("[data-key=alt]");
    const space = root.querySelector<HTMLElement>("[data-key=space]");
    if (!alt || !space) return;
    const press = { y: 3, borderBottomWidth: "1px" };
    const release = { y: 0, borderBottomWidth: "4px" };
    const fast = { type: "spring", bounce: 0, visualDuration: 0.12 } as const;
    const back = { type: "spring", bounce: 0, visualDuration: 0.3 } as const;
    const timers = [
      setTimeout(() => animate(alt, press, fast), 350),
      setTimeout(() => animate(space, press, fast), 520),
      setTimeout(() => animate(space, release, back), 900),
      setTimeout(() => animate(alt, release, back), 960),
    ];
    return () => timers.forEach(clearTimeout);
  }, [inView, still]);
  return ref;
}
