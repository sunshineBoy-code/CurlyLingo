import test from 'node:test'
import assert from 'node:assert/strict'
import { builtin, importTemplates, rulesFor } from '../src/prompts.ts'

test('imported templates remain inactive until selected and cannot overwrite built-ins', () => {
  const [copy] = importTemplates([{id:'docs',scope:'docs',name:'测试',body:'custom',key:'ignored'}])
  const config = { smart:true, templates:[...builtin(),copy], active:{} }
  assert.notEqual(copy.id,'docs')
  assert.ok(!('key' in copy))
  const defaults = rulesFor(config)
  assert.notEqual(defaults.docs,copy.body)
  config.active.docs = copy.id
  assert.deepEqual(rulesFor(config),{...defaults,docs:'custom'})
  config.smart = false
  assert.deepEqual(rulesFor(config),{})
})

test('reject malformed templates before any import', () => {
  for (const invalid of [null,{},[],[{scope:'__proto__',name:'a',body:'b'}],[...builtin(),{scope:'text',name:'a',body:' '}]]) {
    assert.throws(() => importTemplates(invalid))
  }
})
