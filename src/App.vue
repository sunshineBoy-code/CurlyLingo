<template>
  <div class="window" :class="{ night }">
    <header class="titlebar" data-tauri-drag-region>
      <div class="brand" data-tauri-drag-region>
        <img :src="busy ? mark + '#loop' : mark" alt="译小卷" /><span>{{ appName }}</span>
      </div>
      <div v-if="!center" class="switcher" role="group" aria-label="工作区">
        <button :disabled="busy" :aria-pressed="!dev" @click="dev = false">翻译</button>
        <button :disabled="busy" :aria-pressed="dev" @click="openTools">开发工具</button>
      </div>
      <button class="icon theme" :aria-label="night ? '切换到浅色模式' : '切换到深色模式'" @click="toggleTheme">
        <Moon v-if="night" /><Sun v-else />
      </button>
      <button class="quiet capsuleToggle" :disabled="changing" :aria-pressed="enabled" @click="toggle">
        <Orbit />悬浮球
      </button>
      <UpdatePanel ref="updates" :idle="!center && !busy && !panel && !showHistory && !choosingClose && !input && !output && !tools?.dirty" :busy="busy" />
      <button v-if="!center" class="quiet settings" :disabled="busy" @click="center = true">
        <Settings2 /> 设置中心
      </button>
      <span class="divider"></span>
      <button class="windowButton" aria-label="最小化" @click="win.minimize()"><Minus /></button>
      <button class="windowButton" aria-label="最大化或还原" @click="win.toggleMaximize()">
        <Copy v-if="maximized" /><Square v-else />
      </button>
      <CloseDialog ref="closeDialog" :saved="cfg.closeAction" :busy="busy" @active="choosingClose = $event" @update="cfg = $event" />
    </header>

    <SettingsCenter :sample="request" v-if="center" ref="settingsCenter" :config="cfg" :night="night" :enabled="enabled" :warning="warning" :dev="dev"
      @theme="toggleTheme" @toggle="toggle" @panel="panel = $event" @updates="updates?.open()"
      @close-settings="closeDialog?.settings()" @leave="center = false" @saved="saved" />
    <main v-show="!center">
      <div v-show="dev" class="toolArea">
        <component :is="developerView" v-if="developerView" :mode="mode" :rules="rules" :stream="prefs.stream" ref="tools" :busy="busy" @submit="submit" @configure="panel = 'api'"
          @message="status = $event" @reset="resetTask" />
      </div>
      <div v-show="!dev" class="controls">
        <div class="modes" aria-label="翻译模式" role="group">
          <button v-for="item in modes" :key="item.id" :aria-pressed="mode === item.id"
            :disabled="busy" @click="mode = item.id">
            <component :is="item.icon" />{{ item.name }}
          </button>
        </div>
        <div class="group">
          <label class="choice scene" :class="{ disabled: busy }">
            <ScanLine />{{ scenes[scene] }}<ChevronDown class="caret" />
            <select v-model="scene" aria-label="翻译场景" :disabled="busy">
              <option v-for="(label, id) in translationScenes" :key="id" :value="id">{{ label }}</option>
            </select>
          </label>
          <button class="outline project" :disabled="busy" @click="panel = 'project'">
            <BookOpen /> 项目术语 <b v-if="cfg.terms.length">{{ cfg.terms.length }}</b>
          </button>
          <button class="outline project" :disabled="busy" @click="showHistory = true">
            <History /> 历史 <b v-if="historyCount">{{ historyCount }}</b>
          </button>
        </div>
      </div>

      <div v-show="!dev" class="workspace">
        <section class="editor">
          <div class="editTop">
            <label class="choice language" :class="{ disabled: busy }">
              {{ sourceLang === 'auto' ? '自动检测' : languages[sourceLang] }}
              <ChevronDown class="caret" />
              <select v-model="sourceLang" aria-label="源语言" :disabled="busy">
                <option value="auto">自动检测</option>
                <option v-for="(label, code) in languages" :key="code" :value="code">{{ label }}</option>
              </select>
            </label>
            <span v-if="hasInput && sourceLang === 'auto' && info?.source && !info.protected" class="tag">
              {{ languages[info.source] }}
            </span>
            <button v-if="input" class="quiet" :disabled="busy" aria-label="清空原文" @click="clear"><Trash2 />清空</button>
            <button v-else class="quiet" :disabled="busy" @click="paste"><ClipboardPaste />粘贴</button>
          </div>
          <DocumentPreview v-if="formatted" :text="input" aria-label="原文预览，按回车编辑" tabindex="0"
            @click="editPreview" @keydown.enter.exact.prevent="editSource()" @keydown.ctrl.enter.prevent="submit" />
          <textarea v-show="!formatted" ref="editor" v-model="input" aria-label="原文" :readonly="busy"
            placeholder="输入或粘贴要翻译的内容…"
            spellcheck="false" @keydown.ctrl.enter.prevent="submit"></textarea>
          <div class="editBottom">
            <span v-if="hasInput && info"><ScanLine v-if="!canPreview" />{{ scenes[info.scene] }}</span>
            <span v-else>原文</span>
            <button v-if="canPreview" class="quiet viewToggle" :aria-label="formatted ? '查看 Markdown 源码' : '预览 Markdown 排版'"
              @click="togglePreview">
              <CodeXml v-if="formatted" /><Eye v-else />{{ formatted ? '源码' : '预览' }}
            </button>
            <span>{{ input.length.toLocaleString() }} 字符</span>
          </div>
        </section>

        <button class="swap" :disabled="busy" aria-label="交换语言和译文" @click="swap"><ArrowLeftRight /></button>

        <section class="editor result">
          <div class="editTop">
            <label class="choice language" :class="{ disabled: busy }">
              {{ !info && sourceLang === 'auto' && targetLang === 'auto' ? '自动判断' : languages[target] }}<ChevronDown class="caret" />
              <select :value="targetLang" aria-label="目标语言" :disabled="busy"
                @change="chooseTarget(($event.target as HTMLSelectElement).value as Language | 'auto')">
                <option value="auto">自动判断</option>
                <option v-for="(label, code) in languages" :key="code" :value="code">{{ label }}</option>
              </select>
            </label>
            <button v-if="output && (prefs.cache || timing?.warning) && !info?.protected" class="quiet" :disabled="busy" @click="submit(true)">重新翻译</button>
            <button class="quiet" :disabled="!output" @click="copy">
              <Check v-if="copied" /><Copy v-else />{{ copied ? '已复制' : '复制' }}
            </button>
          </div>
          <DocumentPreview v-if="formatted" :text="output" aria-label="译文预览" tabindex="0" />
          <textarea v-else-if="partial" readonly :value="partial" aria-label="正在翻译"></textarea>
          <textarea v-else-if="output" :value="output" readonly aria-label="译文" spellcheck="false"></textarea>
          <div v-else class="empty" role="status">
            <template v-if="busy">
              <LoaderCircle class="spin" />
              <span>{{ snapshot.state === 'working' && snapshot.stage === 'analysis' ? '正在分析语境…' : '正在翻译…' }}</span>
            </template>
            <template v-else-if="error">
              <CircleAlert class="warning" />
              <p>{{ error }}</p>
              <button class="link" @click="panel = 'api'">检查接口设置</button>
            </template>
            <template v-else>
              <img :src="mark" alt="" />
              <span>译文将在这里显示</span>
            </template>
          </div>
          <div class="editBottom">
            <span v-if="timing?.warning" class="warning" role="alert">{{ timing.warning }}</span>
            <span v-else class="safe"><ShieldCheck />代码格式保护</span>
            <span>{{ output.length.toLocaleString() }} 字符</span>
          </div>
        </section>
      </div>

      <footer>
        <label v-if="active" class="choice profile" :class="{ disabled: busy }">
          <span class="plug"><Cpu /></span>
          <div><strong>{{ active.name }}</strong><small v-if="active.name !== active.model">{{ active.model }}</small></div>
          <ChevronDown class="caret" />
          <select :value="active.id" :disabled="busy" aria-label="当前接口" @change="chooseProfile">
            <option v-for="p in cfg.profiles" :key="p.id" :value="p.id">{{ p.name }} · {{ p.model }}</option>
            <option value="">管理接口…</option>
          </select>
        </label>
        <button v-else class="profile" @click="panel = 'api'">
          <span class="plug"><Cable /></span>
          <div><strong>配置 AI 接口</strong><small>支持 OpenAI 兼容接口</small></div>
          <ChevronRight class="caret"/>
        </button>
        <button v-if="timing && !dev && output" class="meta timing" @click="stats?.showModal()">{{ status }} · 耗时详情</button>
        <span v-else class="meta" role="status">{{ status || (!dev && mode === 'deep' && !(hasInput && info?.protected) ? '深度翻译会请求两次 API' : '') }}</span>
        <button class="quiet prompt" @click="showPrompt"><FileCode2 />查看提示词</button>
        <button v-if="busy" class="primary stop" @click="cancel"><Square />{{ dev ? '取消生成' : '取消翻译' }}</button>
        <button v-else-if="dev" class="primary" @click="submit">
          <component :is="tools?.icon" />{{ tools?.tool.action }}<kbd>Ctrl ↵</kbd>
        </button>
        <button v-else class="primary translate" @click="submit">
          <Languages />翻译<kbd>Ctrl ↵</kbd>
        </button>
      </footer>
    </main>

    <dialog ref="swapDialog" class="stats" aria-label="确认原文语言">
      <article>
        <header class="dialogTitle"><strong>请选择原文语言再交换</strong>
          <button class="quiet" @click="swapDialog?.close()">取消</button>
        </header>
        <div class="profiles">
          <button v-for="(label, code) in languages" :key="code" :disabled="code === target"
            @click="swapDialog?.close(); exchange(code)">{{ label }}</button>
        </div>
      </article>
    </dialog>
    <dialog ref="stats" class="stats" aria-label="翻译耗时" @click.self="stats?.close()">
      <article v-if="timing">
        <header class="dialogTitle"><strong>翻译耗时</strong><button class="quiet" @click="stats?.close()">关闭</button></header>
        <p>{{ timing.cached ? '内存缓存 · 未请求接口' : timing.parallel ? '两段并发 · 按实际等待时间统计' : timing.model }}</p>
        <dl>
          <dt>本地准备</dt><dd>{{ timing.prepare }} ms</dd>
          <template v-if="timing.analysis"><dt>语境分析</dt><dd>{{ timing.analysis }} ms</dd></template>
          <template v-if="!timing.cached">
            <template v-if="timing.first != null"><dt>等待首段内容</dt><dd>{{ timing.first }} ms</dd>
              <dt>后续输出</dt><dd>{{ timing.request - timing.first }} ms</dd></template>
            <template v-else><dt>等待完整返回</dt><dd>{{ timing.request }} ms</dd></template>
            <dt>校验与还原</dt><dd>{{ timing.restore }} ms</dd>
          </template>
          <dt>提交到取得结果</dt><dd>{{ timing.total }} ms</dd>
        </dl>
      </article>
    </dialog>
    <dialog ref="full" class="fullText" :aria-label="detail?.title || '翻译全文'" @click.self="full?.close()" @close="detail = undefined">
      <article>
        <header class="dialogTitle"><strong>{{ detail?.title || '翻译全文' }}</strong><button class="quiet" @click="full?.close()">关闭</button></header>
        <div class="body"><small>原文</small><pre>{{ detail?.source }}</pre><small>{{ detail?.title ? '生成结果' : '译文' }}</small><pre>{{ detail?.output }}</pre></div>
      </article>
    </dialog>
    <SettingsDialog v-if="panel" :tab="panel" :config="cfg" :info="dev ? namingInfo : info" :mode="mode" :tool-prompt="dev ? tools?.prompt : undefined"
      :readonly="busy" @update="cfg = $event" @close="panel = null" />
    <HistoryDialog v-if="showHistory" :enabled="prefs.history" @close="showHistory = false"
      @use="useHistoryItem" @enable="enableHistory" @changed="historyCount = $event" />
  </div>
</template>

<script setup lang="ts">
import { defineAsyncComponent, shallowRef, computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { rulesFor } from './prompts'
import { useGeneration } from './generation'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import {
  ArrowLeftRight, BookOpen, Cable, Check, ChevronDown, ChevronRight, CircleAlert, ClipboardPaste,
  CodeXml, Copy, Cpu, Eye, FileCode2, History, Languages, Layers3, LoaderCircle, Minus, Moon, ScanLine, Settings2,
  Orbit, ShieldCheck, Sparkles, Square, Sun, Trash2, Zap,
} from 'lucide-vue-next'
import { useCapsule, type Stage } from './capsule'
const SettingsCenter = defineAsyncComponent(() => import('./SettingsCenter.vue'))
import { bindKeys, loadPreferences, pruneProfiles, type Preferences } from './preferences'
import type { UnlistenFn } from '@tauri-apps/api/event'
import CloseDialog from './CloseDialog.vue'
import DocumentPreview from './DocumentPreview.vue'
import type DeveloperTools from './DeveloperTools.vue'
const HistoryDialog = defineAsyncComponent(() => import('./HistoryDialog.vue'))
const SettingsDialog = defineAsyncComponent(() => import('./SettingsDialog.vue'))
import UpdatePanel from './UpdatePanel.vue'
import { addHistory, changeHistory, loadHistory, type HistoryEntry } from './history'
import mark from './mark.svg?no-inline'
import { fetchSettings, languages, scenes, translationScenes, selectProfile } from './translate'
import type { Metrics, Info, Language, Mode, Settings, Tab } from './translate'

const appName = document.title
const night = ref(localStorage.getItem('theme') === 'night')
const toggleTheme = () => {
  night.value = !night.value
  localStorage.setItem('theme', night.value ? 'night' : 'cream')
}
const win = getCurrentWindow()
const maximized = ref(false)
const modes = [
  { id: 'fast', icon: Zap, name: '极速翻译' },
  { id: 'plain', icon: Languages, name: '普通翻译' },
  { id: 'smart', icon: Sparkles, name: '智能翻译' },
  { id: 'deep', icon: Layers3, name: '深度翻译' },
] as const
const cfg = ref<Settings>({ active: '', profiles: [], terms: [], context: '' })
const scope = computed(() => dev.value ? tools.value?.current || 'comment' : mode.value)
const override = computed(() => prefs.value.routes[scope.value])
const active = computed(() => cfg.value.profiles.find(p => p.id === (override.value || cfg.value.active)))
const stats = ref<HTMLDialogElement>()
const timing = ref<Metrics & {total: number; model: string}>()
const panel = ref<Tab | null>(null)
const choosingClose = ref(false)
const editor = ref<HTMLTextAreaElement>()
const prefs = ref(loadPreferences())
const mode = ref<Mode>(prefs.value.mode)
watch(() => cfg.value.profiles, profiles => {
  if (!pruneProfiles(prefs.value, profiles)) return
  try {
    localStorage.setItem('preferences', JSON.stringify(prefs.value))
    status.value = '已移除失效绑定，相关功能跟随当前接口'
  } catch { status.value = '接口绑定清理未保存，请检查本地存储空间' }
})
const center = ref(false)
const dev = ref(false)
const developerView = shallowRef<typeof DeveloperTools>()
const openTools = async () => {
  developerView.value ??= (await import('./DeveloperTools.vue')).default
  if (!busy.value) dev.value = true
  await nextTick()
}
const tools = ref<InstanceType<typeof DeveloperTools>>()
const settingsCenter = ref<InstanceType<typeof SettingsCenter>>()
const warning = ref('')
const updates = ref<InstanceType<typeof UpdatePanel>>()
const closeDialog = ref<InstanceType<typeof CloseDialog>>()
const full = ref<HTMLDialogElement>()
type Detail = { source: string; output: string; title?: string }
const detail = ref<Detail>()
const rules = computed(() => rulesFor(prefs.value))
const { partial, translate } = useGeneration()
const saved = (next: Preferences, previous: Preferences, rebound: boolean) => {
  if (next.mode !== previous.mode) mode.value = next.mode
  prefs.value = next
  preview = undefined
  if (hasInput.value && next.mode === previous.mode && mode.value !== 'fast' && input.value.length <= 32000) analyze()
  status.value = '设置已保存'
  if (rebound) warning.value = ''
}
const scene = ref<keyof typeof translationScenes>('auto')
const sourceLang = ref<Language | 'auto'>('auto')
const targetLang = ref<Language | 'auto'>('auto')
const showHistory = ref(false)
const historyCount = ref(0)
onMounted(() => { requestIdleCallback(() => { historyCount.value = loadHistory().length }) })
const defaultTarget = (language: Language): Language => language === 'zh' || language === 'zh-tw' ? 'en' : 'zh'
const input = ref('')
const hasInput = computed(() => /\S/.test(input.value))
const output = ref('')
const info = ref<Info>()
const target = computed<Language>(() =>
  targetLang.value !== 'auto'
    ? targetLang.value
    : sourceLang.value === 'auto'
      ? info.value?.target ?? 'zh'
      : defaultTarget(sourceLang.value)
)
const busy = ref(false)
const error = ref('')
const status = ref('')
const copied = ref(false)
const raw = ref(false)
// Keep very large files in the native textareas, without building a DOM node for each token.
const canPreview = computed(() => !!output.value && !timing.value?.warning && info.value?.scene === 'docs'
  && input.value.length + output.value.length <= 100_000)
const formatted = computed(() => canPreview.value && !raw.value)

const editSource = async (offset?: number) => {
  raw.value = true
  await nextTick()
  if (offset !== undefined) editor.value?.setSelectionRange(offset, offset)
  editor.value?.focus()
}
const togglePreview = () => {
  if (formatted.value) return editSource()
  raw.value = false
}
const editPreview = () => {
  const selection = window.getSelection()
  if (!selection?.isCollapsed) return
  const start = selection.anchorNode?.parentElement?.dataset.start
  editSource(start === undefined ? undefined : Number(start) + selection.anchorOffset)
}

const request = computed(() => ({
  text: input.value, mode: mode.value, scene: scene.value,
  source: sourceLang.value, target: targetLang.value,
}))

const listeners: UnlistenFn[] = []
let opening = false
const showConflicts = (conflicts: string[]) => {
  warning.value = conflicts.length ? '快捷键已被占用，请在设置中心修改 ' + conflicts.join('、') : ''
  if (warning.value) status.value = warning.value
}
const shortcut = async (index: number) => {
  if (settingsCenter.value?.recordShortcut(index)) return
  if (index === 0) return invoke('show_main')
  if (index === 2) { if (!changing.value) await toggle(); return }
  if (opening) return
  opening = true
  try { await invoke('open_quick', { menu: index === 3 }) }
  catch (e) { status.value = String(e); await invoke('show_main') }
  finally { opening = false }
}
onMounted(async () => {
  listeners.push(await win.listen<number>('shortcut', ({ payload }) => shortcut(payload)))
  listeners.push(await win.listen('translate-clipboard', () => shortcut(1)))
  listeners.push(await win.listen<Detail>('quick-full', ({payload}) => {
    detail.value = payload
    full.value?.showModal()
  }))
  listeners.push(await win.listen('quick-api', () => { if (!busy.value) panel.value = 'api' }))
  try { showConflicts(await bindKeys(loadPreferences(),true)) }
  catch (e) { warning.value = status.value = String(e) }
})
let cleanup: (() => void) | undefined
let resizeFrame = 0
const syncHistory = (e: StorageEvent) => { if (e.key === 'history') historyCount.value = loadHistory().length }
onMounted(async () => {
  window.addEventListener('storage', syncHistory)
  try {
    cfg.value = await fetchSettings()
    cleanup = await win.onResized(() => {
      if (resizeFrame) return
      resizeFrame = requestAnimationFrame(async () => {
        resizeFrame = 0
        maximized.value = await win.isMaximized()
      })
    })
  } catch (e) { error.value = String(e) }
})
onUnmounted(() => {
  window.removeEventListener('storage', syncHistory)
  listeners.forEach(stop => stop())
  cleanup?.()
  cancelAnimationFrame(resizeFrame)
  window.clearTimeout(previewTimer)
})

let previewTimer: number
let preview: Promise<Info | undefined> | undefined
const analyze = () => {
  window.clearTimeout(previewTimer)
  const req = request.value
  return preview ??= invoke<Info>('analyze', { req: { ...req, templates: rules.value } }).then(result => {
    if (request.value !== req || (busy.value && active.value)) return
    info.value = result
    return result
  }).catch(e => {
    if (request.value === req && (!busy.value || !active.value)) {
      preview = undefined
      error.value = String(e)
    }
    return undefined
  })
}
const namingInfo = ref<Info>()
const showPrompt = async () => {
  const req = dev.value && tools.value?.namingRequest
  if (req) {
    try {
      const result = await invoke<Info>('analyze', { req })
      if (!dev.value || tools.value?.namingRequest !== req) return
      namingInfo.value = result
    } catch (e) { status.value = String(e); return }
  }
  if (dev.value || await analyze()) panel.value = 'prompt'
}

watch(request, () => {
  info.value = undefined
  timing.value = undefined
  error.value = status.value = output.value = ''
  if (snapshot.value.state !== 'idle') snapshot.value = { state: 'idle' }
  raw.value = false
  copied.value = false
  window.clearTimeout(previewTimer)
  preview = undefined
  if (hasInput.value && input.value.length <= 32000 && mode.value !== 'fast') previewTimer = window.setTimeout(analyze, 180)
})

watch(sourceLang, value => {
  if (value !== 'auto' && value === targetLang.value) targetLang.value = 'auto'
})

const chooseTarget = (language: Language | 'auto') => {
  targetLang.value = language
  if (sourceLang.value === language) sourceLang.value = 'auto'
}
const enableHistory = () => {
  const next = { ...prefs.value, history: true }
  localStorage.setItem('preferences', JSON.stringify(next))
  prefs.value = next
  status.value = '已开启本地翻译历史'
}
const useHistoryItem = async (item: HistoryEntry) => {
  showHistory.value = false
  mode.value = item.mode
  timing.value = undefined
  if (item.scene === 'variable' || item.scene === 'function') {
    await openTools()
    await tools.value?.restoreName(item.scene, item.source, item.output)
    status.value = '已从历史记录回填'
    return
  }
  dev.value = false
  sourceLang.value = item.sourceLang || 'auto'
  targetLang.value = item.target
  scene.value = item.scene
  input.value = item.source
  await nextTick()
  output.value = item.output
  status.value = '已从历史记录回填'
}
const clear = async () => {
  input.value = ''
  await nextTick()
  editor.value?.focus()
}
const swapDialog = ref<HTMLDialogElement>()
const swap = async () => {
  const original = request.value
  const detected = sourceLang.value === 'auto' && hasInput.value ? info.value || await analyze() : undefined
  if (busy.value || request.value !== original) return
  const prevTarget = target.value
  const prevSource = sourceLang.value === 'auto' ? detected?.source : sourceLang.value
  if (hasInput.value && (!prevSource || prevSource === prevTarget)) {
    swapDialog.value?.showModal()
    return
  }
  exchange(prevSource || defaultTarget(prevTarget))
}
const exchange = (prevSource: Language) => {
  const prevTarget = target.value
  if (output.value) input.value = output.value
  sourceLang.value = prevTarget
  targetLang.value = prevSource
}
const chooseProfile = async (event: Event) => {
  const select = event.target as HTMLSelectElement
  const id = select.value
  select.value = active.value?.id || cfg.value.active
  if (!id) { panel.value = 'api'; return }
  try {
    if (override.value) {
      const updated = loadPreferences()
      updated.routes[scope.value] = id
      localStorage.setItem('preferences', JSON.stringify(updated))
      prefs.value = updated
    } else cfg.value = await selectProfile(id)
    status.value = error.value = ''
  } catch (e) {
    if (dev.value) status.value = String(e)
    else error.value = String(e)
  }
}
const paste = async () => {
  try {
    input.value = await navigator.clipboard.readText()
    editor.value?.focus()
    if (!input.value) status.value = '剪贴板中没有文本'
  } catch { status.value = '请按 Ctrl + V 粘贴'; editor.value?.focus() }
}
const copy = async () => {
  try {
    await navigator.clipboard.writeText(output.value)
    copied.value = true
    window.setTimeout(() => { copied.value = false }, 1600)
  } catch { status.value = '复制失败，请选中译文后按 Ctrl + C' }
}
let cancelled = false
const cancel = async () => {
  if (!busy.value) return
  cancelled = true
  try { await invoke('cancel') } catch (e) { status.value = String(e) }
}
const { snapshot, enabled, changing, toggle } = useCapsule(cancel, message => { status.value = message })
const resetTask = () => {
  status.value = ''
  if (snapshot.value.state !== 'idle') snapshot.value = { state: 'idle' }
}
watch(dev, resetTask)

const generate = async (refresh: boolean) => {
  const workspace = tools.value
  if (!workspace?.ready()) return
  if (!active.value) {
    if (override.value) status.value = '指定接口已删除，请在翻译偏好中重新选择'
    else panel.value = 'api'
    return
  }
  const start = Date.now()
  const tool = workspace.tool.name
  busy.value = true
  status.value = ''
  snapshot.value = { state: 'working', start, tool }
  try {
    const text = await workspace.generate(refresh)
    const naming = workspace.namingRequest
    let historyFailed = false
    if (naming && prefs.value.history && text) {
      const saved = await changeHistory(() => addHistory({
        source: naming.text, output: text, scene: naming.scene, target: 'en', mode: naming.mode, from: 'main',
      }))
      if (saved) historyCount.value = saved.length
      else historyFailed = true
    }
    const elapsed = Date.now() - start
    status.value = historyFailed ? '生成成功，历史未保存' : '用时 ' + (elapsed / 1000).toFixed(1) + ' 秒'
    snapshot.value = { state: 'done', text, elapsed, tool }
  } catch (e) {
    if (e === '已取消翻译') {
      status.value = '已取消生成'
      snapshot.value = { state: 'cancelled', text: status.value, tool }
    } else {
      workspace.error = String(e)
      snapshot.value = { state: 'error', text: String(e), tool }
    }
  } finally { busy.value = false }
}

const submit = async (refresh?: boolean | Event) => {
  if (busy.value || panel.value) return
  if (dev.value) return generate(refresh === true)
  if (!hasInput.value) {
    editor.value?.focus()
    status.value = '请先输入原文'
    return
  }
  timing.value = undefined
  const start = Date.now()
  cancelled = false
  const stage = (step: Stage) => {
    if (busy.value && snapshot.value.state === 'working' && snapshot.value.stage && snapshot.value.start === start && snapshot.value.stage !== step) {
      snapshot.value = { ...snapshot.value, stage: step }
    }
  }
  snapshot.value = { state: 'working', start, mode: mode.value, stage: mode.value === 'deep' ? 'analysis' : 'translation' }
  busy.value = true
  output.value = status.value = error.value = ''
  try {
    window.clearTimeout(previewTimer)
    if (active.value) preview = undefined
    if (!active.value) {
      const details = await analyze()
      if (cancelled) throw '已取消翻译'
      if (!details) return
      if (details.protected) {
        output.value = input.value
        status.value = '仅含受保护内容，原样保留'
        return
      }
      if (override.value) { status.value = '指定接口已删除，请在翻译偏好中重新选择'; return }
      panel.value = 'api'
      return
    }
    const result = await translate({ ...request.value, templates: rules.value }, prefs.value.stream, stage, refresh === true)
    const total = Date.now() - start
    if (!result.info.protected) timing.value = { ...result.metrics, total, model: active.value?.model || "" }
    output.value = result.text
    info.value = result.info
    preview = Promise.resolve(result.info)
    if (result.metrics.warning) {
      status.value = '仅部分译文可用'
      return
    }
    if (prefs.value.history && !result.info.protected && result.text) {
      const saved = await changeHistory(() => addHistory({
        source: input.value, sourceLang: sourceLang.value, output: result.text,
        scene: result.info.scene, target: result.info.target, mode: mode.value, from: 'main',
      }))
      if (!saved) { status.value = '翻译成功，历史未保存'; return }
      historyCount.value = saved.length
    }
    status.value = result.info.protected ? '仅含受保护内容，原样保留' :
      result.metrics.cached ? '命中缓存' : '用时 ' + (total / 1000).toFixed(2) + ' 秒'
  } catch (e) {
    if (e === '已取消翻译') status.value = e
    else error.value = String(e)
  } finally {
    busy.value = false
    if (timing.value?.warning) snapshot.value = { state: 'error', text: timing.value.warning }
    else if (output.value) snapshot.value = { state: 'done', text: output.value, elapsed: Date.now() - start }
    else if (error.value) snapshot.value = { state: 'error', text: error.value }
    else if (cancelled) snapshot.value = { state: 'cancelled', text: '已取消翻译' }
    else snapshot.value = { state: 'idle' }
  }
}
</script>

<style scoped>
.toolArea { display: contents; }
.stats { width:min(390px,90vw); }
.stats article { padding:20px; }
.stats p { color:var(--muted); overflow-wrap:anywhere; }
.stats dl { display:grid; grid-template-columns:1fr auto; gap:12px; }
.stats dd { text-align:right; font-variant-numeric:tabular-nums; }
.timing { color:var(--caramel); white-space:normal; padding:0 4px; }
.controls { flex-wrap:wrap; gap:6px; }
@media (max-width:1050px) {
  .modes button { padding-inline:8px; gap:4px; font-size:14px; }
}
@media (max-width:900px) {
  .modes svg { display:none; }
  .modes button { padding-inline:6px; font-size:13px; }
}
.switcher { display: flex; margin-right: auto; border-radius: 12px; border: 1px solid var(--line); background: var(--control); }
.switcher button { height: 34px; min-width: 94px; }
.switcher button:hover { background: var(--hover); }
.switcher button[aria-pressed=true] { color: var(--caramel); background: var(--tint); font-weight: 650; }
@media (max-width: 940px) {
  .switcher button { min-width: 58px; padding: 0 9px; font-size: 13px; }
  .brand span { display: none; }
}
.fullText { width:min(760px,92vw); }
.fullText pre { white-space:pre-wrap; overflow-wrap:anywhere; user-select:text; font-family:inherit; font-size:16px; line-height:1.65; }
.fullText small { color:var(--caramel); }
</style>
