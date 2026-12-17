import { Channel, invoke } from '@tauri-apps/api/core'
import { ref } from 'vue'
import { annotate, polishResult, toolPrompt, type Tool } from './developer'
import type { Stage } from './capsule'
import type { Result } from './translate'

export const makePrompt = (rules: Record<string,string>, tool: Tool, language: string, dialect: string, style: string, tone: string) => {
  const rule = rules['dev_' + tool]?.replaceAll('{{targetLanguage}}', tool === 'polish' ? '英语' : language)
  return (rule ? '风格偏好：' + rule + '\n以下任务和格式约束优先：\n' : '') + toolPrompt(tool,language,dialect,style,tone)
}

export const useGeneration = () => {
  const partial = ref('')
  const run = async <T>(cmd: string, args: object, stream: boolean) => {
    let live = true
    const onDelta = new Channel<string>(chunk => { if (live) partial.value += chunk })
    try { return await invoke<T>(cmd, { ...args, stream, onDelta }) }
    finally { live = false; partial.value = '' }
  }
  const translate = (req: object, stream: boolean, stage: (s: Stage) => void) =>
    run<Result>('translate', { req, onStage: new Channel<Stage>(stage) }, stream)
  const generate = (input: string, prompt: string, stream: boolean) => run<string>('generate', { input, prompt }, stream)
  const execute = async (tool: Tool, source: string, prompt: string, stream: boolean, dialect = '', style = '') => {
    const input = tool === 'comment' ? JSON.stringify(source.split('\n')) : source
    const reply = await generate(input, prompt, stream && (tool === 'pr' || tool === 'error'))
    return tool === 'comment' ? annotate(source,reply,dialect,style)
      : tool === 'polish' ? polishResult(reply) : { text: reply }
  }
  return { partial, translate, generate, execute }
}
