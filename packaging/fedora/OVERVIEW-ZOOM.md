# 动画总览缩放

开发分支：`feat/overview-zoom-shm-v26.04`。基于 SHM 定制版 `2eda264e0f6e11b8b8a93b82763b56aa768d361a`，保留 PipeWire SHM/DMA-BUF、`disable-pipewire-dmabuf` 和 `gestures { mouse-navigation "MouseForward" }`。

## 代码来源

[PR #3194](https://github.com/niri-wm/niri/pull/3194) 的最终 head 为 `c2f55397be9aac6b85c45f1aadd4db0345423527`，相对于其上游基线 `feb3e43f1475e0865bb89cbd1e898b34d1d2ccf6` 的功能净补丁已移植为本地提交 `17540859`。它包含 23 项非合并功能提交，包括 jtaala 的关闭动画和记忆缩放修正；排除 49 项历史中的主线同步合并。完整功能提交列表记录在该提交说明和 `artifacts/overview-zoom/upstream/niri-pr3194-feature-commits.txt`。

PR 于 2026-11-25 被作者关闭，未合并上游，功能分支已删除；页面未明确说明关闭原因。源仓库已改名为 [barrulus/biri](https://github.com/barrulus/biri)。本次也核对了作者现有 main 的固定提交 `1006ead5c96406fb27b7e83eeb0b45df0ea84a22`：动态缩放仍采用同一套 presets、动作和弹簧动画，另外加入了 consolidated-carousel、shader 和隔离输出等功能。本次移植保留较小范围，没有引入这些额外功能或作者整个 main。

本地额外修正：

- 全局布局与各输出读取同一动画当前值，使拖动、命中测试与渲染使用一致缩放。
- 普通关闭和自动关闭保留进行中的缩放动画；快速关闭后反向滚动重新打开也从当前画面开始。
- 热重载 `overview.zoom` 更新运行时缩放；打开时平滑过渡；触摸板进入总览遵守 `zoom-remember-last`。
- 校验档位为有限的 `0.0001..=0.75`，与现有渲染范围一致；允许空、无序和重复列表。浮点比较使用 `total_cmp`，缩短列表后循环索引保持有效。
- 更新过时的 IPC/文档行为说明，增加针对上述路径的回归测试。

没有升级 Cargo 依赖；没有修改用户配置、安装软件包、使用 sudo、改版本锁或退出桌面会话。

## 使用

将 [overview-zoom.kdl](./overview-zoom.kdl) 中的字段合并到现有相应配置块，保留原有块内容。同名快捷键已有绑定时先解决重复。示例：

```kdl
overview {
    zoom-presets 0.75 0.65 0.55 0.45 0.35 0.25 0.15
    zoom-remember-last true
}
animations {
    overview-zoom {
        spring damping-ratio=1.0 stiffness=800 epsilon=0.0001
    }
}
binds {
    Ctrl+WheelScrollUp cooldown-ms=100 { overview-zoom-in; }
    Ctrl+WheelScrollDown cooldown-ms=100 { overview-zoom-out; }
}
```

上滚放大，下滚缩小，按离散档位切换，每档之间平滑动画。档位越密，单次变化越小。`cooldown-ms` 可自行调整滚轮触发间隔。可另绑定 `overview-zoom-cycle`，加 `reverse=true` 反向循环列表。

沿用 PR 行为：关闭状态下 Ctrl+下滚会自动进入总览的最大档；总览已在最大档时 Ctrl+上滚会退出总览；最小档继续下滚保持不变。Ctrl+滚轮因此是全局绑定，会占用应用原本的同名组合。没有设置档位或列表为空时三个缩放动作均不生效。`zoom-remember-last` 默认 true；false 时通过普通快捷键/热角/手势进入总览使用 `overview { zoom }`，缩放动作自动进入时仍使用它选定的档位。全局 `animations { off; }` 和单独的 `overview-zoom { off; }` 均遵循现有动画开关。

## 验证与产物

格式、检查、测试与 release 构建使用上次已准备好的 Fedora 45 容器 `niri-shm-build-20261127`，Cargo.lock 不变。标准测试总计 234 项通过，0 失败：niri 206、配置 24、wiki 1、IPC 2、doc-test 1。包含 8 项 overview 布局测试、3 项新配置测试及原鼠标导航/SHM 回归测试。保留一条原有测试 unused import 警告。现有 config、新示例、含 SHM 与 MouseForward 的组合配置使用新二进制验证。日志和校验文件在 `artifacts/overview-zoom/`。

新 RPM：

```text
/home/caohanghang/gitprojects/niri/artifacts/overview-zoom/fedora-rpm/RPMS/x86_64/niri-26.04-3.mouse.navigation.shm.overviewzoom.fc45.x86_64.rpm
```

新 RPM SHA256：`3df7242b0fe312984d3631edc181563c7fbe2420cbaa4846550a6c4be4a76084`。

散列也见 `artifacts/overview-zoom/fedora-rpm/SHA256SUMS`；`source-commit.txt`、`source-status.txt` 和 `binary-version.txt` 记录实际构建版本。二进制来自 `1b95416f7c3780762dd891b27a82c49b3179bf5e`（`niri 26.04 (1b95416f)`）；打包时工作区仅有无关滚轮示例恢复为原文的文档修正，产品源码与该提交一致。RPM 的 95 个常规文件摘要、权限、release 二进制一致性、宿主依赖和提取后二进制配置校验均通过，详见 `artifacts/overview-zoom/package-verification/results.json`。旧 SHM RPM 继续保留：

```text
/home/caohanghang/gitprojects/niri/artifacts/shm-build/fedora-rpm/RPMS/x86_64/niri-26.04-2.mouse.navigation.shm.fc45.x86_64.rpm
SHA256: 91fd08a365f733da1a90b88b5ffc8795ee8c3f1bb8fe058845ce5cd2f5c9facc
```

本次源码和配置备份位于 `artifacts/overview-zoom/pre-change/`。首次自定义版本恢复包和完整回滚说明仍见 [SCREENCAST-SHM.md](./SCREENCAST-SHM.md)。

## 自行安装与回滚

下列 sudo 命令仅供用户自行执行，本次未执行。先核对 SHA256 和 RPM 摘要：

```sh
cd /home/caohanghang/gitprojects/niri
sha256sum -c artifacts/overview-zoom/fedora-rpm/SHA256SUMS
rpm -K --nosignature artifacts/overview-zoom/fedora-rpm/RPMS/x86_64/niri-26.04-3.mouse.navigation.shm.overviewzoom.fc45.x86_64.rpm
sudo dnf --disable-plugin=versionlock install /home/caohanghang/gitprojects/niri/artifacts/overview-zoom/fedora-rpm/RPMS/x86_64/niri-26.04-3.mouse.navigation.shm.overviewzoom.fc45.x86_64.rpm
```

安装成功且 `rpm -q niri` 显示新版本后再更新锁：

```sh
sudo dnf versionlock delete niri
sudo dnf versionlock add niri
dnf versionlock list
niri validate --config /home/caohanghang/.config/niri/config.kdl
```

保存工作后自行注销并重新登录，正在运行的旧会话不会自动换成新合成器。安装后可自行合并示例配置并验证。

回滚到上一版 SHM 包前，自行移除本次新增的 `zoom-presets`、`zoom-remember-last`、`overview-zoom` 动画及三个缩放动作绑定（旧版本不认识这些字段），保留原有鼠标导航/SHM 配置。然后：

```sh
sudo dnf --disable-plugin=versionlock downgrade /home/caohanghang/gitprojects/niri/artifacts/shm-build/fedora-rpm/RPMS/x86_64/niri-26.04-2.mouse.navigation.shm.fc45.x86_64.rpm
```

降级成功后重新 `versionlock delete/add niri` 并自行注销重登。回到最初 MouseForward 原二进制使用 SCREENCAST-SHM.md 中的恢复包命令及相应配置清理。

## 人工验收

真实会话的视觉流畅性尚未验证，自动测试不能替代真机体验。建议依次检查：

1. 普通快捷键进入总览，Ctrl+滚轮从最大档到最小档再返回，观察动画和方向；快速连续滚动和反向滚动没有瞬移。
2. 动画进行中点击窗口或按 Enter/Esc 退出；立即反向滚动重新进入，画面无跳变，窗口选择正确。
3. 最大档上滚退出、关闭状态下滚进入、最小档继续下滚不变化；多显示器时画面缩放同步。
4. 总览中拖动窗口、切换工作区、点击窗口；MouseForward 二维导航与原来一致。配置重载及触摸板总览手势行为正确。
5. 保持原 SHM 屏幕共享验收流程，接收端检查腾讯会议/飞书/Firefox 动态画面。本次仍未声称实际会议黑屏已彻底修复。
