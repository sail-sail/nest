#!/usr/bin/env node
/**
 * `npm run restart`：把重启请求写进 `.dev/restart`。
 *
 * 母进程（`npm run start`）每 400ms 看一眼这个文件，内容变了就重启。
 * 和 HTTP 的 `/dev/restart` 的区别：服务已经挂掉（编译失败、panic）时 HTTP 端点
 * 根本不存在，只有这条通道还能用。
 *
 * 用内容而不是 mtime：NTFS 上同毫秒内两次写入也能区分。
 */
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const scriptDir = path.dirname(fileURLToPath(import.meta.url))
const projectRoot = path.resolve(scriptDir, '../../..')
const devDir = path.join(projectRoot, '.dev')
const triggerFile = path.join(devDir, 'restart')

fs.mkdirSync(devDir, { recursive: true })
fs.writeFileSync(triggerFile, Date.now().toString())

console.log(`已写入 ${triggerFile}`)
console.log('母进程在跑的话，1 秒内会开始重新编译；日志：.dev/server.log')
