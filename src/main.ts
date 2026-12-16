import { createApp } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import './style.css'

// Keep each import in its own branch so Vite preloads the matching scoped CSS.
const label = getCurrentWindow().label
if (label === 'quick') {
  document.documentElement.classList.add('floating')
  import('./Quick.vue').then(({ default: Quick }) => createApp(Quick).mount('#app'))
} else if (label === 'capsule') {
  document.documentElement.classList.add('floating')
  import('./Capsule.vue').then(({ default: Capsule }) => createApp(Capsule).mount('#app'))
} else {
  import('./App.vue').then(({ default: App }) => createApp(App).mount('#app'))
}
