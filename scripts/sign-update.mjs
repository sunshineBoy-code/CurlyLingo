import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'

const read = path => readFileSync(path, 'utf8').trim()
const { version, productName, plugins } = JSON.parse(read('src-tauri/tauri.conf.json'))
const cargoVersion = read('src-tauri/Cargo.toml').match(/^version\s*=\s*"([^"]+)"/m)?.[1]
if (version !== JSON.parse(read('package.json')).version || version !== cargoVersion) {
  throw new Error('请先统一前端、Tauri 和 Cargo 版本号')
}
const key = process.env.TAURI_SIGNING_PRIVATE_KEY_PATH || join(homedir(), '.tauri', 'CurlyLingo', 'updater.key')
if (read(key + '.pub') !== plugins.updater.pubkey) {
  throw new Error('签名公钥与应用内置公钥不匹配')
}

const build = 'src-tauri/target/x86_64-pc-windows-msvc/release'
const folder = join('release', 'CurlyLingo', 'Capsule-' + version)
const file = 'CurlyLingo_' + version + '_x64-setup.exe'
const installer = join(folder, file)
mkdirSync(folder, { recursive: true })
copyFileSync(join(build, 'bundle', 'nsis', productName + '_' + version + '_x64-setup.exe'), installer)
const result = spawnSync(process.execPath, [
  'node_modules/@tauri-apps/cli/tauri.js', 'signer', 'sign',
  '--private-key-path', key, '--app-version', version, installer,
], { windowsHide: true, stdio: ['ignore', 'ignore', 'inherit'] })
if (result.error) throw result.error
if (result.status !== 0) throw new Error('安装包签名失败')

const signature = read(installer + '.sig')
const url = 'https://github.com/sunshineBoy-code/CurlyLingo/releases/download/' + version + '/' + file
const manifest = { version, platforms: { 'windows-x86_64': { url, signature } } }
writeFileSync(join(folder, 'latest.json'), JSON.stringify(manifest, null, 2) + '\n')
const sha256 = createHash('sha256').update(readFileSync(installer)).digest('hex')
writeFileSync(join(folder, 'SHA256SUMS.txt'), sha256 + '  ' + file + '\n')
copyFileSync(join(build, 'curlylingo.exe'), join(folder, 'CurlyLingo.exe'))
for (const name of ['LICENSE', 'THIRD-PARTY-NOTICES.txt']) copyFileSync(name, join(folder, name))
console.log('本地更新文件已生成', folder)
