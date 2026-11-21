import type { CSSProperties, PointerEvent, ReactNode } from "react";
import type { SizeKey } from "../../../widgets/types";
import { StaleMark, useStaleLabel } from "../Freshness";
import { Sparkline } from "../Sparkline";
import { editing, Press } from "./Press";
import s from "./tiles.module.css";

/**
 * Square widget: a round button in the middle of the tile (Notifications,
 * Show Desktop...). Medium adds the name and a status line beside it.
 */
export function IconTile({
  size,
  icon,
  label,
  status,
  active,
  activeColor = "var(--c-accent)",
  onClick,
  still,
}: {
  size: SizeKey;
  icon: ReactNode;
  label: string;
  status?: string;
  active?: boolean;
  activeColor?: string;
  onClick?: () => void;
  still?: boolean;
}) {
  const style = active ? ({ "--tile-on": activeColor } as CSSProperties) : undefined;
  return (
    <div className={`surface ${s.iconTile} ${size === "small" ? "" : s.iconTileWide}`}>
      <Press still={still} label={label} onClick={onClick} className={`${s.disc} ${active ? s.discOn : ""}`} style={style}>
        {icon}
      </Press>
      {size !== "small" && (
        <span className={s.iconText}>
          <strong>{label}</strong>
          {status && <span>{status}</span>}
        </span>
      )}
    </div>
  );
}

/** Square tile holding any centred content (Language, battery variants). */
export function SquareTile({ children, className = "", title }: { children: ReactNode; className?: string; title?: string }) {
  return (
    <div className={`surface ${s.square} ${className}`} title={title}>
      {children}
    </div>
  );
}

/** Rounded logo square used by the online widgets (brand colour behind a glyph). */
export function LogoSquare({ background, children, size = 44, radius = 11 }: { background: string; children: ReactNode; size?: number; radius?: number }) {
  return (
    <span className={s.logo} style={{ background, width: size, height: size, borderRadius: radius }}>
      {children}
    </span>
  );
}

/** Follower-style count: 940, 2.4K, 12.4K, 1.2M. */
export const fmtCount = (n: number) => {
  const short = (v: number, unit: string) => `${v >= 100 ? Math.round(v) : v.toFixed(1).replace(/\.0$/, "")}${unit}`;
  return n >= 1e6 ? short(n / 1e6, "M") : n >= 1e3 ? short(n / 1e3, "K") : String(Math.round(n));
};

/** ▲ 19% in green, ▼ in red. */
export function Delta({ value, gap = true }: { value: number; gap?: boolean }) {
  const up = value >= 0;
  return (
    <span className={up ? s.up : s.down}>
      {up ? "▲" : "▼"}
      {gap ? " " : ""}
      {Math.abs(Math.round(value))}%
    </span>
  );
}

/**
 * Logo, a big number and a line under it; optionally a green sparkline on
 * the right (Plausible, Dub): the shape shared by the social and analytics cards.
 */
export function StatCard({
  logo,
  value,
  delta,
  sub,
  spark,
  big = false,
  updatedAt,
  error,
}: {
  logo: ReactNode;
  value: string;
  delta?: number;
  sub: ReactNode;
  spark?: number[];
  /** Larger number with the change on the second line (Search Console, social profiles). */
  big?: boolean;
  /** When the value comes from (with `error`: the last refresh failed). */
  updatedAt?: number;
  error?: string | null;
}) {
  // Couldn't refresh: the number stays, and the line under it says how old it is.
  const stale = useStaleLabel(updatedAt, error);
  return (
    <div className={`surface ${s.stat} ${big ? s.statBig : ""}`}>
      {logo}
      <StaleMark updatedAt={updatedAt} error={error} />
      <span className={s.statText}>
        <span className={s.statValue}>
          <span className="tnum">{value}</span>
          {delta !== undefined && !big && <Delta value={delta} gap={false} />}
        </span>
        <span className={s.statSub}>
          {stale ?? sub}
          {delta !== undefined && big && (
            <>
              {"  "}
              <Delta value={delta} />
            </>
          )}
        </span>
      </span>
      {spark && spark.length > 1 && (
        <span className={s.statSpark}>
          <Sparkline values={spark} width={44} height={18} max={Math.max(...spark) * 1.05} color="var(--sys-green)" bare />
        </span>
      )}
    </div>
  );
}

/** Setup state for widgets that need an account or key first. */
export function SetupTile({ logo, title, hint, detail, action }: { logo: ReactNode; title: string; hint: string; detail?: string; action?: ReactNode }) {
  return (
    <div className={`surface ${s.stat}`} title={detail ?? hint}>
      {logo}
      <span className={s.statText}>
        <span className={s.setupTitle}>{title}</span>
        <span className={s.statSub}>
          {hint}
          {action && <> {action}</>}
        </span>
      </span>
    </div>
  );
}

/** Dots filling left to right, row by row; footer with a label and a percentage. */
export function DotGrid({ total, lit, cols, dot, gap, label, pct }: { total: number; lit: number; cols: number; dot: number; gap: number; label: string; pct: number }) {
  return (
    <div className={`surface ${s.dots}`}>
      <div className={s.dotGrid} style={{ gridTemplateColumns: `repeat(${cols}, ${dot}px)`, gap }} aria-hidden>
        {Array.from({ length: total }, (_, i) => (
          <span key={i} className={i < lit ? s.dotOn : undefined} style={{ width: dot, height: dot }} />
        ))}
      </div>
      <div className={s.dotFooter}>
        <span>{label}</span>
        <strong className="tnum">{Math.floor(pct * 100)}%</strong>
      </div>
    </div>
  );
}

/** Icon, name, percentage, and a pill slider under them (Brightness, Audio Output). */
export function SliderCard({
  icon,
  iconRound,
  title,
  value,
  color,
  onChange,
  still,
}: {
  icon: ReactNode;
  iconRound?: boolean;
  title: string;
  /** 0..100, null = unavailable. */
  value: number | null;
  color: string;
  onChange?: (v: number) => void;
  still?: boolean;
}) {
  const v = value ?? 0;
  const live = !still && !!onChange && value !== null;
  const set = (e: PointerEvent<HTMLDivElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    onChange?.(Math.round(Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * 100));
  };
  return (
    <div className={`surface ${s.slider}`}>
      <div className={s.sliderHead}>
        <span className={iconRound ? s.sliderIconRound : s.sliderIcon}>{icon}</span>
        <strong className={s.sliderTitle}>{title}</strong>
        <span className={`${s.sliderPct} tnum`}>{value === null ? "—" : `${v}%`}</span>
      </div>
      <div
        className={s.track}
        role={live ? "slider" : undefined}
        aria-label={title}
        aria-valuenow={v}
        aria-valuemin={0}
        aria-valuemax={100}
        onPointerDown={
          live
            ? (e) => {
                if (editing()) return;
                e.stopPropagation();
                e.currentTarget.setPointerCapture(e.pointerId);
                set(e);
              }
            : undefined
        }
        onPointerMove={live ? (e) => e.currentTarget.hasPointerCapture(e.pointerId) && set(e) : undefined}
      >
        <span className={s.fill} style={{ width: `${v}%`, background: color }} />
      </div>
    </div>
  );
}
