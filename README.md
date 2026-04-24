# loredmenu

Linux 上基于 [iced](https://iced.rs) 的轻量级 **dmenu** 风格启动器，参考 **rofi** 的 `drun` 行为，优先面向 **Wayland** 会话。

## 功能

- **`--drun`**（默认在「stdin 为 TTY」时启用）：扫描 XDG `applications` 目录下的 `.desktop` 并启动；列表**只显示一条标题**（按 `LC_ALL` / `LC_MESSAGES` / `LANG` / `LANGUAGE` 匹配 `Name[locale]`，否则用 `Name=`），其它语言的名称与描述仍参与**搜索**。
- **stdin 模式**（管道输入或 `--stdin`）：每行一条候选项，回车后把选中行打印到 stdout（兼容 dmenu 脚本用法）。
- **模糊过滤**：对显示名与扩展搜索字段做模糊匹配；支持中文等 Unicode（NFKC 归一化）。
- **缓存**：`drun` 扫描结果缓存到 `~/.cache/loredmenu/drun-cache-v4.json`（可用配置关闭）。
- **输入法**：Wayland 下依赖 winit/合成器；说明见 [docs/IME.md](docs/IME.md)。

## 构建

```bash
cargo build --release
```

## 配置

可选文件：`~/.config/loredmenu/config.toml`

```toml
font_family = "Sans"
font_size = 18.0
window_width = 720.0
max_visible = 14
cache_enabled = true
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

| 键       | 作用           |
|----------|----------------|
| ↑ / ↓    | 移动选中项     |
| Enter    | 确认           |
| Esc      | 退出           |
| 鼠标点击 | 选中该项并聚焦 |

## 启动 `.desktop`（与 wofi / GTK 同源策略）

`drun` 选中条目后执行 **`gio launch /path/to/app.desktop`**（GLib），由系统处理 **`Terminal=true`**、DBus 激活、`Exec` 字段码等，与 **wofi** 这类基于 GTK/GIO 的启动方式一致。

若系统没有 `gio` 命令，会回退尝试 **`gtk-launch <应用名>`**（需该 `.desktop` 能在 XDG `applications` 目录下被解析到）。请安装 **glib2**（提供 `gio`），这是推荐路径。

终端模拟器选择由 **GLib / 桌面会话**（以及你在环境里为终端类应用配置的偏好）决定，不再在 loredmenu 内硬编码终端列表。
