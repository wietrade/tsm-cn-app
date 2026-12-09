<template>
  <div class="app">
    <!-- 顶部导航栏 -->
    <header class="header">
      <div class="header-content">
        <h1>TSM CN App</h1>
        <span class="version">v1.0.0</span>
      </div>
    </header>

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
        <!-- 配置页面 -->
        <div v-if="activeTab === 'config'" class="page">
          <h2>配置</h2>

          <div class="form-group">
            <label>游戏目录</label>
            <div class="input-group">
              <input
                v-model="config.wow_dir"
                type="text"
                placeholder="选择游戏目录"
                readonly
              />
              <button @click="browseDirectory" class="btn-primary">浏览</button>
            </div>
            <span v-if="gameDir" class="hint">✓ 已检测</span>
          </div>

          <div class="form-group">
            <label>服务器地址</label>
            <input
              v-model="config.server_url"
              type="text"
              placeholder="https://api.nowhub.org"
            />
          </div>

          <div class="form-group">
            <label>API 密钥</label>
            <div class="input-group">
              <input
                v-model="config.api_key"
                :type="showApiKey ? 'text' : 'password'"
                placeholder="输入 API 密钥"
              />
              <button @click="showApiKey = !showApiKey" class="btn-icon">
                {{ showApiKey ? '隐藏' : '显示' }}
              </button>
            </div>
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
              <label>同步间隔（分钟）</label>
              <input
                v-model.number="config.interval"
                type="number"
                min="5"
                max="60"
              />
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
      </section>
    </main>

    <!-- 状态栏 -->
    <footer class="footer">
      <span class="status">{{ statusMessage }}</span>
    </footer>
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'

const activeTab = ref('config')
const config = ref({
  wow_dir: '',
  server_url: 'https://api.nowhub.org',
  api_key: '',
  auto_sync: true,
  interval: 15,
})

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
]

onMounted(async () => {
  await loadConfig()
  await detectGameDir()
})

async function loadConfig() {
  try {
    const savedConfig = await invoke('load_config')
    if (savedConfig) {
      config.value = savedConfig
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
</style>
