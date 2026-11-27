# Fedora 自定义 niri：PipeWire SHM 屏幕共享交付说明

交付日期：2026-11-27。此版本在保留现有鼠标二维导航的基础上，回移上游 PipeWire 共享内存（SHM/MemFd）支持，供不兼容 DMA-BUF 的屏幕共享客户端协商使用。客户端能打开选择器，只能说明选择器可用；是否修复腾讯会议、飞书的实际共享，必须由另一台设备上的接收端确认。

本次没有执行 `sudo`、安装或降级系统软件包、修改用户配置、重启服务、退出或重启正在运行的桌面会话。下文带 `sudo` 的命令是供用户审阅后自行执行的操作说明。

## 源码范围与上游依据

原始自定义基线为 `b1ced9addc29dcfb9cdfec9b1aefab13da86ebf0`（`config: make mouse navigation trigger configurable`），其上游基线为 `8ed0da44d974c32c6877d2f4630c314da0717ecb`。SHM 回移序列结束于 `11e575247a3548459dc5b9a96def8d07b185db6e`。下表按应用顺序列出全部 **19 个**上游提交；每个本地提交都保留 `cherry picked from commit` 来源。

| 序号 | 本地提交 | 上游提交 | 内容 |
| --- | --- | --- | --- |
| 1 | `f7b3dfb4f0c371756b8bcaad850f80b952525c0a` | `a30ca7983b2f1fc3ddeb209b3fe18fa78e0dbd25` | 将帧头 PTS 设置为 -1，修正 GStreamer 将所有帧视为同一时间戳的问题 |
| 2 | `6c5a13f5e1a5b2daf02639210f8334975c5df497` | `aa1f64cbc7d35458997e492f589ad0f016e51acf` | 提取 `DmaNegotiation` |
| 3 | `8a0a17851ac04bfb2f838c2943367c0c17964a10` | `3644e03d2fb229994b324e3a248d2359a2ccdde6` | 整理 modifier 协商分支 |
| 4 | `8da39b8bfa5471a24be44da36fb2ff0097860523` | `4dc2750becd50dae0ed511a775888c63d4fb8db3` | 使用可选的 DMA 协商状态 |
| 5 | `b56ff52ad143bcdb2710d2576539f9a3287abec4` | `be6ec0a36696769bd9c0de9af4e1a291922516b6` | 初始协商提供 SHM fallback |
| 6 | `0e31396b0848c2082807bf3d516ab45981225e66` | `1cf98949af46eac04d764af110d8aa8750e74ef8` | 连接后处理 SHM 协商 |
| 7 | `280d28a7c4daceabe7220557239de39ddfbb4092` | `937a3b3342015cd77c1441aa6198ab73f9489ea7` | 增删 SHM 缓冲区 |
| 8 | `b295a444603e8445831b220472c6e1f697d8da1b` | `5b174f86fe281603778ac71bc7a54c9214489a56` | 按共享类型完成缓冲区元数据 |
| 9 | `bcde4f97f5d77705c9f3bd5382207439db31afa0` | `f6f8290dd8c7a3a581b9206ea994de0784a2bfa0` | 向 SHM 渲染和清屏 |
| 10 | `3d3d5b5cbcdba2519f8f0d83c395a4f22a76738e` | `94b7dcddac09737cf92ce6b2135f066fb7874268` | 提取缓冲区回调以便格式化 |
| 11 | `d686a44ddf85626b9cb2c3141fb0686d61dbd0b8` | `b754f26c3d8fea7203c3d5f2f258df927c98a828` | 简化 modifier fixation 分支 |
| 12 | `397c5f8f33582e3b646c1a4fcb372abfbe3bf928` | `403b283d52c7cdfbb0b775afd506eb92885fba65` | 增加 SHM 就绪日志 |
| 13 | `b232a5918303951288727bb2c78f222768909069` | `bfb5dd51b3bda39206cc3a60f52b533695c964b8` | 允许无 GBM 时使用 SHM |
| 14 | `5d392e93b5eeee0126f31dfd90c0facb017544da` | `f66343f37bde03ec06782f4229de5d2322722bd1` | 增加 `disable-pipewire-dmabuf` 调试选项 |
| 15 | `73982bcaed05e30a741086099a7ebb3b44d56316` | `6e6e829c113312e3076e42d5dbcf8f5c7bd9ab4e` | 渲染和清屏时借用 SHM 缓冲区 |
| 16 | `841cd24705b0ab88b1a1cac2dc02ac543417b23c` | `6b02f427d81d931fea51dfabadead509c318a07a` | 在缓冲区生命周期内保留映射 |
| 17 | `e91add213c3c5c9c93528edacdf44399c5626ea1` | `d5bc484df172c5aaf34e38a79b218ac41977c009` | 增加 SHM 映射 Tracy spans |
| 18 | `0b3d721548a12aa4be88a4da2149d81c1768109e` | `4fa7fdfc216b0a67fbe210394bae42e396623210` | 保持协商后的捕获帧间隔，避免累计调度漂移 |
| 19 | `11e575247a3548459dc5b9a96def8d07b185db6e` | `8be4c6df68ddef2afd4ccdde7f27dbc782c30603` | 说明捕获节奏的时间基准 |

依据包括 [SHM 主 PR #1791](https://github.com/niri-wm/niri/pull/1791)、[映射生命周期修正 PR #4588](https://github.com/niri-wm/niri/pull/4588)、[DMA-BUF 客户端兼容性讨论 #455](https://github.com/niri-wm/niri/issues/455)、[飞书共享问题 #2254](https://github.com/niri-wm/niri/issues/2254) 和 [相关问题 #3415](https://github.com/niri-wm/niri/issues/3415)。这些记录支持回移 SHM，但不能单独证明本机共享失败的原因。

`Cargo.toml` 和 `Cargo.lock` 相对原始自定义基线保持不变。现有 PipeWire 0.9、Smithay 和渲染接口已经具备本次需要的能力；回移时保留原来的 `iterate(Duration::ZERO)` 等兼容 API，无需升级 PipeWire 至 0.10、替换 Smithay 或把鼠标导航移植到新的主线快照。没有纳入后来的 DeviceFd 重构、ext-image-copy 重构或 `PipeWireStreamAddedV2` 门户接口变化。

实现和本地检查覆盖：

- 默认保留 DMA-BUF 优先级，为 BGRA/BGRx 分别提供无 modifier 的 SHM 备选；保留 modifier fixation 的 `MANDATORY` / `DONT_FIXATE` 语义。
- 无 GBM 或手动启用 `disable-pipewire-dmabuf` 时仅提供 SHM。
- 使用固定大小、加 seal 的 memfd，检查尺寸、stride、总长度和 SPA 可表示范围；每个缓冲区映射一次，释放时解除映射并关闭文件描述符。
- 通过现有 damage tracker 渲染，经 GPU readback 同步后复制到 SHM，发布完整 chunk 长度，并清除成功复用缓冲区上残留的损坏标记。
- 保留现有 DMA 同步和光标元数据/嵌入/隐藏模式；包含映射生命周期与帧节奏修正。
- 保留原有 `gestures { mouse-navigation "…" }` 配置和鼠标二维导航测试，保留上游 SHM 布局边界测试，增加协商备选/标志回归覆盖。

## 交付产物与备份

所有路径均为本机绝对路径。新旧 RPM 都在 `target` 之外；未安装到系统。开发分支为 `fix/pipewire-shm-v26.04`，原 `mouse-navigation` 分支仍指向 `b1ced9ad`。

| 项目 | 路径或信息 |
| --- | --- |
| 新 SHM RPM | `/home/caohanghang/gitprojects/niri/artifacts/shm-build/fedora-rpm/RPMS/x86_64/niri-26.04-2.mouse.navigation.shm.fc45.x86_64.rpm` |
| 新 RPM SHA256 | `91fd08a365f733da1a90b88b5ffc8795ee8c3f1bb8fe058845ce5cd2f5c9facc` |
| 新 RPM 构建源码提交、工作区状态 | `b3a0abd8123ce278e2cc6b95885af04e2492322f`；打包时只有交付文档和打包脚本来源记录修正在工作区，产品源码与此提交一致；二进制版本 `niri 26.04 (b3a0abd8)` |
| 原始备份目录 | `/home/caohanghang/gitprojects/niri/artifacts/pre-shm-20261127-122900` |
| 首选回滚 RPM（已验证安装载荷恢复包） | `/home/caohanghang/gitprojects/niri/artifacts/pre-shm-20261127-122900/installed-payload-recovery/RPMS/x86_64/niri-26.04-1.mouse.navigation.fc45.x86_64.rpm` |
| 首选回滚 RPM SHA256 | `e6873ee5259b86df959926e4beb4501379c5ea436de7ead7a3b2af87848516e7` |
| 原基线重新源码构建 RPM | `/home/caohanghang/gitprojects/niri/artifacts/original-rebuild/fedora-rpm/RPMS/x86_64/niri-26.04-1.mouse.navigation.fc45.x86_64.rpm` |
| 原基线源码重建 SHA256、构建验证 | `710c21327401b8addf48f6fff3eb928ad13ea0f139c6648f1ec155542ae0de35`；release 构建、现有配置验证、3 项鼠标导航测试、RPM 解包校验通过 |
| 构建与检查日志目录 | `/home/caohanghang/gitprojects/niri/artifacts/shm-build/logs` |
| 自动检查结果与测试统计 | nightly 全工作区格式检查、`cargo check --locked`、release 构建通过；标准自动测试 223 项通过，0 失败；现有配置、默认配置及强制 SHM 配置副本验证通过 |

构建环境采用固定 Fedora 45 镜像 `docker.io/library/fedora@sha256:53d138f25f6738257c78553d51369b662efc0e0eb1cd1556a2fe0ad5a115be88`，在隔离容器内使用 Fedora Rust/Cargo 1.100.0、GCC 16.2.1；宿主 `rpmbuild` 沿用之前成功的自定义布局和依赖。依赖包版本清单位于 `/home/caohanghang/gitprojects/niri/artifacts/shm-build/container-packages.txt`。格式工具固定为 nightly 2026-11-26，镜像下载的组件先通过官方 manifest SHA256 验证。

标准测试命令为 `cargo test --locked --workspace --exclude niri-visual-tests`，包含 niri 198 项、配置 21 项、wiki 1 项、IPC 2 项和 doc-test 1 项；3 项鼠标导航与 3 项 SHM 布局/协商检查包含在其中。未运行可选的长时间随机/slow 测试和视觉测试。测试输出保留一条原有 `src/layout/tests.rs` 的未使用 import 警告；RPM 保留原流程的缺少 changelog 时间戳警告，不影响通过。`cargo check` 命令为 `cargo check --locked --workspace --exclude niri-visual-tests`，release 使用 `cargo build --release --locked`，均使用默认功能（包括 PipeWire 屏幕共享）。

新包 95 个、源码重建旧包 67 个常规文件的 SHA256/权限已从解包载荷逐一检查，包内二进制与各自 release 构建完全一致；两包的 header/payload digests、宿主运行依赖及包内二进制的配置校验均通过。重建旧源码使用 `git archive`，按仓库 `export-ignore` 规则省略 wiki 图片，导致文档文件数不同；原二进制恢复包保留全部原安装文件。详细记录在 `/home/caohanghang/gitprojects/niri/artifacts/package-verification/results.json`。

原先安装用的原始 RPM 已被删除，不能声称找回了原 RPM 文件。首选回滚包从修改前备份的已安装文件重建，保留原来精确的程序二进制。验证记录位于 `/home/caohanghang/gitprojects/niri/artifacts/pre-shm-20261127-122900/installed-payload-recovery/validation.log`：103 条文件元数据及 Requires/Recommends/Provides 与原安装 RPM 数据库匹配，提取后的 95 个常规文件 SHA256 全部匹配，RPM header/payload digests 检查通过。它与被删除的原 RPM 并非相同 RPM 文件。目录内的 `*.first-unverified.rpm` 是早期中间产物，不能用于回滚。

原基线源码重建包则重新编译 `b1ced9ad`，可用于验证源码可重建；即使 NEVRA 与旧安装版本相同，也不能推断它的二进制与原安装二进制一致。默认回滚使用上表的已验证载荷恢复包。

备份目录还保留 `repository.bundle`、`source-b1ced9ad.tar.gz`、`worktree.patch`、鼠标导航补丁、`installed-niri-files.tar.gz`、`niri-user-config.tar.gz`、原 spec、原包元数据、`versionlock.toml` 和 `SHA256SUMS`。恢复旧 RPM 不需要覆盖当前用户配置。

## 用户自行安装与版本锁定

本机只读核对结果：Fedora 45 的 `/usr/bin/dnf` 指向 DNF5，版本为 `5.4.8.0`；`dnf5 --help` 支持 `--disable-plugin=versionlock`，`dnf5 versionlock --help` 支持 `delete` 和 `add`。以下命令使用本机的 `dnf` 命令名。

先核对当前版本、锁定状态和新 RPM 的 SHA256（必须与上表值相同）：

```sh
rpm -q niri
dnf versionlock list
sha256sum /home/caohanghang/gitprojects/niri/artifacts/shm-build/fedora-rpm/RPMS/x86_64/niri-26.04-2.mouse.navigation.shm.fc45.x86_64.rpm
rpm -K --nosignature /home/caohanghang/gitprojects/niri/artifacts/shm-build/fedora-rpm/RPMS/x86_64/niri-26.04-2.mouse.navigation.shm.fc45.x86_64.rpm
```

这些是本地自定义未签名 RPM；`--nosignature` 检查载荷和头部摘要，不代表签名认证。确认路径和散列后执行安装。单次禁用 versionlock 插件可以绕过旧锁，安装失败时旧锁仍然保留：

```sh
sudo dnf --disable-plugin=versionlock install /home/caohanghang/gitprojects/niri/artifacts/shm-build/fedora-rpm/RPMS/x86_64/niri-26.04-2.mouse.navigation.shm.fc45.x86_64.rpm
```

**仅在安装成功后**核对 `rpm -q niri` 输出为 `niri-26.04-2.mouse.navigation.shm.fc45.x86_64`，然后删除旧锁、锁定当前已安装版本并复查。不要在安装前删除旧锁。

```sh
rpm -q niri
sudo dnf versionlock delete niri
sudo dnf versionlock add niri
dnf versionlock list
/usr/bin/niri --version
```

安装替换磁盘文件不会让正在运行的旧 niri 进程自动加载新代码。保存工作后，用户自行完整注销并重新登录 niri 会话，再做下文验收。不要把在旧会话里执行 `/usr/bin/niri --version` 的结果当成当前合成器已经更新的证据。

## 默认自动协商与强制 SHM

正常使用无需增加配置，先以默认自动协商完成验收。自动模式允许客户端优先使用 DMA-BUF，也允许客户端选择 SHM；本机看到画面不能据此推断实际选择了哪种共享方式。

如需隔离 DMA-BUF 兼容性问题，用户可自行在当前生效配置的 `debug` 块中临时加入以下一行；已有 `debug` 块时合并进去。此处仅展示片段，本次工作没有写入用户配置。

```kdl
debug {
    disable-pipewire-dmabuf
}
```

若正在使用默认配置路径，可在用户编辑后自行验证；如果通过 `NIRI_CONFIG` 或 `--config` 指定了其他文件，改为该文件的绝对路径：

```sh
/usr/bin/niri validate --config /home/caohanghang/.config/niri/config.kdl
```

该选项在创建新的共享流时读取。确认配置已成功重载后，先彻底停止当前共享，再重新发起共享，使其重新协商。支持调试级日志的会话中，可只读查看：

```sh
journalctl --user -u niri.service --since "10 minutes ago" --no-pager
```

`negotiated inefficient shm stream, moving to ready state` 是本次 SHM 协商成功的 debug 日志。若会话未记录 debug 级日志，缺少此行并不能证明未使用 SHM；不要为获取日志启动第二个会话实例或重启门户。强制 SHM 后重复完整验收。完成后由用户移除这行、确认配置重载、停止并重新开始共享，再回到自动模式。

## 腾讯会议、飞书与 Firefox 人工验收

以下验收尚需在真实新会话及真实客户端中执行。构建、单元测试、配置验证和选择器预览都不能替代接收端确认。建议记录 niri RPM 版本、客户端版本、Wayland/Xwayland 运行方式、显示器分辨率和缩放、自动/强制 SHM 模式，以及失败时的日志时间。

先准备另一台设备或另一个参会者作为接收端；共享源显示持续变化的秒表、滚动文字或动画，并移动鼠标。接收端必须实际看到连续变化的内容和移动光标，不能只看发送端预览或一个静态首帧。

1. **腾讯会议**：进入测试会议，由另一台设备加入。依次共享一个窗口和整块屏幕，由接收端逐项确认下表。停止共享后重新选择目标并再次共享。
2. **飞书**：进入测试会议，使用独立接收端重复窗口和整屏共享。记录具体飞书版本与运行方式，不把腾讯会议通过直接计为飞书通过。
3. **Firefox**：使用 Firefox 中支持屏幕共享的 WebRTC 通话页面，建立有实际远端接收画面的会话，重复窗口和屏幕共享。也可先用 [WebRTC getDisplayMedia 示例](https://webrtc.github.io/samples/src/content/getusermedia/getdisplaymedia/)检查浏览器本地捕获，但示例预览通过不能代替远端通话验收。若客户端或浏览器未提供某类目标，记录为该项不可测。

三种客户端都要在默认自动模式和强制 SHM 模式分别记录以下结果：

| 检查 | 通过条件 |
| --- | --- |
| 窗口共享 | 接收端持续显示目标窗口的动态内容，无黑屏、加载停滞、花屏或首帧冻结 |
| 屏幕共享 | 接收端持续显示整屏动态变化；多显示器时记录所选输出，不能误共享其他屏幕 |
| 光标 | 在客户端配置为显示光标时，接收端看到光标随发送端移动，位置正确，无旧光标残影 |
| 窗口 resize | 共享期间反复调整目标窗口大小，接收端继续更新，尺寸正确，无撕裂、越界画面或卡死 |
| 停止并重开 | 连续完成至少 3 次停止、重新选择目标和开始共享，每次接收端均恢复动态画面 |
| 连续共享 | 每种模式、每种客户端至少连续运行 5 分钟，持续产生画面变化，观察卡顿、冻结、闪退和资源持续增长 |
| 鼠标二维导航 | 按现有自定义触发键拖动，水平方向移动视图、垂直方向切换工作区；共享前、共享中和共享结束后均与旧版一致 |

鼠标导航沿用用户原本的触发配置；不要为了测试覆盖配置。若原来是 `MouseForward`，使用前进侧键；若原来是 `Mod+MouseMiddle`，使用原组合。共享窗口时应继续捕获原选定窗口；共享整屏时接收端应看到相应的视图/工作区变化。

验收记录表（每格填写结果、接收端确认人/设备及时间；未测保留“未测”）：

| 客户端 | 自动协商：窗口/整屏/光标/resize/重开/5 分钟/导航 | 强制 SHM：窗口/整屏/光标/resize/重开/5 分钟/导航 |
| --- | --- | --- |
| 腾讯会议 | 未测 | 未测 |
| 飞书 | 未测 | 未测 |
| Firefox WebRTC | 未测 | 未测 |

若自动模式失败而强制 SHM 成功，记录差异后可以由用户决定保留临时选项；SHM 包含 GPU readback 和内存复制，应同时观察高分辨率共享时的负载与流畅度。两种模式都失败时保留接收端现象、客户端版本和日志，不据此改写系统门户配置。

## 回滚到原二进制

首选下面已验证的安装载荷恢复 RPM。先核对其 SHA256 必须为 `e6873ee5259b86df959926e4beb4501379c5ea436de7ead7a3b2af87848516e7`：

```sh
sha256sum /home/caohanghang/gitprojects/niri/artifacts/pre-shm-20261127-122900/installed-payload-recovery/RPMS/x86_64/niri-26.04-1.mouse.navigation.fc45.x86_64.rpm
rpm -K --nosignature /home/caohanghang/gitprojects/niri/artifacts/pre-shm-20261127-122900/installed-payload-recovery/RPMS/x86_64/niri-26.04-1.mouse.navigation.fc45.x86_64.rpm
sudo dnf --disable-plugin=versionlock downgrade /home/caohanghang/gitprojects/niri/artifacts/pre-shm-20261127-122900/installed-payload-recovery/RPMS/x86_64/niri-26.04-1.mouse.navigation.fc45.x86_64.rpm
```

**仅在降级成功后**，确认安装版本为 `niri-26.04-1.mouse.navigation.fc45.x86_64`，再刷新锁：

```sh
rpm -q niri
sudo dnf versionlock delete niri
sudo dnf versionlock add niri
dnf versionlock list
```

若用户曾手动加入 `disable-pipewire-dmabuf`，回到旧版前也应由用户移除这行；旧版不认识这个新增配置。保存工作后自行注销并重新登录，才能实际运行回滚后的旧二进制。本次不会替用户恢复配置归档或重启会话。

只有在已经安装相同旧 NEVRA、但需要用原二进制覆盖该版本的源码重建包或修复损坏文件时，`downgrade` 才不适用。这种应急情形可明确使用同一个已验证恢复包执行 `reinstall`，成功后按上面的命令刷新锁：

```sh
sudo dnf --disable-plugin=versionlock reinstall /home/caohanghang/gitprojects/niri/artifacts/pre-shm-20261127-122900/installed-payload-recovery/RPMS/x86_64/niri-26.04-1.mouse.navigation.fc45.x86_64.rpm
```

原基线的源码重建包保留作独立验证和备选，不替代默认的原二进制恢复包；两个旧包名称和 NEVRA 相同，执行前务必核对完整目录及各自散列。

## 重现构建与打包

容器 `niri-shm-build-20261127` 保留供复现；所有 Cargo 缓存位于工作目录 `.build-env/cargo`。下面只执行构建，不安装宿主软件。使用该容器的已备妥环境：

```sh
cd /home/caohanghang/gitprojects/niri
podman start niri-shm-build-20261127
podman exec -e CARGO_HOME=/work/.build-env/cargo -e CARGO_BUILD_JOBS=4 niri-shm-build-20261127 cargo check --locked --workspace --exclude niri-visual-tests
podman exec -e CARGO_HOME=/work/.build-env/cargo -e CARGO_BUILD_JOBS=4 -e CARGO_PROFILE_DEV_DEBUG=1 -e LIBGL_ALWAYS_SOFTWARE=1 niri-shm-build-20261127 cargo test --locked --workspace --exclude niri-visual-tests
podman exec -e LD_LIBRARY_PATH=/work/.build-env/nightly-fmt/rustc-nightly-x86_64-unknown-linux-gnu/rustc/lib -e RUSTFMT=/work/.build-env/nightly-fmt/rustfmt-nightly-x86_64-unknown-linux-gnu/rustfmt-preview/bin/rustfmt niri-shm-build-20261127 cargo fmt --all -- --check
podman exec -e CARGO_HOME=/work/.build-env/cargo -e CARGO_BUILD_JOBS=4 niri-shm-build-20261127 cargo build --release --locked
```

宿主打包脚本拒绝覆盖已有同名 RPM。重新打包时指定新的空输出目录：

```sh
/home/caohanghang/gitprojects/niri/packaging/fedora/build-rpm.sh /home/caohanghang/gitprojects/niri /home/caohanghang/gitprojects/niri/artifacts/shm-repack 2.mouse.navigation.shm
```

旧基线源码保留在 `/home/caohanghang/gitprojects/niri/.build-env/original`，以相同容器编译，构建时显式设置 `NIRI_BUILD_COMMIT=b1ced9ad`。旧版打包选择 release `1.mouse.navigation` 并使用单独输出目录。打包源需取确定的提交，避免后来修改源码后误称与本次产物一致。
