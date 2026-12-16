// Preview only. Keep the original UTF-16 offsets for clicking back into the textarea.
interface Part { start: number; text: string; tone?: string }
interface Block { start: number; kind: string; spaced: boolean; parts: Part[] }

export const partsFor = (text: string, start: number, code: boolean) => {
  const parts: Part[] = []
  const pattern = code
    ? /\b(?:const|let|var|function|async|await|return|export|import|from|class|if|else|new|def|fn|pub|type|interface)\b|\b[A-Za-z_$][\w$]*(?=\()/g
    : /^#{1,6}(?=[ \t])|(?<!`)`[^`\n]+`(?!`)/g
  let pos = 0
  for (const match of text.matchAll(pattern)) {
    const index = match.index
    if (index > pos) parts.push({ start: start + pos, text: text.slice(pos, index) })
    const value = match[0]
    pos = index + value.length
    if (code) {
      parts.push({ start: start + index, text: value, tone: text[pos] === '(' ? 'call' : 'keyword' })
    } else if (value[0] === '#') {
      parts.push({ start: start + index, text: value, tone: 'marker' })
    } else {
      parts.push({ start: start + index + 1, text: value.slice(1, -1), tone: 'inline' })
    }
  }
  if (pos < text.length) parts.push({ start: start + pos, text: text.slice(pos) })
  return parts
}

// Highlight just headings and code. All content stays in Vue text nodes, including HTML and URLs.
export const previewBlocks = (source: string) => {
  const blocks: Block[] = []
  const lines = source.split('\n')
  let start = 0
  let spaced = false
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const offset = start
    start += line.length + 1
    if (!line.trim()) {
      spaced = blocks.length > 0
      continue
    }
    const fence = /^ {0,3}(`{3,}|~{3,})/.exec(line)?.[1]
    if (fence) {
      const begin = start
      while (++i < lines.length) {
        const closing = /^ {0,3}(`{3,}|~{3,})\s*$/.exec(lines[i])?.[1]
        if (closing?.startsWith(fence)) break
        start += lines[i].length + 1
      }
      // Keep incomplete or empty fences visible, even if the document is just a delimiter.
      const hasBody = i < lines.length && start > begin + 1
      const codeStart = hasBody ? begin : offset
      const end = !hasBody && i < lines.length ? start + lines[i].length : start - 1
      const body = source.slice(codeStart, end)
      blocks.push({ start: offset, kind: 'code', spaced, parts: partsFor(body, codeStart, true) })
      if (i < lines.length) start += lines[i].length + 1
    } else {
      const heading = /^(#{1,6})[ \t]/.exec(line)?.[1]
      const kind = heading === '#' ? 'heading' : heading ? 'subheading' : 'line'
      blocks.push({ start: offset, kind, spaced, parts: partsFor(line, offset, false) })
    }
    spaced = false
  }
  return blocks
}
