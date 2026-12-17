import type { Language, Mode, Scene } from './translate'

export interface HistoryEntry {
  id: string
  source: string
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

const storeOf = (storage?: StorageLike) => storage ?? localStorage

export const loadHistory = (storage?: StorageLike): HistoryEntry[] => {
  try {
    const raw = storeOf(storage).getItem(KEY)
    if (!raw) return []
    const parsed = JSON.parse(raw)
    if (!Array.isArray(parsed)) return []
    return parsed.filter(
      (item): item is HistoryEntry =>
        !!item && typeof item.id === 'string' && typeof item.source === 'string' && typeof item.output === 'string'
    )
  } catch {
    return []
  }
}

export const saveHistory = (items: HistoryEntry[], storage?: StorageLike) => {
  storeOf(storage).setItem(KEY, JSON.stringify(items))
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
    latestUnpinned.scene === entry.scene
  ) {
    latestUnpinned.time = Date.now()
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
