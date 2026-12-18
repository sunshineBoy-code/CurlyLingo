<template>
  <div class="center">
    <nav>
      <h2>设置中心</h2>
      <button v-for="i in [0,1,2,7,3,4,5,6]" :key="i" :disabled="running" :aria-pressed="page === i" @click="page = i">
        <component :is="pages[i].icon" />{{ pages[i].name }}
      </button>
      <button class="return" :disabled="running" @click="leave"><ArrowLeft />{{ dev ? '返回开发工具' : '返回翻译' }}</button>
    </nav>
    <section>
      <div class="scroll">
        <h1>{{ pages[page].name }}</h1>
        <p>{{ pages[page].hint }}</p>
        <PromptManager v-if="page === 7" :draft="draft" :config="config" :sample="sample" @running="running = $event" />
        <div v-else class="sheet">
          <template v-if="page === 0">
            <label>深色模式<input class="switch" type="checkbox" :checked="night" @change="emit('theme')" /></label>
            <div>关闭主窗口<button class="outline" @click="emit('closeSettings')">
              {{ config.closeAction === 'tray' ? '最小化到系统托盘' : config.closeAction === 'exit' ? '退出程序' : '每次询问' }}<ChevronRight />
            </button></div>
          </template>
          <template v-if="page === 1">
            <div v-for="profile in config.profiles" :key="profile.id" class="profileLine">
              <span>{{ profile.name }}<small>{{ profile.model }}</small></span>
              <span v-if="profile.id === config.active" class="tag">使用中</span>
            </div>
            <div>{{ config.profiles.length ? '管理模型与密钥' : '尚未添加接口' }}
              <button class="outline" @click="emit('panel','api')">接口设置<ChevronRight /></button>
            </div>
          </template>
          <template v-if="page === 2">
            <label>默认翻译模式<select v-model="draft.mode"><option value="fast">极速翻译</option><option value="plain">普通翻译</option><option value="smart">智能翻译</option><option value="deep">深度翻译</option></select></label>
            <label>内存缓存（退出后清空）<input v-model="draft.cache" class="switch" type="checkbox" /></label>
            <div>最多保留 128 条整篇 + 512 条按行缓存<button class="outline" @click="clearCache">清空缓存</button></div>
            <label>长文分段并发<input v-model="draft.parallel" class="switch" type="checkbox" /></label>
            <div class="tip">至少 4 行可译文本、合计满 2 KiB 时自动分 2–4 段并发请求，首段实时流式显示。可能增加费用或影响上下文连贯性，深度翻译和命名不分段。</div>
            <details>
              <summary>按功能选择模型</summary>
              <p>选择已保存的接口。指定后，该功能会将内容发送到指定接口。</p>
              <label v-for="(name, id) in routes" :key="id">{{ name }}
                <select v-model="draft.routes[id]">
                  <option :value="undefined">跟随当前接口</option>
                  <option v-for="p in config.profiles" :key="p.id" :value="p.id">{{ p.name }} · {{ p.model }}</option>
                </select>
              </label>
            </details>
            <details>
              <summary>按接口关闭模型思考</summary>
              <p>仅选择服务商支持的参数。出现请求错误时恢复默认。</p>
              <label v-for="p in config.profiles" :key="p.id">{{ p.name }}
                <select v-model="draft.thinking[p.id]">
                  <option :value="undefined">接口默认</option>
                  <option value="thinking">thinking.type = disabled</option>
                  <option value="enable_thinking">enable_thinking = false</option>
                  <option value="reasoning_effort">reasoning_effort = none</option>
                </select>
              </label>
              <p v-if="!config.profiles.length">请先添加 AI 接口。</p>
            </details>
            <label>保存本地翻译历史<input v-model="draft.history" class="switch" type="checkbox" /></label>
            <div>项目上下文与术语表<button class="outline" @click="emit('panel','project')">项目术语<ChevronRight /></button></div>
            <div class="tip"><Info />翻译历史仅保存在本机，可随时在主窗口查看或清空，默认关闭。</div>
          </template>
          <template v-if="page === 3">
            <label><b>启用全局快捷键</b><input v-model="draft.shortcuts" class="switch" type="checkbox" /></label>
            <div v-for="(item,i) in actions" :key="item.name" class="binding">
              <component :is="item.icon" />{{ item.name }}
              <button :disabled="!draft.shortcuts" :aria-label="'修改'+item.name+'快捷键'" :class="{ listening: recording === i }"
                @click="record(i)" @blur="stopRecording" @keydown="capture($event,i)">
                <span v-if="recording === i">请按组合键…</span>
                <template v-else>
                  <template v-for="(key,j) in draft.keys[i].split('+')" :key="j">
                    <span v-if="j">+</span><kbd>{{ key }}</kbd>
                  </template>
                </template>
                <Pencil />
              </button>
            </div>
            <div class="tip"><Info />复制文本后按 {{ draft.keys[1].split('+').join(' + ') }}，查看剪贴板译文。</div>
          </template>
          <template v-if="page === 4">
            <label>目标语言<select v-model="draft.target">
              <option value="auto">自动判断中英方向</option>
              <option v-for="(label, code) in languages" :key="code" :value="code">{{ label }}</option>
            </select></label>
            <label>默认置顶结果窗口<input v-model="draft.pin" class="switch" type="checkbox" /></label>
            <div class="tip"><Info />仅在主动触发时读取文本并发送到当前 AI 接口。请勿复制敏感信息。</div>
          </template>
          <template v-if="page === 5">
            <div class="demo"><img :src="mark + (draft.motion ? '#loop' : '#still')" alt="悬浮球预览" :style="{width:draft.size+'px',opacity:draft.opacity/100}" /></div>
            <label>显示悬浮球<input class="switch" type="checkbox" :checked="enabled" @change="emit('toggle')" /></label>
            <label v-for="slider in sliders" :key="slider.id">{{ slider.name }}
              <input v-model.number="draft[slider.id]" type="range" :min="slider.min" :max="slider.max" :step="slider.step" />
              <output>{{ draft[slider.id] || '不收起' }}{{ draft[slider.id] ? slider.unit : '' }}</output>
            </label>
            <label>开启动效<input v-model="draft.motion" class="switch" type="checkbox" /></label>
          </template>
          <template v-if="page === 6">
            <div><b>译小卷 · CurlyLingo {{ version }}</b><button class="outline" @click="emit('updates')">软件更新<ChevronRight /></button></div>
            <div class="tip"><Info />Windows x64 · MIT · sunshineBoy-code</div>
          </template>
        </div>
        <p v-if="message || (page === 3 && warning)" class="problem" role="alert">{{ message || warning }}</p>
      </div>
      <footer>
        <button v-if="[2,3,4,5].includes(page)" class="link" @click="reset"><RotateCcw />恢复默认</button>
        <button class="outline cancel" :disabled="saving || running" @click="leave">{{ editable ? '取消' : '返回' }}</button>
        <button v-if="editable" class="primary" :disabled="saving || running" @click="save">保存设置</button>
      </footer>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { getVersion } from '@tauri-apps/api/app'
import { Settings, Network, Languages, Keyboard, ScanText, Orbit, Info, Sparkles, ArrowLeft, ChevronRight, Pencil, RotateCcw, AppWindow, Clipboard } from 'lucide-vue-next'
import { bindKeys, defaults, loadPreferences, pruneProfiles, shortcutText, type Preferences } from './preferences'
import PromptManager from './PromptManager.vue'
import { languages, type Settings as Config, type Mode, type Scene, type Tab } from './translate'
import mark from './mark.svg?no-inline'

import { invoke } from '@tauri-apps/api/core'
const routes = { fast: '极速翻译', plain: '普通翻译', smart: '智能翻译', deep: '深度翻译', variable: '变量命名', function: '函数命名', comment: '代码注释', pr: 'PR 描述', error: '报错解释', polish: '英文润色' }
const clearCache = async () => {
  try { await invoke('clear_cache'); message.value = '缓存已清空' }
  catch (e) { message.value = String(e) }
}
const running = ref(false)
const props = defineProps<{ sample: {text:string;mode:Mode;scene:Scene;target:string}; config: Config; night: boolean; enabled: boolean; warning: string; dev: boolean }>()
const emit = defineEmits<{ leave: []; saved: [prefs: Preferences, previous: Preferences, rebound: boolean]; toggle: []; theme: []; panel: [tab: Tab]; updates: []; closeSettings: [] }>()
const pages = [
  {name:'通用设置', icon:Settings, hint:'调整外观与窗口行为，修改后立即生效。'},
  {name:'AI 接口', icon:Network, hint:'管理兼容 OpenAI 的服务和模型。'},
  {name:'翻译偏好', icon:Languages, hint:'为主窗口和快捷翻译设置默认模式。'},
  {name:'全局快捷键', icon:Keyboard, hint:'点击右侧按键组合即可修改。'},
  {name:'剪贴板翻译', icon:ScanText, hint:'复制文本后，用快捷键打开翻译卡片。'},
  {name:'悬浮球', icon:Orbit, hint:'右键打开快捷菜单。自动收起时间设为 0 可保留结果。'},
  {name:'关于与更新', icon:Info, hint:'检查正式版并管理自动更新。'},
  {name:'提示词管理',icon:Sparkles,hint:'管理翻译和开发工具的风格偏好，格式与代码保护规则始终生效。'},
]
const actions = [{name:'唤起主窗口',icon:AppWindow},{name:'翻译剪贴板',icon:Clipboard},{name:'显示或隐藏悬浮球',icon:Orbit},{name:"划词 AI 菜单",icon:Sparkles}]
const sliders = [
  {id:'size',name:'悬浮球大小',min:40,max:88,step:2,unit:' px'},
  {id:'opacity',name:'不透明度',min:30,max:100,step:5,unit:'%'},
  {id:'delay',name:'自动收起时间',min:0,max:30,step:0.5,unit:' 秒'},
] as const
const page = ref(3)
const version = ref('')
getVersion().then(v => { version.value = v })
const initial = loadPreferences()
const draft = ref(loadPreferences())
watch(() => props.config.profiles, profiles => pruneProfiles(draft.value, profiles))
const editable = computed(() => [2,3,4,5,7].includes(page.value) || JSON.stringify(draft.value) !== JSON.stringify(initial))
const recording = ref(-1)
const message = ref('')
const saving = ref(false)
const stopRecording = () => { recording.value = -1 }
const record = (i:number) => { recording.value = i; message.value = '' }
// Windows consumes registered shortcuts before the WebView receives keydown.
const recordShortcut = (index:number) => {
  if (recording.value < 0) return false
  draft.value.keys[recording.value] = loadPreferences().keys[index]
  stopRecording()
  return true
}
defineExpose({ recordShortcut })
const capture = (event:KeyboardEvent,i:number) => {
  if (recording.value !== i || event.key === 'Tab') return
  event.preventDefault()
  if (event.key === 'Escape') return stopRecording()
  if (['Control','Alt','Shift'].includes(event.key)) return
  const value = shortcutText(event)
  if (!value) { message.value = '请按 Ctrl 或 Alt 搭配字母、数字、空格或 F1–F12，可加 Shift。'; return }
  draft.value.keys[i] = value
  message.value = ''
  stopRecording()
}
const reset = () => {
  const d = defaults()
  if (page.value === 3) Object.assign(draft.value,{keys:d.keys,shortcuts:d.shortcuts})
  if (page.value === 2) Object.assign(draft.value,{mode:d.mode,history:d.history,cache:d.cache,parallel:d.parallel,routes:{},thinking:{}})
  if (page.value === 4) Object.assign(draft.value,{pin:d.pin,target:d.target})
  if (page.value === 5) Object.assign(draft.value,{size:d.size,opacity:d.opacity,motion:d.motion,delay:d.delay})
  message.value = ''
}
const leave = () => { stopRecording(); emit('leave') }
const save = async () => {
  saving.value = true
  try {
    const previous = loadPreferences()
    const rebound = page.value === 3 || previous.shortcuts !== draft.value.shortcuts || previous.keys.join() !== draft.value.keys.join()
    if (!draft.value.cache && previous.cache) await invoke("clear_cache")
    if (rebound) await bindKeys(draft.value)
    localStorage.setItem('preferences',JSON.stringify(draft.value))
    emit('saved',draft.value,previous,rebound)
    leave()
  } catch (e) { message.value = String(e) }
  finally { saving.value = false }
}
</script>

<style scoped>
.center { display:flex; flex:1; min-height:0; }
nav { overflow:auto; display:flex; flex-direction:column; gap:5px; padding:24px 14px 16px; width:clamp(174px,22vw,246px); border-right:1px solid var(--line); }
h2 { margin:0 12px 14px; font-size:22px; }
nav button { justify-content:flex-start; height:clamp(34px,6.6vh,48px); gap:14px; font-size:16px; }
nav button:hover { background:var(--hover); }
nav button[aria-pressed=true] { background:var(--tint); color:var(--caramel); font-weight:650; border-radius:13px; }
nav svg, .binding>svg { width:20px; height:20px; }
.return { margin-top:auto; }
section { display:flex; flex:1; min-width:0; flex-direction:column; padding:0 clamp(18px,3vw,48px); }
.scroll { flex:1; overflow:auto; padding:clamp(16px,4vh,38px) 2px 14px; }
h1 { margin:0; font-size:27px; }
p { color:var(--muted); margin:9px 0 20px; line-height:1.5; }
.sheet { border:1px solid var(--line); border-radius:15px; background:var(--paper); padding:0 22px; box-shadow:var(--shadow); }
.sheet>div,.sheet>label { display:flex; align-items:center; gap:12px; min-height:clamp(50px,9vh,78px); padding:6px 0; font-size:16px; }
.sheet>:not(:last-child) { border-bottom:1px solid var(--rule); }
.sheet label,.binding button { cursor:pointer; }
.sheet button,.sheet select,.sheet input,.profileLine .tag { margin-left:auto; }
.sheet button { flex-shrink:0; }
details { padding: 16px 0; }
summary { cursor: pointer; font-weight: 600; }
details label { display:flex; align-items:center; gap:8px; margin:10px 0; overflow-wrap:anywhere; }
details p { font-size:14px; }
.sheet select { max-width:60%; border:1px solid var(--line); background:var(--control); padding:8px; border-radius:8px; }
.switch { appearance:none; width:46px; height:26px; border-radius:14px; background:#aaa; cursor:pointer; padding:3px; }
.switch:checked { background:#485ff0; }
.switch:before { content:''; display:block; background:white; width:20px; height:20px; border-radius:50%; }
.switch:checked:before { transform:translateX(20px); }
input[type=range] { width:40%; accent-color:#485ff0; }
output { width:58px; text-align:right; font-variant-numeric:tabular-nums; }
.demo { justify-content:center; min-height:104px!important; }
.demo img { background:#fffaf3; border:1px solid #eee3d8; border-radius:50%; padding:4px; box-shadow:var(--shadow); }
.binding button { gap:8px; padding:0 6px; }
.binding button:hover,.listening { background:var(--hover); outline:2px solid var(--blue); }
.binding button svg { margin-left:16px; }
kbd { background:var(--control); border:1px solid var(--line); padding:3px 10px; border-radius:7px; font:500 15px "Segoe UI"; box-shadow:0 1px 2px #31220e1c; }
.sheet .tip,small { color:var(--muted); font-size:14px; }
small { display:block; }
.profileLine { overflow-wrap:anywhere; }
.problem { color:var(--danger); }
footer { padding:16px 0; gap:10px; border-top:1px solid var(--line); }
.cancel { margin-left:auto; }
@media(max-width:820px),(max-height:620px){
  nav { padding:14px 9px; gap:2px; }
  nav button,.sheet>div,.sheet>label { font-size:14px; gap:7px; }
  .sheet { padding:0 12px; }
  h1,h2 { font-size:20px; }
  p { margin:5px 0 12px; }
  kbd { padding:3px 5px; font-size:13px; }
  .binding button svg { margin-left:2px; }
  footer { padding:9px 0; }
}
</style>
