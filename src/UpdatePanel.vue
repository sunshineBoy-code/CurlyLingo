<template>
  <button class="quiet updates" :class="{ available: version }" @click="open">
    <Download />{{ version ? '有更新' : '更新' }}
  </button>
  <dialog ref="dialog" aria-labelledby="update-heading" @cancel.prevent="close" @click.self="close">
    <article>
      <header class="dialogTitle">
        <div id="update-heading"><span class="plug"><Download /></span>软件更新</div>
        <button class="icon" aria-label="关闭更新面板" :disabled="phase === 'installing'" @click="close"><X /></button>
      </header>
      <div class="body">
        <div class="product">
          <img :src="mark" alt="" /><div><strong>译小卷 · CurlyLingo</strong><p>当前版本 {{ current }}</p></div>
        </div>
        <label class="option">
          <input v-model="automatic" type="checkbox" @change="savePreference" />自动更新
        </label>
        <p class="hint">开启后启动时检查 GitHub 正式版，自动下载并验证签名。仅在编辑区为空且没有进行中的任务时自动安装并重启。便携版更新会安装到当前 Windows 用户。</p>
        <div class="notice" :class="{ problem: phase === 'error' }" role="status">
          {{ message }}
          <progress v-if="phase === 'downloading'" max="100" :value="percent || undefined" aria-label="下载进度"></progress>
        </div>
        <p v-if="phase === 'ready' && !idle" class="hint">{{ busy ? '任务完成后可安装。' : '重启会清空当前内容，请先复制需要保留的文本。' }}</p>
      </div>
      <footer class="dialogFooter">
        <button class="outline cancel" :disabled="phase === 'installing'" @click="close">稍后</button>
        <button v-if="phase === 'available'" class="primary" @click="download(false)">下载更新</button>
        <button v-else-if="phase === 'ready'" class="primary" :disabled="busy" @click="install">安装并重启</button>
        <button v-else class="primary" :disabled="running" @click="check(false)">
          <LoaderCircle v-if="running" class="spin" /><RefreshCw v-else />{{ running ? '处理中' : '检查更新' }}
        </button>
      </footer>
    </article>
  </dialog>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import { getVersion } from '@tauri-apps/api/app'
import { Download, LoaderCircle, RefreshCw, X } from 'lucide-vue-next'
import mark from './mark.svg?no-inline'

const props = defineProps<{ idle: boolean; busy: boolean }>()
const dialog = ref<HTMLDialogElement>()
const automatic = ref(localStorage.getItem('automaticUpdates') === 'true')
const current = ref('')
const version = ref<string | null>(null)
const phase = ref<'idle' | 'checking' | 'current' | 'available' | 'downloading' | 'ready' | 'installing' | 'error'>('idle')
const percent = ref(0)
const problem = ref('')
const countdown = ref(0)
const running = computed(() => ['checking', 'downloading', 'installing'].includes(phase.value))
const message = computed(() => ({
  idle: '点击「检查更新」获取最新正式版。',
  checking: '正在检查更新…',
  current: '当前已是最新版本。',
  available: '发现新版本 ' + version.value,
  downloading: percent.value === 100 ? '正在校验安装包…' : '正在下载 ' + version.value + (percent.value ? ' · ' + percent.value + '%' : '…'),
  ready: countdown.value ? countdown.value + ' 秒后自动安装并重启' : '版本 ' + version.value + ' 已通过签名校验。',
  installing: '正在启动安装程序…',
  error: problem.value,
})[phase.value])
let interval: number
let startup: number
let defer = false
const open = () => dialog.value?.showModal()
defineExpose({ open })
const pause = () => {
  defer = true
  window.clearInterval(interval)
  countdown.value = 0
}
const close = () => {
  if (phase.value === 'installing') return
  pause()
  dialog.value?.close()
}
const savePreference = () => {
  localStorage.setItem('automaticUpdates', String(automatic.value))
  if (!automatic.value) pause()
}
const fail = (error: unknown) => {
  problem.value = String(error)
  phase.value = 'error'
  version.value = null
}
const install = async () => {
  if (props.busy || phase.value !== 'ready') return
  pause()
  phase.value = 'installing'
  try { await invoke('install_update') } catch (e) { fail(e) }
}
const download = async (auto: boolean) => {
  if (phase.value !== 'available') return
  percent.value = 0
  phase.value = 'downloading'
  try {
    const onProgress = new Channel<number>(value => { percent.value = value })
    await invoke('download_update', { onProgress })
    phase.value = 'ready'
    if (auto && automatic.value && props.idle && !document.hidden && !defer && !dialog.value?.open) {
      open()
      countdown.value = 10
      interval = window.setInterval(() => {
        if (!props.idle || !automatic.value || defer) pause()
        else if (--countdown.value === 0) install()
      }, 1000)
    }
  } catch (e) { fail(e) }
}
const check = async (auto: boolean) => {
  if (running.value || version.value) return
  phase.value = 'checking'
  try {
    version.value = await invoke<string | null>('check_update')
    phase.value = version.value ? 'available' : 'current'
    if (version.value && auto && automatic.value && !defer) await download(true)
  } catch (e) { fail(e) }
}
watch(() => props.idle, idle => { if (!idle) pause() })
const onVisibility = () => { if (document.hidden && countdown.value) pause() }
onMounted(async () => {
  document.addEventListener('visibilitychange', onVisibility)
  current.value = await getVersion()
  if (automatic.value) startup = window.setTimeout(() => {
    if (automatic.value && !dialog.value?.open) check(true)
  }, 2500)
})
onUnmounted(() => {
  document.removeEventListener('visibilitychange', onVisibility)
  pause()
  window.clearTimeout(startup)
})
</script>

<style scoped>
.available { color: var(--blue); font-weight: 650; }
.product, .option { display: flex; align-items: center; gap: 10px; }
.product img { width: 46px; }
.product strong { font-size: 17px; }
.product p { margin-top: 3px; font-size: 13px; color: var(--muted); }
.option { cursor: pointer; font-weight: 600; }
.option input { margin: 0; width: 17px; height: 17px; accent-color: #485ff0; }
.notice { padding: 13px 15px; background: var(--code-bg); border-radius: 10px; }
.problem { color: var(--danger); }
progress { display: block; width: 100%; margin-top: 8px; accent-color: #485ff0; }
</style>
