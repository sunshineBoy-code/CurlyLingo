<template>
  <div class="controls">
    <div class="modes" role="group" aria-label="开发工具">
      <button v-for="(tool, key) in tools" :key="key" :aria-pressed="key === current"
        :disabled="busy" @click="current = key"><component :is="icons[key]" />{{ tool.name }}</button>
    </div>
    <label v-if="current === 'polish'" class="choice scene">
      语气 · {{ tone }}<ChevronDown class="caret" />
      <select v-model="tone" :disabled="busy" aria-label="润色语气">
        <option v-for="name in ['友好','正式','简洁']" :key="name">{{ name }}</option>
      </select>
    </label>
    <label v-else-if="!namingRequest" class="choice scene">
      {{ draft.language }}<ChevronDown class="caret" />
      <select v-model="draft.language" :disabled="busy" aria-label="生成语言">
        <option v-for="label in Object.values(languages)" :key="label">{{ label }}</option>
      </select>
    </label>
    <span v-else class="nameFormat">{{ mode === 'deep' ? '深度命名 · 两次请求' : '英文小驼峰' }}</span>
  </div>
  <div class="workspace dev" @keydown.ctrl.enter.prevent="emit('submit')">
    <section class="editor">
      <div class="editTop">
        <strong>{{ tool.input }}</strong>
        <label v-if="code" class="choice scene">
          {{ dialect || selected }}<ChevronDown class="caret" />
          <select v-model="selected" :disabled="busy" aria-label="编程语言">
            <option v-for="name in dialects" :key="name">{{ name }}</option>
          </select>
        </label>
        <button v-if="draft.input" class="quiet" :disabled="busy" @click="clear"><Trash2 />清空</button>
        <button v-else class="quiet" :disabled="busy" @click="paste"><ClipboardPaste />粘贴</button>
      </div>
      <CodePreview v-if="previewCode && !editing" :text="draft.input" aria-label="原始代码，按回车编辑"
        @click="edit" @keydown.enter.exact.prevent="edit()" />
      <textarea v-else ref="editor" v-model="draft.input" :readonly="busy" spellcheck="false"
        :key="current" :aria-label="tool.input" :placeholder="tool.hint"
        :class="{ mono: code || current === 'error', log: current === 'error' && draft.input }"
        @blur="editing = false"></textarea>
    </section>
    <section class="editor result">
      <div class="editTop">
        <strong>{{ tool.output }}</strong>
        <label v-if="code" class="choice scene">
          {{ style }}<ChevronDown class="caret" />
          <select v-model="style" :disabled="busy" aria-label="注释风格">
            <option v-for="name in styles" :key="name">{{ name }}</option>
          </select>
        </label>
        <button v-if="markdown && result.text && small" class="quiet viewToggle" @click="raw = !raw">
          {{ raw ? '预览' : '源码' }}
        </button>
        <button v-if="namingRequest && result.text" class="quiet" @click="emit('submit', true)">重新生成</button>
        <button class="quiet" :disabled="!result.text" @click="copy">
          <Check v-if="copied" /><Copy v-else />{{ copied ? '已复制' : '复制' }}
        </button>
      </div>
      <textarea v-if="partial" readonly :value="partial" aria-label="正在生成"></textarea>
      <div v-else-if="!result.text" class="empty" role="status">
        <template v-if="busy"><LoaderCircle class="spin" />正在{{ tool.action }}…</template>
        <template v-else-if="error">
          <CircleAlert class="warning" /><p>{{ error }}</p>
          <button class="link" @click="emit('configure')">检查接口设置</button>
        </template>
        <template v-else><img :src="mark" alt="" />{{ tool.output }}将在这里显示</template>
      </div>
      <CodePreview v-else-if="previewCode" :text="result.text" :added="highlight ? result.added : undefined" aria-label="注释结果" />
      <div v-else-if="current === 'polish'" class="document polished" tabindex="0" aria-label="润色结果">
        <span v-for="(part, i) in words" :key="i" :class="{ changed: part.changed }">{{ part.text }}</span>
        <p v-if="result.note">{{ result.note }}</p>
      </div>
      <DocumentPreview v-else-if="markdown && !raw && small" :text="result.text" readable tabindex="0" :aria-label="tool.output" />
      <textarea v-else readonly spellcheck="false" class="mono" :value="result.text" :aria-label="tool.output"></textarea>
    </section>
    <div class="editBottom">
      <span class="safe" v-if="code && result.text"><ShieldCheck />仅添加注释，保留原有代码</span>
      <span v-else>提交时会将完整输入发送至所选接口，请先移除敏感信息</span>
      <button v-if="code && small" role="switch" :aria-checked="highlight" @click="highlight = !highlight">
        高亮新增<i></i>
      </button>
      <span v-else>{{ draft.input.length.toLocaleString() }} 字符</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onUnmounted, reactive, ref, watch } from 'vue'
import { useGeneration, makePrompt } from './generation'
import { Check, ChevronDown, CircleAlert, ClipboardPaste, CodeXml, Copy, GitPullRequest, LoaderCircle, ShieldCheck, Trash2, TriangleAlert, Variable, FunctionSquare, WandSparkles } from 'lucide-vue-next'
import { changedWords, detectCode, dialects, stylesFor, tools as generators, type Tool } from './developer'
import { languages, scenes, type Mode } from './translate'
import CodePreview from './CodePreview.vue'
import DocumentPreview from './DocumentPreview.vue'
import mark from './mark.svg?no-inline'

const props = defineProps<{ busy: boolean; mode: Mode; rules: Record<string,string>; stream: boolean }>()
const { partial, execute, translate } = useGeneration()
const emit = defineEmits<{ submit: [refresh?: boolean]; configure: []; reset: []; message: [text: string] }>()
const tools = {
  ...generators,
  variable: { name: scenes.variable, input: '变量用途', output: '变量名', action: '生成变量名', hint: '描述变量保存的内容，例如「当前用户权限列表」' },
  function: { name: scenes.function, input: '函数用途', output: '函数名', action: '生成函数名', hint: '描述函数执行的操作，例如「获取当前用户权限」' },
}
type Naming = Exclude<keyof typeof tools, Tool>
const icons = { comment: CodeXml, pr: GitPullRequest, error: TriangleAlert, polish: WandSparkles, variable: Variable, function: FunctionSquare }
const current = ref<keyof typeof tools>('comment')
const tool = computed(() => tools[current.value])
const code = computed(() => current.value === 'comment')
const markdown = computed(() => current.value === 'pr' || current.value === 'error')
type Result = { text: string; note?: string; added?: Set<number> }
const blank = () => ({ input: '', language: '简体中文', result: { text: '' } as Result })
const drafts = reactive({ comment: blank(), pr: blank(), error: blank(), polish: blank(), variable: blank(), function: blank() })
const dirty = computed(() => Object.values(drafts).some(d => d.input || d.result.text))
const draft = computed(() => drafts[current.value])
const result = computed(() => draft.value.result)
const small = computed(() => result.value.text.length + draft.value.input.length <= 100_000)
const previewCode = computed(() => code.value && !!result.value.text && small.value)
const words = computed(() => small.value ? changedWords(draft.value.input, result.value.text) : [{ text: result.value.text, changed: false }])
const tone = ref('友好')
const selected = ref('自动识别')
const dialect = computed(() => selected.value === '自动识别' ? detectCode(drafts.comment.input) : selected.value)
const styles = computed(() => stylesFor(dialect.value))
const style = ref(styles.value[0])
watch(dialect, () => { style.value = styles.value[0] })
const namingRequest = computed(() => {
  const scene = current.value
  if (scene === 'variable' || scene === 'function') {
    return { scene, text: draft.value.input, target: 'en', mode: props.mode }
  }
})
const prompt = computed(() => {
  const id = current.value
  if (id !== 'variable' && id !== 'function') return makePrompt(props.rules, id, draft.value.language, dialect.value, style.value, tone.value)
})
const restoreName = async (id: Naming, source: string, text: string) => {
  current.value = id
  drafts[id].input = source
  await nextTick()
  drafts[id].result = { text }
}
const editor = ref<HTMLTextAreaElement>()
const editing = ref(false)
const highlight = ref(true)
const raw = ref(false)
const copied = ref(false)
const error = ref('')
let timer: number
onUnmounted(() => window.clearTimeout(timer))
const reset = () => {
  raw.value = copied.value = false
  error.value = ''
  emit('reset')
}
watch(current, () => { editing.value = false; reset() })
for (const entry of Object.values(drafts)) {
  watch([() => entry.input, () => entry.language], () => {
    entry.result = { text: '' }
    reset()
  })
}
watch([style, tone, selected], () => {
  draft.value.result = { text: '' }
  reset()
})

const edit = async (event?: MouseEvent) => {
  const selection = window.getSelection()
  if (event && !selection?.isCollapsed) return
  const start = selection?.anchorNode?.parentElement?.dataset.start
  const offset = event && start ? Number(start) + (selection?.anchorOffset ?? 0) : 0
  editing.value = true
  await nextTick()
  editor.value?.focus()
  editor.value?.setSelectionRange(offset, offset)
}
const clear = () => { draft.value.input = ''; edit() }
const paste = async () => {
  const target = draft.value
  try {
    const text = await navigator.clipboard.readText()
    if (target !== draft.value || target.input) return
    target.input = text
    if (!text) emit('message', '剪贴板中没有文本')
  } catch { emit('message', '请按 Ctrl + V 粘贴') }
  editor.value?.focus()
}
const copy = async () => {
  const value = result.value
  try {
    await navigator.clipboard.writeText(value.text)
    if (value !== result.value) return
    copied.value = true
    window.clearTimeout(timer)
    timer = window.setTimeout(() => { copied.value = false }, 1600)
  } catch { emit('message', '复制失败，请选中结果后按 Ctrl + C') }
}
const ready = () => {
  if (!draft.value.input.trim()) {
    editor.value?.focus()
    emit('message', '请先输入' + tool.value.input)
    return false
  }
  if (code.value && !dialect.value) {
    emit('message', '请选择编程语言')
    return false
  }
  return true
}
const generate = async (refresh = false) => {
  raw.value = copied.value = false
  error.value = ''
  const source = draft.value.input
  draft.value.result = { text: '' }
  const id = current.value
  if (id === 'variable' || id === 'function') {
    const { text } = await translate(namingRequest.value!, false, () => {}, refresh)
    draft.value.result = { text }
  } else {
    draft.value.result = await execute(id,source,prompt.value!,props.stream,dialect.value,style.value)
  }
  editing.value = false
  return result.value.text
}
defineExpose({ current, namingRequest, restoreName, tool, icon: computed(() => icons[current.value]), dirty, prompt, ready, generate, error })
</script>

<style scoped>
.nameFormat { color: var(--muted); font-size: 14px; }
.controls { flex-wrap: wrap; gap: 6px; }
.modes { flex-wrap: wrap; }
@media (max-width: 1080px) {
  .modes button { padding-inline: 8px; gap: 4px; font-size: 14px; }
}
@media (max-width: 840px) {
  .modes button { padding-inline: 6px; font-size: 13px; }
  .modes svg { display: none; }
}
.dev { grid-template-rows: minmax(0, 1fr) auto; }
.dev .editTop { padding: 0; margin: 0 var(--inset); gap: 14px; }
.editTop strong { font-size: 17px; white-space: nowrap; }
.editTop .scene { height: 32px; font-size: 14px; padding: 0 10px; }
.editTop .quiet { padding-inline: 4px; }
.viewToggle + .quiet { margin-left: 0; }
.dev .mono { font: clamp(14px, 1.4vw, 18px)/1.65 Consolas, "Microsoft YaHei UI", monospace; }
.log { margin: var(--inset); width: auto; border-radius: 10px; background: color-mix(in srgb, var(--danger) 5%, transparent); color: var(--danger); }
.polished { overflow: auto; white-space: pre-wrap; user-select: text; }
.changed { color: var(--success); background: color-mix(in srgb, var(--success) 14%, transparent); font-weight: 600; border-radius: 4px; }
.polished p { color: var(--muted); font-size: .9em; margin-top: 16px; }
.editBottom { grid-column: 1 / -1; border-top: 1px solid var(--rule); }
.editBottom button { padding: 0; }
i { background: var(--muted); padding: 3px; width: 38px; border-radius: 20px; }
i::before { content: ''; display: block; width: 16px; height: 16px; border-radius: 50%; background: white; transition: transform .15s; }
[aria-checked=true] i { background: #485ff0; }
[aria-checked=true] i::before { transform: translateX(16px); }
@media (max-width: 900px) {
  .dev .editTop { gap: 6px; margin: 0 12px; }
  .editTop strong { font-size: 14px; }
  .editTop .scene { padding: 0 6px; font-size: 13px; gap: 3px; }
}
</style>
