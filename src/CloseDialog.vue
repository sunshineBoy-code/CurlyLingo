<template>
  <button class="windowButton close" aria-label="关闭" @click="requestClose" @contextmenu.prevent="open(true)">
    <X />
  </button>
  <dialog ref="dialog" aria-labelledby="close-heading" @cancel.prevent="dismiss" @click.self="dismiss">
    <article>
      <header class="dialogTitle">
        <div id="close-heading">
          <img :src="mark" alt="" />{{ editing ? '关闭行为设置' : '关闭译小卷时' }}
        </div>
        <button class="icon" aria-label="关闭对话框" :disabled="pending" @click="dismiss"><X /></button>
      </header>
      <form @submit.prevent="confirm">
        <div class="body">
          <div class="options" role="radiogroup" aria-labelledby="close-heading">
            <label v-if="editing">
              <input v-model="choice" type="radio" name="action" value="ask" />每次询问
            </label>
            <label>
              <input v-model="choice" type="radio" name="action" value="tray" />
              <span>最小化到系统托盘<small>保留当前内容并继续翻译，单击托盘图标即可恢复。</small></span>
            </label>
            <label>
              <input v-model="choice" type="radio" name="action" value="exit" />
              <span>退出程序<small>{{ busy ? '正在翻译，退出会中断当前任务。' : '关闭主窗口和悬浮球，不保留原文与译文。' }}</small></span>
            </label>
          </div>
          <label v-if="!editing" class="remember">
            <input v-model="remember" type="checkbox" />记住我的选择
          </label>
          <p v-if="problem" class="failure" role="alert">{{ problem }}</p>
          <p v-else class="hint">{{ editing ? '保存后，下次点击 × 时生效。' : '右键单击托盘图标，可随时更改关闭行为。' }}</p>
        </div>
        <footer class="dialogFooter">
          <button class="outline cancel" type="button" :disabled="pending" @click="dismiss">取消</button>
          <button class="primary" type="submit" :disabled="pending">{{ editing ? '保存' : '确定' }}</button>
        </footer>
      </form>
    </article>
  </dialog>
</template>

<script setup lang="ts">
import { nextTick, onMounted, onUnmounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { X } from 'lucide-vue-next'
import mark from './mark.svg?no-inline'
import { saveCloseAction, type CloseAction, type Settings } from './translate'

const props = defineProps<{ saved?: CloseAction; busy: boolean }>()
const emit = defineEmits<{ active: [value: boolean]; update: [settings: Settings] }>()
const dialog = ref<HTMLDialogElement>()
const editing = ref(false)
const choice = ref<CloseAction | 'ask'>('tray')
const remember = ref(true)
const problem = ref('')
const pending = ref(false)
const listeners: UnlistenFn[] = []

const open = async (settings: boolean) => {
  if (pending.value) return
  editing.value = settings
  choice.value = props.saved ?? (settings ? 'ask' : 'tray')
  remember.value = true
  problem.value = ''
  emit('active', true)
  await nextTick()
  dialog.value?.showModal()
  dialog.value?.querySelector<HTMLInputElement>('input:checked')?.focus()
}
defineExpose({ settings: () => open(true) })
const dismiss = () => {
  if (pending.value) return
  dialog.value?.close()
  emit('active', false)
}
const closeMain = (action: CloseAction) => invoke('close_main', { action })

const requestClose = async () => {
  if (pending.value || dialog.value?.open) return
  if (!props.saved) return open(false)
  pending.value = true
  try {
    await closeMain(props.saved)
  } catch (error) {
    pending.value = false
    await open(false)
    problem.value = String(error)
  } finally { pending.value = false }
}

const confirm = async () => {
  if (pending.value) return
  pending.value = true
  const action = choice.value
  const saved = action === 'ask' || !remember.value ? null : action
  try {
    if (saved !== (props.saved ?? null)) emit('update', await saveCloseAction(saved))
    if (!editing.value && action !== 'ask') await closeMain(action)
  } catch (error) {
    problem.value = String(error)
    return
  } finally { pending.value = false }
  dismiss()
}

onMounted(async () => {
  const win = getCurrentWindow()
  listeners.push(await win.onCloseRequested(async event => {
    event.preventDefault()
    if (!props.saved) await invoke('show_main')
    await requestClose()
  }))
  listeners.push(await win.listen('close-settings', () => open(true)))
})
onUnmounted(() => listeners.forEach(stop => stop()))
</script>

<style scoped>
dialog { width: min(428px, 90vw); }
.dialogTitle img { width: 36px; }
.body { gap: 12px; }
.options { display: grid; gap: 10px; }
label { display: flex; gap: 10px; align-items: flex-start; cursor: pointer; }
.options label {
  border: 1px solid var(--line);
  background: var(--control);
  border-radius: 12px;
  padding: 13px 15px;
  font-weight: 600;
  line-height: 20px;
}
.options label:has(:checked) { border-color: var(--blue); background: var(--code-bg); }
input { margin: 2px 0 0; width: 16px; height: 16px; flex: none; accent-color: #485ff0; }
input:focus-visible { outline: 2px solid var(--blue); outline-offset: 2px; }
small { display: block; margin-top: 4px; font-size: 12px; color: var(--muted); font-weight: 400; }
.remember { line-height: 20px; margin-top: 3px; }
.failure { font-size: 13px; }
</style>
