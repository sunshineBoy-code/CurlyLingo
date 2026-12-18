import { Channel, invoke } from '@tauri-apps/api/core'
import { ref } from 'vue'
import { annotate, polishResult, toolPrompt, type Tool } from './developer'
import type { Stage } from './capsule'
import { loadPreferences } from './preferences'
import type { Result } from './translate'

export const makePrompt = (rules: Record<string,string>, tool: Tool, language: string, dialect: string, style: string, tone: string) => {
  const rule = rules['dev_' + tool]?.replaceAll('{{targetLanguage}}', tool === 'polish' ? '英语' : language)
  return (rule ? '风格偏好：' + rule + '\n以下任务和格式约束优先：\n' : '') + toolPrompt(tool,language,dialect,style,tone)
}

export const routeFor = (scene: string, mode: string) =>
  scene === 'variable' || scene === 'function' ? scene : mode

export const useGeneration = (preview = false) => {
  const options = (scope: string, refresh = false) => {
    const prefs = loadPreferences()
    return {
      profile: preview ? '' : prefs.routes[scope] || '',
      thinking: prefs.thinking, parallel: !preview && prefs.parallel,
      cache: !preview && prefs.cache, refresh,
    }
  }
  const partial = ref('')
  const run = async <T>(cmd: string, args: object, stream: boolean) => {
    let live = true
    let buffer = ''
    let frame = 0
    const onDelta = new Channel<string>(chunk => {
      if (!live) return
      buffer += chunk
      if (!frame) frame = requestAnimationFrame(() => {
        partial.value += buffer
        buffer = ''
        frame = 0
      })
    })
    try { return await invoke<T>(cmd, { ...args, stream, onDelta }) }
    finally { live = false; cancelAnimationFrame(frame); partial.value = '' }
  }
  const translate = <T extends {scene: string; mode: string}>(req: T, stream: boolean, stage: (s: Stage) => void, refresh = false) =>
    run<Result>('translate', { req, options: options(routeFor(req.scene, req.mode), refresh), onStage: new Channel<Stage>(stage) }, stream)
  const generate = (input: string, prompt: string, stream: boolean, scope = '') => run<string>('generate', { input, prompt, options: options(scope) }, stream)
  const execute = async (tool: Tool, source: string, prompt: string, stream: boolean, dialect = '', style = '') => {
    const input = tool === 'comment' ? JSON.stringify(source.split('\n')) : source
    const reply = await generate(input, prompt, stream && (tool === 'pr' || tool === 'error'), tool)
    return tool === 'comment' ? annotate(source,reply,dialect,style)
      : tool === 'polish' ? polishResult(reply) : { text: reply }
  }
  return { partial, translate, generate, execute }
}
