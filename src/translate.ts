import { invoke } from '@tauri-apps/api/core'

export const translationScenes = {
  auto: '自动识别', text: '技术文本', comment: '代码注释', docs: 'Markdown 文档',
  commit: 'Git Commit', error: '报错信息', api: 'API 文档',
}
export const scenes = {
  ...translationScenes, variable: '变量命名', function: '函数命名',
}
export const languages = {
  zh: '简体中文',
  en: '英语',
  'zh-tw': '繁体中文',
  ja: '日语',
  ko: '韩语',
  fr: '法语',
  de: '德语',
  es: '西班牙语',
  ru: '俄语',
} as const
export type Language = keyof typeof languages
export type Scene = keyof typeof scenes
export type Mode = 'fast' | 'plain' | 'smart' | 'deep'
export type Tab = 'api' | 'project' | 'prompt'
export type CloseAction = 'tray' | 'exit'
export interface Profile {
  id: string
  name: string
  model: string
  baseUrl: string
}
export interface Settings {
  closeAction?: CloseAction
  profiles: Profile[]
  active: string
  context: string
  terms: [string, string][]
}
export interface Info {
  source: Language | null
  scene: Scene
  target: Language
  prompt: string
  protected: boolean
}
export interface Metrics {
  warning: string | null
  cached: boolean; parallel: boolean; prepare: number; analysis: number
  first: number | null; request: number; restore: number
}
export interface Result { text: string; info: Info; metrics: Metrics }

export const fetchSettings = () => invoke<Settings>('settings')
export const saveCloseAction = (action: CloseAction | null) => invoke<Settings>('save_close_action', { action })
export const selectProfile = (id: string) => invoke<Settings>('select_profile', { id })
export const deleteProfile = (id: string) => invoke<Settings>('delete_profile', { id })
export const saveProfile = (profile: Profile, key: string) => invoke<Settings>('save_profile', { profile, key })
export const testProfile = (profile: Profile, key: string, thinking: string) => invoke<void>('test_profile', { profile, key, thinking })
export const listModels = (profile: Profile, key: string) => invoke<string[]>('list_models', { profile, key })
export const saveProject = (context: string, terms: Settings['terms']) => invoke<Settings>('save_project', { context, terms })
