/**
 * Dates, times, numbers and units in the language in use, through Intl.
 * Formatters are cached per language and options: building one is the slow part.
 */
import { getLocale } from "./index";

const cache = new Map<string, Intl.DateTimeFormat | Intl.NumberFormat | Intl.RelativeTimeFormat | Intl.ListFormat>();

function cached<T extends Intl.DateTimeFormat | Intl.NumberFormat | Intl.RelativeTimeFormat | Intl.ListFormat>(kind: string, opts: object, make: (l: string) => T): T {
  const locale = getLocale();
  const key = `${kind}|${locale}|${JSON.stringify(opts)}`;
  let f = cache.get(key) as T | undefined;
  if (!f) cache.set(key, (f = make(locale)));
  return f;
}

type DateInput = Date | number;

export const dateTime = (d: DateInput, opts: Intl.DateTimeFormatOptions): string =>
  cached("dt", opts, (l) => new Intl.DateTimeFormat(l, opts)).format(d);

/** "14:05" or "2:05 PM", as the language writes clock times. */
export const time = (d: DateInput, opts: Intl.DateTimeFormatOptions = {}): string => dateTime(d, { hour: "numeric", minute: "2-digit", ...opts });

export const weekday = (d: DateInput, style: "long" | "short" | "narrow" = "short"): string => dateTime(d, { weekday: style });
export const monthName = (d: DateInput, style: "long" | "short" = "long"): string => dateTime(d, { month: style });

export const number = (n: number, opts: Intl.NumberFormatOptions = {}): string => cached("n", opts, (l) => new Intl.NumberFormat(l, opts)).format(n);

/** 0.42 -> "42 %" / "42%", as the language writes it. */
export const percent = (fraction: number, digits = 0): string => number(fraction, { style: "percent", maximumFractionDigits: digits });

/** "1.2K", "3,4 Mio." */
export const compact = (n: number): string => number(n, { notation: "compact", maximumFractionDigits: 1 });

/** Measures with a unit Intl knows ("celsius", "kilometer-per-hour", "megabyte"...). */
export const unit = (n: number, u: string, opts: Intl.NumberFormatOptions = {}): string => number(n, { style: "unit", unit: u, ...opts });

export const currency = (n: number, code: string, opts: Intl.NumberFormatOptions = {}): string => number(n, { style: "currency", currency: code, ...opts });

/** "in 5 minutes", "il y a 2 jours". */
export const relativeTime = (value: number, u: Intl.RelativeTimeFormatUnit, opts: Intl.RelativeTimeFormatOptions = { numeric: "auto" }): string =>
  cached("rt", opts, (l) => new Intl.RelativeTimeFormat(l, opts)).format(value, u);

/** "a, b and c". */
export const list = (items: string[], type: Intl.ListFormatType = "conjunction"): string =>
  cached("lf", { type }, (l) => new Intl.ListFormat(l, { type })).format(items);

/** First letter upper-cased, for a date that starts a heading ("novembre" -> "Novembre"). */
export const capitalize = (s: string): string => s.charAt(0).toLocaleUpperCase(getLocale()) + s.slice(1);
