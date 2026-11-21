/**
 * Bounded module-level caches. A `Map` keeps insertion order, so the first
 * key is the least recently used one as long as hits are moved to the end.
 */

/** The cached value, marked as just used. */
export function recall<K, V>(map: Map<K, V>, key: K): V | undefined {
  const v = map.get(key);
  if (v !== undefined) {
    map.delete(key);
    map.set(key, v);
  }
  return v;
}

/** Stores a value, dropping the least recently used ones past `max`. */
export function remember<K, V>(map: Map<K, V>, key: K, value: V, max: number): void {
  map.delete(key);
  map.set(key, value);
  while (map.size > max) {
    const oldest = map.keys().next();
    if (oldest.done) break;
    map.delete(oldest.value);
  }
}
