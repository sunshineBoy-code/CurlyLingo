import assert from 'node:assert/strict'
import test from 'node:test'
import { previewBlocks } from '../src/markdown.ts'

const content = block => block.parts.map(part => part.text).join('')

test('preview tokens map to the original textarea offsets, including emoji and fenced code', () => {
  const text = '# 🐶 安装\n\n调用 `getUser()` 获取用户。\n\n```ts\nconst user = await getUser(id)\n```\n\n## 权限'
  const blocks = previewBlocks(text)
  assert.deepEqual(blocks.map(b => b.kind), ['heading', 'line', 'code', 'subheading'])
  assert.equal(content(blocks[1]), '调用 getUser() 获取用户。')
  assert.equal(content(blocks[2]), 'const user = await getUser(id)')
  for (const { parts } of blocks) {
    for (const { start, text: token } of parts) {
      assert.equal(text.slice(start, start + token.length), token)
    }
  }
})

test('only a matching fence closes code and code contents remain literal', () => {
  const code = '# Example\n```\n~~~\n<img src="x">\n`foo`'
  const blocks = previewBlocks('````md\n' + code + '\n````\n# End')
  assert.equal(blocks.length, 2)
  assert.equal(content(blocks[0]), code)
  assert.equal(content(blocks[1]), '# End')
})

test('empty and unfinished fences never hide the source text', () => {
  for (const text of ['```', '~~~ts\n~~~', '```ts\nconst x = 1']) {
    assert.equal(content(previewBlocks(text)[0]), text)
  }
})
