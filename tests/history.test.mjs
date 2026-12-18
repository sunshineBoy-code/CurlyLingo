import test from 'node:test'
import assert from 'node:assert/strict'
import { addHistory, changeHistory, clearHistory, filterHistory, loadHistory, removeHistory, togglePin } from '../src/history.ts'

test('dedup updates metadata and distinguishes source languages', () => {
  const store = memoryStorage()
  const item = { source: 'Test', output: '测试', scene: 'text', target: 'zh', mode: 'smart', from: 'main' }
  addHistory(item, 10, store)
  const latest = addHistory({ ...item, mode: 'fast', from: 'quick', sourceLang: 'auto' }, 10, store)
  assert.equal(latest.length, 1)
  assert.equal(latest[0].from, 'quick')
  assert.equal(latest[0].mode, 'fast')
  assert.equal(addHistory({ ...item, sourceLang: 'de' }, 10, store).length, 2)
})

test('storage errors stay inside the shared history lock', async () => {
  const calls = []
  const locks = { request: (key, work) => { calls.push(key); return work() } }
  assert.equal(await changeHistory(() => { throw Error('quota') }, locks), null)
  assert.deepEqual(calls, ['curlylingo-history'])
})

const memoryStorage = () => {
  const data = new Map()
  return {
    getItem: (k) => data.get(k) ?? null,
    setItem: (k, v) => data.set(k, String(v)),
  }
}

test('addHistory deduplicates consecutive identical entries and respects max limit while keeping pinned', () => {
  const store = memoryStorage()
  addHistory({ source: 'Hello', output: '你好', scene: 'text', target: 'zh', mode: 'smart' }, 2, store)
  addHistory({ source: 'Hello', output: '你好', scene: 'text', target: 'zh', mode: 'smart' }, 2, store)
  assert.equal(loadHistory(store).length, 1)

  const pinnedId = loadHistory(store)[0].id
  togglePin(pinnedId, store)

  addHistory({ source: 'One', output: '一', scene: 'text', target: 'zh', mode: 'smart' }, 2, store)
  addHistory({ source: 'Two', output: '二', scene: 'text', target: 'zh', mode: 'smart' }, 2, store)
  addHistory({ source: 'Three', output: '三', scene: 'text', target: 'zh', mode: 'smart' }, 2, store)

  const items = loadHistory(store)
  assert.equal(items.length, 3) // 1 pinned + 2 newest unpinned
  assert.ok(items.some(i => i.id === pinnedId && i.pinned))
  assert.ok(items.some(i => i.source === 'Three'))
  assert.ok(items.some(i => i.source === 'Two'))
  assert.ok(!items.some(i => i.source === 'One'))
})

test('filterHistory searches source and output, prioritizes pinned items, and clearHistory can preserve pinned', () => {
  const store = memoryStorage()
  addHistory({ source: 'git status', output: '查看状态', scene: 'docs', target: 'zh', mode: 'smart' }, 10, store)
  addHistory({ source: 'TypeError', output: '类型错误', scene: 'error', target: 'zh', mode: 'deep' }, 10, store)
  const first = loadHistory(store).find(i => i.source === 'git status')
  togglePin(first.id, store)

  const all = filterHistory(loadHistory(store), '')
  assert.equal(all[0].source, 'git status')

  const matched = filterHistory(loadHistory(store), '类型')
  assert.equal(matched.length, 1)
  assert.equal(matched[0].source, 'TypeError')

  const pinnedOnly = filterHistory(loadHistory(store), '', true)
  assert.equal(pinnedOnly.length, 1)
  assert.equal(pinnedOnly[0].source, 'git status')

  clearHistory(true, store)
  assert.equal(loadHistory(store).length, 1)

  removeHistory(first.id, store)
  assert.equal(loadHistory(store).length, 0)
})
