#!/usr/bin/env node
/**
 * Rust 开发期母进程：`npm run start`。
 *
 * 职责只有四件：
 *   1. 起 `cargo run`，把 stdout/stderr 同时写终端和 `.dev/server.log`
 *      —— 打包成桌面程序/后台跑时终端不一定看得到，AI 更要靠日志读编译错误；
 *   2. 子进程退出就自动拉起（编译失败、panic、被 `/dev/restart` 结束都算），
 *      短时间内反复退避重试，避免配置错误时空转刷屏；
 *   3. 盯 `.dev/restart` 触发文件：内容一变立刻重启（不管进程还活着还是已经崩了）；
 *   4. Ctrl+C 时连子进程树一起收掉。
 *
 * 为什么用触发器文件而不只靠 HTTP：编译失败时进程根本不存在，HTTP 端点也没了，
 * 那时候唯一还能用的入口就是文件（`npm run restart`）。
 *
 * 为什么不用 cargo-watch / 默认文件监听：AI 改代码是先落盘再触发的，文件监听会
 * 在它连续改多个文件的中途重启，白编译好几轮；显式触发让"什么时候重启"可控。
 * 想边改边跑就加 `--watch`。
 *
 * 用法：
 *   npm run start            # 起母进程
 *   npm run start -- --watch # 额外监听 app/ generated/ 下的 .rs，改动 1.2s 后自动重启
 *   npm run restart          # 只写触发文件（母进程在跑时等价于重启）
 */
import { spawn, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const scriptDir = path.dirname(fileURLToPath(import.meta.url))
const projectRoot = path.resolve(scriptDir, '../../..')
const devDir = path.join(projectRoot, '.dev')
const logFile = path.join(devDir, 'server.log')
const triggerFile = path.join(devDir, 'restart')

/** 子进程意外退出后多久重启。 */
const AUTO_RESTART_DELAY_MS = 1000
/** 触发文件轮询间隔。 */
const TRIGGER_POLL_MS = 400
/** 等进程树退出的上限。 */
const KILL_TIMEOUT_MS = 8000
/** 连续这么多次在 10s 内退出，就认为起不来，退避到 5s。 */
const FAST_FAIL_LIMIT = 3

const ANSI = /\u001b\[[0-9;]*m/g

fs.mkdirSync(devDir, { recursive: true })
// 上一轮残留的触发文件没有意义，启动时先清掉，否则一起来就自己重启
fs.rmSync(triggerFile, { force: true })

let child = null
let childPid = 0
let childStartedAt = 0
let startCount = 0
let fastFailStreak = 0
let shuttingDown = false
let restarting = false
let queuedRestart = ''
let autoRestartTimer = null
let killedByUs = 0
let lastTriggerToken = ''

function stamp() {
  return new Date().toLocaleTimeString('zh-CN', { hour12: false })
}

/** 终端看得见、日志里也留一份（去掉 ANSI，方便 grep）。 */
function log(message) {
  const line = `[mother ${stamp()}] ${message}`
  console.error(line)
  appendLog(line)
}

function appendLog(text) {
  try {
    fs.appendFileSync(logFile, text.endsWith('\n') ? text : `${text}\n`)
  } catch {
    /* 日志写不进去不该影响服务本身 */
  }
}

function readPort() {
  try {
    const text = fs.readFileSync(path.join(projectRoot, '.env'), 'utf8')
    const match = text.match(/^\s*server_port\s*=\s*"?(\d+)"?/m)
    if (match) return match[1]
  } catch {
    /* 没有 .env 就用默认端口 */
  }
  return '4001'
}

function pipeTo(stream, sink) {
  stream.setEncoding('utf8')
  stream.on('data', (chunk) => {
    sink(chunk)
    appendLog(chunk.replace(ANSI, '').replace(/[ \t]+$/gm, ''))
    if (chunk.includes('app started:')) {
      log(`服务已就绪：http://localhost:${readPort()}  （真实 pid 看 GET /dev/info）`)
    }
  })
}

function waitFor(check, timeoutMs) {
  return new Promise((resolve) => {
    if (check()) return resolve()
    const startedAt = Date.now()
    const timer = setInterval(() => {
      if (check() || Date.now() - startedAt >= timeoutMs) {
        clearInterval(timer)
        resolve()
      }
    }, 100)
  })
}

/**
 * 杀进程树而不是只杀 cargo：Windows 上 `cargo run` 会把二进制作为子进程再起，
 * 只 kill cargo 会留下 mrf4bd.exe 占着端口，下一次启动直接 EADDRINUSE。
 */
function killTree(pid) {
  return new Promise((resolve) => {
    if (!pid) return resolve()
    if (process.platform === 'win32') {
      spawnSync('taskkill', ['/PID', String(pid), '/T', '/F'], { stdio: 'ignore' })
      return resolve()
    }
    try {
      process.kill(pid, 'SIGTERM')
    } catch {
      /* 已经没了 */
    }
    resolve()
  })
}

function startChild(reason) {
  const port = readPort()
  const cargo = process.platform === 'win32' ? 'cargo.exe' : 'cargo'
  startCount += 1
  log(`启动 #${startCount}（${reason}）：${cargo} run　→ 端口 ${port}`)
  appendLog(`\n${'='.repeat(78)}\n[mother] ${new Date().toISOString()} 启动 #${startCount}：${reason}\n${'='.repeat(78)}`)

  child = spawn(cargo, ['run'], {
    cwd: projectRoot,
    env: {
      ...process.env,
      // 触发文件路径显式传下去：`CARGO_MANIFEST_DIR` 是 app crate 的目录，
      // Rust 侧自己推容易推到 rust/app/.dev/ 里去
      DEV_RESTART_FILE: triggerFile,
      CARGO_TERM_COLOR: 'always',
    },
    stdio: ['ignore', 'pipe', 'pipe'],
    windowsHide: true,
  })
  // 抓住这一轮的对象与 pid：后面回调里不能读模块变量，否则晚到的 exit 会认错进程
  const spawned = child
  const spawnedPid = spawned.pid ?? 0
  childPid = spawnedPid
  childStartedAt = Date.now()

  pipeTo(spawned.stdout, (chunk) => process.stdout.write(chunk))
  pipeTo(spawned.stderr, (chunk) => process.stderr.write(chunk))

  spawned.on('error', (err) => {
    log(`无法启动 cargo：${err.message}`)
  })
  spawned.on('exit', (code, signal) => onChildExit(spawned, spawnedPid, code, signal))
}

function onChildExit(spawned, pid, code, signal) {
  // 只有「当前这一轮」退出才改变状态；旧进程的迟到事件直接忽略
  if (child !== spawned) return
  child = null
  childPid = 0
  if (shuttingDown) return
  // 主动杀掉的那次退出由 restart() 自己接管，这里不再排重启
  if (pid && pid === killedByUs) {
    killedByUs = 0
    return
  }
  const lived = Date.now() - childStartedAt
  fastFailStreak = lived < 10_000 ? fastFailStreak + 1 : 0
  // 这次退出本身就是要完成的那次重启（触发文件已经生效），把文件消费掉，
  // 免得 400ms 后的轮询又拿着同一个触发再重启一次
  fs.rmSync(triggerFile, { force: true })
  const delay = fastFailStreak >= FAST_FAIL_LIMIT ? 5000 : AUTO_RESTART_DELAY_MS
  log(`子进程退出：code=${code} signal=${signal ?? '-'}，存活 ${Math.round(lived / 1000)}s，${delay}ms 后重启`)
  if (restarting) return
  if (autoRestartTimer) clearTimeout(autoRestartTimer)
  autoRestartTimer = setTimeout(() => {
    autoRestartTimer = null
    if (child || shuttingDown || restarting) return
    startChild('自动拉起')
  }, delay)
}

async function restart(reason) {
  if (shuttingDown) return
  // 触发文件一律消费掉，避免和"退出后自动拉起"撞成两次启动
  fs.rmSync(triggerFile, { force: true })

  if (restarting) {
    queuedRestart = reason
    return
  }
  restarting = true
  if (autoRestartTimer) {
    clearTimeout(autoRestartTimer)
    autoRestartTimer = null
  }

  if (child) {
    const pid = childPid
    killedByUs = pid
    log(`结束进程树 ${pid}（${reason}）`)
    await killTree(pid)
    await waitFor(() => child === null, KILL_TIMEOUT_MS)
  }

  restarting = false
  startChild(reason)

  if (queuedRestart) {
    const next = queuedRestart
    queuedRestart = ''
    await restart(next)
  }
}

/** 触发文件：用内容而不是 mtime 判定，NTFS 上同毫秒写入也不会漏。 */
function watchTrigger() {
  setInterval(() => {
    if (shuttingDown) return
    let token = ''
    try {
      token = fs.readFileSync(triggerFile, 'utf8').trim()
    } catch {
      return
    }
    if (!token || token === lastTriggerToken) return
    lastTriggerToken = token
    void restart('触发文件')
  }, TRIGGER_POLL_MS).unref()
}

async function watchSources() {
  const watchDirs = ['app', 'generated'].map((dir) => path.join(projectRoot, dir))
  let timer = null
  const onChange = (file) => {
    if (!String(file).endsWith('.rs')) return
    if (timer) clearTimeout(timer)
    timer = setTimeout(() => {
      timer = null
      void restart(`改动 ${path.basename(String(file))}`)
    }, 1200)
  }

  try {
    const { watch } = await import('chokidar')
    const watcher = watch(watchDirs, { ignoreInitial: true, ignored: /(^|[/\\])(\.git|target|node_modules)[/\\]/ })
    watcher.on('change', onChange).on('add', onChange).on('unlink', onChange)
    log('已开启文件监听（--watch）：app/ generated/ 下的 .rs 改动 1.2s 后重启')
    return
  } catch {
    /* 没装 chokidar 就退到 fs.watch */
  }

  for (const dir of watchDirs) {
    try {
      fs.watch(dir, { recursive: true }, (_event, file) => file && onChange(file))
    } catch {
      /* 个别平台不支持递归监听，忽略 */
    }
  }
  log('已开启文件监听（--watch，fs.watch 兜底）')
}

async function shutdown(signal) {
  if (shuttingDown) return
  shuttingDown = true
  log(`收到 ${signal}，停止子进程树并退出`)
  if (autoRestartTimer) clearTimeout(autoRestartTimer)
  await killTree(childPid)
  process.exit(0)
}

process.on('SIGINT', () => void shutdown('SIGINT'))
process.on('SIGTERM', () => void shutdown('SIGTERM'))

log(`工作目录 ${projectRoot}`)
log(`日志 ${logFile}`)
log('重启方式：POST /dev/restart（服务在跑时），或 npm run restart（任何时候）')

watchTrigger()
if (process.argv.includes('--watch')) void watchSources()
startChild('首次启动')
