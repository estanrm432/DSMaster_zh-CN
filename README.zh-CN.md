<h1 align="center">
  <img src="assets/icon-blue.svg" alt="DSMaster" width="96" align="absmiddle" />
  &nbsp;DSMaster
</h1>

<p align="center">
  轻巧快速的 Windows 应用，用于 PlayStation 5 DualSense 与 DualSense Edge 手柄，采用 Rust 编写，界面由 GPU 加速的 <a href="https://gpui.rs/">GPUI</a> 渲染。
</p>

![DSMaster 界面概览](assets/screenshot.jpg)

> English: [README.md](README.md)

## 功能特性

- **USB 与蓝牙 DualSense / DualSense Edge：** 支持 USB 或蓝牙即插即用，提供实时输入监视、电量显示以及硬件/固件诊断。
- **手柄模拟：** 通过 ViGEmBus 模拟 **Xbox 360** 或 **DualShock 4** 手柄，或通过 `usbip-win2` 模拟 **虚拟 DualSense**，让游戏在蓝牙下也能获得原生自适应扳机、灯条 RGB、玩家指示灯与震动。
- **防双输入：** 内置 **HidHide** 隐藏功能，向游戏隐藏物理手柄，避免出现重复输入。
- **自适应扳机与震动：** 独立的 L2/R2 扳机预设（`关闭`、`轻柔`、`坚硬`、`武器`、`弓`、`斜坡`、`脉冲`、`机枪`、`疾驰`、`自定义`），可调力度与位置，并支持震动强度缩放与实时马达测试。
- **灯光与指示灯：** 完整 RGB 取色器、灯条动画（`常亮`、`呼吸`、`彩虹`、`电量`、`扳机联动`）、亮度控制、玩家指示灯、麦克风静音指示灯覆盖、低电量红色闪烁与空闲变暗定时。
- **蓝牙音频、麦克风与音频转触觉：** 将电脑音频串流到手柄内置扬声器或 3.5mm 耳机接口，把手柄麦克风用作 Windows 输入设备，并将电脑或手柄音频转为实时高清触觉反馈。
- **摇杆、扳机、重映射与快捷键：** 径向/轴向死区、反死区、外死区、响应曲线、短行程扳机、完整的按键重映射、连发，以及**键盘快捷键、媒体键与多步宏**（例如把麦克风键绑定为 Discord 静音）。
- **触摸板鼠标、陀螺仪瞄准与 Flick Stick：** 把触摸板当作桌面鼠标（双指滚动、轻触点击、左右键分离），使用校准后的陀螺仪瞄准（鼠标或右摇杆），并用 **Flick Stick** 快速转身。
- **模拟器与 Mod 支持：** 内置 **CemuHook / DSU** 动作服务器（端口 `26760`），支持 Cemu、Dolphin、Ryujinx 与 RPCS3；另有 **兼容 DSX 的 UDP Mod 服务器**（端口 `6969`），供驱动自适应扳机与指示灯的 Mod 使用。
- **按程序配置与桌面体验：** 按游戏自动切换配置文件、TOML 导入/导出、系统托盘实时电量图标、桌面通知（连接、断开、低电量）、可选的蓝牙空闲自动断开、开机启动，以及内置的 GitHub Releases 自动更新。

## 系统要求

- Windows 10 或 Windows 11（x64）
- [Nefarius ViGEmBus](https://github.com/nefarius/ViGEmBus/releases) 驱动：用于 Xbox 360 与 DualShock 4 模拟
- [Nefarius HidHide](https://github.com/nefarius/HidHide/releases) 驱动（可选）：用于隐藏物理手柄
- [vadimgrn/usbip-win2](https://github.com/vadimgrn/usbip-win2/releases)（BSD-2-Clause，可选）：用于虚拟 DualSense 模拟。*反作弊提示：* 虚拟 USB/IP 模拟适用于单机与原生 DualSense 的 PC 游戏；在带有严格内核级反作弊的竞技游戏（如 FACEIT、Vanguard、Ricochet）中，请将 DSMaster 切换到 **直通** 模式（并避免运行 `usbip-win2`）。

## 构建

### MSVC（需 Windows 11 SDK）

```powershell
cargo build --release
```

### MinGW / GNU（`x86_64-pc-windows-gnu`）

```powershell
cargo build --profile gui
```

运行单元测试：

```powershell
cargo test
```

## 代码结构

- `src/protocol/` — 零分配的 DualSense USB/蓝牙报文解析与编码、输出报文解析/编码、IMU 校准、自适应扳机数据、合成功能报文（`0x05`、`0x09`、`0x20`），以及净室实现的 USB/HID 描述符。
- `src/hid/` — 重叠 I/O 的 Win32 HID 传输、三层虚拟设备自排除、PnP 设备插拔监视，以及蓝牙电源断开（`IOCTL_BTH_DISCONNECT_DEVICE`）。
- `src/emu/` — DualSense 到 XUSB/DS4 的映射、纯 Rust 的 `ViGEmBus` IOCTL 客户端，以及净室实现的 USB/IP v1.1.1 虚拟 DualSense 与 UAC 音频后端（`usbip-win2`）。
- `src/cloak/` — 直接调用 `HidHide` IOCTL 的客户端、虚拟设备安全保护与 NT 路径转换。
- `src/engine/` — MMCSS `"Games"` 级别的每手柄 I/O 循环、输入处理、鼠标/Flick Stick 与键盘/宏注入、CemuHook DSU 与 DSX UDP 服务器、`ArcSwap` 配置文件、前台程序监视，以及无等待的 `SeqLock` 遥测。
- `src/tray.rs`、`src/startup.rs`、`src/drivers.rs`、`src/updater.rs` — 动态电量系统托盘与通知、单实例保护、Windows 启动项注册、驱动安装程序与 GitHub Releases 更新器。
- `src/ui/` — GPUI 界面（`theme`、`widgets`、`icons`、`controller_view`、`DsMasterView`）。

## 免责声明

DSMaster 是一个独立的净室开源项目，与 Sony Interactive Entertainment LLC、Microsoft Corporation 或 Valve Corporation 没有隶属、认可或赞助关系。PlayStation、DualSense、DualShock 与 Xbox 均为其各自所有者的商标，此处仅用于互操作性识别。

## 许可证

基于 [MIT 许可证](LICENSE) 发布。
