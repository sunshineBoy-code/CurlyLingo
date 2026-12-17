# 译小卷 · CurlyLingo

译小卷（原名 DevTranslate）是面向开发者的 Windows 中英翻译工具。粘贴 README、代码注释、Git 提交信息或报错，译小卷会识别场景、保护代码格式，再通过你选择的 OpenAI 兼容接口翻译。

[下载 Windows x64 安装包](https://github.com/sunshineBoy-code/CurlyLingo/releases/download/1.3.0/CurlyLingo_1.3.0_x64-setup.exe) · [全部版本与校验文件](https://github.com/sunshineBoy-code/CurlyLingo/releases) · [反馈问题](https://github.com/sunshineBoy-code/CurlyLingo/issues) · [MIT 许可](LICENSE)

![译小卷翻译 Markdown 文档，保留标题层级、行内代码和 TypeScript 代码块](docs/preview.png)

*截图使用模拟接口，展示格式保护效果。实际译文取决于所选模型。*

## 安装与首次翻译

旧版安装包仍以 DevTranslate 命名。译小卷在 Windows 中有独立的安装项，沿用旧版的接口、凭据和术语表。卸载任一版本时，如需保留这些配置，请勿勾选删除应用数据。

1. 从 [Releases](https://github.com/sunshineBoy-code/CurlyLingo/releases/latest) 下载以 `x64-setup.exe` 结尾的安装包，在 Windows x64 上运行。安装程序按当前用户安装。若缺少 Microsoft Edge WebView2 运行时，安装时需要联网下载。
2. 打开「设置中心」→「AI 接口」→「接口设置」，填写服务商提供的 Base URL 和 API Key。远程地址使用 HTTPS，例如 `https://api.openai.com/v1`，无需添加 `/models` 或 `/chat/completions`。
3. 点击「拉取模型」，搜索并选择支持 Chat Completions 的对话模型。服务商未提供模型列表时，可以直接填写模型 ID。
4. 点击「测试连接」，成功后选择「保存并使用」。测试会向所选接口发送一次简短请求，可能产生费用。
5. 在左侧粘贴原文，按 **Ctrl + Enter** 翻译。点击「复制」取得译文，也可用中间的交换按钮反向翻译。

应用不附带模型或 API Key。可以保存多组接口，在主窗口左下角切换。

## 开发工具

点击标题栏的「开发工具」，选择工具并粘贴内容，按 **Ctrl + Enter** 生成结果。四个工具共用左下角选中的 AI 接口，每次生成请求一次。可在提交前查看提示词，生成中可从主窗口或悬浮球取消。

| 工具 | 用法 |
|---|---|
| 代码注释 | 检查自动识别的编程语言，必要时手动选择。模型返回注释和插入行号，应用在本地插入并高亮新增行。JavaScript 和 TypeScript 可选 JSDoc。请核对插入位置，尤其是跨行字符串和续行。 |
| PR 描述 | 粘贴变更摘要、提交记录或 Git diff，可附测试结果。支持预览和查看源码，复制时保留 Markdown。 |
| 报错解释 | 粘贴错误日志和相关代码，查看可能原因和排查建议。 |
| 英文润色 | 可选友好、正式或简洁语气。右侧展示改动和中文说明，复制时只复制润色后的英文。 |

切换工具时各自保留草稿，退出应用后清空。开发工具会把**完整输入**（包括代码）发送给当前接口，不附加项目背景和术语表。请先移除密钥、敏感代码和日志中的个人信息。

## 阅读与编辑

默认界面为奶油浅色。点击标题栏的太阳或月亮图标可以切换浅色和深色，应用会在本机记住选择。

翻译 Markdown 文档后，左右两栏会突出标题、行内代码和代码块。点击左侧原文可回到对应位置编辑，点击左下角的「源码」或「预览」可同时切换两栏。右上角的「复制」始终复制完整译文，保留 Markdown 标记。原文和译文合计超过 10 万字符时，应用直接显示源码，减少长文档的渲染开销。

## 智能提示词与流式输出

在「设置中心 → 提示词管理」预览原文匹配的场景、方向和术语数量。智能翻译、深度翻译和开发工具会按场景选用模板。普通翻译和变量、函数命名保留原来的规则。关闭智能匹配后停用附加模板，保留基础指令与格式校验。

- 编辑内置模板或为某个场景新建模板。用 `{{targetLanguage}}` 代表目标语言。每个场景选用一个模板。
- 点击「AI 一键优化」会将模板、场景和优化要求发送到当前模型。对照高亮结果，依次点击「应用到模板」「保存并选用」「保存设置」。测试模板会发送测试输入并可能产生费用。
- JSON 导出仅包含模板。导入时生成副本，检查内容后再启用。模板保存在本机，请勿写入密钥。
- 默认开启流式输出。单行无占位符的文本翻译、PR 描述、报错解释与提示词优化可逐段显示。多行翻译、含占位符的译文、命名、注释和英文润色在完整校验后显示。接口直接返回普通 JSON 时会显示完整结果，若接口拒绝流式请求，请在提示词管理关闭流式输出。

## 设置中心与快捷翻译

在「设置中心」→「全局快捷键」点击组合键，再按下新组合并保存。可使用 Ctrl 或 Alt 搭配字母、数字、空格或 F1–F12，也可加 Shift。按 Esc 取消录入。如果组合已被其他程序占用，请更换组合，或关闭全局快捷键。

| 默认组合 | 功能 |
| --- | --- |
| Alt + Space | 唤起主窗口 |
| Alt + Q | 翻译当前选中的文字 |
| Alt + W | 翻译剪贴板文本 |
| Alt + B | 显示或隐藏悬浮球 |
| Alt + E | 打开划词 AI 菜单 |

按 Alt + E 后先在本机预览选区，再选择翻译、润色、代码注释、报错解释或 PR 描述。开发工具会向当前接口发送完整选区，提交前请移除敏感内容。按 Esc 关闭。若已自定义占用 Alt + E，请在全局快捷键中查看分配的组合键。

选中文字后按 Alt + Q，译文会出现在鼠标附近。可以调整语言方向、复制、置顶或查看全文。独立卡片不会覆盖主窗口的草稿。只有兼容的可编辑选区才支持「替换原文」，替换前会重新核对窗口和选中文字。部分应用未通过 Windows 辅助功能接口提供选区，遇到这种情况可手动复制后按 Alt + W。

快捷翻译仅在触发时读取选区或剪贴板，单次最多 32000 个 UTF-16 代码单元。内容会发送到所选 AI 接口，请避免敏感信息。可以在「划词翻译」调整目标语言、默认置顶和替换权限，在「翻译偏好」选择默认翻译模式。

## 桌面悬浮球

标题栏的「悬浮球」控制显示和隐藏，应用会记住你的选择。拖动泰迪头像可以移动悬浮球，单击头像返回主窗口，右键可选择翻译剪贴板、打开主窗口、贴边隐藏或隐藏悬浮球。贴边后移入鼠标即可展开，拖动头像可解除贴边。主窗口最小化到任务栏或系统托盘后，悬浮球仍可显示进度。

可在「设置中心」→「悬浮球」预览大小（40–88 px）、不透明度（30%–100%）和动效，设置结果自动收起时间（0–30 秒，0 表示不自动收起）。点击「保存设置」应用修改。

翻译时，悬浮球展开为胶囊，显示当前阶段和用时。深度翻译会依次显示「分析语境 1/2」和「正在翻译 2/2」。点击右侧停止按钮可取消任务。完成后会短暂显示两行译文预览，「复制译文」会复制全文，「查看全文」会打开主窗口。屏幕共享时如需避免显示预览，可提前关闭悬浮球。

## 系统托盘与退出

运行时，Windows 右下角的系统托盘会显示译小卷图标。如果没有看到，请展开隐藏图标。单击图标可恢复主窗口，右键菜单可直接退出程序。

首次点击主窗口的 **×** 或按 **Alt + F4**，可以选择「最小化到系统托盘」或「退出程序」。最小化到托盘会保留当前内容并继续翻译，退出会结束任务并关闭悬浮球。标题栏的 **－** 仍然最小化到任务栏。

「记住我的选择」默认勾选，取消勾选后每次关闭都会询问。要更改选择，右键单击托盘图标并选择「关闭行为设置」，也可以右键单击主窗口的 **×**。选择「每次询问」并保存即可恢复提示。

## 软件更新

点击标题栏的「更新」→「检查更新」，可以查看 GitHub 上是否有更高版本的正式版。发现新版后可选择「下载更新」，签名和版本校验通过后再点击「安装并重启」。安装前请复制需要保留的内容。

自动更新默认关闭。勾选后，应用会在下次启动时检查并下载更新。只有编辑区为空、没有翻译任务且未打开设置时，才会开始 10 秒的安装倒计时。点击「稍后」可取消本次自动安装。便携版使用更新功能时，会将新版安装到当前 Windows 用户。

## 如何翻译开发项目中的文本

| 模式 | 处理方式 | 每次翻译的请求数 |
| --- | --- | --- |
| 普通翻译 | 使用基础中英翻译指令 | 1 |
| 智能翻译（默认） | 在本机识别场景，组装对应的系统提示词 | 1 |
| 深度翻译 | 先请模型分析术语和歧义，再结合建议翻译 | 2 |

**场景识别**支持技术文本、代码注释、Markdown 文档、Git Commit、报错信息和 API 文档。识别有误时可手动指定场景和语言方向。点击「查看提示词」可查看翻译阶段的系统指令。

**格式保护**会分离识别出的代码块、行内代码、链接地址、标识符和模板变量，翻译后再还原。只有受保护内容时会原样返回，不请求模型。如果模型修改了占位符或行数，程序会拦截结果。建议将代码放进 Markdown 围栏或反引号中。

例如，翻译一条 Git 提交信息时，提交前缀和标识符会保留。

```text
fix(auth): 修复 refreshToken 过期后重复请求的问题
fix(auth): prevent duplicate requests after refreshToken expires
```

**项目术语**支持填写项目背景和双向术语表。每行一组，例如

```text
租户 = tenant
工作区 = workspace
权限 = permission
```

**命名建议**需要手动选择「变量命名」或「函数命名」。输入用途描述后，可生成一个英文驼峰标识符，例如「获取当前用户权限」可生成 `getCurrentUserPermissions`。

## 数据与隐私

- 普通文本翻译会将待翻译片段、项目背景和匹配到的术语发送到所选接口。命名模式会发送完整的输入描述。格式识别有局限，请先移除密钥、口令和敏感源码。
- API Key 存放在 Windows 凭据管理器中。切换到新的接口地址后需要重新填写密钥。
- 接口信息、项目背景、术语表和关闭偏好保存在 `%APPDATA%\app.devtranslate.desktop\settings.json`。应用不保存翻译历史。
- 检查更新会访问 GitHub 的公开发布信息，不会发送翻译内容或 API Key。
- 取消翻译会停止客户端等待。服务商可能继续处理已收到的请求。

## 从源码构建

前端使用 Vue 3、TypeScript 和 Vite，桌面端使用 Tauri 2 和 Rust。开发环境需要 Node.js 22、pnpm 10、Rust stable 的 x64 MSVC 工具链、Visual Studio C++ 构建工具、Windows SDK 和 WebView2。详细要求见 [Tauri Windows 开发环境](https://v2.tauri.app/start/prerequisites/#windows)。

在配置好 MSVC 的 PowerShell 中运行以下命令。

```powershell
git clone https://github.com/sunshineBoy-code/CurlyLingo.git
cd CurlyLingo
rustup toolchain install stable-x86_64-pc-windows-msvc
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-msvc'
pnpm install --frozen-lockfile
pnpm tauri dev
```

| 目标 | 在仓库根目录执行 |
| --- | --- |
| 前端类型检查与构建 | `pnpm build` |
| Markdown 预览测试 | `node --experimental-strip-types --test tests/markdown.test.mjs` |
| Rust 测试 | `cd src-tauri` 后执行 `cargo test --release --locked`，完成后返回仓库根目录 |
| 单文件便携版 | `pnpm run package --target x86_64-pc-windows-msvc` |
| Windows x64 安装包 | `pnpm run installer` |
| 为刚构建的安装包签名并生成更新清单 | `pnpm run sign:update` |

可执行文件位于 `src-tauri/target/x86_64-pc-windows-msvc/release/curlylingo.exe`，安装包位于同目录的 `bundle/nsis/`。首次构建安装包时，Tauri 会下载 NSIS 工具。

### 发布签名更新

普通构建无需签名私钥。发布者需将 `package.json`、`src-tauri/Cargo.toml` 和 `src-tauri/tauri.conf.json` 中的版本统一为更高的正式版本，依次执行 `pnpm run installer` 和 `pnpm run sign:update`。签名脚本默认读取 `%USERPROFILE%\.tauri\CurlyLingo\updater.key`，也可用 `TAURI_SIGNING_PRIVATE_KEY_PATH` 指定密钥文件。对应的 `.pub` 文件必须和应用内置公钥一致。请离线备份私钥，切勿提交或上传私钥。

脚本只生成本地文件。将 `release/CurlyLingo/Capsule-<版本号>/` 中的 `CurlyLingo_<版本号>_x64-setup.exe`、对应的 `.sig`、`latest.json` 和 `SHA256SUMS.txt` 一起上传到 GitHub Release，标签使用不带 `v` 的版本号，并将其设为最新正式版。更新器会校验来源、安装包签名和签名绑定的版本号。已有同版本的客户端不会触发更新。

## 贡献与许可

欢迎通过 [Issues](https://github.com/sunshineBoy-code/CurlyLingo/issues) 提交可复现的问题。请先移除 API Key 和私有项目内容。代码改动请从独立分支向 `main` 提交 Pull Request。

译小卷使用 [MIT 许可证](LICENSE)。第三方组件的版权和许可信息见 [第三方声明](THIRD-PARTY-NOTICES.txt)。
