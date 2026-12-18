<template>
  <div :class="['shell',{still:!prefs.motion}]" :style="{opacity:prefs.opacity/100}" @contextmenu.prevent="toggleMenu" @mouseenter="enter" @mouseleave="leave"
    @keydown.esc="collapse" @focusin="hold" @focusout="schedule">
    <button v-if="shape === 'edge'" class="edge" aria-label="展开悬浮球" @click="unfold"><img :src="portrait" alt="" /></button>
    <div v-if="shape === 'menu'" class="menu">
      <button @click="clipboard"><Clipboard />翻译剪贴板</button>
      <button @click="openMain"><AppWindow />打开主窗口</button>
      <button @click="dock"><PanelRightClose />贴边隐藏</button>
      <button @click="hide"><EyeOff />隐藏悬浮球</button>
    </div>
    <section v-if="shape !== 'edge'" :class="['capsule', shape]" @pointerdown="beginDrag" @pointermove="move"
      @pointerup="press = undefined" @pointercancel="press = undefined">
      <div class="top">
        <button class="mascot" aria-label="打开译小卷主窗口" @click="openMain">
          <img :src="portrait" alt="" draggable="false" />
        </button>
        <template v-if="task.state === 'working' && !menu">
          <div class="activity">
            <strong>{{ task.tool || (task.stage === 'analysis' ? '分析语境' : '正在翻译') }}</strong>
            <small>{{ modeText }} · {{ seconds }} 秒</small>
          </div>
          <button class="stopTask" aria-label="取消任务" @click="emitTo('main', 'capsule-cancel', task.start)">
            <Square fill="currentColor" />
          </button>
        </template>
        <template v-else-if="shape === 'card'">
          <strong v-if="task.state === 'done' || task.state === 'error'">{{ task.tool || '翻译' }}{{ task.state === 'done' ? '完成' : '失败' }}</strong>
          <small v-if="task.state === 'done'">{{ (task.elapsed / 1000).toFixed(1) }} 秒</small>
          <button class="icon dismiss" aria-label="收起悬浮球" @click="collapse"><X /></button>
        </template>
        <strong v-else-if="task.state === 'cancelled'">{{ task.text }}</strong>
      </div>
      <template v-if="shape === 'card' && (task.state === 'done' || task.state === 'error')">
        <p :class="{ failureText: task.state === 'error' }">{{ task.text }}</p>
        <div class="actions">
          <button v-if="task.state === 'done'" class="primary" @click="copy">
            <Check v-if="copied" /><Copy v-else />{{ copied ? '已复制' : task.tool ? '复制结果' : '复制译文' }}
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
import { loadPreferences } from './preferences'
import { Clipboard, AppWindow, PanelRightClose, EyeOff, Check, Copy, ExternalLink, Square, X } from 'lucide-vue-next'
import type { Snapshot } from './capsule'
import mark from './mark.svg?no-inline'

const win = getCurrentWindow()
const prefs = ref(loadPreferences())
const menu = ref(false)
const docked = ref(false)
const hovering = ref(false)
const diameter = computed(() => prefs.value.size+'px')
const task = ref<Snapshot>({ state: 'idle' })
const folded = ref(false)
const copied = ref(false)
const failed = ref(false)
const now = ref(Date.now())
const shape = computed(() => {
  if (menu.value) return 'menu'
  if (folded.value || task.value.state === 'idle') return docked.value && !hovering.value ? 'edge' : 'ball'
  return task.value.state === 'working' || task.value.state === 'cancelled' ? 'pill' : 'card'
})
const hidden = ref(document.hidden)
const portrait = computed(() => mark + (hidden.value || !prefs.value.motion ? '#still' : task.value.state === 'working' ? '#loop'
  : task.value.state === 'done' && !folded.value ? '#done' : ''))
const modeText = computed(() => {
  const t = task.value
  if (t.state !== 'working') return ''
  if (t.tool) return '正在生成'
  if (t.mode === 'deep') return '深度翻译 ' + (t.stage === 'analysis' ? '1/2' : '2/2')
  if (t.mode === 'fast') return '极速翻译'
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
  if (menu.value) { menu.value = false; schedule(); return }
  if (task.value.state !== 'working') folded.value = true
}
const schedule = () => {
  hold()
  if (menu.value || hovering.value) return
  if ((shape.value === 'card' && prefs.value.delay) || task.value.state === 'cancelled') {
    timer = window.setTimeout(collapse, task.value.state === 'cancelled' ? 1600 : prefs.value.delay * 1000)
  }
}
const enter = () => { hovering.value = true; hold() }
const leave = () => {
  hovering.value = false
  if (menu.value) { hold(); timer = window.setTimeout(collapse, 600) }
  else schedule()
}
const toggleMenu = () => { menu.value = !menu.value; schedule() }
const dock = () => { menu.value = false; hovering.value = false; docked.value = true; collapse() }
const unfold = () => { docked.value = false }
const clipboard = () => { menu.value = false; schedule(); emitTo('main','translate-clipboard') }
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
  unfold()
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
const layout = () => invoke('layout_capsule', { shape: shape.value, size: prefs.value.size })
watch([shape,diameter],layout)
const changed = (e:StorageEvent) => {
  if (e.key === 'preferences') { prefs.value = loadPreferences(); schedule() }
}
const syncClock = () => {
  hidden.value = document.hidden
  window.clearInterval(clock)
  if (!hidden.value && task.value.state === 'working') {
    now.value = Date.now()
    clock = window.setInterval(() => { now.value = Date.now() }, 250)
  }
}
onMounted(async () => {
  document.addEventListener('visibilitychange', syncClock)
  window.addEventListener('storage', changed)
  listener = await win.listen<Snapshot>('task-state', ({ payload }) => {
    menu.value = false
    task.value = payload
    folded.value = copied.value = failed.value = false
    syncClock()
    schedule()
  })
  await layout()
  await emitTo('main', 'capsule-ready')
})
onUnmounted(() => {
  document.removeEventListener('visibilitychange', syncClock)
  hold()
  window.clearInterval(clock)
  window.removeEventListener('storage',changed)
  listener?.()
})
</script>

<style scoped>
.shell { padding:4px; height:100%; display:flex; align-items:center; gap:8px; }
.shell .capsule { flex:1; }
.shell .ball,.shell .capsule.menu { height:v-bind(diameter); }
.shell :is(.ball,.menu) .mascot { width:100%; height:100%; }
.still *, .still *::after { animation:none!important; transition:none!important; }
div.menu { width:168px; background:#fffaf3; padding:6px; border:1px solid #eee3d8; border-radius:16px; box-shadow:var(--shadow); }
div.menu button { display:flex; width:100%; height:34px; gap:10px; justify-content:flex-start; }
div.menu button:hover { color:var(--caramel); background:var(--tint); }
.edge { width:100%; padding:0; height:90%; border-radius:10px; background:#f7c998; overflow:hidden; }
.edge img { width:26px; }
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
