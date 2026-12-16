import assert from 'node:assert/strict'
import test from 'node:test'
import { annotate, changedWords, detectCode, polishResult, stylesFor } from '../src/developer.ts'

test('annotations use original line numbers and keep source lines verbatim', () => {
  const source = 'class X {\n  foo() {\n    return 1\n  }\n}\n'
  const reply = JSON.stringify([{ line: 2, comment: '获取值。\n@returns 数字' }, { line: 1, comment: '示例' }])
  const { text, added } = annotate(source, reply, 'TypeScript', 'JSDoc')
  assert.equal(text.split('\n').filter((_, i) => !added.has(i)).join('\n'), source)
  assert.ok(text.includes('  /**\n   * 获取值。\n   * @returns 数字\n   */\n  foo()'))
  assert.equal(annotate('  return x','[{"line":1,"comment":"结果"}]', 'Python','行注释').text, '  # 结果\n  return x')
})

test('reject rewritten source, invalid locations and premature comment terminators', () => {
  for (const reply of ['const x = 0', '[]', '[{"line":2,"comment":"x"}]', '[{"line":1,"comment":"*/ bad()"}]']) {
    assert.throws(() => annotate('const x = 1', reply, 'JavaScript', 'JSDoc'))
  }
})
test('detect common source formats and only offer JSDoc for JS/TS', () => {
  assert.equal(detectCode('function x(a: number) {}'), 'TypeScript')
  assert.equal(detectCode('def foo():\n    pass'), 'Python')
  assert.equal(detectCode('foo()'), '')
  assert.equal(stylesFor('JavaScript')[0], 'JSDoc')
  assert.ok(!stylesFor('Python').includes('JSDoc'))
})
test('polish keeps explanation separate and highlights inserted words without altering punctuation', () => {
  const value = polishResult('```json\n{"text":"Could you review it?","note":"语气更友好"}\n```')
  const words = changedWords('Please review it?', value.text)
  assert.equal(words.map(w => w.text).join(''), 'Could you review it?')
  assert.deepEqual(words.filter(w => w.changed).map(w => w.text), ['Could', 'you'])
  assert.throws(() => polishResult('{"text":""}'))
})
