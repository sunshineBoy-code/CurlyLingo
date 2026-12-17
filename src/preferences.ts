import { invoke } from '@tauri-apps/api/core'
import type { Mode, Language } from './translate'

import { builtin } from './prompts'

export const defaults = () => ({
  shortcuts: true, keys: ['Alt+Space', 'Alt+Q', 'Alt+W', 'Alt+B', 'Alt+E'],
  smart: true, stream: true, history: false, templates: builtin(), active: {} as Record<string,string>,
  size: 56, opacity: 100, delay: 6.5, motion: true,
  mode: 'smart' as Mode, target: 'auto' as Language | 'auto', pin: false, replace: true,
})
export type Preferences = ReturnType<typeof defaults>
export const loadPreferences = (): Preferences => {
  const value = localStorage.getItem('preferences')
  const prefs: Preferences = value ? { ...defaults(), ...JSON.parse(value) } : defaults()
  if (prefs.keys.length === 4) {
    const extra = ['Alt+E','Ctrl+Alt+E','Alt+R','Ctrl+Alt+R','Alt+T'].find(key => !prefs.keys.includes(key))!
    prefs.keys.push(extra)
  }
  return prefs
}
export const bindKeys = (prefs: Preferences, startup = false) =>
  invoke<string[]>('set_shortcuts', { keys: prefs.shortcuts ? prefs.keys : [], startup })
export const shortcutText = (event: KeyboardEvent) => {
  const key = event.code.replace(/^(Key|Digit)/, '')
  if (!/^(?:[A-Z0-9]|Space|F(?:[1-9]|1[0-2]))$/.test(key) || !(event.ctrlKey || event.altKey) || event.metaKey) return ''
  return [event.ctrlKey && 'Ctrl', event.altKey && 'Alt', event.shiftKey && 'Shift', key].filter(Boolean).join('+')
}
