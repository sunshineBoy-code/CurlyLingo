export const presets = {
  docs: ['技术文档翻译','按开发者阅读习惯组织说明，将术语统一为 {{targetLanguage}}，保留 Markdown 结构。'],
  text: ['技术文本翻译','准确表达技术概念，优先使用自然简洁的短句。'],
  commit: ['Git 提交翻译','突出变更目的，保留作用域和关联编号。'],
  comment: ['注释翻译','简要说明代码意图，保持参数名和类型不变。'],
  error: ['报错翻译','准确区分异常原因和调用位置，保留错误码。'],
  api: ['API 文档翻译','保留字段名、枚举值与请求示例。'],
  dev_comment: ['代码注释生成','解释设计意图和边界条件，不重复描述代码。'],
  dev_pr: ['PR 描述生成','先说明用户可见变化，再列出验证方法和风险。'],
  dev_error: ['报错解释','优先定位首个相关堆栈帧，按可能性列出可验证的假设。'],
  dev_polish: ['英文润色','使用自然的开发者英语，避免改变承诺和技术细节。'],
}
export type Scope = keyof typeof presets
export type Template = { id: string; scope: Scope; name: string; body: string }
export const builtin = () => (Object.keys(presets) as Scope[]).map(scope => ({
  id: scope as string, scope, name: presets[scope][0], body: presets[scope][1],
}))
export const rulesFor = (config: { smart: boolean; templates: Template[]; active: Record<string,string> }) => {
  const rules: Record<string,string> = {}
  if (config.smart) for (const t of config.templates) {
    if ((config.active[t.scope] ?? t.scope) === t.id) rules[t.scope] = t.body
  }
  return rules
}
export const importTemplates = (data: unknown): Template[] => {
  if (!Array.isArray(data) || !data.length || data.length > 100) throw '请导入 1–100 个模板'
  return data.map(item => {
    if (typeof item?.scope !== 'string' || !Object.hasOwn(presets,item.scope)
      || typeof item.name !== 'string' || !item.name.trim() || item.name.length > 64
      || typeof item.body !== 'string' || !item.body.trim() || item.body.length > 12000) throw '模板格式无效'
    return { id: crypto.randomUUID(), scope: item.scope, name: item.name, body: item.body }
  })
}
