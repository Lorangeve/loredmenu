# loredmenu

Linux 上基于 [iced](https://iced.rs) 的轻量级 **dmenu** 风格启动器，参考 **rofi** 的 `drun` 行为，优先面向 **Wayland** 会话。

## 功能

- **`--drun`**（默认在「stdin 为 TTY」时启用）：扫描 XDG `applications` 目录下的 `.desktop` 并启动；列表**只显示一条标题**（按 `LC_ALL` / `LC_MESSAGES` / `LANG` / `LANGUAGE` 匹配 `Name[locale]`，否则用 `Name=`），其它语言的名称与描述仍参与**搜索**。
- **stdin 模式**（管道输入或 `--stdin`）：每行一条候选项，回车后把选中行打印到 stdout（兼容 dmenu 脚本用法）。
- **模糊过滤**：对显示名与扩展搜索字段做模糊匹配；支持中文等 Unicode（NFKC 归一化）。
- **缓存**：`drun` 扫描结果缓存到 `~/.cache/loredmenu/drun-cache-v7.json`（可用配置 `cache_enabled` 关闭；缓存条目含界面语言标签，切换语言后会自动重建）。
- **界面语言（i18n）**：窗口文案、配置/drun/stdin 相关警告等来自 `locales/` 下的 TOML 目录（内置 `en` 与 `zh-CN`）。默认按 `LC_MESSAGES` / `LANG` / `LANGUAGE` 判断是否为中文；可用环境变量 **`LOREDMENU_LOCALE=zh-CN`** 或 **`en`** 强制。`cargo run -- --help` 仍为英文（clap 静态文案）。
- **输入法**：Wayland 下依赖 winit/合成器；说明见 [docs/IME.md](docs/IME.md)。

## 模式与 CLI

- **管道 / 非 TTY stdin**：固定为 stdin 模式（每行一项）。
- **TTY 且无 `--drun` / `--stdin`**：由配置文件中的 **`default_mode`** 决定 `drun` 或 `stdin`。若设为 `stdin` 却在终端直接运行且无管道输入，菜单会为空；请用管道或改用 `drun`。
- 完整说明见 `loredmenu --help`（含 `long_about`）。

## 构建

```bash
cargo build --release
```

## 配置

可选文件：`~/.config/loredmenu/config.toml`（首次运行会尝试创建；若目录不可写，请手动复制仓库中的 [`config.example.toml`](config.example.toml)）。

**与仓库示例保持一致**：请直接参考根目录 [`config.example.toml`](config.example.toml)（含 `exit_on_unfocus`、`default_mode`、`show_shortcut_hints` 等）。若 TOML 任一处解析失败，**整份配置文件会被忽略**并回退到内置默认值，终端会打印警告（常见原因：引号/逗号、`default_mode` 拼写等）。

若系统无法解析 XDG 配置目录（例如未设置 `HOME`），程序会回退到当前目录下的 `./loredmenu/config.toml` 并打印警告。

常用字段摘要：

```toml
font_family = "Sans"
font_size = 18.0
window_width = 720.0
max_visible = 14
cache_enabled = true
exit_on_unfocus = true
show_shortcut_hints = true
default_mode = "drun"
```

`font_family` 会传给 iced 的字体解析（建议系统已安装对应中文无衬线字体，或通过字体配置做 fallback）。

## 运行示例

```bash
# 应用列表（Wayland 会话中）
./target/release/loredmenu

# 显式 drun
./target/release/loredmenu --drun

# dmenu 风格
printf '%s\n' foo bar baz | ./target/release/loredmenu
```

## 快捷键

| 键 | 作用 |
|----|------|
| ↑ / ↓ | 在列表中移动选中（搜索框有输入焦点时用于编辑文字，不抢列表） |
| PgUp / PgDn | 按 `max_visible` 翻页 |
| Home / End | 跳到列表首/尾 |
| Enter | 确认（stdin：打印行；drun：启动） |
| Esc | 退出 |
| 单击行 | 选中 |
| 双击行 | 确认（等价 Enter） |
| Ctrl+P / Ctrl+N | 在列表中上移/下移 |
| Ctrl+Y / Ctrl+E | 滚动主列表区域 |
| Ctrl+Shift+Y / Ctrl+Shift+E | 滚动下方详情区（仅 drun） |

启动失败时，错误会显示在窗口顶部（不仅写入 stderr），便于从快捷键/面板启动时排查。

## 启动 `.desktop`（与 wofi / GTK 同源策略）

`drun` 选中条目后执行 **`gio launch /path/to/app.desktop`**（GLib），由系统处理 **`Terminal=true`**、DBus 激活、`Exec` 字段码等，与 **wofi** 这类基于 GTK/GIO 的启动方式一致。

若系统没有 `gio` 命令，会回退尝试 **`gtk-launch <应用名>`**（需该 `.desktop` 能在 XDG `applications` 目录下被解析到）。请安装 **glib2**（提供 `gio`），这是推荐路径。

终端模拟器选择由 **GLib / 桌面会话**（以及你在环境里为终端类应用配置的偏好）决定，不再在 loredmenu 内硬编码终端列表。
