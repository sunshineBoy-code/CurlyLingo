<template>
  <div class="window" :class="{ night }">
    <nav v-if="source?.menu">
      <header><img :src="mark" alt="" /><strong>译小卷</strong></header>
      <button v-for="item in actions" :key="item.id" :aria-pressed="action === item.id" :disabled="busy || !source.text"
        @click="choose(item.id)"><component :is="item.icon" />{{ item.name }}</button>
      <button :disabled="busy" @click="clipboard"><Clipboard />翻译剪贴板</button>
    </nav>
    <section>
      <header data-tauri-drag-region>
        <img :src="mark" alt="" />
        <strong>{{ source?.menu ? current?.name || '划词 AI 菜单' : source?.clipboard ? '剪贴板翻译' : '划词翻译' }}</strong>
        <template v-if="prefs.shortcuts && !source?.menu">
          <template v-for="(key,i) in prefs.keys[source?.clipboard ? 2 : 1].split('+')" :key="i">
            <span v-if="i">+</span><kbd>{{ key }}</kbd>
          </template>
        </template>
        <button class="icon pin" :aria-pressed="pinned" aria-label="置顶" @click="pin(!pinned)"><Pin /></button>
        <button class="icon" aria-label="关闭" @click="close"><X /></button>
      </header>
      <div v-if="source?.menu" class="excerpt" :class="{log:action === 'error'}">{{ source.text }}</div>
      <div v-if="action === 'translate'" class="langs">
        <select v-model="from" aria-label="源语言" :disabled="busy || !source?.text" @change="changeFrom">
          <option value="auto">自动检测</option>
          <option v-for="(label, code) in languages" :key="code" :value="code">{{ label }}</option>
        </select>
        <ArrowRight />
        <select v-model="to" aria-label="目标语言" :disabled="busy || !source?.text" @change="changeTo">
          <option value="auto">自动判断</option>
          <option v-for="(label, code) in languages" :key="code" :value="code">{{ label }}</option>
        </select>
        <span role="status">{{ notice }}</span>
      </div>
      <div v-else class="langs">
        <select v-if="action === 'comment'" v-model="dialect" aria-label="编程语言" :disabled="busy" @change="translate">
          <option disabled value="">选择编程语言</option><option v-for="lang in dialects.slice(1)" :key="lang">{{ lang }}</option>
        </select>
        <span role="status">{{ notice }}</span>
      </div>
      <div class="resultText" role="status" :class="{ problem: error }">
        <DocumentPreview v-if="partial && (action === 'pr' || action === 'error') && partial.length < 16000" :text="partial" readable class="streaming" />
        <template v-else-if="partial">{{ partial }}<i></i></template>
        <template v-else-if="busy"><LoaderCircle class="spin" /> {{ stage === 'analysis' ? '分析语境…' : '正在生成…' }}</template>
        <template v-else-if="error">{{ error }}</template>
        <small v-else-if="!action">选择左侧操作后，选中文本会发送至当前 AI 接口。</small>
        <DocumentPreview v-else-if="(action === 'pr' || action === 'error') && output.length <= 100000" :text="output" readable />
        <template v-else><template v-for="(part,i) in parts" :key="i"><code v-if="i % 2">{{ part }}</code><template v-else>{{ part }}</template></template></template>
      </div>
      <footer v-if="output">
        <button class="primary" @click="copy"><Copy />{{ action === 'translate' ? '复制译文' : '复制结果' }}</button>
        <button v-if="prefs.replace && !source?.clipboard && action === 'translate'" class="outline" :disabled="!source?.editable || replacing" @click="replace"><ArrowLeftRight />替换原文</button>
        <button class="quiet" @click="showFull"><ExternalLink />查看全文</button>
      </footer>
      <footer v-else>
        <template v-if="busy"><small>正在生成 · {{ seconds }} 秒</small><button class="primary" @click="cancel"><Square />停止生成</button></template>
        <button v-else-if="source?.text && action" class="primary" @click="translate">重试</button>
        <button class="quiet" @click="openApp">{{ error.includes('接口') || error.includes('API Key') ? '接口设置' : '打开主窗口' }}<ExternalLink /></button>
      </footer>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useGeneration, makePrompt } from './generation'
import { rulesFor } from './prompts'
import DocumentPreview from './DocumentPreview.vue'
import { detectCode, dialects, stylesFor, type Tool } from './developer'
import { Clipboard, Languages, WandSparkles, CodeXml, GitPullRequest, Bug, Square } from 'lucide-vue-next'
import { invoke } from '@tauri-apps/api/core'
import { emitTo, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Pin, X, ArrowRight, ArrowLeftRight, Copy, ExternalLink, LoaderCircle } from 'lucide-vue-next'
import { loadPreferences } from './preferences'
import { addHistory } from './history'
import { languages, type Language as Locale } from './translate'
import type { Stage } from './capsule'
import mark from './mark.svg?no-inline'

type Language = Locale | 'auto'
const actions = [
  { id:'translate', name:'翻译选中文本', icon:Languages },
  { id:'polish', name:'英文润色', icon:WandSparkles },
  { id:'comment', name:'生成代码注释', icon:CodeXml },
  { id:'error', name:'解释报错', icon:Bug },
  { id:'pr', name:'生成 PR 描述', icon:GitPullRequest },
] as const
type Action = Tool | 'translate'
const action = ref<Action>()
const current = computed(() => actions.find(t => t.id === action.value))
const dialect = ref('')
const seconds = ref('0.0')
let timer: number
const { partial, translate: request, execute } = useGeneration()
const choose = (id:Action) => { action.value = id; translate() }
const clipboard = () => emitTo('main','translate-clipboard')
type Source = {menu:boolean; text:string; clipboard:boolean; editable:boolean; error:string}
const win = getCurrentWindow()
const prefs = ref(loadPreferences())
const night = ref(localStorage.getItem('theme') === 'night')
const source = ref<Source>()
const output = ref('')
const parts = computed(() => output.value.split(/(\x60[^\x60\n]+\x60|\b[a-zA-Z_$][\w$]*\(\))/g))
const error = ref('')
const notice = ref('')
const from = ref<Language>('auto')
const to = ref<Language>('auto')
const pinned = ref(false)
const busy = ref(false)
const replacing = ref(false)
const stage = ref<Stage>('translation')
const pin = async (value:boolean) => { await win.setAlwaysOnTop(value); pinned.value = value }
const cancel = () => invoke('cancel')
const close = async () => { if (busy.value) await cancel(); await win.close() }
const translate = async () => {
  if (busy.value || !source.value?.text) return
  notice.value = error.value = output.value = ''
  const id = action.value
  if (!id) return
  if (id === 'comment' && !dialect.value) { notice.value = '请先选择编程语言'; return }
  busy.value = true
  const start = Date.now()
  seconds.value = '0.0'
  timer = window.setInterval(() => { seconds.value = ((Date.now()-start)/1000).toFixed(1) }, 200)
  stage.value = prefs.value.mode === 'deep' ? 'analysis' : 'translation'
  try {
    const settings = loadPreferences()
    const templates = rulesFor(settings)
    if (id !== 'translate') {
      stage.value = 'translation'
      const style = stylesFor(dialect.value)[0]
      const prompt = makePrompt(templates,id,languages[settings.target === 'auto' ? 'zh' : settings.target],dialect.value,style,'友好')
      output.value = (await execute(id,source.value.text,prompt,settings.stream,dialect.value,style)).text
      return
    }
    const req = {text:source.value.text, scene:'auto', mode:settings.mode, target:to.value, templates}
    const result = await request(req,settings.stream,s => { stage.value = s })
    to.value = result.info.target
    if (from.value === to.value) from.value = 'auto'
    output.value = result.text
    if (settings.history && !result.info.protected && result.text) {
      addHistory({
        source: source.value.text, output: result.text,
        scene: result.info.scene, target: result.info.target, mode: settings.mode, from: 'quick',
      })
    }
    if (!source.value.editable && !source.value.clipboard && prefs.value.replace) notice.value = '只读选区'
  } catch (e) { error.value = e === '已取消翻译' ? '已停止生成' : String(e) }
  finally { window.clearInterval(timer); busy.value = false }
}
const opposite = (v:Language) => v === 'auto' ? 'auto' : v === 'zh' ? 'en' : 'zh'
const changeFrom = () => {
  if (from.value !== 'auto' && (to.value === 'auto' || to.value === from.value)) {
    to.value = opposite(from.value)
  }
  translate()
}
const changeTo = () => {
  if (to.value !== 'auto' && from.value === to.value) from.value = 'auto'
  translate()
}
const load = async () => {
  prefs.value = loadPreferences()
  night.value = localStorage.getItem('theme') === 'night'
  source.value = await invoke<Source>('quick_data')
  await pin(prefs.value.pin)
  from.value = 'auto'
  to.value = prefs.value.target
  output.value = notice.value = ''
  error.value = source.value.error
  dialect.value = detectCode(source.value.text)
  action.value = source.value.menu ? undefined : 'translate'
  if (!error.value && action.value) await translate()
}
const copy = async () => {
  try { await navigator.clipboard.writeText(output.value); notice.value = '已复制' }
  catch { notice.value = '复制失败，请手动复制' }
}
const replace = async () => {
  replacing.value = true
  try { await invoke('replace_selection',{original:source.value?.text,output:output.value}); await close() }
  catch (e) { notice.value = String(e); await win.setFocus() }
  finally { replacing.value = false }
}
const showFull = async () => {
  await invoke('show_main')
  await emitTo('main','quick-full',{source:source.value?.text,output:output.value,title:action.value === 'translate' ? undefined : current.value?.name})
  await close()
}
const openApp = async () => {
  await invoke('show_main')
  if (/接口|API Key/.test(error.value)) await emitTo('main','quick-api')
  await close()
}
let stop: UnlistenFn
onMounted(async () => {
  stop = await win.listen('quick-refresh',load)
  window.addEventListener('keydown',escape)
  await load()
})
const escape = (event: KeyboardEvent) => { if (event.key === 'Escape') close() }
onUnmounted(() => { window.clearInterval(timer); stop?.(); window.removeEventListener('keydown',escape) })
</script>

<style scoped>
.window { background:transparent; padding:7px; flex-direction:row; gap:4px; }
nav { display:flex; flex-direction:column; width:185px; background:var(--cream); border-radius:18px; padding:0 10px 12px; border:1px solid var(--line); overflow:auto; }
nav header { margin:0 8px 8px; flex:none; }
nav button { justify-content:flex-start; height:46px; font-size:15px; }
nav button:hover { background:var(--hover); }
nav button[aria-pressed=true] { background:var(--tint); color:var(--caramel); font-weight:650; }
nav button:last-child { border-top:1px solid var(--line); margin-top:auto; }
section { flex:1; min-width:0; }
.excerpt { background:var(--code-bg); border-radius:8px; padding:10px; margin-top:8px; text-overflow:ellipsis; white-space:nowrap; overflow:hidden; user-select:text; }
.log { background:color-mix(in srgb,var(--danger) 7%,transparent); color:var(--danger); font-family:Consolas,monospace; }
i,.streaming :deep(> div:last-child)::after { content:''; border-right:3px solid var(--blue); }
nav button[aria-pressed=true] { opacity:1; }
small { color:var(--muted); }
.resultText .document { padding:0; font-size:16px; white-space:pre-wrap; }
footer { flex-wrap:wrap; }
section { display:flex; flex-direction:column; height:100%; border-radius:18px; padding:0 19px 15px; background:var(--cream); border:1px solid var(--line); box-shadow:0 2px 7px #24190729; }
header,.langs,footer { display:flex; align-items:center; gap:8px; }
header { height:59px; border-bottom:1px solid var(--line); flex:none; }
header img { width:33px; pointer-events:none; }
strong { font-size:18px; margin-right:5px; }
.pin, .quiet { margin-left:auto; }
.pin[aria-pressed=true] { color:var(--blue); background:var(--hover); }
kbd,select { background:var(--control); border:1px solid var(--line); border-radius:7px; padding:3px 7px; font:13px "Segoe UI",sans-serif; }
.langs { padding:11px 0 6px; }
.langs span { font-size:12px; color:var(--caramel); margin-left:auto; }
select:last-of-type,code { color:var(--caramel); background:var(--tint); border-color:transparent; }
.resultText { font-size:18px; line-height:1.55; white-space:pre-wrap; overflow-wrap:anywhere; user-select:text; overflow:auto; flex:1; padding:4px 0; }
.problem { font-size:15px; color:var(--danger); }
code { font:16px Consolas,monospace; border-radius:5px; padding:1px 4px; }
footer { margin-top:8px; }
</style>
