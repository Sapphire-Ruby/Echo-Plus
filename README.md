# Echo-Plus

[下载 Windows x64 安装包](https://github.com/Sapphire-Ruby/Echo-Plus/releases/latest/download/Echo-Setup-x64.exe) · [版本记录和 SHA-256 校验值](https://github.com/Sapphire-Ruby/Echo-Plus/releases)

Echo-Plus 是基于 [Echo 0.3.0](https://github.com/Mystic-Stars/echo/tree/feae705ae7a2588c39feeebd4be8c39a00428745) 的 Windows 社区版本。安装后程序名仍是 **Echo**。在「设置 → 关于」里可以确认版本和更新来源。

## 屏幕使用

在 **日、周、月、年、累计** 之间切换。「年」展示十二个月的趋势，可用左右箭头翻到其他年份。「累计」从最早的屏幕记录算到今天。

在年或累计视图搜索应用，点击应用名称可以查看首次和最近使用时间、总时长、活跃天数、单日峰值以及每段前台使用的起止时间。应用在后台常驻的时间不计入。支持上游的应用改名和分组功能。

![屏幕使用的年度视图](docs/year.png)

<details>
<summary>展开查看应用的使用明细</summary>

![单个应用的年度详情](docs/application.png)

</details>

## 键盘统计

同样提供 **日、周、月、年、累计**。按键总数、键盘热力图、快捷键排行、一天内各小时的按键分布和鼠标统计都会随时间范围变化。选「年」后可切换年份，选「累计」则从最早的输入记录算到今天。

![键盘统计的累计视图](docs/keyboard.png)

上方截图均由模拟记录生成。键盘和屏幕各自按实际数据统计，只有前台时长的历史数据不能还原按键次数。保留上游 0.3.0 的历史导入机制。按天导入的屏幕汇总单独展示，输入汇总与原生记录重叠的日期优先使用原生记录。

## 安装或升级

适用于 Windows 10 1903 及以上版本和 Windows 11 的 x64 环境。下载 `Echo-Setup-x64.exe` 后运行。安装包未做代码签名，Windows 可能提示发布者未知。可在 PowerShell 中运行 `Get-FileHash .\Echo-Setup-x64.exe -Algorithm SHA256`，与对应版本的 `SHA256SUMS.txt` 核对。

**本分支与上游共用安装标识、程序名和本机数据目录。** 如果已安装原版，建议先退出界面和托盘后台，备份 `%LOCALAPPDATA%\Echo`，再覆盖安装。无需先卸载。已保存在本机的记录继续使用，安装包不含用户数据库、历史备份。换电脑时还需要另外迁移自己的数据。

### 更新渠道

从 **0.3.1** 起，手动检查和自动更新只使用 [Sapphire-Ruby/Echo-Plus 的正式发布](https://github.com/Sapphire-Ruby/Echo-Plus/releases/latest)。自动更新开关沿用本机设置。启用后后台会定期检查，主窗口关闭时可安装更高版本。应用不会自动同步原作者的新版。

**已安装原版或 0.2.1.1 的用户**须先从上方链接下载并覆盖安装一次。旧版内置的检查更新仍指向上游。无需另外卸载，共用安装项的卸载器会移除当前版本。

发布者使用三段式版本号和形如 `v0.3.1` 的标签。将 `Echo-Setup-x64.exe` 与 `SHA256SUMS.txt` 附加到正式 Release，标为 Latest。客户端仅接受本仓库对应标签下的固定安装包，并对照 GitHub 返回的大小和 SHA-256 校验下载文件。

## 从源码构建

在 Windows x64 上准备 Rust 1.94 或兼容版本、相应的 Windows 编译和资源工具，以及 [Inno Setup 6](https://jrsoftware.org/isinfo.php)。本次发布使用 Rust 1.94 的 GNU 工具链、MinGW-w64 和 Inno Setup 6.7.3。界面使用 Windows 系统字体。安装向导优先使用 Inno Setup 的简体中文翻译，也可从 [Inno Setup 翻译项目](https://github.com/jrsoftware/issrc/tree/main/Files/Languages) 获取 `ChineseSimplified.isl` 并放在 `installer` 下，缺少时向导使用英文。

在仓库根目录打开 PowerShell。如果 ISCC.exe 已加入 PATH，可省略 `-Iscc` 参数。

```powershell
.\scripts\package.ps1 -Iscc 'C:\Program Files (x86)\Inno Setup 6\ISCC.exe'
```

安装包和校验文件会出现在 `dist` 目录。只编译程序可运行 `cargo build --locked --release -p echo-ui -p echo-daemon`。

### 验证统计与界面

在单独的 PowerShell 窗口中运行以下命令。界面测试需要 Python 3，测试数据写入新建的临时目录。

```powershell
$env:ECHO_DATA_DIR = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
$env:ECHO_NO_DAEMON = '1'
python .\crates\echo-ui\tests\lifetime_fixture.py
cargo test --locked -p echo-core
cargo test --locked -p echo-ui pages::screen
cargo test --locked -p echo-ui pages::keyboard
cargo test --locked -p echo-ui lifetime_flow -- --ignored --nocapture
```

测试生成的界面预览在 `$env:ECHO_DATA_DIR\preview`。

## 来源与许可

感谢 Mystic-Stars 与 Echo 贡献者。上游基线为 [Echo v0.3.0](https://github.com/Mystic-Stars/echo/tree/feae705ae7a2588c39feeebd4be8c39a00428745)。

- 2026-12-27 · Sapphire-Ruby 更新至 0.3.1。合入上游 0.3.0，新增键盘年度与累计统计、独立更新渠道、安装包校验与相应测试。
- 2026-12-24 · Sapphire-Ruby 基于 Echo 0.2.1 发布 0.2.1.1。新增屏幕年度与累计统计、应用搜索与分段明细，调整字体回退、安装脚本和版本显示。

本项目依照 [GPL-3.0-only](LICENSE) 发布。第三方声明见 [THIRD-PARTY-NOTICES.txt](installer/THIRD-PARTY-NOTICES.txt) 和 [RUST-NOTICES.txt](installer/RUST-NOTICES.txt)。
