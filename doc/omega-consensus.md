# Omega 共识规则与实施基线

## 项目方向

Omega（西牛加贝）是一条全新的 C++ 区块链及原生币，采用 Bitcoin Core 作为代码底座，并以 Bitcoin 成熟的共识机制为默认方案。用户已明确授权：日常技术细节按规范由 Cue 选择并推进，不再反复要求用户回答其无法判断的技术问题。

## 首版共识默认值

在没有相反明确要求时，首版按 Bitcoin 主网的经济与工作量证明参数实现：

- 工作量证明：SHA-256d；
- 目标出块间隔：600 秒；
- 难度调整：每 2,016 个区块调整一次，调整跨度按 14 天计算，并沿用 Bitcoin Core 的难度校验算法；
- 初始区块补贴：50 OMEGA；每 210,000 个区块减半；
- 记账精度：1 OMEGA = 100,000,000 个最小单位，发行量约 2,100 万 OMEGA；
- 交易、区块、UTXO、脚本和网络协议：以仓库所固定 Bitcoin Core 快照中的实现为起点，任何偏离都必须有明确理由、相应测试和文档记录。

这些是本项目的工程默认值；它们不代表主网已经上线、已经有矿工或已经具有市场价值。

## Omega 与 Bitcoin 必须分开的链身份

共识机制相同，不等于可以共用同一条网络。Omega 必须拥有自己的创世区块、P2P 消息标识、默认端口、地址前缀、数据目录及测试网络身份。除非 Omega 自己实际运营相应基础设施，否则不得沿用 Bitcoin 的 DNS 种子、固定种子、链状态统计、历史检查点、AssumeValid 或 AssumeUTXO 快照；这些值绑定 Bitcoin 的历史链，不能用于 Omega。

对新链审计共识代码时，Bitcoin 既有的历史激活高度、历史区块哈希例外和启动时期策略也不能不加检查地复制。实现应在 Omega 从创世开始所需的规则与 Bitcoin 当前规则之间作一致、可复现的选择，并为创世和激活规则编写专门测试。

## 已撤回的旧草案

用户已撤回此前讨论的 2029 年 7 月 13 日目标日期、约 115.4 秒出块间隔，以及由该讨论派生出的难度和 Taproot 激活参数。它们不属于当前 Omega 规则，也不得用于修改代码或测试，除非用户日后明确重新提出。

## 当前仓库状态

私有仓库目前是 Bitcoin Core 源码树的独立快照，保留上游目录布局、MIT 许可文件及源码版权声明；已记录的上游快照为 [`aa38c399a16365a2728a9879f65f8eb63674d3a9`](https://github.com/bitcoin/bitcoin/commit/aa38c399a16365a2728a9879f65f8eb63674d3a9)。已实现并验证 `omegaregtest` 本地回归网；随后新增 `omegatestnet` 开发网络配置，沿用 Bitcoin Testnet4 的 10 分钟目标间隔、两周/2,016 区块难度调整、BIP94 防时间扭曲规则和 210,000 区块减半规则，同时使用独立创世区块、消息标识、端口和地址前缀，并禁用 Bitcoin 的种子节点、历史工作量、AssumeValid 和 UTXO 快照。完整 848 项 C++ 单元测试、双节点手动互联功能测试及 smoke test 均通过。`omegatestnet` 尚无运营中的种子或固定节点，只能由运营者手动配置 peer 互联；它不是已上线的公共服务，也不具备主网级经济安全。当前构建关闭了 GUI，因此 GUI 专属改动仍需在具备 Qt 依赖的构建中验证。Omega 主网尚未实现，默认 `main` 仍是 Bitcoin 主网参数。

### `omegatestnet` 测试网络开发配置

这是可供多节点手动互联的测试网配置，不代表已有公开节点或运营服务：

- 链名/数据目录：`omegatestnet`；P2P 端口 `38444`，RPC 端口 `38443`；P2P magic 为 ASCII `OMTN`（`4f4d544e`）。
- 创世区块：时间戳 `1796763600`（2026-12-08 21:00 UTC）、nonce `9822668`、bits `0x1e00ffff`；coinbase 输出是带 `OMEGATEST` 标记的不可花费 `OP_RETURN`。预期 genesis hash 为 `00000016f35f684fdb111376675e9d026f80c681536f1472508663bc6f141f8f`。
- 沿用 Bitcoin Testnet4 的区块间隔、难度调整算法、最小难度测试网规则、BIP94 和部署规则，并每 210,000 个区块减半。为确保标准难度计算的中间乘法不溢出，测试网 PoW 上限设为 `0x1e00ffff`；这只是测试网参数，不能用来衡量主网安全性。
- 使用 Bech32 前缀 `ot`、Silent Payments 前缀 `sot` 和独立 Base58 版本。没有 DNS/固定种子、AssumeValid、最低链工作量或 AssumeUTXO 快照。节点需由运营者显式添加 peer；只有在实际运营发现基础设施后才配置种子服务。

### `omegaregtest` 本地回归网

这是给开发与自动化测试使用的隔离网络，不是公共测试网或主网：

- 链名/数据目录：`omegaregtest`；P2P 端口 `28444`，RPC 端口 `28443`；P2P magic 为 `b2f19faa`。
- 地址前缀：Bech32 `omrt`，Silent Payments `somrt`；Base58 版本也使用独立的回归网值。
- 创世区块：时间戳 `1700000000`、nonce `3`、bits `0x207fffff`；coinbase 输出是不可花费的 `OP_RETURN` Omega 标记。预期 genesis hash 为 `06d1c6f2c1be50b5543e504c855f028c926632f64a676507fadef07d14f96c96`。
- 只继承 Bitcoin Core 的回归测试网共识机制：极易挖掘的测试难度、不自动调难度、每 150 个区块减半，以及为测试加快的部署周期。它**不**使用上文主网默认的 210,000 区块减半或 2,016 区块调难参数。
- 不配置 DNS/固定种子，不继承 Bitcoin 的 AssumeUTXO 快照；最小链工作量和 AssumeValid 均为零。没有 Omega 运营的节点发现基础设施。

## 共识激活规则审查

本轮只审查仓库中已经存在的 `omegaregtest` 和 `omegatestnet`，没有实现或改写 Omega 主网。`main` 仍由 Bitcoin 主网参数构造；它的历史激活高度和区块哈希不能作为 Omega 主网规则。

- Omega 回归网沿用 regtest：BIP34、BIP65、BIP66、CSV 的埋入激活高度均为 1，SegWit 高度为 0；Omega 测试网沿用 Testnet4：上述高度均为 1。高度 1 表示规则从首个非创世区块生效，创世区块仍是预先固定的特殊引导块。`SegwitHeight` 控制 witness commitment 与 BIP147 `NULLDUMMY` 等区块规则；P2SH、witness、Taproot 脚本验证标志由通用验证代码默认启用。两个 Omega 参数集的脚本例外表均为空。
- 两个 Omega 开发网络的 `BIP34Hash` 均为空值，没有引用 Bitcoin 的 BIP34 锚点。验证代码中的 BIP30 重复区块/不可花费输出例外以 Bitcoin 的具体高度和区块哈希匹配，Omega 没有复制这些例外；一般的重复输出检查保留。空的 BIP34 哈希也避免用未经 Omega 审核的锚点跳过 BIP30 检查。
- 现有 BIP9 版本位条目只有测试用 `testdummy`：测试网设为永不激活，回归网沿用测试设置。没有可供 Omega 主网直接继承的 Bitcoin Taproot BIP9 启动/超时计划；新部署必须另行明定。
- 后续新增 Omega 主网参数时，建议将 BIP34、BIP65、BIP66、CSV、SegWit/BIP147 设为从高度 1 生效，保持 `BIP34Hash` 为空且不设置 Bitcoin 历史脚本例外；这会让第一块普通区块即执行这些规则，而不把 Bitcoin 的数十万区块历史等待期带入新链。主网参数尚未存在，所以本轮没有把该建议写入代码，也没有把 Bitcoin `main` 冒充成 Omega 主网。

新增的 `ChainParams_OMEGA_buried_deployments` 单元测试锁定两个开发网络的埋入高度、空 BIP34 哈希和空脚本例外表，并直接检查高度 0/1 的激活边界；regtest 与 testnet 的 SegWit 高度差异也分别断言。现有版本位测试和 `blockscriptflags` 测试继续覆盖脚本标志和 BIP9 状态机。尚未覆盖的 Omega 主网实际区块验证，须在独立主网参数定案后补测。

## 实施顺序

现存开发网络的激活规则审查已完成。下一步按风险由低到高评审独立主网身份与创世参数、钱包兼容、节点互联、发行规则和安全发布流程；发现节点基础设施只有在实际运营后才配置。未通过独立测试、代码审查和可复现构建前，不宣称 Omega 已可用于生产或接收有价值的资金。

## 后量子签名后续议题

后量子签名方案暂不纳入当前共识；待公开提案与独立安全审查成熟后再评估具体方案。

Bitcoin Optech 于 2026 年 12 月 4 日报道，9 位 Bitcoin 开发者计划在 2027 年 1 月底前提出后量子签名方案、Bitcoin Script 集成方式及至少一种新输出类型。签署者表示，他们目前未获悉具体攻击，也没有非公开信息；这项进展作为技术跟踪依据，不表示 Omega 需要立即升级或改动共识。

参考：[Bitcoin Optech Newsletter #434](https://bitcoinops.org/en/newsletters/2026/12/04/)
