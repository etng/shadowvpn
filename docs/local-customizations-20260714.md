# 本地定制变更记录

本文记录保存在 `local-customization-20260714` 分支上的本地改动，便于后续从 fork 恢复、筛选或继续整理。

## 分支来源

- 上游仓库：`madeye/shadowvpn`
- fork 仓库：`etng/shadowvpn`
- 分支名：`local-customization-20260714`
- 基线：上游 `main` 在 2026-07-14 拉取到的最新状态

## 变更分组

### 1. obfs 头部常量边界断言

相关文件：

- `src/obfs.rs`

用途：

- 为 `PN_LEN` 增加编译期断言，确保发出的 QUIC packet-number 长度保持在协议允许的 `1..=4` 字节范围内。
- 这是通用防御性约束，后续如继续维护 fork 可保留。

### 2. 本地 IPv4 网段计算工具

相关文件：

- `src/bin/ip_calc.rs`

用途：

- 快速输出指定 IPv4 地址和 netmask 的 network、broadcast 以及二进制位视图。
- 当前代码内含本地排查用地址 `192.168.10.70/26`，主要用于复盘当时的本地路由/网段计算，不应直接当作通用 CLI 功能对外发布。

### 3. docs lockfile 生成器漂移

相关文件：

- `docs/package-lock.json`

说明：

- 当前差异只移除了若干 optional native package 的 `libc` 元数据。
- 这看起来是不同 npm 版本重写 `package-lock.json` 后产生的格式漂移，不代表依赖版本升级。
- 如果后续准备向上游提通用 PR，建议先用项目约定的 Node/npm 版本重新生成或单独丢弃这组差异。

## 未纳入提交的本地噪音

- `.codegraph/` 已在全局 git ignore 中忽略，不属于本分支提交内容。

## 恢复和继续整理

查看完整差异：

```bash
git diff upstream/main...local-customization-20260714
```

原始移植前 patch 备份在 git-bundles 工作区：

```text
data/shadowvpn-local-customizations-before-rebase-20260714.patch
```
