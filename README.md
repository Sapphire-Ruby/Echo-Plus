# Echo-Plus

[下载 Windows x64 安装包](https://github.com/Sapphire-Ruby/Echo-Plus/releases/latest/download/Echo-Setup-x64.exe) · [版本记录和 SHA-256 校验值](https://github.com/Sapphire-Ruby/Echo-Plus/releases)

Echo-Plus 是 [Echo](https://github.com/Mystic-Stars/echo) 的社区分支。安装后程序依然叫 **Echo**。打开「屏幕使用」，就能在 **日、周、月、年、累计** 五个范围之间切换。

- **年**　用左右箭头切换自然年。每个月的柱形对应当月的前台使用时间，下面的应用排行也会随年份切换。
- **累计**　从第一条记录看到今天。搜索应用，点击排行中的名称，查看首次与最近一次使用时间、累计时长、活跃天数、单日峰值和每段使用的起止时间。
- **日、周、月**　沿用 Echo 的短期统计。历史视图遵循本机的统计日分界和应用排除设置。

![屏幕使用的年度视图](docs/year.png)

<details>
<summary>展开查看单个应用的年度详情</summary>

![一个模拟应用的使用详情](docs/application.png)

</details>

以上截图使用脚本生成的示例数据。统计反映应用在前台的时间，后台常驻的时间不计入。

## 安装或升级

适用于 Windows 10 1903 及以上版本和 Windows 11 的 x64 环境。下载 `Echo-Setup-x64.exe` 后运行。安装包未做代码签名，Windows 可能提示发布者未知。可在 PowerShell 中运行 `Get-FileHash .\Echo-Setup-x64.exe -Algorithm SHA256`，与对应版本的 `SHA256SUMS.txt` 核对。

**本分支与上游共用安装标识、程序名和本机数据目录。** 如果已安装原版，建议先退出界面和托盘后台，备份 `%LOCALAPPDATA%\Echo`，再覆盖安装。无需先卸载。已保存在本机的记录继续使用，安装包不含用户数据库、历史备份或迁移工具。换电脑时还需要另外迁移自己的数据。

**后续更新**　请收藏上方的下载链接。应用内的「检查上游更新」连接原版 Echo，安装上游版本会覆盖本分支的扩展功能。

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
cargo test --locked -p echo-ui pages::screen
cargo test --locked -p echo-ui lifetime_flow -- --ignored --nocapture
```

测试生成的界面预览在 `$env:ECHO_DATA_DIR\preview`。

## 来源与许可

基于 Mystic-Stars 及贡献者的 [Echo v0.2.1](https://github.com/Mystic-Stars/echo/tree/69aa04b8bba650b92d8c24ad07d2a0e1b294b7d3)。感谢上游作者。

Sapphire-Ruby 于 2026-12-24 发布修改版 0.2.1.1，新增年度和累计统计、应用搜索、分段明细及相应测试，调整系统字体回退、版本显示、安装脚本和发布说明。沿用上游的记录服务与数据库格式。Cargo 工作区版本为 0.2.1，Windows 文件版本的第四段表示本分支的修订号。

本项目依照 [GPL-3.0-only](LICENSE) 发布。第三方声明见 [THIRD-PARTY-NOTICES.txt](installer/THIRD-PARTY-NOTICES.txt) 和 [RUST-NOTICES.txt](installer/RUST-NOTICES.txt)。
