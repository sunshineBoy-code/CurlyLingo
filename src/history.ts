import type { Language, Mode, Scene } from './translate'

export interface HistoryEntry {
  id: string
  source: string
  sourceLang?: Language | 'auto'
  output: string
  scene: Scene
  target: Language
  mode: Mode
  time: number
  pinned?: boolean
  from?: 'main' | 'quick'
}

export interface StorageLike {
  getItem(key: string): string | null
  setItem(key: string, value: string): void
}

const KEY = 'history'
const DEFAULT_LIMIT = 200

// Reuse the parsed list only while storage still has the same value (other windows can write).
let recent: { raw: string; items: HistoryEntry[] } | undefined
const storeOf = (storage?: StorageLike) => storage ?? localStorage

export const loadHistory = (storage?: StorageLike): HistoryEntry[] => {
  try {
    const raw = storeOf(storage).getItem(KEY)
    if (!raw) { recent = undefined; return [] }
    if (recent?.raw === raw) return recent.items.map(item => ({ ...item }))
    const parsed = JSON.parse(raw)
    if (!Array.isArray(parsed)) return []
    const items = parsed.filter(
      (item): item is HistoryEntry =>
        !!item && typeof item.id === 'string' && typeof item.source === 'string' && typeof item.output === 'string'
    )
    recent = raw.length <= 512_000 ? { raw, items: items.map(item => ({ ...item })) } : undefined
    return items
  } catch {
    return []
  }
}

export const saveHistory = (items: HistoryEntry[], storage?: StorageLike) => {
  const raw = JSON.stringify(items)
  storeOf(storage).setItem(KEY, raw)
  recent = raw.length <= 512_000 ? { raw, items: items.map(item => ({ ...item })) } : undefined
}

export const addHistory = (
  entry: Omit<HistoryEntry, 'id' | 'time'>,
  max = DEFAULT_LIMIT,
  storage?: StorageLike
): HistoryEntry[] => {
  const items = loadHistory(storage)
  const latestUnpinned = items.find(item => !item.pinned)
  if (
    latestUnpinned &&
    latestUnpinned.source === entry.source &&
    latestUnpinned.output === entry.output &&
    latestUnpinned.target === entry.target &&
    latestUnpinned.scene === entry.scene &&
    (latestUnpinned.sourceLang ?? 'auto') === (entry.sourceLang ?? 'auto')
  ) {
    items[items.indexOf(latestUnpinned)] = { ...entry, id: latestUnpinned.id, time: Date.now() }
    saveHistory(items, storage)
    return items
  }
  const next: HistoryEntry = {
    ...entry,
    id: typeof crypto !== 'undefined' && crypto.randomUUID ? crypto.randomUUID() : `${Date.now()}-${Math.random()}`,
    time: Date.now(),
  }
  const pinned = items.filter(item => item.pinned)
  const unpinned = items.filter(item => !item.pinned)
  const trimmed = [...pinned, next, ...unpinned.slice(0, Math.max(0, max - 1))]
  saveHistory(trimmed, storage)
  return trimmed
}

// Web Locks serialize read-modify-write across the main and quick WebViews.
export const changeHistory = async (change: () => HistoryEntry[], locks = navigator.locks) => {
  try {
    return await locks.request('curlylingo-history', change)
  } catch {
    return null
  }
}

export const togglePin = (id: string, storage?: StorageLike): HistoryEntry[] => {
  const items = loadHistory(storage).map(item => (item.id === id ? { ...item, pinned: !item.pinned } : item))
  saveHistory(items, storage)
  return items
}

export const removeHistory = (id: string, storage?: StorageLike): HistoryEntry[] => {
  const items = loadHistory(storage).filter(item => item.id !== id)
  saveHistory(items, storage)
  return items
}

export const clearHistory = (keepPinned = false, storage?: StorageLike): HistoryEntry[] => {
  const items = keepPinned ? loadHistory(storage).filter(item => item.pinned) : []
  saveHistory(items, storage)
  return items
}

export const filterHistory = (items: HistoryEntry[], query: string, pinnedOnly = false): HistoryEntry[] => {
  const q = query.trim().toLowerCase()
  return items
    .filter(item => (!pinnedOnly || item.pinned) && (!q || item.source.toLowerCase().includes(q) || item.output.toLowerCase().includes(q)))
    .sort((a, b) => Number(!!b.pinned) - Number(!!a.pinned) || b.time - a.time)
}
