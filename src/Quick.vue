<template>
  <div class="window" :class="{ night }">
    <section>
      <header data-tauri-drag-region>
        <img :src="mark" alt="" />
        <strong>{{ source?.clipboard ? '剪贴板翻译' : '划词翻译' }}</strong>
        <template v-if="prefs.shortcuts">
          <template v-for="(key,i) in prefs.keys[source?.clipboard ? 2 : 1].split('+')" :key="i">
            <span v-if="i">+</span><kbd>{{ key }}</kbd>
          </template>
        </template>
        <button class="icon pin" :aria-pressed="pinned" aria-label="置顶" @click="pin(!pinned)"><Pin /></button>
        <button class="icon" aria-label="关闭" @click="close"><X /></button>
      </header>
      <div class="langs">
        <select v-model="from" aria-label="源语言" :disabled="busy || !source?.text" @change="changeFrom">
          <option value="auto">自动检测</option><option value="en">英语</option><option value="zh">简体中文</option>
        </select>
        <ArrowRight />
        <select v-model="to" aria-label="目标语言" :disabled="busy || !source?.text" @change="changeTo">
          <option value="auto">自动判断</option><option value="zh">简体中文</option><option value="en">英语</option>
        </select>
        <span role="status">{{ notice }}</span>
      </div>
      <div class="resultText" role="status" :class="{ problem: error }">
        <template v-if="busy"><LoaderCircle class="spin" /> {{ stage === 'analysis' ? '分析语境…' : '正在翻译…' }}</template>
        <template v-else-if="error">{{ error }}</template>
        <template v-else><template v-for="(part,i) in parts" :key="i"><code v-if="i % 2">{{ part }}</code><template v-else>{{ part }}</template></template></template>
      </div>
      <footer v-if="output">
        <button class="primary" @click="copy"><Copy />复制译文</button>
        <button v-if="prefs.replace && !source?.clipboard" class="outline" :disabled="!source?.editable || replacing" @click="replace"><ArrowLeftRight />替换原文</button>
        <button class="quiet" @click="showFull"><ExternalLink />查看全文</button>
      </footer>
      <footer v-else>
        <button v-if="busy" class="outline" @click="cancel">取消翻译</button>
        <button v-else-if="source?.text" class="primary" @click="translate">重试</button>
        <button class="quiet" @click="openApp">{{ error.includes('接口') || error.includes('API Key') ? '接口设置' : '打开主窗口' }}<ExternalLink /></button>
      </footer>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import { emitTo, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Pin, X, ArrowRight, ArrowLeftRight, Copy, ExternalLink, LoaderCircle } from 'lucide-vue-next'
import { loadPreferences } from './preferences'
import type { Language as Locale, Result } from './translate'
import type { Stage } from './capsule'
import mark from './mark.svg?no-inline'

type Language = Locale | 'auto'
type Source = {text:string; clipboard:boolean; editable:boolean; error:string}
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
  busy.value = true
  stage.value = prefs.value.mode === 'deep' ? 'analysis' : 'translation'
  try {
    const req = {text:source.value.text, scene:'auto', mode:prefs.value.mode, target:to.value}
    const result = await invoke<Result>('translate',{req,onStage:new Channel<Stage>(s => { stage.value = s })})
    to.value = result.info.target
    from.value = to.value === 'en' ? 'zh' : 'en'
    output.value = result.text
    if (!source.value.editable && !source.value.clipboard && prefs.value.replace) notice.value = '只读选区'
  } catch (e) { error.value = String(e) }
  finally { busy.value = false }
}
const opposite = (v:Language) => v === 'auto' ? 'auto' : v === 'zh' ? 'en' : 'zh'
const changeFrom = () => { to.value = opposite(from.value); translate() }
const changeTo = () => { from.value = opposite(to.value); translate() }
const load = async () => {
  prefs.value = loadPreferences()
  night.value = localStorage.getItem('theme') === 'night'
  source.value = await invoke<Source>('quick_data')
  await pin(prefs.value.pin)
  from.value = 'auto'
  to.value = prefs.value.target
  output.value = notice.value = ''
  error.value = source.value.error
  if (!error.value) await translate()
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
  await emitTo('main','quick-full',{source:source.value?.text,output:output.value})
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
onUnmounted(() => { stop?.(); window.removeEventListener('keydown',escape) })
</script>

<style scoped>
.window { background:transparent; padding:7px; }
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
