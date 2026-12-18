<template>
  <dialog ref="dialog" class="historyDialog" aria-label="翻译历史" @click.self="close" @close="emit('close')">
    <article>
      <header class="dialogTitle">
        <div><History /><strong>翻译历史</strong><span v-if="items.length" class="tag">{{ items.length }}</span></div>
        <button class="quiet" @click="close"><X />关闭</button>
      </header>
      <div class="body">
        <div v-if="!enabled" class="banner">
          <span>翻译历史默认关闭，仅保存在本机。开启后将自动记录主窗口和剪贴板翻译结果。</span>
          <button class="primary" @click="emit('enable')">立即开启</button>
        </div>
        <p v-if="problem" role="alert">{{ problem }}</p>
        <div class="toolbar">
          <label class="search">
            <Search />
            <input v-model="query" type="search" placeholder="搜索原文或译文…" aria-label="搜索翻译历史" />
          </label>
          <div class="filterGroup" role="group" aria-label="筛选">
            <button :aria-pressed="!pinnedOnly" @click="pinnedOnly = false">全部</button>
            <button :aria-pressed="pinnedOnly" @click="pinnedOnly = true">已置顶</button>
          </div>
          <button v-if="items.length" class="quiet dangerBtn" @click="clear">
            <Trash2 />{{ confirming ? '确认清空' : hasPinned ? '清空未置顶' : '清空全部' }}
          </button>
        </div>

        <div v-if="visible.length" class="list">
          <div v-for="item in visible" :key="item.id" class="entry" :class="{ pinned: item.pinned }">
            <div class="meta">
              <span class="tag">{{ scenes[item.scene] ?? item.scene }}</span>
              <span class="tag lang">→ {{ languages[item.target] ?? item.target }}</span>
              <span v-if="item.from === 'quick'" class="pill">快捷</span>
              <time>{{ formatTime(item.time) }}</time>
              <div class="actions">
                <button class="quiet" @click="emit('use', item)"><ArrowUpLeft />回填</button>
                <button class="quiet" @click="copy(item)">
                  <Check v-if="copiedId === item.id" /><Copy v-else />{{ copiedId === item.id ? '已复制' : '复制' }}
                </button>
                <button class="icon" :aria-pressed="!!item.pinned" :aria-label="item.pinned ? '取消置顶' : '置顶'" @click="pin(item.id)">
                  <Pin />
                </button>
                <button class="icon" aria-label="删除" @click="remove(item.id)"><Trash2 /></button>
              </div>
            </div>
            <div class="pair">
              <pre>{{ item.source }}</pre>
              <pre class="out">{{ item.output }}</pre>
            </div>
          </div>
        </div>
        <p v-else class="emptyState">{{ query || pinnedOnly ? '没有匹配的记录' : '暂无翻译历史' }}</p>
      </div>
    </article>
  </dialog>
</template>

<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { ArrowUpLeft, Check, Copy, History, Pin, Search, Trash2, X } from 'lucide-vue-next'
import { changeHistory, clearHistory, filterHistory, loadHistory, removeHistory, togglePin, type HistoryEntry } from './history'
import { languages, scenes } from './translate'

defineProps<{ enabled: boolean }>()
const emit = defineEmits<{ close: []; use: [item: HistoryEntry]; enable: []; changed: [count: number] }>()

const dialog = ref<HTMLDialogElement>()
const items = ref<HistoryEntry[]>([])
const query = ref('')
const pinnedOnly = ref(false)
const confirming = ref(false)
const copiedId = ref('')
let clearTimer = 0
let copyTimer = 0

const hasPinned = computed(() => items.value.some(i => i.pinned))
const visible = computed(() => filterHistory(items.value, query.value, pinnedOnly.value))

const refresh = () => {
  items.value = loadHistory()
  emit('changed', items.value.length)
}

const close = () => dialog.value?.close()

const problem = ref('')
const applyChange = async (change: () => HistoryEntry[]) => {
  const next = await changeHistory(change)
  problem.value = next ? '' : '历史记录未保存，请检查本地存储空间'
  if (next) {
    items.value = next
    emit('changed', next.length)
  }
}
const pin = (id: string) => applyChange(() => togglePin(id))
const remove = (id: string) => applyChange(() => removeHistory(id))

const clear = () => {
  if (!confirming.value) {
    confirming.value = true
    window.clearTimeout(clearTimer)
    clearTimer = window.setTimeout(() => { confirming.value = false }, 3000)
    return
  }
  confirming.value = false
  applyChange(() => clearHistory(hasPinned.value))
}

const copy = async (item: HistoryEntry) => {
  try {
    await navigator.clipboard.writeText(item.output)
    copiedId.value = item.id
    window.clearTimeout(copyTimer)
    copyTimer = window.setTimeout(() => { copiedId.value = '' }, 1600)
  } catch { /* ignore */ }
}

const formatTime = (ts: number) => {
  const d = new Date(ts)
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${d.getMonth() + 1}/${d.getDate()} ${pad(d.getHours())}:${pad(d.getMinutes())}`
}

const onStorage = (e: StorageEvent) => { if (e.key === 'history') refresh() }

onMounted(() => {
  refresh()
  dialog.value?.showModal()
  window.addEventListener('storage', onStorage)
})

onUnmounted(() => {
  window.removeEventListener('storage', onStorage)
  window.clearTimeout(clearTimer)
  window.clearTimeout(copyTimer)
})
</script>

<style scoped>
.historyDialog { width: min(820px, 94vw); max-height: 86vh; }
.body { display: flex; flex-direction: column; gap: 12px; min-height: 0; max-height: 72vh; }
.banner {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  padding: 10px 14px; border-radius: 10px; background: var(--tint); color: var(--caramel); font-size: 13px;
}
.toolbar { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.search {
  flex: 1; min-width: 180px; display: flex; align-items: center; gap: 8px;
  height: 36px; padding: 0 12px; border-radius: 9px; border: 1px solid var(--line); background: var(--control);
}
.search input { flex: 1; border: 0; background: transparent; outline: none; min-width: 0; }
.filterGroup { display: inline-flex; border: 1px solid var(--line); border-radius: 9px; background: var(--control); }
.filterGroup button { height: 34px; padding: 0 12px; font-size: 13px; }
.filterGroup button[aria-pressed=true] { background: var(--tint); color: var(--caramel); font-weight: 600; }
.dangerBtn { color: var(--danger); }
.list { display: flex; flex-direction: column; gap: 10px; overflow: auto; padding-right: 2px; }
.entry {
  border: 1px solid var(--line); border-radius: 12px; padding: 10px 12px; background: var(--control);
  display: flex; flex-direction: column; gap: 8px;
}
.entry.pinned { border-color: var(--caramel); }
.meta { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.meta time { font-size: 12px; color: var(--muted); margin-left: 4px; }
.pill { font-size: 11px; padding: 2px 7px; border-radius: 9px; background: var(--hover); color: var(--secondary); }
.actions { margin-left: auto; display: inline-flex; align-items: center; gap: 2px; }
.actions .quiet { height: 28px; padding: 0 8px; font-size: 12px; }
.actions .icon { width: 28px; height: 28px; }
.actions .icon[aria-pressed=true] { color: var(--caramel); background: var(--tint); }
.pair { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
.pair pre {
  margin: 0; padding: 8px 10px; border-radius: 8px; background: var(--code-bg);
  font-family: inherit; font-size: 13px; line-height: 1.5;
  white-space: pre-wrap; overflow-wrap: anywhere; max-height: 110px; overflow: auto; user-select: text;
}
.pair pre.out { background: var(--paper); border: 1px solid var(--rule); }
.emptyState { text-align: center; color: var(--muted); padding: 36px 0; }
@media (max-width: 680px) { .pair { grid-template-columns: 1fr; } }
</style>
