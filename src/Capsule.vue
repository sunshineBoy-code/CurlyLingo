<template>
  <div class="shell" @contextmenu.prevent="hide" @mouseenter="hold" @mouseleave="schedule"
    @keydown.esc="collapse" @focusin="hold" @focusout="schedule">
    <section :class="['capsule', shape]" @pointerdown="beginDrag" @pointermove="move"
      @pointerup="press = undefined" @pointercancel="press = undefined">
      <div class="top">
        <button class="mascot" aria-label="打开译小卷主窗口" @click="openMain">
          <img :src="portrait" alt="" draggable="false" />
        </button>
        <template v-if="task.state === 'working'">
          <div class="activity">
            <strong>{{ task.stage === 'analysis' ? '分析语境' : '正在翻译' }}</strong>
            <small>{{ modeText }} · {{ seconds }} 秒</small>
          </div>
          <button class="stopTask" aria-label="取消翻译" @click="emitTo('main', 'capsule-cancel', task.start)">
            <Square fill="currentColor" />
          </button>
        </template>
        <template v-else-if="shape === 'card'">
          <strong>{{ task.state === 'done' ? '翻译完成' : '翻译失败' }}</strong>
          <small v-if="task.state === 'done'">{{ (task.elapsed / 1000).toFixed(1) }} 秒</small>
          <button class="icon dismiss" aria-label="收起悬浮球" @click="collapse"><X /></button>
        </template>
        <strong v-else-if="shape === 'pill'">已取消翻译</strong>
      </div>
      <template v-if="shape === 'card' && (task.state === 'done' || task.state === 'error')">
        <p :class="{ failureText: task.state === 'error' }">{{ task.text }}</p>
        <div class="actions">
          <button v-if="task.state === 'done'" class="primary" @click="copy">
            <Check v-if="copied" /><Copy v-else />{{ copied ? '已复制' : '复制译文' }}
          </button>
          <button class="quiet" @click="openMain">{{ task.state === 'error' ? '返回主窗口' : '查看全文' }}<ExternalLink /></button>
          <span v-if="failed" role="status">复制失败</span>
        </div>
      </template>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { emitTo, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Check, Copy, ExternalLink, Square, X } from 'lucide-vue-next'
import type { Snapshot } from './capsule'
import mark from './mark.svg?no-inline'

const win = getCurrentWindow()
const task = ref<Snapshot>({ state: 'idle' })
const folded = ref(false)
const copied = ref(false)
const failed = ref(false)
const now = ref(Date.now())
const shape = computed(() => {
  if (folded.value || task.value.state === 'idle') return 'ball'
  return task.value.state === 'working' || task.value.state === 'cancelled' ? 'pill' : 'card'
})
const portrait = computed(() => mark + (task.value.state === 'working' ? '#loop'
  : task.value.state === 'done' && !folded.value ? '#done' : ''))
const modeText = computed(() => {
  const t = task.value
  if (t.state !== 'working') return ''
  if (t.mode === 'deep') return '深度翻译 ' + (t.stage === 'analysis' ? '1/2' : '2/2')
  return t.mode === 'smart' ? '智能翻译' : '普通翻译'
})
const seconds = computed(() => task.value.state === 'working'
  ? (Math.max(0, now.value - task.value.start) / 1000).toFixed(1) : '')

let timer: number
let clock: number
let listener: UnlistenFn
let press: { x: number; y: number } | undefined
let dragged = false
const hold = () => window.clearTimeout(timer)
const collapse = () => {
  if (task.value.state !== 'working') folded.value = true
}
const schedule = () => {
  hold()
  if (shape.value === 'card' || task.value.state === 'cancelled') {
    timer = window.setTimeout(collapse, task.value.state === 'cancelled' ? 1600 : 6500)
  }
}
const hide = () => emitTo('main', 'capsule-hide')
const beginDrag = (event: PointerEvent) => {
  dragged = false
  if (event.button !== 0 || (event.target as HTMLElement).closest('button:not(.mascot)')) return
  press = { x: event.screenX, y: event.screenY }
  ;(event.target as HTMLElement).setPointerCapture(event.pointerId)
}
const move = (event: PointerEvent) => {
  if (!press || !(event.buttons & 1) || Math.hypot(event.screenX - press.x, event.screenY - press.y) < 4) return
  press = undefined
  dragged = true
  win.startDragging()
}
const openMain = async (event: MouseEvent) => {
  if (event.detail && dragged) return
  await invoke('show_main')
  collapse()
}
const copy = async () => {
  if (task.value.state !== 'done') return
  try {
    await navigator.clipboard.writeText(task.value.text)
    copied.value = true
    failed.value = false
    hold()
    timer = window.setTimeout(collapse, 1100)
  } catch { failed.value = true }
}
watch(shape, next => invoke('layout_capsule', { shape: next }))
onMounted(async () => {
  listener = await win.listen<Snapshot>('task-state', ({ payload }) => {
    task.value = payload
    folded.value = copied.value = failed.value = false
    window.clearInterval(clock)
    if (payload.state === 'working') {
      now.value = Date.now()
      clock = window.setInterval(() => { now.value = Date.now() }, 100)
    }
    schedule()
  })
  await invoke('layout_capsule', { shape: shape.value })
  await emitTo('main', 'capsule-ready')
})
onUnmounted(() => {
  hold()
  window.clearInterval(clock)
  listener?.()
})
</script>

<style scoped>
.shell { padding: 4px; height: 100%; }
.capsule {
  height: 100%;
  color: #22202a;
  background: #fffaf3;
  border: 1px solid #eee3d8;
  border-radius: 50px;
  box-shadow: 0 2px 4px #38231422;
  overflow: hidden;
  cursor: grab;
  touch-action: none;
}
.capsule:active { cursor: grabbing; }
.top, .actions { display: flex; gap: 10px; align-items: center; }
.top { height: 100%; }
strong { font-size: 17px; font-weight: 650; white-space: nowrap; }
small { font-size: 13px; color: #635d63; white-space: nowrap; font-variant-numeric: tabular-nums; }
.mascot { position: relative; width: 54px; height: 54px; border-radius: 50%; padding: 4px; }
.mascot:focus-visible { outline-offset: -3px; }
.mascot img { width: 100%; pointer-events: none; }
.pill { padding: 0 15px 0 9px; }
.activity { display: grid; gap: 3px; flex: 1; }
.pill:has(.activity) .mascot::after {
  content: ''; position: absolute; inset: -1px; border-radius: 50%;
  border: 3px solid transparent; border-right-color: #5264f1; border-left-color: #aab4ff;
  animation: rotate 1.4s linear infinite;
}
.stopTask { border: 1px solid #aea39b; border-radius: 50%; width: 34px; height: 34px; padding: 0; }
.stopTask svg { width: 13px; }
.stopTask:hover { background: #ffeadf; color: #b74724; }
.card { border-radius: 25px; padding: 10px 17px 14px; }
.card .top { height: 44px; }
.card .mascot { width: 46px; height: 46px; padding: 0; }
.dismiss { margin-left: auto; align-self: flex-start; margin-right: -6px; }
p { margin: 6px 0 10px; font-size: 16px; line-height: 23px; height: 46px; display: -webkit-box;
  -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow-wrap: anywhere; overflow: hidden; }
.actions button { height: 34px; font-size: 14px; gap: 6px; }
.actions span, .failureText { color: #ae3a28; font-size: 14px; }
@media (prefers-reduced-motion: no-preference) {
  .pill { animation: stretch .22s ease-out; }
  .card { animation: expand .24s ease-out; }
  .ball { animation: settle .18s ease-out; }
  @keyframes stretch { from { clip-path: inset(4% 0 4% 76% round 40px); } to { clip-path: inset(0 round 40px); } }
  @keyframes expand { from { clip-path: inset(22% 0 22% 16% round 40px); } to { clip-path: inset(0 round 25px); } }
  @keyframes settle { from { transform: scale(.89); } }
}
@media (prefers-reduced-motion: reduce) { .pill:has(.activity) .mascot::after { animation: none; } }
</style>
