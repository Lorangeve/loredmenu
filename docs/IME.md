# 输入法与 Wayland 说明

`loredmenu` 使用 **iced 0.14**（底层 **winit**）创建窗口。在 **Wayland** 下，文本输入与输入法（Fcitx5、IBus 等）依赖合成器与 winit 对 **text-input / input-method** 相关协议的实现。

## 预期行为

- **已上屏文字**：由 `TextInput` 管理，可用于中文显示与过滤。
- **预编辑（拼音下划线）**：由平台 IME 与 winit/iced 协同绘制；不同合成器（Sway、Hyprland、KDE、GNOME）表现可能略有差异。
- **候选框位置**：通常由输入法自身弹出；若出现偏移，属于当前栈（合成器 + IME + winit）的已知差异，并非本应用单独可完全修复。

## 若输入法异常

1. 确认已安装并启用 **Fcitx5** 或 **IBus**，且环境变量在图形会话中正确（如 `GTK_IM_MODULE`、`QT_IM_MODULE`、`SDL_IM_MODULE`、`XMODIFIERS` 等，依桌面环境文档为准）。
2. 在 **Wayland** 会话中优先使用带 IME 支持的终端/合成器组合进行测试。
3. 若预编辑不可用但直接选词上屏可用，仍可作为过渡使用；完整候选框对齐属于后续增强项。

## 回退策略（实现层面）

- 应用侧不拦截字母数字与组合键，避免破坏 IME。
- 全局快捷键仅处理 **Esc**、**↑/↓**（列表导航）；**Enter** 通过 `TextInput::on_submit` 与列表选择共用「确认」逻辑。
