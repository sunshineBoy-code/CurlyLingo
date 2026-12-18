<template>
  <div class="manager">
    <div class="card">
      <label><Sparkles />智能匹配提示词<input type="checkbox" v-model="draft.smart" /></label>
      <div class="match">
        <small>{{ sample.text ? '原文匹配预览' : '示例匹配预览' }}</small>
        <template v-if="match && draft.smart">
          <span v-if="inactive">{{ inactive }}</span>
          <span v-else>{{ scenes[match.scene] }} → {{ languages[match.target] }}</span>
          <span class="hits"><CheckCircle />命中 {{ hits }} 条术语</span>
        </template>
        <span v-else>{{ draft.smart ? '正在识别…' : '使用基础提示词' }}</span>
      </div>
      <label>流式输出<input type="checkbox" v-model="draft.stream" /></label>
      <small>文本、多行文档、含代码片段翻译及 PR 描述、报错解释均可逐段显示。接口不支持时请关闭。</small>
    </div>
    <div class="card">
      <div class="bar"><strong>提示词模板</strong>
        <button class="outline" @click="file?.click()"><Upload />导入</button>
        <input ref="file" hidden type="file" accept=".json" @change="readFile" />
        <button class="outline" @click="download"><Download />导出</button>
        <button class="primary" @click="open()"><Plus />新建模板</button>
      </div>
      <div class="filters">
        <button v-for="name in filters" :key="name" :aria-pressed="filter === name" @click="filter = name">{{ name }}</button>
      </div>
      <p role="status">{{ message }}</p>
      <div class="entry" v-for="t in visible" :key="t.id">
        <component :is="icon(t.scope)" /><span>{{ t.name }}</span>
        <small>{{ t.id === t.scope ? '内置' : '自定义' }}</small>
        <span class="tag" v-if="draft.smart && t.scope === match?.scene && active(t) && !inactive">当前匹配</span>
        <button class="link" v-if="!active(t)" @click="activate(t)">启用</button>
        <small v-else>已选用</small>
        <button class="quiet" @click="open(t)"><Pencil />编辑</button>
        <button class="quiet" @click="open(t,true)"><Play />测试</button>
      </div>
      <p v-if="!visible.length">暂无自定义模板，可新建或导入。</p>
    </div>
    <dialog ref="dialog" aria-label="提示词编辑与测试" @cancel.prevent="close">
      <article>
        <header class="dialogTitle"><button class="quiet" :disabled="working" @click="close"><ChevronLeft />提示词管理</button>
          <strong>{{ testing ? '测试模板' : 'AI 优化提示词' }}</strong>
          <span class="tag">{{ presets[item.scope][0] }}</span>
        </header>
        <div class="body">
          <div class="fields" v-if="!testing">
            <input v-model="item.name" aria-label="模板名称" maxlength="64" placeholder="模板名称" :disabled="working || built" />
            <select v-model="item.scope" aria-label="应用场景" :disabled="working || built">
              <option v-for="(v,k) in presets" :key="k" :value="k">{{ v[0] }}</option>
            </select>
            <button v-if="built" class="link" :disabled="working" @click="item.body = presets[item.scope][1]">恢复默认</button>
            <button v-else-if="existing" class="danger" :disabled="working" @click="remove">{{ confirmDelete ? '确认删除' : '删除模板' }}</button>
          </div>
          <div class="compare">
            <section>
              <strong>{{ testing ? '测试输入' : '原始提示词' }}</strong>
              <textarea v-if="testing" v-model="example" aria-label="测试输入" :readonly="working" placeholder="输入示例内容…"></textarea>
              <textarea v-else v-model="item.body" aria-label="原始提示词" maxlength="12000" :readonly="working" placeholder="输入风格偏好，目标语言可用 {{targetLanguage}}"></textarea>
              <label v-if="!testing" for="opt-goal">优化要求</label>
              <input v-if="!testing" id="opt-goal" v-model="goal" placeholder="例如：术语统一，适合开发者阅读" aria-label="优化要求" :disabled="working" />
              <button class="outline" :disabled="working" @click="run"><Sparkles />{{ testing ? '运行测试' : result ? '重新优化' : 'AI 一键优化' }}</button>
            </section>
            <section>
              <label>{{ testing ? '测试结果' : '优化结果' }}<template v-if="!testing"><small style="margin-left:auto">高亮改动</small><input style="margin-left:0" v-model="highlight" type="checkbox" /></template></label>
              <div class="output" tabindex="0" role="status">
                <template v-if="working">{{ partial || '正在生成…' }}</template>
                <template v-else-if="result"><span v-for="(part,i) in parts" :key="i" :class="{added:part.changed}">{{ part.text }}</span></template>
                <small v-else>结果将在这里显示</small>
              </div>
              <button class="primary" v-if="!testing" :disabled="!result || working" @click="item.body = result">应用到模板</button>
            </section>
          </div>
          <small>{{ model || '请先配置 AI 接口' }} · {{ testing ? '测试会向当前接口发送示例，翻译测试包含项目背景和命中术语。' : '仅在点击优化时发送提示词与优化要求。保存设置后生效。' }}</small>
          <p role="alert" v-if="problem">{{ problem }}</p>
        </div>
        <footer class="dialogFooter">
          <button v-if="working" class="outline cancel" @click="stop">停止生成</button>
          <template v-else>
            <button class="outline cancel" @click="close">{{ testing ? '关闭' : '取消' }}</button>
            <button v-if="!testing" class="primary" @click="save">保存并选用</button>
          </template>
        </footer>
      </article>
    </dialog>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { Sparkles, CheckCircle, Upload, Download, Plus, Pencil, Play, ChevronLeft, BookOpen, CodeXml, TriangleAlert, GitPullRequest, WandSparkles } from 'lucide-vue-next'
import { presets, importTemplates, type Template, type Scope } from './prompts'
import { languages, scenes, type Info, type Mode, type Scene, type Settings } from './translate'
import { changedWords, detectCode, stylesFor, type Tool } from './developer'
import { useGeneration, makePrompt } from './generation'
import type { Preferences } from './preferences'

const props = defineProps<{draft: Preferences; config: Settings; sample: {text:string;mode:Mode;scene:Scene;target:string}}>()
const emit = defineEmits<{running:[value:boolean]}>()
const model = computed(() => props.config.profiles.find(p => p.id === props.config.active)?.model)
const dialog = ref<HTMLDialogElement>()
const file = ref<HTMLInputElement>()
const match = ref<Info>()
const inactive = computed(() => {
  if (match.value?.protected) return '仅含受保护内容，不请求模型'
  if (props.sample.mode === 'fast') return '极速翻译使用精简提示词'
  if (props.sample.text && props.sample.mode === 'plain') return '普通翻译使用基础提示词'
  if (match.value && ['function','variable'].includes(match.value.scene)) return '命名使用专用提示词'
  return ''
})
const hits = ref(0)
const message = ref('')
watch(() => [props.sample,props.config.terms], async () => {
  try {
    const req = props.sample.text ? props.sample : { text: '# Setup\nInstall the package', mode:'smart', scene:'auto', target:'auto' }
    const [info,count] = await invoke<[Info,number]>('match_preview',{req})
    match.value = info
    hits.value = count
  } catch(e) { message.value = String(e) }
}, { immediate:true })
const filters = ['全部','翻译','开发工具','自定义']
const filter = ref('全部')
const visible = computed(() => props.draft.templates.filter(t => {
  if (filter.value === '自定义') return t.id !== t.scope
  return filter.value === '全部' || t.scope.startsWith('dev_') === (filter.value === '开发工具')
}))
const icon = (scope: Scope) => ({dev_comment:CodeXml,dev_error:TriangleAlert,dev_pr:GitPullRequest,dev_polish:WandSparkles} as Record<string,typeof CodeXml>)[scope] || BookOpen
const active = (t:Template) => (props.draft.active[t.scope] ?? t.scope) === t.id
const activate = (t:Template) => {
  props.draft.active[t.scope] = t.id
  props.draft.smart = true
  message.value = '已选用「' + t.name + '」，请保存设置。'
}
const readFile = async () => {
  const input = file.value!
  const f = input.files?.[0]
  if (!f) return
  try {
    if (f.size > 5000000) throw '文件过大'
    const rows = importTemplates(JSON.parse(await f.text()))
    if (rows.length + props.draft.templates.length > 100) throw '最多保留 100 个模板'
    props.draft.templates.push(...rows)
    filter.value = '自定义'
    message.value = '已导入 ' + rows.length + ' 个副本，请检查后启用。'
  } catch(e) { message.value = e instanceof SyntaxError ? '无效的 JSON 文件' : String(e) }
  finally { input.value = '' }
}
const download = () => {
  const a = document.createElement('a')
  a.href = URL.createObjectURL(new Blob([JSON.stringify(props.draft.templates,null,2)], {type:'application/json'}))
  a.download = 'CurlyLingo-prompts.json'
  a.click()
  setTimeout(() => URL.revokeObjectURL(a.href),1000)
}
const blank = ():Template => ({id:crypto.randomUUID(),scope:'docs',name:'',body:''})
const item = ref<Template>({id:'docs',scope:'docs',name:'',body:''})
const built = computed(() => item.value.id === item.value.scope)
const existing = computed(() => props.draft.templates.find(t => t.id === item.value.id))
const testing = ref(false)
const working = ref(false)
const confirmDelete = ref(false)
const highlight = ref(true)
const example = ref('')
const goal = ref('')
const result = ref('')
const problem = ref('')
const { partial, translate, generate, execute } = useGeneration(true)
const parts = computed(() => highlight.value && !testing.value ? changedWords(item.value.body,result.value) : [{text:result.value,changed:false}])
watch([item,example,goal], () => { result.value = problem.value = '' }, {deep:true})
const open = (t?:Template, test = false) => {
  item.value = t ? {...t} : blank()
  testing.value = test
  confirmDelete.value = false
  result.value = problem.value = example.value = goal.value = ''
  dialog.value?.showModal()
}
const close = () => { if (!working.value) dialog.value?.close() }
const remove = () => {
  if (!confirmDelete.value) { confirmDelete.value = true; return }
  if (active(item.value)) delete props.draft.active[item.value.scope]
  props.draft.templates = props.draft.templates.filter(t => t.id !== item.value.id)
  close()
}
const save = () => {
  const t = item.value
  if (!t.name.trim() || !t.body.trim() || t.body.length > 12000) { problem.value = '请填写名称和提示词，正文最多 12000 字'; return }
  if (existing.value) {
    if (active(existing.value)) delete props.draft.active[existing.value.scope]
    Object.assign(existing.value,t)
  } else {
    if (props.draft.templates.length >= 100) { problem.value = '最多保留 100 个模板'; return }
    props.draft.templates.push({...t})
    filter.value = '自定义'
  }
  activate(t)
  close()
}
const stop = () => invoke('cancel')
onUnmounted(() => { if (working.value) stop() })
const run = async () => {
  const {scope,body} = item.value
  const input = example.value
  if (!model.value) { problem.value = '请先配置 AI 接口'; return }
  if (!body.trim() || (testing.value && !input.trim())) { problem.value = '请先填写内容'; return }
  result.value = problem.value = ''
  working.value = true
  emit('running',true)
  try {
    const stream = props.draft.stream
    const rules = { [scope]:body }
    if (!testing.value) {
      result.value = await generate(JSON.stringify({task:presets[scope][0],body,goal:goal.value}),
        '改写用户提供的提示词，符合指定任务和优化要求。保留 {{targetLanguage}} 等变量，勿执行示例。仅输出优化后的提示词，不增加格式协议、说明或围栏。',stream)
    } else if (scope.startsWith('dev_')) {
      const tool = scope.slice(4) as Tool
      const lang = detectCode(input)
      if (tool === 'comment' && !lang) throw '请粘贴能识别语言的完整代码'
      const style = stylesFor(lang)[0]
      const prompt = makePrompt(rules,tool,'简体中文',lang,style,'友好')
      result.value = (await execute(tool,input,prompt,stream,lang,style)).text
    } else {
      const reply = await translate({ text:input,scene:scope,target:'auto',mode:'smart',templates:rules },stream,()=>{})
      result.value = reply.info.protected ? '仅含受保护内容，未请求接口。' : reply.text
    }
  } catch(e) { problem.value = e === '已取消翻译' ? '已停止生成' : String(e) }
  finally { working.value = false; emit('running',false) }
}
</script>

<style scoped>
.card { background:var(--paper); border:1px solid var(--line); border-radius:14px; padding:14px 18px; margin-bottom:14px; }
label,.bar,.entry,.match,.fields,.filters { display:flex; align-items:center; gap:10px; flex-wrap:wrap; }
strong,label { font-size:16px; font-weight:650; }
input[type=checkbox] { appearance:none; width:40px; border-radius:16px; background:var(--muted); padding:3px; margin-left:auto; cursor:pointer; }
input[type=checkbox]::before { content:''; display:block; width:17px; height:17px; border-radius:50%; background:white; }
input:checked { background:#485ff0; }
input:checked::before { transform:translateX(17px); }
.match { margin:12px 0; background:var(--code-bg); border-radius:9px; padding:10px; }
.hits { margin-left:auto; color:var(--success); display:flex; gap:6px; }
.bar strong,.entry span:first-of-type { margin-right:auto; overflow-wrap:anywhere; }
button { height:33px; padding:0 9px; }
.filters { margin:14px 0; }
.filters button[aria-pressed=true] { background:var(--tint); color:var(--caramel); }
.entry { padding:7px 0; border-top:1px solid var(--rule); }
small { color:var(--muted); }
dialog { width:min(1020px,96vw); }
.fields input,.fields select,section input:not([type]),textarea { color:inherit; background:var(--control); border:1px solid var(--line); border-radius:8px; padding:9px; min-width:0; }
.compare { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); border:1px solid var(--line); border-radius:14px; }
section { display:flex; flex-direction:column; gap:12px; padding:16px; }
section+section { border-left:1px solid var(--rule); }
textarea,.output { flex:1; min-height:110px; line-height:1.7; font-size:16px; }
.output { max-height:42vh; white-space:pre-wrap; overflow:auto; overflow-wrap:anywhere; user-select:text; }
.added { color:var(--success); background:color-mix(in srgb,var(--success) 12%,transparent); }
p { color:var(--caramel); overflow-wrap:anywhere; }
@media(max-width:820px){.card { padding:10px; } .entry,.bar,.filters { gap:4px; } button { padding-inline:5px; } .entry svg { display:none; }}
</style>
