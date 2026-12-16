import { onMounted, onUnmounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { emitTo, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import type { Mode } from './translate'

export type Stage = 'analysis' | 'translation'
export type Snapshot =
  | { state: 'idle' }
  | { state: 'working'; mode: Mode; stage: Stage; start: number; tool?: never }
  | { state: 'working'; tool: string; start: number; stage?: never; mode?: never }
  | { state: 'done'; text: string; elapsed: number; tool?: string }
  | { state: 'error' | 'cancelled'; text: string; tool?: string }

export const useCapsule = (cancel: () => void, report: (message: string) => void) => {
  const snapshot = ref<Snapshot>({ state: 'idle' })
  const enabled = ref(false)
  const changing = ref(true)
  const listeners: UnlistenFn[] = []
  const publish = () => emitTo('capsule', 'task-state', snapshot.value)
  const toggle = async () => {
    changing.value = true
    const next = !enabled.value
    try {
      await invoke('set_capsule', { enabled: next })
      enabled.value = next
      localStorage.setItem('capsule', String(next))
    } catch {
      report('无法切换悬浮球，请重试')
    } finally { changing.value = false }
  }
  watch(snapshot, () => {
    if (enabled.value) publish().catch(() => report('悬浮球状态同步失败'))
  })
  onMounted(async () => {
    const win = getCurrentWindow()
    listeners.push(await win.listen('capsule-ready', publish))
    listeners.push(await win.listen<number>('capsule-cancel', ({ payload }) => {
      if (snapshot.value.state === 'working' && snapshot.value.start === payload) cancel()
    }))
    listeners.push(await win.listen('capsule-hide', () => {
      if (enabled.value && !changing.value) toggle()
    }))
    listeners.push(await win.listen('capsule-closed', () => {
      enabled.value = false
    }))
    if (localStorage.getItem('capsule') !== 'false') await toggle()
    else changing.value = false
  })
  onUnmounted(() => listeners.forEach(stop => stop()))
  return { snapshot, enabled, changing, toggle }
}
