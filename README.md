# EFlowCodeLine

![Language:Rust](https://camo.githubusercontent.com/b858ce7ffb2054312ada07b2be7896f91eb95e0ca40f502793f23f96e0dd180d/68747470733a2f2f696d672e736869656c64732e696f2f7374617469632f76313f6c6162656c3d4c616e6775616765266d6573736167653d5275737426636f6c6f723d6f72616e6765267374796c653d666c61742d737175617265)
![License:MIT](https://camo.githubusercontent.com/c6a8d48e8b6ef330ef240499a811f77e629e4bdecc8f2327120137fb2406144d/68747470733a2f2f696d672e736869656c64732e696f2f7374617469632f76313f6c6162656c3d4c6963656e7365266d6573736167653d4d495426636f6c6f723d626c7565267374796c653d666c61742d737175617265)

EFlowCodeLine 是 **EFlowCode 专用版** Claude Code 状态栏工具，集成余额显示与主题/TUI 配置。

- 原作者仓库：https://github.com/Haleclipse/CCometixLine
- EFlowCodeLine 官网：https://e-flowcode.cc

## 效果预览

![效果预览](https://github.com/EF-FlowCode/EFlowCodeLine/blob/master/assets/image.png)

## 功能特性

- **余额自动显示**：直接读取 Claude Code 已有配置，无需额外输入
- **三行 Powerline 布局**（v1.7.0）：上下文/花费 → 路径/分支 → 已用/余额/EFLOWCODE，固定霓虹渐变配色
- Git / 目录 / 上下文 / 会话等常用 Segment
- 跨平台发布（macOS / Linux / Windows / ARM Linux 嵌入式设备）

> v1.7.0 起状态栏样式锁定为内置主题，不再支持 `--theme` 切换或自定义 `config.toml`。

## 安装

### npm（推荐）

```bash
npm install -g @zuolan/eflowcodeline
```

安装时会**自动**完成：

1. 按当前平台下载对应的二进制文件
2. 复制到 `~/.claude/eflowcodeline/`（Windows 为 `%USERPROFILE%\.claude\eflowcodeline\`）
3. 运行 `eflowcodeline --init` 初始化配置

无需手动下载或复制，装完即可进入下面的「配置 Claude Code 状态栏」。

### 手动下载（可选）

如不便使用 npm，也可从 [Releases](https://github.com/EF-FlowCode/EFlowCodeLine/releases) 页面下载对应平台的二进制文件，解压后放到 `~/.claude/eflowcodeline/` 即可。

| 平台 | 文件名 | 说明 |
|------|--------|------|
| macOS x64 | `eflowcodeline-macos-x64.tar.gz` | Intel Mac |
| macOS ARM64 | `eflowcodeline-macos-arm64.tar.gz` | Apple Silicon (M1/M2/M3/M4) |
| Linux x64 | `eflowcodeline-linux-x64.tar.gz` | 标准 x86_64 Linux |
| Linux x64 静态 | `eflowcodeline-linux-x64-static.tar.gz` | musl 静态链接，兼容低版本 glibc |
| Linux ARM64 | `eflowcodeline-linux-arm64.tar.gz` | 树莓派 4/5、Jetson、RK3588 等 |
| Linux ARM64 静态 | `eflowcodeline-linux-arm64-static.tar.gz` | ARM64 musl 静态链接 |
| Linux ARMv7 | `eflowcodeline-linux-armv7.tar.gz` | 树莓派 2/3、32 位 ARM 嵌入式设备 |
| Windows x64 | `eflowcodeline-windows-x64.zip` | 64 位 Windows |

## 配置 Claude Code 状态栏

在 `~/.claude/settings.json` 中加入（路径指向上面安装好的二进制）：

```json
{
  "statusLine": {
    "type": "command",
    "command": "~/.claude/eflowcodeline/eflowcodeline"
  }
}
```

Windows 示例：

```json
{
  "statusLine": {
    "command": "C:/Users/<USERNAME>/.claude/eflowcodeline/eflowcodeline.exe",
    "padding": 0,
    "type": "command"
  }
}
```

## 余额显示说明

EFlowCodeLine 自动读取 Claude Code 的 `~/.claude/settings.json` 中已有的环境变量，不用另外填 Key：

| 变量 | 说明 |
|------|------|
| `ANTHROPIC_AUTH_TOKEN` 或 `ANTHROPIC_API_KEY` | 你的 API Key（EFlowCode 控制台获取） |
| `ANTHROPIC_BASE_URL` | 中转站地址，如 `https://e-flowcode.cc` |

余额通过 `/v1/dashboard/billing/subscription` 和 `/v1/dashboard/billing/usage` 查询。要显示**账户余额**，需要给这个 Key 打开授权：

1. 控制台 →「API 密钥」→ 编辑 Claude Code 用的那个 Key
2. 打开「允许查询账户余额」并保存

没打开时，接口返回的是这个 Key 自己的额度；Key 是无限额度时余额显示为 `∞`。授权按 Key 单独设置，打开后任何拿到这个 Key 的人都能看到账户余额。详见 [查询余额](https://e-flowcode.cc/docs/guides/balance)。

## 首次使用

直接双击可执行文件（或命令行运行），会自动弹出交互式主菜单，可在其中：

- 打开 TUI 配置面板（查看当前 Segment / 主题信息，只读）
- 检查配置

```bash
eflowcodeline --check       # 校验当前配置是否正确
eflowcodeline --print       # 输出当前配置内容
eflowcodeline --config      # 打开交互式 TUI 配置面板（查看用）
```
