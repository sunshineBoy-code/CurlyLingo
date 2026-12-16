<template>
  <div class="document codeView" role="region" tabindex="0">
    <div v-for="(line, index) in lines" :key="index" class="row" :class="{ added: added?.has(index) }">
      <span class="number" aria-hidden="true">{{ index + 1 }}</span>
      <span class="source" :data-start="line.start"><span v-for="part in line.parts" :key="part.start"
        :data-start="part.start" :class="part.tone">{{ part.text }}</span></span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { partsFor } from './markdown'

const props = defineProps<{ text: string; added?: Set<number> }>()
const lines = computed(() => {
  let start = 0
  return props.text.split('\n').map(line => {
    const row = { start, parts: partsFor(line, start, true) }
    start += line.length + 1
    return row
  })
})
</script>

<style scoped>
.codeView { overflow: auto; user-select: text; font: clamp(14px, 1.4vw, 18px)/1.65 Consolas, "Microsoft YaHei UI", monospace; padding-inline: 10px; }
.row { display: flex; }
.number { text-align: right; min-width: 3ch; user-select: none; color: var(--muted); margin-right: 1ch; }
.source { flex: 1; white-space: pre-wrap; padding-inline: .6ch; }
.keyword { color: var(--blue); }
.call { color: var(--caramel); }
.added .source { color: var(--success); background: color-mix(in srgb, var(--success) 10%, transparent); }
</style>
