import { invoke } from '@tauri-apps/api/core'
import type { Mode, Language } from './translate'

import { builtin } from './prompts'

export const defaults = () => ({
  shortcuts: true, shortcutVersion: 2, keys: ['Alt+Space', 'Alt+W', 'Alt+B', 'Alt+E'],
  cache: true, parallel: false, routes: {} as Record<string,string>, thinking: {} as Record<string,string>,
  smart: true, stream: true, history: false, templates: builtin(), active: {} as Record<string,string>,
  size: 56, opacity: 100, delay: 6.5, motion: true,
  mode: 'smart' as Mode, target: 'auto' as Language | 'auto', pin: false,
})
export type Preferences = ReturnType<typeof defaults>
export const loadPreferences = (): Preferences => {
  const value = localStorage.getItem('preferences')
  if (!value) return defaults()
  const saved = JSON.parse(value)
  if (saved.keys && !saved.shortcutVersion) {
    // Older layouts had selection translation at index 1 and an optional AI menu.
    saved.keys.splice(1, 1)
    if (saved.keys.length === 3) {
      saved.keys.push(['Alt+E','Ctrl+Alt+E','Alt+R','Ctrl+Alt+R'].find(key => !saved.keys.includes(key)))
    }
    delete saved.replace
  }
  return { ...defaults(), ...saved }
}
export const pruneProfiles = (prefs: Preferences, profiles: { id: string }[]) => {
  const ids = new Set(profiles.map(p => p.id))
  let changed = false
  for (const [scope, id] of Object.entries(prefs.routes)) {
    if (id && !ids.has(id)) { delete prefs.routes[scope]; changed = true }
  }
  for (const id of Object.keys(prefs.thinking)) {
    if (!ids.has(id)) { delete prefs.thinking[id]; changed = true }
  }
  return changed
}
export const bindKeys = (prefs: Preferences, startup = false) =>
  invoke<string[]>('set_shortcuts', { keys: prefs.shortcuts ? prefs.keys : [], startup })
export const shortcutText = (event: KeyboardEvent) => {
  const key = event.code.replace(/^(Key|Digit)/, '')
  if (!/^(?:[A-Z0-9]|Space|F(?:[1-9]|1[0-2]))$/.test(key) || !(event.ctrlKey || event.altKey) || event.metaKey) return ''
  return [event.ctrlKey && 'Ctrl', event.altKey && 'Alt', event.shiftKey && 'Shift', key].filter(Boolean).join('+')
}
