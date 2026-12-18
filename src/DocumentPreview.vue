<template>
  <div class="document" role="region">
    <div v-for="block in blocks" :key="block.start" :class="[block.kind, { spaced: block.spaced }]">
      <span v-for="part in block.parts" :key="part.start" :class="part.tone" :data-start="part.start">{{ part.text }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { previewBlocks } from './markdown'

const props = defineProps<{ text: string; readable?: boolean }>()
const blocks = computed(() => {
  const rows = previewBlocks(props.text)
  if (props.readable) {
    for (const row of rows) {
      const first = row.parts[0]
      if (first?.tone === 'marker') {
        row.parts.shift()
        if (row.parts[0]) row.parts[0].text = row.parts[0].text.trimStart()
      } else if (row.kind === 'line' && first && !first.tone) {
        first.text = first.text.replace(/^[-*] \[([ xX])\] /, (_, check) => check === ' ' ? '☐  ' : '☑  ')
          .replace(/^[-*] /, '•  ')
      }
    }
  }
  return rows
})
</script>

<style scoped>
.document {
  overflow: auto;
  user-select: text;
  white-space: pre-wrap;
  cursor: text;
}
.document > div { content-visibility:auto; contain-intrinsic-block-size:auto 1.65em; }
.spaced { margin-top: 1.35em; }
.heading, .subheading { font-size: 1.28em; font-weight: 700; line-height: 1.45; }
.subheading { font-size: 1.17em; }
.marker { color: var(--caramel); font-family: Consolas, monospace; }
.code, .inline {
  background: var(--code-bg);
  font: .96em/1.65 Consolas, "Microsoft YaHei UI", monospace;
  border-radius: 6px;
}
.inline { color: var(--caramel); padding: .1em .32em; }
.code {
  border: 1px solid var(--rule);
  border-radius: 9px;
  padding: .65em 1.1em;
}
.keyword { color: var(--blue); }
.call { color: var(--caramel); }
@media (max-width: 760px) {
  .editor .document { font-size: 15px; }
  .code { font-size: .89em; }
}
@media (max-height: 630px) {
  .spaced { margin-top: .85em; }
  .code { padding: .45em .65em; }
}
</style>
