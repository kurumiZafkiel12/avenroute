# AvenRoute Windows x64 TUN

普通代理模式可直接运行，Wintun 模式需要 Windows 管理员权限。便携包随附 Wintun 0.14.1 的 amd64 DLL 和许可文本 `WINTUN-LICENSE.txt`。驱动与内核须放在同一目录。CI 从官方 ZIP 提取驱动并分别固定 ZIP 和 DLL 的 SHA-256，缺件或不匹配即停止打包。

## 预检与重载

`AvenRoute.exe --check config.yaml` 默认总超时 30 秒，可传 `--check-timeout 5`。
`--offline` 只读本地文件和已有缓存。需要 DNS 才能确定是否与捕获网段冲突时，离线检查会失败。
`GET /configs` 的 `tun.enabled` 和 `tun.route-address` 表示运行配置。重载不重建适配器，
调整 TUN 或监听地址后应查看 `warnings` 并重启。动态 GEOIP、GEOSITE 规则仍需在隔离环境验证。

## 普通代理

完整解压，然后在 PowerShell 中运行：

    .\AvenRoute.exe -f .\avenroute.example.yaml

## Wintun

1. 复制示例 YAML，在有管理员权限的 PowerShell 中使用复制件启动。
2. 在配置中添加或编辑顶层 `tun` 节：

       tun:
         enable: true
         device: AvenRoute
         mtu: 1500
         auto-route: false

3. 进程输出 `TUN <设备名>` 表示已打开 Wintun 会话。以上示例未启用自动路由。若需内核管理路由，请配置 `auto-route: true` 和显式 `route-address`，并检查 `TUN-ROUTES` 行。配置路由时需让内核自身的出站、DNS 和健康检查保持走物理出口。
4. 先用单个测试目的地址确认包能通，再扩大捕获范围。可选 `dns-hijack: ["any:53", "tcp://any:53"]` 作用于已经进入 TUN 的流量。
5. 在前台按 Ctrl+C 停止。由外部配置的路由也应由同一工具清理。

启动失败时，先看 stderr；明确启用 TUN 时，内核会在驱动、网卡地址、MTU 或会话配置失败后退出。无管理员 Windows 实测覆盖缺 DLL、无效 DLL、拒绝当前目录的 DLL，以及退出后端口释放。实际接管网卡和管理员退出恢复仍待验收。

[Wintun 官方文档与驱动](https://www.wintun.net/)

### 0.1.7 恢复输出

`AvenRoute.exe --recover-tun` 成功输出 TUN-RECOVERED 和计数（包含 0），失败输出 TUN-RECOVERED-FAILED 和原因。损坏记录可用 `AvenRoute.exe --recover-tun --force` 在取得排他锁后隔离。无法确认归属的路由不会被删除，请用 netsh 和 Get-NetAdapter 复查。便携版客户端要求受保护的 Program Files 一级子目录，系统代理作用于当前提权账户。
