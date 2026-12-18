<template>
  <dialog ref="dialog" aria-labelledby="dialog-title" @cancel.prevent="close" @click.self="close">
    <article v-if="picking" class="modelPicker">
      <header class="dialogTitle">
        <div id="dialog-title"><span class="plug"><Boxes /></span>选择模型 <span class="tag">{{ models.length }}</span></div>
        <button class="quiet" @click="close"><ArrowLeft />返回设置</button>
      </header>
      <div class="field modelSearch">
        <Search />
        <input ref="searchInput" v-model="query" aria-label="搜索模型" placeholder="搜索模型 ID"
          spellcheck="false" autocomplete="off" @keydown.enter.prevent="selectSingle" />
      </div>
      <div class="modelList">
        <button v-for="id in filteredModels" :key="id" :aria-pressed="id === draft.model" @click="selectModel(id)">
          {{ id }}<Check v-if="id === draft.model" />
        </button>
        <p v-if="!filteredModels.length" role="status">没有匹配的模型，可返回设置手动填写</p>
      </div>
      <p class="hint"><Radio />请选择支持对话的模型，可在返回后测试连接。</p>
    </article>
    <article v-else>
      <header class="dialogTitle">
        <div id="dialog-title"><span class="plug"><component :is="titles[tab].icon" /></span>{{ titles[tab].label }}</div>
        <button class="icon" :disabled="submitting" aria-label="关闭面板" @click="close"><X /></button>
      </header>
      <div class="body">
        <template v-if="tab === 'api'">
          <div v-if="config.profiles.length" class="profiles">
            <button v-for="item in config.profiles" :key="item.id" :disabled="working"
              :aria-pressed="draft.id === item.id" @click="edit(item)">{{ item.name }}</button>
            <button :disabled="working" :aria-pressed="!draft.id" @click="edit()"><Plus />新增接口</button>
          </div>
          <label class="field">接口名称
            <input v-model="draft.name" placeholder="可选，留空使用模型名称" :disabled="working" maxlength="40" />
          </label>
          <label class="field">Base URL
            <input v-model="draft.baseUrl" :disabled="working" placeholder="https://api.openai.com/v1" spellcheck="false" />
            <small>填写 OpenAI 兼容地址，无需添加 /models 或 /chat/completions</small>
          </label>
          <label class="field">API Key
            <span class="secret">
              <input v-model="key" :disabled="working" :type="showKey ? 'text' : 'password'" autocomplete="off"
                :placeholder="savedKey ? '已保存，留空沿用当前密钥' : '输入 API Key'" spellcheck="false" />
              <button class="icon" :aria-label="showKey ? '隐藏密钥' : '显示密钥'" @click.prevent="showKey = !showKey">
                <EyeOff v-if="showKey" /><Eye v-else />
              </button>
            </span>
          </label>
          <div class="field">
            <label for="model-id">模型名称</label>
            <div class="modelRow">
              <div class="modelInput">
                <input id="model-id" ref="modelInput" v-model="draft.model" :disabled="working"
                  placeholder="手动填写或从列表中选择" spellcheck="false" />
                <button v-if="models.length" class="icon" :disabled="working" aria-label="打开模型列表"
                  @click="picking = true"><ChevronDown /></button>
              </div>
              <button class="outline" :disabled="working" @click="fetchModels">
                <LoaderCircle v-if="loadingModels" class="spin" /><RefreshCw v-else />
                {{ loadingModels ? '拉取中…' : '拉取模型' }}
              </button>
            </div>
          </div>
          <p class="hint"><LockKeyhole />密钥保存在 Windows 凭据管理器。翻译内容会发送至所选接口。</p>
          <div v-if="confirmDelete" class="confirm">
            确认删除这个接口及其密钥？绑定它的功能将改为跟随当前接口。
            <button class="link" @click="confirmDelete = false">取消</button>
            <button class="danger" :disabled="working" @click="remove">确认删除</button>
          </div>
        </template>

        <template v-else-if="tab === 'project'">
          <label class="field">项目上下文
            <textarea v-model="context" rows="3" placeholder="例如，Vue 3 多租户管理后台，文档面向前端开发者。"></textarea>
          </label>
          <label class="field">中英术语表
            <textarea v-model="glossary" rows="7" :placeholder="'租户 = tenant\n权限 = permission\n工作区 = workspace'" spellcheck="false"></textarea>
            <small>每行一组「中文 = 英文」，中英互译时自动匹配。</small>
          </label>
          <p class="hint"><BookOpen />项目上下文和匹配的术语会随原文发送。请勿填写敏感信息。</p>
        </template>

        <template v-else>
          <div v-if="toolPrompt" class="preview">
            <pre>{{ toolPrompt }}</pre>
            <p>开发工具会将完整输入发送至当前接口，不附加项目背景和术语表。</p>
          </div>
          <div v-else-if="info" class="preview">
            <div class="group"><span class="tag">{{ scenes[info.scene] }}</span><span class="tag">{{ languages[info.target] }}</span></div>
            <pre>{{ info.prompt }}</pre>
            <p v-if="mode === 'deep' && !info.protected">深度翻译先请求术语与语境建议，再将建议作为数据用于第二次请求。</p>
            <p v-if="info.protected">当前没有需要翻译的自然语言，不会发起 API 请求。</p>
            <p v-else>项目上下文与命中的术语会随原文一起作为用户数据发送。</p>
          </div>
        </template>
      </div>
      <p v-if="message" role="status" :class="success ? 'success' : 'failure'">{{ message }}</p>
      <footer class="dialogFooter">
        <template v-if="tab === 'api'">
          <button v-if="draft.id" class="danger" :disabled="working" @click="confirmDelete = true">删除</button>
          <button class="outline" :disabled="working" @click="test">
            <LoaderCircle v-if="submitting" class="spin" /><Radio v-else />测试连接
          </button>
        </template>
        <button class="outline cancel" :disabled="submitting" @click="close">{{ tab === 'prompt' ? '关闭' : '取消' }}</button>
        <button v-if="tab !== 'prompt'" class="primary" :disabled="working || readonly" @click="save">
          {{ tab === 'api' ? '保存并使用' : '保存' }}
        </button>
      </footer>
    </article>
  </dialog>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import {
  ArrowLeft, BookOpen, Boxes, Check, ChevronDown, Eye, EyeOff, FileCode2, LoaderCircle, LockKeyhole,
  Plus, Radio, RefreshCw, Search, Settings2, X,
} from 'lucide-vue-next'
import { loadPreferences } from './preferences'
import { deleteProfile, languages, listModels, saveProfile, saveProject, scenes, testProfile } from './translate'
import type { Info, Mode, Profile, Settings, Tab } from './translate'

const props = defineProps<{ tab: Tab; config: Settings; info?: Info; toolPrompt?: string; mode: Mode; readonly: boolean }>()
const emit = defineEmits<{ close: []; update: [value: Settings] }>()
const titles = {
  api: { label: '接口设置', icon: Settings2 },
  project: { label: '项目术语', icon: BookOpen },
  prompt: { label: '系统提示词', icon: FileCode2 },
}
const dialog = ref<HTMLDialogElement>()
const submitting = ref(false)
const loadingModels = ref(false)
const working = computed(() => submitting.value || loadingModels.value)
const success = ref(false)
const message = ref('')
const key = ref('')
const showKey = ref(false)
const confirmDelete = ref(false)
const blank = (): Profile => ({ id: '', name: '', baseUrl: 'https://api.openai.com/v1', model: '' })
const draft = ref<Profile>(blank())
const savedKey = computed(() => props.config.profiles.some(p => p.id === draft.value.id && p.baseUrl === draft.value.baseUrl))
const context = ref(props.config.context)
const glossary = ref(props.config.terms.map(t => t.join(' = ')).join('\n'))
const models = ref<string[]>([])
const picking = ref(false)
const modelInput = ref<HTMLInputElement>()
const searchInput = ref<HTMLInputElement>()
const query = ref('')
const filteredModels = computed(() => {
  const filter = query.value.trim().toLowerCase()
  return filter ? models.value.filter(id => id.toLowerCase().includes(filter)) : models.value
})

const edit = (profile?: Profile) => {
  draft.value = profile ? { ...profile } : blank()
  models.value = []
  key.value = ''
  showKey.value = confirmDelete.value = false
}
watch([draft, key], () => { message.value = '' }, { deep: true })
watch(() => draft.value.baseUrl, () => { key.value = '' })
watch([() => draft.value.baseUrl, key], () => { models.value = [] })
watch(picking, open => {
  if (open) searchInput.value?.focus()
  else modelInput.value?.focus()
}, { flush: 'post' })
onMounted(() => {
  edit(props.config.profiles.find(p => p.id === props.config.active))
  dialog.value?.showModal()
})

const close = () => {
  if (picking.value) {
    picking.value = false
    query.value = ''
    return
  }
  if (submitting.value) return
  key.value = ''
  dialog.value?.close()
  emit('close')
}

const fetchModels = async () => {
  confirmDelete.value = false
  message.value = ''
  success.value = false
  loadingModels.value = true
  try {
    models.value = await listModels(draft.value, key.value)
    picking.value = true
  } catch (e) {
    models.value = []
    message.value = String(e)
  } finally { loadingModels.value = false }
}
const selectModel = (id: string) => {
  draft.value.model = id
  close()
}
const selectSingle = (event: KeyboardEvent) => {
  if (!event.isComposing && filteredModels.value.length === 1) selectModel(filteredModels.value[0])
}

const execute = async (action: () => Promise<Settings | void>) => {
  message.value = ''
  submitting.value = true
  success.value = false
  try {
    const settings = await action()
    if (settings) {
      emit('update', settings)
      submitting.value = false
      close()
    } else {
      success.value = true
      message.value = '连接成功，模型已正常响应'
    }
  } catch (e) { message.value = String(e) }
  finally { submitting.value = false }
}
const test = () => execute(() => testProfile(draft.value, key.value, loadPreferences().thinking[draft.value.id] || ''))
const remove = () => execute(() => deleteProfile(draft.value.id))
const save = () => execute(async () => {
  if (props.tab === 'api') return saveProfile(draft.value, key.value)
  const terms: Settings['terms'] = []
  for (const line of glossary.value.split('\n')) {
    if (!line.trim()) continue
    const [zh, en, extra] = line.split('=').map(part => part.trim())
    if (!zh || !en || extra !== undefined) throw new Error('术语格式应为「中文 = 英文」')
    terms.push([zh, en])
  }
  return saveProject(context.value, terms)
})
</script>
