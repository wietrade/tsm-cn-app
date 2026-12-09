<template>
  <div class="app" :data-theme="isDark ? 'dark' : 'light'">
    <!-- 主容器 -->
    <main class="main">
      <!-- 侧边栏 -->
      <aside class="sidebar">
        <nav class="nav">
          <button
            v-for="item in navItems"
            :key="item.id"
            :class="['nav-item', { active: activeTab === item.id }]"
            @click="activeTab = item.id"
          >
            <span class="icon">{{ item.icon }}</span>
            <span class="label">{{ item.label }}</span>
          </button>
        </nav>
      </aside>

      <!-- 内容区域 -->
      <section class="content">
        <!-- 启动时检测到新版本的提示条 -->
        <div v-if="showUpdateBanner" class="update-banner">
          <span>发现新版本 v{{ appUpdate.latest }}（当前 v{{ appVersion }}）</span>
          <button class="btn-link" @click="openUpdateUrl">前往下载</button>
          <button class="btn-link" @click="updateDismissed = true">忽略</button>
        </div>

        <!-- 配置页面 -->
        <div v-if="activeTab === 'config'" class="page">
          <h2>配置</h2>

          <div class="form-group">
            <label>添加游戏目录</label>
            <div class="version-list">
              <div
                v-for="(row, index) in rows"
                :key="index"
                :class="['version-row', { active: row.key && isActiveKey(row.key) }]"
              >
                <img
                  v-if="versionOf(row.key)"
                  class="version-icon"
                  :src="versionOf(row.key).icon"
                  alt=""
                  @error="$event.target.style.visibility = 'hidden'"
                />
                <div class="version-meta">
                  <span class="version-name">{{ versionOf(row.key) ? versionOf(row.key).name : '未选择' }}</span>
                  <span v-if="versionOf(row.key)" class="version-sub">{{ versionOf(row.key).subtitle }}</span>
                </div>
                <input
                  readonly
                  :value="row.exePath"
                  placeholder="请选择 Wow.exe 或 WowClassic.exe"
                />
                <button @click="pickRowExe(row)" class="btn-primary">浏览</button>
                <div v-if="row.exePath" class="addon-status">
                  <span v-if="addonChecks[row.exePath] && addonChecks[row.exePath].loading" class="addon-loading">检测插件中…</span>
                  <template v-else-if="addonChecks[row.exePath]">
                    <span v-if="!addonChecks[row.exePath].dirExists" class="addon-note">未找到 Interface\AddOns 目录</span>
                    <span
                      v-for="addon in addonChecks[row.exePath].addons"
                      :key="addon.id"
                      :class="['addon-chip', addon.state]"
                      :title="addon.id"
                    >{{ addon.title }}
                      <template v-if="addon.version"> {{ addon.version }}</template>
                      <template v-if="addon.state === 'outdated'"> → 需更新到 {{ addon.latest }}</template>
                      <template v-else-if="addon.state === 'missing'"> 未安装</template>
                      <template v-else-if="addon.state === 'ok'"> · 已最新</template>
                      <template v-else-if="addon.state === 'newer'"> · 版本较新</template>
                      <button
                        v-if="(addon.state === 'outdated' || addon.state === 'missing') && addon.downloadUrl"
                        class="btn-link"
                        :disabled="isAddonUpdating(row.exePath, addon.id)"
                        @click="updateAddon(row, addon)"
                      >{{ isAddonUpdating(row.exePath, addon.id) ? '处理中…' : (addon.state === 'missing' ? '安装' : '更新') }}</button>
                    </span>
                    <span v-if="addonChecks[row.exePath].manifestError" class="addon-note" :title="addonChecks[row.exePath].manifestError">（离线清单）</span>
                    <button class="btn-link" @click="checkAddons(row)">重新检测</button>
                  </template>
                </div>
              </div>
            </div>
            <button class="add-row" @click="addRow">＋ 添加游戏目录</button>
          </div>

          <button @click="saveConfig" class="btn-primary btn-large">保存配置</button>
        </div>

        <!-- 账号页面 -->
        <div v-if="activeTab === 'account'" class="page">
          <h2>账号信息</h2>

          <div v-if="accounts.length > 0" class="account-list">
            <div
              v-for="account in accounts"
              :key="account.id"
              :class="['account-card', { selected: selectedAccount === account.id }]"
              @click="selectedAccount = account.id"
            >
              <div class="account-id">{{ account.id }}</div>
              <div class="account-details">
                <p><strong>服务器键：</strong> {{ account.realm_key }}</p>
                <p><strong>区域键：</strong> {{ account.region_key }}</p>
              </div>
            </div>
          </div>
          <div v-else class="empty-state">
            <p>未找到账号</p>
            <p class="hint">请先进游戏执行一次拍卖行扫描</p>
          </div>
        </div>

        <!-- 同步页面 -->
        <div v-if="activeTab === 'sync'" class="page">
          <h2>同步设置</h2>

          <div class="sync-control">
            <div class="toggle">
              <input
                v-model="config.auto_sync"
                type="checkbox"
                id="auto-sync"
              />
              <label for="auto-sync">启用自动同步</label>
            </div>

            <div v-if="config.auto_sync" class="interval-setting">
              <label>检查间隔（分钟）</label>
              <input
                v-model.number="config.interval"
                type="number"
                min="1"
                max="60"
              />
              <span class="hint">启动时自动拉取行情；每到间隔检查有无新扫描，有就上传；游戏退出后立即上传</span>
            </div>
          </div>

          <div class="sync-status">
            <div class="status-item">
              <span class="label">后台调度器：</span>
              <span :class="['value', { running: schedulerRunning }]">
                {{ schedulerRunning ? '🟢 运行中' : '⚪ 已停止' }}
              </span>
            </div>
            <div class="status-item">
              <span class="label">最后同步时间：</span>
              <span class="value">{{ lastSyncTime || '(未同步)' }}</span>
            </div>
            <div class="status-item">
              <span class="label">下次同步时间：</span>
              <span class="value">{{ nextSyncTime || '(待计算)' }}</span>
            </div>
            <div class="status-item">
              <span class="label">同步状态：</span>
              <span :class="['value', { syncing: isSyncing }]">
                {{ isSyncing ? '同步中...' : '就绪' }}
              </span>
            </div>
          </div>

          <!-- 同步进度条 -->
          <div v-if="isSyncing" class="progress-section">
            <div class="progress-bar">
              <div class="progress-fill" :style="{ width: syncProgress + '%' }"></div>
            </div>
            <div class="progress-text">
              {{ syncProgressMessage }}
            </div>
          </div>

          <!-- 同步统计 -->
          <div v-if="lastSyncResult" class="sync-result">
            <h3>最后同步结果</h3>
            <div class="result-item">
              <span class="label">上传项目：</span>
              <span class="value">{{ lastSyncResult.uploaded }}</span>
            </div>
            <div class="result-item">
              <span class="label">重复：</span>
              <span class="value">{{ lastSyncResult.duplicate }}</span>
            </div>
            <div class="result-item">
              <span class="label">跳过：</span>
              <span class="value">{{ lastSyncResult.skipped }}</span>
            </div>
            <div class="result-item">
              <span class="label">失败：</span>
              <span class="value error">{{ lastSyncResult.failed }}</span>
            </div>
          </div>

          <div class="button-group">
            <button
              @click="startAutoSync"
              :disabled="schedulerRunning"
              class="btn-primary btn-large"
            >
              {{ schedulerRunning ? '已启动自动同步' : '启动自动同步' }}
            </button>

            <button
              @click="stopAutoSync"
              :disabled="!schedulerRunning"
              class="btn-secondary btn-large"
            >
              {{ schedulerRunning ? '停止自动同步' : '已停止' }}
            </button>

            <button
              @click="startSync"
              :disabled="isSyncing"
              class="btn-primary btn-large"
            >
              {{ isSyncing ? '同步中...' : '立即同步' }}
            </button>
          </div>

          <button
            @click="saveConfig"
            class="btn-secondary btn-large"
          >
            保存同步设置
          </button>
        </div>

        <!-- 日志页面 -->
        <div v-if="activeTab === 'logs'" class="page">
          <h2>日志</h2>

          <div class="log-viewer">
            <div class="log-container">
              <div
                v-for="(log, index) in logs"
                :key="index"
                :class="['log-entry', log.level]"
              >
                <span class="time">{{ log.time }}</span>
                <span class="message">{{ log.message }}</span>
              </div>
            </div>
            <button @click="clearLogs" class="btn-secondary">清空日志</button>
          </div>
        </div>

        <!-- 设置页面 -->
        <div v-if="activeTab === 'settings'" class="page">
          <h2>设置</h2>

          <div class="form-group">
            <label>外观</label>
            <div class="segmented">
              <button
                v-for="opt in themeOptions"
                :key="opt.value"
                :class="['seg-btn', { active: (config.theme || 'system') === opt.value }]"
                @click="setTheme(opt.value)"
              >
                {{ opt.label }}
              </button>
            </div>
            <span class="hint">「跟随系统」随 Windows 深色/浅色模式自动切换</span>
          </div>

          <div class="form-group">
            <label>关闭窗口时</label>
            <select class="select" :value="config.close_action || 'exit'" @change="setCloseAction($event.target.value)">
              <option value="exit">退出程序</option>
              <option value="tray">最小化到系统托盘</option>
            </select>
            <span class="hint">选「最小化到系统托盘」时，点 ✕ 只隐藏窗口；左键托盘图标或菜单可重新打开，菜单里也能退出</span>
          </div>

          <div class="form-group">
            <label>版本与更新</label>
            <div class="update-row">
              <span class="settings-meta">
                当前 v{{ appVersion || '—' }}
                <template v-if="appUpdate && appUpdate.latest"> · 最新 v{{ appUpdate.latest }}</template>
              </span>
              <span v-if="appUpdate" :class="['addon-chip', updateChipState]">{{ updateChipText }}</span>
              <button class="btn-secondary" :disabled="updateChecking" @click="checkAppUpdate(true)">
                {{ updateChecking ? '检查中…' : '检查更新' }}
              </button>
              <button v-if="updateDownloadUrl" class="btn-link" @click="openUpdateUrl">打开发布页</button>
            </div>
            <span v-if="appUpdate && appUpdate.error" class="hint">检查失败：{{ appUpdate.error }}</span>
          </div>

          <div class="settings-meta">
            <button @click="saveConfig" class="btn-secondary">保存设置</button>
          </div>
        </div>
      </section>
    </main>

    <!-- 状态栏 -->
    <footer class="footer">
      <span class="status">{{ statusMessage }}</span>
      <span class="version">v{{ appVersion || '—' }}</span>
    </footer>
  </div>
</template>

<script setup>
import { ref, onMounted, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { openUrl } from '@tauri-apps/plugin-opener'
import { listen } from '@tauri-apps/api/event'

const DEFAULTS = {
  wow_dir: '',
  server_url: 'https://api-tsmcn.nowhub.org',
  api_key: '',
  auto_sync: true,
  interval: 5,
  theme: 'system',        // system | light | dark
  close_action: 'exit',   // exit | tray
  game_paths: {},         // 版本 key -> 该版本 Wow.exe / WowClassic.exe 完整路径
}

const activeTab = ref('config')
const config = ref({ ...DEFAULTS })

const themeOptions = [
  { value: 'system', label: '跟随系统' },
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
]

const isDark = ref(false)
const appVersion = ref('')
const appUpdate = ref(null)
const updateChecking = ref(false)
const updateDismissed = ref(false)

const updateDownloadUrl = computed(() => {
  if (!appUpdate.value) return ''
  return appUpdate.value.downloadUrl || appUpdate.value.releaseUrl || ''
})

const showUpdateBanner = computed(() => !updateDismissed.value
  && !!appUpdate.value
  && appUpdate.value.state === 'outdated')

const updateChipState = computed(() => {
  const state = appUpdate.value ? appUpdate.value.state : 'unknown'
  if (state === 'outdated') return 'outdated'
  if (state === 'ok') return 'ok'
  return 'installed'
})

const updateChipText = computed(() => {
  const state = appUpdate.value ? appUpdate.value.state : 'unknown'
  if (state === 'outdated') return '有新版本'
  if (state === 'ok') return '已是最新'
  if (state === 'newer') return '开发版'
  return '未检测'
})

async function checkAppUpdate(manual = false) {
  if (updateChecking.value) return
  updateChecking.value = true
  try {
    const info = await invoke('check_app_update')
    appUpdate.value = info
    if (manual) {
      if (info.state === 'outdated') addLog(`发现新版本 v${info.latest}`, 'warn')
      else if (info.state === 'ok') addLog('已是最新版本', 'success')
      else addLog(`检查更新失败: ${info.error}`, 'error')
    } else if (info.state === 'outdated') {
      addLog(`发现新版本 v${info.latest}（当前 v${info.current}）`, 'warn')
    }
  } catch (error) {
    if (manual) addLog(`检查更新失败: ${error}`, 'error')
  } finally {
    updateChecking.value = false
  }
}

async function openUpdateUrl() {
  const url = updateDownloadUrl.value
  if (!url) return
  try {
    await openUrl(url)
  } catch (error) {
    addLog(`打开链接失败: ${error}`, 'error')
  }
}

const systemDark = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null

function applyTheme() {
  const mode = config.value.theme || 'system'
  isDark.value = mode === 'dark' || (mode === 'system' && !!systemDark && systemDark.matches)
}

// 与 Rust 侧 versions.rs 保持一致；后端可用 list_versions 覆盖
const VERSION_FALLBACK = [
  { key: 'retail', name: '至暗之夜', subtitle: '正式服 - 至暗之夜', folder: '_retail_', exe: 'Wow.exe', icon: 'https://cdn.modus.cool/modus/wow/assets/flavors/midnight.svg' },
  { key: 'classic_era', name: '经典旧世', subtitle: '怀旧服 - 经典旧世', folder: '_classic_era_', exe: 'WowClassic.exe', icon: 'https://cdn.modus.cool/modus/wow/assets/flavors/vanilla.svg' },
  { key: 'classic', name: '熊猫人之谜', subtitle: '怀旧服 - 熊猫人之谜', folder: '_classic_', exe: 'WowClassic.exe', icon: 'https://cdn.modus.cool/modus/wow/assets/flavors/mop.svg' },
  { key: 'classic_titan', name: '泰坦重铸', subtitle: '时光服 - 泰坦重铸', folder: '_classic_titan_', exe: 'WowClassic.exe', icon: 'https://cdn.modus.cool/modus/wow/assets/flavors/titan.svg' },
  { key: 'anniversary', name: '燃烧的远征', subtitle: '周年服 - 燃烧的远征', folder: '_anniversary_', exe: 'WowClassic.exe', icon: 'https://cdn.modus.cool/modus/wow/assets/flavors/tbc.svg' },
  { key: 'forever', name: '魔兽世界无限服', subtitle: '无限服 - 全新冒险', folder: '_forever_', exe: 'Wow.exe', icon: 'https://cdn.modus.cool/modus/wow/assets/flavors/forever.svg' },
]

const gameVersions = ref(VERSION_FALLBACK)
// 每一行 = 一个游戏目录；key 为 null 表示还没选择
const rows = ref([])
// 插件检测结果：exePath -> { loading, dirExists, addons, manifestError }
const addonChecks = ref({})
// 正在更新的插件：`exePath|addonId` -> true
const addonUpdating = ref({})

function versionOf(key) {
  if (!key) return null
  return gameVersions.value.find((item) => item.key === key) || null
}

function dirOf(path) {
  const idx = Math.max(path.lastIndexOf('\\'), path.lastIndexOf('/'))
  return idx > 0 ? path.slice(0, idx) : ''
}

function isActiveKey(key) {
  const exePath = config.value.game_paths && config.value.game_paths[key]
  return !!exePath && !!config.value.wow_dir && config.value.wow_dir === dirOf(exePath)
}

function ensureEmptyRow() {
  if (!rows.value.some((row) => !row.key)) {
    rows.value.push({ key: null, exePath: '' })
  }
}

function syncRowsFromConfig() {
  const paths = config.value.game_paths || {}
  const filled = Object.entries(paths).map(([key, exePath]) => ({ key, exePath }))
  filled.sort((a, b) => {
    const order = gameVersions.value.map((item) => item.key)
    return order.indexOf(a.key) - order.indexOf(b.key)
  })
  rows.value = filled
  ensureEmptyRow()
}

function addRow() {
  rows.value.push({ key: null, exePath: '' })
}

async function checkAddons(row) {
  const exePath = row && row.exePath
  if (!exePath) return
  addonChecks.value = { ...addonChecks.value, [exePath]: { loading: true, addons: [] } }
  try {
    const result = await invoke('check_addons', { exePath })
    addonChecks.value = {
      ...addonChecks.value,
      [exePath]: {
        loading: false,
        dirExists: result.dirExists,
        addons: result.addons || [],
        manifestError: result.manifestError || null,
      },
    }
  } catch (error) {
    addonChecks.value = {
      ...addonChecks.value,
      [exePath]: { loading: false, dirExists: false, addons: [], manifestError: String(error) },
    }
  }
}

function addonUpdateKey(exePath, addonId) {
  return `${exePath}|${addonId}`
}

function isAddonUpdating(exePath, addonId) {
  return !!addonUpdating.value[addonUpdateKey(exePath, addonId)]
}

async function updateAddon(row, addon) {
  const key = addonUpdateKey(row.exePath, addon.id)
  const action = addon.state === 'missing' ? '安装' : '更新'
  addonUpdating.value = { ...addonUpdating.value, [key]: true }
  addLog(`正在${action} ${addon.title} ${addon.latest || ''}…`, 'info')
  try {
    const result = await invoke('update_addon', { exePath: row.exePath, addonId: addon.id })
    addonChecks.value = {
      ...addonChecks.value,
      [row.exePath]: {
        loading: false,
        dirExists: result.dirExists,
        addons: result.addons || [],
        manifestError: result.manifestError || null,
      },
    }
    addLog(`${addon.title} 已${action} ${addon.latest || ''}`, 'success')
  } catch (error) {
    addLog(`${addon.title} ${action}失败: ${error}`, 'error')
  } finally {
    const next = { ...addonUpdating.value }
    delete next[key]
    addonUpdating.value = next
  }
}

async function pickRowExe(row) {
  try {
    const selected = await open({
      multiple: false,
      directory: false,
      title: '选择 Wow.exe 或 WowClassic.exe',
      filters: [{ name: '游戏可执行文件', extensions: ['exe'] }],
    })
    if (!selected) return

    const info = await invoke('detect_version', { exePath: selected })
    const detected = versionOf(info.key)

    row.key = info.key
    row.exePath = selected
    config.value.game_paths = { ...(config.value.game_paths || {}), [info.key]: selected }
    if (!config.value.wow_dir) config.value.wow_dir = info.dir
    await saveConfig()

    addLog(`已添加 ${detected ? detected.name : info.key}: ${info.dir}`, 'success')
    await detectAccounts()
    await checkAddons(row)
  } catch (error) {
    addLog(`选择失败: ${error}`, 'error')
  }
}

const gameDir = ref(null)
const accounts = ref([])
const selectedAccount = ref(null)
const showApiKey = ref(false)
const isSyncing = ref(false)
const lastSyncTime = ref(null)
const lastSyncResult = ref(null)
const syncProgress = ref(0)
const syncProgressMessage = ref('')
const logs = ref([])
const schedulerRunning = ref(false)
const nextSyncTime = ref(null)
const statusMessage = ref('就绪')

const navItems = [
  { id: 'config', label: '配置', icon: '⚙️' },
  { id: 'account', label: '账号', icon: '👤' },
  { id: 'sync', label: '同步', icon: '🔄' },
  { id: 'logs', label: '日志', icon: '📋' },
  { id: 'settings', label: '设置', icon: '🎨' },
]

onMounted(async () => {
  applyTheme()
  if (systemDark && systemDark.addEventListener) {
    systemDark.addEventListener('change', () => {
      if ((config.value.theme || 'system') === 'system') applyTheme()
    })
  }
  try {
    const versions = await invoke('list_versions')
    if (Array.isArray(versions) && versions.length > 0) gameVersions.value = versions
  } catch (error) {
    // 浏览器预览等无 Tauri 环境时使用内置列表
  }
  try {
    appVersion.value = await invoke('app_version')
  } catch (error) {
    appVersion.value = ''
  }
  await loadConfig()
  syncRowsFromConfig()
  await detectGameDir()
  rows.value.filter((row) => row.exePath).forEach((row) => { checkAddons(row) })
  checkAppUpdate()
  registerAutoSyncListeners()
  updateSchedulerStatus()
})

function registerAutoSyncListeners() {
  listen('auto_sync_completed', (event) => {
    const result = event.payload || {}
    lastSyncResult.value = result
    lastSyncTime.value = new Date().toLocaleTimeString('zh-CN', { hour12: false })
    addLog(`✓ 自动同步完成 - 上传: ${result.uploaded}, 重复: ${result.duplicate}, 失败: ${result.failed}`, 'success')
    statusMessage.value = '自动同步完成'
  })
  listen('auto_sync_failed', (event) => {
    addLog(`自动同步提示: ${event.payload}`, 'warn')
  })
  listen('auto_pull_completed', (event) => {
    addLog(`已自动刷新行情数据（${event.payload} 字节）`, 'info')
  })
}

async function setTheme(value) {
  config.value.theme = value
  applyTheme()
  await saveConfig()
}

async function setCloseAction(value) {
  config.value.close_action = value
  await saveConfig()
}

async function loadConfig() {
  try {
    const savedConfig = await invoke('load_config')
    if (savedConfig) {
      config.value = { ...DEFAULTS, ...savedConfig }
      applyTheme()
      addLog('配置已加载', 'info')
    }
  } catch (error) {
    addLog(`加载配置失败: ${error}`, 'error')
  }
}

async function saveConfig() {
  try {
    await invoke('save_config', { config: config.value })
    addLog('配置已保存', 'success')
  } catch (error) {
    addLog(`保存配置失败: ${error}`, 'error')
  }
}

async function browseDirectory() {
  try {
    const selected = await open({
      directory: true,
      title: '选择 World of Warcraft 游戏目录',
    })

    if (selected) {
      config.value.wow_dir = selected
      await detectAccounts()
      addLog(`游戏目录已选择: ${selected}`, 'info')
    }
  } catch (error) {
    addLog(`选择目录失败: ${error}`, 'error')
  }
}

async function detectGameDir() {
  try {
    const dir = await invoke('detect_game_dir')
    if (dir) {
      config.value.wow_dir = dir
      gameDir.value = dir
      await detectAccounts()
      addLog(`自动检测到游戏目录: ${dir}`, 'info')
    }
  } catch (error) {
    addLog(`检测游戏目录失败: ${error}`, 'error')
  }
}

async function detectAccounts() {
  try {
    if (!config.value.wow_dir) return

    const accts = await invoke('detect_accounts', { wowDir: config.value.wow_dir })
    accounts.value = accts

    if (accts.length > 0) {
      selectedAccount.value = accts[0].id
      addLog(`检测到 ${accts.length} 个账号`, 'info')
    } else {
      addLog('未检测到账号', 'warn')
    }
  } catch (error) {
    addLog(`检测账号失败: ${error}`, 'error')
  }
}

async function startSync() {
  if (isSyncing.value) return
  if (!config.value.wow_dir) {
    addLog('请先选择游戏目录', 'warn')
    return
  }

  try {
    isSyncing.value = true
    statusMessage.value = '同步中...'
    syncProgress.value = 0
    addLog('开始同步...', 'info')

    // 阶段 1: 检测账号 (20%)
    syncProgressMessage.value = '检测账号...'
    syncProgress.value = 20
    await new Promise(resolve => setTimeout(resolve, 300))

    // 阶段 2: 安装插件 (40%)
    syncProgressMessage.value = '检查并安装必要插件...'
    syncProgress.value = 40
    addLog('正在检查插件...', 'info')
    await new Promise(resolve => setTimeout(resolve, 500))

    // 阶段 3: 上传数据 (70%)
    syncProgressMessage.value = '上传扫描数据到服务器...'
    syncProgress.value = 70
    addLog('正在上传扫描数据...', 'info')

    const result = await invoke('start_sync', { config: config.value })

    // 阶段 4: 下载数据 (95%)
    syncProgressMessage.value = '下载最新价格数据...'
    syncProgress.value = 95
    addLog('正在下载 AppData.lua...', 'info')
    await new Promise(resolve => setTimeout(resolve, 300))

    // 完成 (100%)
    syncProgress.value = 100
    syncProgressMessage.value = '同步完成！'

    lastSyncTime.value = new Date().toLocaleTimeString()
    lastSyncResult.value = result

    addLog(`✓ 同步完成 - 上传: ${result.uploaded}, 重复: ${result.duplicate}`, 'success')
    statusMessage.value = '同步完成'

    // 2 秒后隐藏进度条
    await new Promise(resolve => setTimeout(resolve, 2000))
    syncProgress.value = 0
  } catch (error) {
    addLog(`❌ 同步失败: ${error}`, 'error')
    statusMessage.value = '同步失败'
    syncProgress.value = 0
  } finally {
    isSyncing.value = false
  }
}

async function startAutoSync() {
  if (!config.value.wow_dir) {
    addLog('请先选择游戏目录', 'warn')
    return
  }

  try {
    addLog('启动后台自动同步...', 'info')
    await invoke('start_auto_sync', { config: config.value })
    schedulerRunning.value = true
    addLog('✓ 后台自动同步已启动', 'success')

    // 定期更新状态
    updateSchedulerStatus()
    setInterval(updateSchedulerStatus, 5000)
  } catch (error) {
    addLog(`❌ 启动自动同步失败: ${error}`, 'error')
  }
}

async function stopAutoSync() {
  try {
    addLog('停止后台自动同步...', 'info')
    await invoke('stop_auto_sync')
    schedulerRunning.value = false
    addLog('✓ 后台自动同步已停止', 'success')
  } catch (error) {
    addLog(`❌ 停止自动同步失败: ${error}`, 'error')
  }
}

async function updateSchedulerStatus() {
  try {
    const status = await invoke('get_scheduler_status')
    schedulerRunning.value = status.is_running
    if (status.last_sync_time) {
      lastSyncTime.value = status.last_sync_time
    }
    if (status.next_sync_time) {
      nextSyncTime.value = status.next_sync_time
    }
  } catch (error) {
    console.error('Failed to update scheduler status:', error)
  }
}

function addLog(message, level = 'info') {
  const time = new Date().toLocaleTimeString()
  logs.value.push({ time, message, level })

  // 保持最多 100 条日志
  if (logs.value.length > 100) {
    logs.value.shift()
  }
}

function clearLogs() {
  logs.value = []
  addLog('日志已清空', 'info')
}
</script>

<style scoped>
* { margin: 0; padding: 0; box-sizing: border-box; }

.app {
  display: flex;
  flex-direction: column;
  height: 100vh;
  background: #f5f5f5;
  font: 13px/1.45 -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
  color: #333;
}

.header { background: #2c3e50; color: #fff; padding: 7px 12px; }
.header-content { display: flex; justify-content: space-between; align-items: center; }
.header h1 { font-size: 14px; font-weight: 600; }
.version { font-size: 11px; opacity: .65; }

.main { display: flex; flex: 1; min-height: 0; }

.sidebar {
  width: 104px;
  flex-shrink: 0;
  background: #fff;
  border-right: 1px solid #e5e5e5;
  overflow-y: auto;
}
.nav { display: flex; flex-direction: column; padding: 4px 0; }
.nav-item {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 10px;
  border: none;
  border-left: 3px solid transparent;
  background: none;
  color: #666;
  font-size: 12.5px;
  text-align: left;
  cursor: pointer;
  transition: background .15s, color .15s;
}
.nav-item:hover { background: #f5f5f5; color: #333; }
.nav-item.active { background: #e3f2fd; color: #1976d2; border-left-color: #1976d2; }
.nav-item .icon { font-size: 13px; }

.content { flex: 1; min-width: 0; display: flex; flex-direction: column; overflow: hidden; padding: 10px 14px; }

.page { flex: 1; min-height: 0; display: flex; flex-direction: column; overflow-y: auto; }
.page h2 { flex-shrink: 0; font-size: 14px; font-weight: 600; margin-bottom: 10px; color: #2c3e50; }

.form-group { margin-bottom: 10px; }
.form-group label { display: block; margin-bottom: 3px; font-size: 12px; font-weight: 500; color: #444; }
.form-group input {
  width: 100%;
  padding: 4px 8px;
  border: 1px solid #d9d9d9;
  border-radius: 3px;
  background: #fff;
  color: #333;
  font-size: 12.5px;
}
.form-group input:focus { outline: none; border-color: #1976d2; box-shadow: 0 0 0 2px rgba(25, 118, 210, .12); }

.input-group { display: flex; gap: 5px; }
.input-group input { flex: 1; min-width: 0; }

.btn-primary, .btn-secondary {
  padding: 4px 12px;
  border: none;
  border-radius: 3px;
  font-size: 12.5px;
  white-space: nowrap;
  cursor: pointer;
  transition: background .15s;
}
.btn-primary { background: #1976d2; color: #fff; }
.btn-primary:hover:not(:disabled) { background: #1565c0; }
.btn-primary:disabled { background: #ccc; cursor: not-allowed; }
.btn-secondary { background: #757575; color: #fff; }
.btn-secondary:hover { background: #616161; }

.btn-icon {
  padding: 4px 7px;
  border: 1px solid #d9d9d9;
  border-radius: 3px;
  background: #f2f2f2;
  font-size: 12px;
  cursor: pointer;
}
.btn-large { width: 100%; padding: 6px; font-weight: 500; }

.hint { display: block; margin-top: 2px; font-size: 11px; color: #888; }

.toggle { display: flex; align-items: center; gap: 6px; margin-bottom: 8px; font-size: 12.5px; }
.toggle input { cursor: pointer; }
.interval-setting { display: flex; align-items: center; gap: 6px; margin: 0 0 10px 14px; font-size: 12.5px; }
.interval-setting input {
  width: 60px;
  padding: 3px 6px;
  border: 1px solid #d9d9d9;
  border-radius: 3px;
  font-size: 12.5px;
}

.account-list { display: flex; flex-direction: column; gap: 6px; }
.account-card {
  padding: 7px 9px;
  border: 1px solid #e0e0e0;
  border-radius: 3px;
  cursor: pointer;
  transition: border-color .15s, background .15s;
}
.account-card:hover { border-color: #1976d2; }
.account-card.selected { background: #e3f2fd; border-color: #1976d2; }
.account-id { margin-bottom: 2px; font-size: 12.5px; font-weight: 500; }
.account-details p { margin: 1px 0; font-size: 11.5px; color: #777; }

.empty-state { padding: 18px 8px; text-align: center; font-size: 12.5px; color: #999; }
.empty-state .hint { margin-top: 4px; }

.sync-control { margin-bottom: 10px; }
.sync-status {
  margin: 8px 0;
  padding: 7px 9px;
  border-left: 3px solid #1976d2;
  border-radius: 3px;
  background: #f8f8f8;
}
.status-item { display: flex; justify-content: space-between; margin: 2px 0; font-size: 12px; }
.status-item .label { font-weight: 500; color: #444; }
.status-item .value { color: #777; }
.status-item .value.syncing { color: #1976d2; animation: pulse 1s infinite; }
.status-item .value.running { color: #2e7d32; font-weight: 500; }

.button-group { display: flex; flex-wrap: wrap; gap: 7px; margin: 8px 0; }
.button-group .btn-large { flex: 1; min-width: 110px; }

.progress-section { margin: 8px 0; }
.progress-bar { width: 100%; height: 6px; overflow: hidden; border-radius: 3px; background: #e5e5e5; }
.progress-fill { height: 100%; background: #1976d2; transition: width .2s; }
.progress-text { margin-top: 3px; font-size: 11px; color: #777; }

.sync-result { margin: 8px 0; padding: 7px 9px; border-radius: 3px; background: #f8f8f8; font-size: 12px; }
.sync-result h3 { margin-bottom: 4px; font-size: 12.5px; color: #2c3e50; }
.result-item { display: flex; justify-content: space-between; margin: 1px 0; }
.result-item .label { color: #555; }
.result-item .value { color: #333; font-weight: 500; }
.result-item .value.error { color: #c62828; }

@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: .45; }
}

.log-viewer { flex: 1; min-height: 0; display: flex; flex-direction: column; margin-top: 2px; }
.log-container {
  flex: 1;
  min-height: 80px;
  overflow-y: auto;
  padding: 6px 8px;
  border-radius: 3px;
  background: #1e1e1e;
  color: #d4d4d4;
  font: 11.5px/1.4 Consolas, 'Courier New', monospace;
}
.log-viewer .btn-secondary { flex-shrink: 0; margin-top: 6px; }
.log-entry { display: flex; gap: 8px; padding: 1px 0; white-space: pre-wrap; word-break: break-all; }
.log-entry .time { flex-shrink: 0; color: #888; }
.log-entry.info .message { color: #d4d4d4; }
.log-entry.success .message { color: #4ec9b0; }
.log-entry.warn .message { color: #dcdcaa; }
.log-entry.error .message { color: #f48771; }

.footer {
  display: flex;
  justify-content: space-between;
  padding: 5px 12px;
  border-top: 1px solid #e5e5e5;
  background: #fff;
  font-size: 11px;
  color: #999;
}

@media (max-width: 520px) {
  .main { flex-direction: column; }
  .sidebar { width: 100%; border-right: none; border-bottom: 1px solid #e5e5e5; }
  .nav { flex-direction: row; overflow-x: auto; }
  .content { padding: 8px 10px; }
}

/* ---- 新增：设置页控件（下拉框 / 分段选择） ---- */
.select {
  width: 100%;
  padding: 4px 8px;
  border: 1px solid #d9d9d9;
  border-radius: 3px;
  background: #fff;
  color: #333;
  font-size: 12.5px;
}
.select:focus {
  outline: none;
  border-color: #1976d2;
  box-shadow: 0 0 0 2px rgba(25, 118, 210, .12);
}

.segmented {
  display: inline-flex;
  overflow: hidden;
  border: 1px solid #d9d9d9;
  border-radius: 3px;
  background: #f2f2f2;
}
.seg-btn {
  padding: 4px 14px;
  border: none;
  background: transparent;
  color: #666;
  font-size: 12.5px;
  cursor: pointer;
  transition: background .15s, color .15s;
}
.seg-btn + .seg-btn { border-left: 1px solid #d9d9d9; }
.seg-btn:hover { color: #333; }
.seg-btn.active { background: #1976d2; color: #fff; }

.settings-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-top: auto;
  padding-top: 8px;
  font-size: 11px;
  color: #999;
}

/* ---- 新增：深色主题（只覆盖颜色，不改动上面的既有规则） ---- */
.app[data-theme='dark'] {
  color-scheme: dark;
  background: #16181c;
  color: #e6e8ea;
}
.app[data-theme='dark'] .header { background: #101216; color: #e6e8ea; }
.app[data-theme='dark'] .sidebar { background: #1e2126; border-right-color: #33383f; }
.app[data-theme='dark'] .nav-item { color: #9aa3ad; }
.app[data-theme='dark'] .nav-item:hover { background: #262a30; color: #e6e8ea; }
.app[data-theme='dark'] .nav-item.active { background: rgba(76, 154, 255, .16); color: #4c9aff; border-left-color: #4c9aff; }

.app[data-theme='dark'] .page h2 { color: #e6e8ea; }
.app[data-theme='dark'] .form-group label { color: #9aa3ad; }
.app[data-theme='dark'] .form-group input,
.app[data-theme='dark'] .interval-setting input,
.app[data-theme='dark'] .select {
  background: #14161a;
  border-color: #33383f;
  color: #e6e8ea;
}

.app[data-theme='dark'] .btn-primary { background: #4c9aff; color: #0c0e11; }
.app[data-theme='dark'] .btn-primary:hover:not(:disabled) { background: #6fb0ff; }
.app[data-theme='dark'] .btn-primary:disabled { background: #33383f; color: #9aa3ad; }
.app[data-theme='dark'] .btn-secondary { background: #2c3138; color: #d5d9de; }
.app[data-theme='dark'] .btn-secondary:hover { background: #363c44; }
.app[data-theme='dark'] .btn-icon { background: #2c3138; border-color: #33383f; color: #d5d9de; }

.app[data-theme='dark'] .hint { color: #9aa3ad; }
.app[data-theme='dark'] .account-card { background: #1e2126; border-color: #33383f; }
.app[data-theme='dark'] .account-card.selected { background: rgba(76, 154, 255, .16); border-color: #4c9aff; }
.app[data-theme='dark'] .account-details p { color: #9aa3ad; }
.app[data-theme='dark'] .empty-state { color: #9aa3ad; }

.app[data-theme='dark'] .sync-status { background: #262a30; border-left-color: #4c9aff; }
.app[data-theme='dark'] .status-item .label { color: #e6e8ea; }
.app[data-theme='dark'] .status-item .value { color: #9aa3ad; }
.app[data-theme='dark'] .status-item .value.running { color: #6ecf7d; }
.app[data-theme='dark'] .sync-result { background: #262a30; }
.app[data-theme='dark'] .result-item .label { color: #9aa3ad; }
.app[data-theme='dark'] .result-item .value { color: #e6e8ea; }
.app[data-theme='dark'] .result-item .value.error { color: #f48771; }
.app[data-theme='dark'] .progress-bar { background: #33383f; }
.app[data-theme='dark'] .progress-text { color: #9aa3ad; }

.app[data-theme='dark'] .log-container { background: #0e1013; color: #cfd4da; }
.app[data-theme='dark'] .log-entry.success .message { color: #4ec9b0; }
.app[data-theme='dark'] .log-entry.warn .message { color: #dcdcaa; }
.app[data-theme='dark'] .log-entry.error .message { color: #f48771; }

.app[data-theme='dark'] .footer { background: #1e2126; border-top-color: #33383f; color: #9aa3ad; }

.app[data-theme='dark'] .segmented { background: #262a30; border-color: #33383f; }
.app[data-theme='dark'] .seg-btn { color: #9aa3ad; }
.app[data-theme='dark'] .seg-btn + .seg-btn { border-left-color: #33383f; }
.app[data-theme='dark'] .seg-btn:hover { color: #e6e8ea; }
.app[data-theme='dark'] .seg-btn.active { background: #4c9aff; color: #0c0e11; }
.app[data-theme='dark'] .settings-meta { color: #9aa3ad; }

/* ---- 新增：游戏版本目录列表 ---- */
.version-list { display: flex; flex-direction: column; gap: 3px; }
.version-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  padding: 2px 4px;
  border: 1px solid transparent;
  border-radius: 3px;
}
.version-icon { width: 20px; height: 20px; flex-shrink: 0; object-fit: contain; }
.version-row.active { border-color: #1976d2; background: #e3f2fd; }
.version-meta { display: flex; flex-direction: column; width: 128px; flex-shrink: 0; line-height: 1.2; }
.version-name { font-size: 12.5px; font-weight: 500; color: #333; }
.version-sub { font-size: 10.5px; color: #999; }
.version-row input {
  flex: 1;
  min-width: 0;
  padding: 4px 8px;
  border: 1px solid #d9d9d9;
  border-radius: 3px;
  background: #fff;
  color: #333;
  font-size: 11.5px;
}


.add-row {
  margin-top: 5px;
  padding: 3px 10px;
  border: 1px dashed #c9ced6;
  border-radius: 3px;
  background: transparent;
  color: #666;
  font-size: 12px;
  cursor: pointer;
}
.add-row:hover { border-color: #1976d2; color: #1976d2; }

.app[data-theme='dark'] .version-row.active { border-color: #4c9aff; background: rgba(76, 154, 255, .16); }
.app[data-theme='dark'] .version-name { color: #e6e8ea; }
.app[data-theme='dark'] .version-sub { color: #9aa3ad; }
.app[data-theme='dark'] .version-row input { background: #14161a; border-color: #33383f; color: #e6e8ea; }
.app[data-theme='dark'] .add-row { border-color: #4a5058; color: #9aa3ad; }
.app[data-theme='dark'] .add-row:hover { border-color: #4c9aff; color: #4c9aff; }

/* ---- 新增：插件检测状态 ---- */
.addon-status {
  flex-basis: 100%;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px;
  padding-left: 26px;
  font-size: 11px;
  line-height: 1.4;
}
.addon-loading, .addon-note { color: #999; }
.addon-chip {
  padding: 0 5px;
  border: 1px solid transparent;
  border-radius: 8px;
  font-size: 10.5px;
  white-space: nowrap;
}
.addon-chip.ok { color: #1b7f3b; background: #e7f6ec; border-color: #c3e6ce; }
.addon-chip.outdated { color: #a85800; background: #fff4e5; border-color: #f3d3a6; }
.addon-chip.missing { color: #b3261e; background: #fdeceb; border-color: #f5c6c3; }
.addon-chip.newer, .addon-chip.installed { color: #4a5560; background: #eef1f4; border-color: #d8dee4; }
.btn-link {
  padding: 0 2px;
  border: none;
  background: none;
  color: #1976d2;
  font-size: 10.5px;
  cursor: pointer;
  text-decoration: underline;
}
.btn-link:disabled { color: #999; cursor: default; text-decoration: none; }
.app[data-theme='dark'] .addon-loading, .app[data-theme='dark'] .addon-note { color: #8d949c; }
.app[data-theme='dark'] .addon-chip.ok { color: #7ee2a0; background: rgba(30, 160, 80, .16); border-color: rgba(30, 160, 80, .35); }
.app[data-theme='dark'] .addon-chip.outdated { color: #ffc078; background: rgba(220, 140, 20, .18); border-color: rgba(220, 140, 20, .38); }
.app[data-theme='dark'] .addon-chip.missing { color: #ff9d97; background: rgba(200, 60, 50, .18); border-color: rgba(200, 60, 50, .38); }
.app[data-theme='dark'] .addon-chip.newer, .app[data-theme='dark'] .addon-chip.installed { color: #b9c0c8; background: rgba(255, 255, 255, .06); border-color: rgba(255, 255, 255, .12); }
.app[data-theme='dark'] .btn-link { color: #4c9aff; }
.app[data-theme='dark'] .btn-link:disabled { color: #6b727a; }

/* ---- 新增：程序更新提示 ---- */
.update-banner {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 0 6px;
  padding: 5px 8px;
  border: 1px solid #f3d3a6;
  border-radius: 3px;
  background: #fff8ec;
  color: #a85800;
  font-size: 11.5px;
}
.update-banner .btn-link { font-size: 11.5px; }
.update-row { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; }
.app[data-theme='dark'] .update-banner {
  background: rgba(220, 140, 20, .14);
  border-color: rgba(220, 140, 20, .38);
  color: #ffc078;
}
</style>
