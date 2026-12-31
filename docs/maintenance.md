# 版本与反馈 · Versions and feedback

先在[变更记录](../CHANGELOG.md)核对版本，再看[平台支持](quality-baseline.md)与[迁移规则](../API.md#兼容与迁移)。本地文档中的版本来自 Cargo 清单，提交编号来自生成文档时使用的源码。开发快照会标记未提交改动。只有实际发布的版本才能作为跨版本升级起点。

Match the [changelog](../CHANGELOG.md) to the dependency in your lockfile. Review the [support matrix](quality-baseline.md) and [migration policy](../API.md#兼容与迁移). A local snapshot records its checkout and package version. A development snapshot does not establish publication.

## 离线查阅 · Offline reference

在源码根目录使用 Python 3.11 或更新版本。依赖仅用于生成文档。生成后可直接打开 `target/docs/index.html`，无需启动服务器。选择对应版本和提交，使用 Ctrl+K、⌘K 或 / 查找组件、方法、任务与已知限制。用方向键浏览结果，Enter 跳转，Esc 返回。复制命令前先核对版本。

```sh
python -m pip install -r tools/docs-requirements.txt
python -B -X utf8 tools/build_docs.py
python -B -X utf8 tools/test_docs.py
```

Build each checkout into the same local library. Pass `--source ../other-checkout` to index a second checkout. Use `--output` to choose a separate library. Each snapshot contains its own reference pages, local search and linked source excerpts. External issue and upstream links require a network connection. No publication is performed.

## 复现一项问题 · Report a problem

1. 在[任务指南](tasks.md)找到对应组件，再从[组件索引](components/README.md)复制最小示例。先排除业务网络与真实数据。
2. 在同一份依赖和功能开关下复现，记下完整操作、期望与实际差异。仅提供脱敏日志或截图。
3. 使用[缺陷表单](https://github.com/Y-ASLant/ElegantUI/issues/new?template=bug_report.yml)或将下方记录交给项目维护者。尚未合入默认分支的模板可查看[本地副本](../.github/ISSUE_TEMPLATE/bug_report.yml)。

Start from a [standalone application](../CONTRIBUTING.md#保留可运行的宿主--export-runnable-apps). Reduce the problem to one window, one component and one interaction. Share the smallest reproducible example, the expected behavior and a regression check. Use synthetic data.

```text
组件与任务 / Component and task
版本、提交、功能开关 / Version, commit and features
平台、GPU、缩放、输入法 / OS, graphics, scale and input method
最小代码与命令 / Minimal example and command
复现步骤与频率 / Steps and frequency
期望与实际 / Expected and actual behavior
最后正常版本与规避方法 / Last good version and workaround
回归测试与复测结果 / Regression check and result
```

## 维护节奏 · Maintenance

| 频率 | 责任角色 | 需要留下的结果 |
| --- | --- | --- |
| 发现阻断时 | SDK 维护者和平台维护者 | 崩溃、数据丢失、串写、键盘无法退出、重复提交或无法恢复的黑窗立即进入发布阻断清单。记录受影响版本、规避方法、修复和回退路径。 |
| 每周 | 缺陷分级由 SDK 维护者负责 | 去重、标记严重性与受影响的任务。为每项安排复现环境、修复负责人和下一次复测。回看试用者与社区反馈，保留无法复现的缺失条件。 |
| 每月 | 上游差异由 Kit 集成维护者负责 | 核对[上游模块与方法](kit-parity.md)、[默认值](defaults.md)与锁文件差异，评估升级影响、兼容期和迁移成本。记录社区高频问题与文档缺口。 |
| 每次候选 | 发布维护者汇总，平台维护者复核 | 对照[质量矩阵](quality-matrix.md)，注明提交、功能集、回归证据和未测设备。更新文档快照，核对包与发布说明，指定紧急修复联系人和最终批准人。 |

Triage defects and community feedback weekly. Review upstream Kit changes, migration costs and documentation gaps monthly. Blocking regressions require immediate review. These are maintenance responsibilities. This repository creates no reminders or automatic releases.

## 升级与回退 · Upgrade and rollback

保存可恢复的锁文件和脱敏配置。在独立分支运行同一应用与相同输入，核对旧主题、输入组合、事件次数和配置读回。失败时恢复原依赖、锁文件和兼容配置，再复跑同一组操作。用[验收模板](../CONTRIBUTING.md#反馈与版本复核)记录结果。

Keep a working lockfile and a restorable copy of the configuration. Compare the same application before and after the dependency change. Check existing themes, serialized values, focus, keyboard actions and event counts. To roll back, restore dependencies, the lockfile and configuration together, then repeat the original checks.
