# Concord

开工、交付与关闭 Issue 前阅读 [PerishLab 交付治理](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)。组织级 Issue、拉取请求、验收、版本与发布政策以它为准；本文件只保留 Concord 封域章程与硬约束，禁止复写组织法源。

## Question

如何把 GitHub Issue 锚定的本地执行（Member、Claim、Boundary、Artifact、交付）与独立受托的原生 Project 规划接到同一控制面，同时不另存规划或工作账本，并让 Keel 庄园、Git 载荷与提供方事实保持一致？此前每个产品会话各自重建 worktree 编排、准入、落地与 cutover/relocate 关系，并把迁移恢复步骤散落在局部 Markdown。Concord 拥有这份以 Issue 为锚的执行控制面；规划事实仍只存在于原生 Project。

## Responsibility

Concord 拥有 Issue 执行、Member 座位、Claim/Boundary 证明编排、私有 Artifact 保管、编译进二进制的 Cookbook 恢复条目，以及显式提供方适配器。GitHub Issue 拥有有界工作、依赖、生命周期与验收；GitHub Project 拥有优先级、周期分配与条目顺序；Git 拥有 Member 载荷；一份精确 Keel 庄园是 Issue 锚定本地执行状态的权威。Plumb 拥有仓库治理、Guard 证明、共享 Cookbook 模型、提供方中立交付内核与 Auto 运维；Wharf 拥有分发；Runseal 的进程内客户端承载默认 GitHub 凭据与传输。选择、占用、活动与会话观察不授予权威。

核心对象：

- **Anchor**：稳定 GitHub 节点身份、再次观察所需最小坐标、本地执行修订。
- **Integration**：已注册的干净 `main` 检出。
- **Member**：锚定到单一 Issue 的工作树座位。
- **Claim**：供协调及该 Member 的 Boundary 证明使用的规范化声明。
- **Boundary**：证明一次已提交 Member 增量落在其 Claim 内。
- **Artifact**：该 Issue 座位下的私有载荷。
- **Space / data home**：一份解析后的数据家对应唯一 Space，保管 `workspace` 身份、庄园、锁、执行座位与 Artifact。
- **Acceptance**：原生 Issue 评论中的声明、修订与结案。
- **Phase**：原生组织字段与选项；配置只存引用。

## Invariants

### Project

Project 观察按坐标或规范 URL 选定显式组织 Project，且在打开本地庄园之前运行。提供方凭据归外部提供方。字段身份与原生所有权区分 Project 值与附属 Issue 字段，显示名不能确立归属。有界投影保留游标、未知内容与只读 Auto 分类。成功读取不授予规划、Issue 或本地执行权威。

Project 普查读取有界、提供方可见的组织清单与显式 Project，不打开庄园。稳定 Issue 身份对共享工作去重，各 Project 保留自身取值与原生顺序。不完整清单或成员关系不能证明完备缺失集。窄投影不读取附属 Issue 值，也不判定目标贡献。当前无周期、范围歧义、无合格候选是不同观察，绝非自动导入、结转或权威。

Project 准备绑定当前原生事实且不写入；应用已准备意图需要新鲜一致、窄变异与独立回读。原生请求/确认的规划更新保留理由。恢复只观察当前事实，不重放不确定写入，也不声称其作者身份。Auto 与未知 Issue 类型保持只读；已启用的原生工作流拒绝候选维护。既有视图分组/排序与 Type 可见性缺少受支持的可观察写入环，拒绝这些请求并保留既有视图身份。通用字段清除需要完备空值证据，并保护周期历史。已确认的动作变异最多可获得三次新鲜确认观察，间隔 250 ms，且不重放变异。提供方错误立即为未知；规划上下文已变则拒绝继续写入。已准备的 Project 状态采集丢弃部分观察，并在可识别的分页/元数据冲突上从根最多重启三次，间隔 250 ms；其余错误保留拒绝，不重放变异。

Project 规划只写入合格的 Project 自有优先级与迭代字段。局部关系是对精确 Project 自有字段与普通 Issue 条目身份的显式 TEXT/SINGLE_SELECT 设置或清除。保留的生命周期/规划名与规范优先级/状态 schema 拒绝；任意重命名的业务角色仍是受托操作员判断。禁止用此路径复制 Phase 或绕过专用规划语义。准备保留旧值；未知写入只读恢复且不重放；另一 Project 的值不属于本次变异。空优先级表示未审定，空迭代表示未分配。原生迭代 ID 与已完成历史在配置更新后仍然存活。日历日期不能证明已耗用工作。排序要求两个锚点同属所选周期；这些选择永不改变 Issue 依赖或验收权威。

`project next` 消费 Asia/Shanghai 日历下唯一明确的当前原生周期与原生条目顺序，报告优先级且不重排，跳过已知阻塞与 `needs:` 标签，并在缺失/歧义规划范围上弃权。必需但不完整的事实拒绝。它不打开本地庄园；本地执行观察经 Issue 预检可用，永不成为所有权或自动排除。Next 是查询，不是座位。

完整 Project 观察以至多四组并发 Issue 读取/确认对读取附属 Issue 字段。每对保留其分页与精确身份/新鲜度检查；条目顺序与最终 Project 元数据检查不变。一组在返回任何错误前完成其全部有界读取；失败后不启动后续组或后台延续。

Phase 绑定精确的原生组织/字段/选项。未设置即未分类；schema 不可用或已变则为未知/拒绝。保留 Issue 真相，禁止用 Project 局部值镜像或重定义。

### Issue、Anchor 与验收

普通打开只重放当前 Issue 执行模型，绝不演化、修复、迁移或回退到更旧受管形态。显式 Issue 关闭独立于本地庄园。准备绑定精确 Issue/正文与当前已采纳声明/关闭；应用在一次 GitHub completed-close 请求前复用当前验收求值器，并在之后独立确认生命周期与同一基线。Auto、未知类型与自身 `needs:` 标签拒绝。不发生正文、裁决、Phase、Project 或 Member 写入。GitHub 不提供原子正文/审查 CAS：写后事实已变则结果不定。恢复只观察、不声称作者身份，且永不重试、重开或改写验收。恢复之后的新动作仍是操作员显式决定。

Issue Anchor 只保留稳定 GitHub 节点身份、再次观察所需最小坐标与本地执行修订。Forge 散文、状态、类型、评论与关系仍是 GitHub 真相。新的 Member、Claim、Boundary 与拉取引用状态直接关联一个 Anchor，并在数据家 `workspace/issues` 下使用其稳定节点身份；Issue 标题与坐标变化不能移动本地载荷。Member 从已同步 `main` 建立，提交必须落在 Claim 内。待处理计划不是完成；同一待处理计划经当前证明、候选/基线、验收与保管校验恢复。基线变化使先前审查失效，须修订承诺。合并须回读后再同步 `main` 并释放 Member。发布验收需要精确的包含性完整分发与所承诺的已安装事实。关闭前须显式裁决全部条件；未知关闭走 `close recover`。分别报告未满足与未知，以及 source / stable / installed / provider 事实。

Auto Issue 由自动化持有且只读。Plumb 拥有其操作、分支、拉取请求、验证与生命周期。Concord 观察其与人工 Claim 的重叠，不取得保管，也不排除工作。

### Member、Claim、Boundary 与 Artifact

Git 拥有 Member 载荷。Concord 拥有 Member 座位，并核验源身份、分支、已注册工作树与派生路径一致。Claim 是用于协调及一个 Member 的 Boundary 证明的规范化声明，不是所有权、租约或全局排他锁。共享同一规范仓库的 Member 之间重叠只是观察，不是变异或审计故障。Boundary 只证明一次已提交 Member 增量落在该 Member 的 Claim 内。Concord 由现场 Issue、Member 与 Boundary 组成精确的 Issue 主导交付计划，并把仓库证明与候选构造委托给 Plumb 已发布交付内核。默认 PR 适配器使用 Runseal 进程内客户端与显式选定的 token。默认 Issue 投影、精确 PR 汇总与受支持的 Project 条目变异共享该客户端。其余提供方命令路径保留各自回读门。Concord 不存储提供方凭据，仓库策略留在交付内核。

### 交付与权威

默认落地等待拉取检查，且不等待期间持有 Integration 锁。每个稳定 Issue Anchor 一次立即的 Radicula 文件准入覆盖整次调用，包括等待与再入。原始句柄保持到作用域释放；持久持有者 PID/计划诊断永不授予准入。诊断原子地另行发布，使 Windows 竞争者不必读取被独占锁定的文件。锁文件永不被替换或删除。竞争者在提供方工作前拒绝。其他 Issue 保留独立准入。任一检查仍 pending、在标记前、或合并被 GitHub 以 pending 拒绝后：从锁定流返回，以退避轮询检查至多 30 分钟，再进入并整段重验落地。预算耗尽仍 pending 则以 `concord.delivery.pending` 拒绝并点名这些检查。任一检查一旦失败，等待立即以 `concord.delivery.checks` 拒绝，点名每个失败检查及其链接，不标记也不合并；重跑中的检查再次为 pending 而非 failed。合并被拒且无 pending 时点名失败检查。显式 no-wait 做完整校验并在观察到 pending 时以退出码 3 返回，不轮询 CI。Pending 保留 Member，不是完成或验收证明。调用方拥有跨次运行的时序与重试预算。不存在定时器副本或后台作业。

Guard 证明只接受 Concord 编译所对的 Plumb，或由其发布封印点名的当前 Plumb stable；Plumb 的精确 producer 与 Depot 裁决不变。计划记录其准备时所依据的权威，并在该权威不再被接受时、于每次提供方变异前拒绝。一旦落地读到精确拉取已合并，Confirm 时所裁决的令状成立：清偿该合并（同一次落地或重跑）不再按当时当前权威重裁。stable 不可达时只保留编译权威，拒绝须点名不可达权威。stable 位置固定；测试经 `Authorities` trait 注入权威，绝不经运行时配置。

Wharf 原生门是独立显式权威，准备与落地均须选定。它只接纳已注册的 `PerishLab/wharf` 仓库节点，永不从 Guard 回退。已发布共享原生内核拒绝 Plumb 治理的源或基线。Concord 只运行固定的 selfcheck 与 unittest 命令，清除继承环境并构造工具 PATH，在每次提供方变异前绑定实现、源/树、基线与 Python/Git 身份。原生证据点名输入而不证明结果，故落地只在标记拉取前执行该门一次（仅当因合并被 GitHub 以 pending 拒绝而再入时再次执行），并在其余变异前只确认身份而不执行；同一次落地若无该执行则不得合并。此环境边界不是文件系统沙箱。仅完整固定 unittest 套件有 30 分钟执行上限；selfcheck 与工具观察保留五分钟。每条命令保留 1 MiB 合计输出上限。超时、过量输出与失败退出均拒绝，并在拒绝时杀死并回收已尝试子进程；这不承诺进程组隔离。预算策略是编译期的，不是运行时旋钮。门权威散列 runner 与门实现以及已解析工作区依赖锁，故策略或依赖实现变化会使旧证据失效。原生证据与状态名永不声称 Guard 权威；精确提供方回读与 Member 释放仍为必需。

治理仓库的人工交付是另一独立显式权威，仅限已注册的 `PerishLab/.github` 节点。严格审查输入绑定稳定仓库/Issue 身份、源/基线/树与非空人工理由。源与基线保留其已提交的规范 manual-maintenance 声明；Plumb 治理的源或基线拒绝。共享原生内核把这些审查输入、实现与 Git 身份带入候选/squash 证据；此权威声称人工审查，从不声称自动测试执行。每一步提供方操作都经正常 Issue、验收、候选与保管流重验该证据。其他权威拒绝审查输入。缺失配置不是回退，也不接受任意校验命令。

### 观测与准入

可选 Locus 事实与私有活动账本只是观察，永不确立作者身份、所有权、在场、授权或生命周期，也永不替代命令结果。CLI 观察由 `concord.toml` 的 `[locus] enabled = true` 打开。HTTPS 须同时设置 `endpoint` 与绝对写入 `key_file`。Unix 上 `sender` 可点名受信任的绝对 Locus 可执行文件。本地传输字段缺失时，由 `LOCUS_API`、`LOCUS_API_KEY_FILE` 与 `LOCUS_SENDER` 一并供给。默认回环 API 使用所选数据家下的 `state/locus`。HTTPS 把待发 Concord 事件保留在 `state/locus.https/concord`，以 `locus deliver --buffer <queue>` 重试。其 trace 是它所识别的单一 agent 会话。一次调用的每条记录（含被追踪函数帧）携带其 `concord.command`；每帧保留自己的 `locus.span`。共享传输上的每次 GitHub 命令交换记录一条 `provider.call`（操作、调用点、时长与结果，永不记录参数或回复）；提供方加诸交付的每次等待记录一条 `provider.wait`。二者是提供方时间的度量；`provider.projection` 汇总一次投影读取上的调用。Issue 简报、关系图与关闭就绪是有界的现场 GitHub 投影，保留精确提供方游标与观察时间，区分结构亲子与阻塞，永不缓存生命周期状态，并把提供方失败或截断报告为失败/截断而非缺失。占用只记录成功写入，过期不断言会话死亡，并在相交的 Issue、Member 或规范化仓库写入面上告警。它不是锁，也不是授权源。Member、活动、会话、占用与 Claim 重叠都是观察，不是权威、所有权或排除。保留未知。

准入从当前操作内部推导所需范围。共享控制保管、精确模型与资源关系仍为强制。Issue 附加检查控制身份与唯一性，不依赖外部 Git。Artifact 操作检查其 Issue 座位。Member 与交付操作检查精确 Issue 座位、Member 与 Integration；仓库范围变更检查受影响 Integration 及其座位。独立仓库或兄弟 Member 故障不否认无关工作。完整审计仍报告全部故障。相关源、分支、注册、路径、修订与证明不一致则拒绝；不可读的必需事实保持未知。不存在调用方豁免。

具有独立路径与分支的附属工作树仍是审计发现与作用域观察。额外工作树若共享必需分支，或与受管/必需载荷路径重叠，则拒绝作用域准入。Concord 保留外来载荷，不做自动修复。Member 清理在外部移除或庄园结算失败时恢复原先干净的分支/HEAD。精确 `member recover` 只在庄园锁下、其所需范围内无其他故障且不覆盖载荷时，把已声明缺失的 Member 恢复到保留的 Boundary HEAD 或未改变的基线。恢复保留修订与证明；正常生命周期门仍拥有释放。未改变的完成只在庄园结算前退役其精确 topic HEAD；回滚仅在该引用仍不存在时重建被删分支。已移动或新近被占用的引用被保留，并报告为恢复失败。

每次变异都锁定 Space、重读相关修订、比较，并提交一个 Keel 批次。协议一致与协调/健康观察分开。观察可引导操作员，但不能授权或阻止工作。每个受协议守卫的步骤在自己的锁下检查当前必需事实；检查结果永不跨锁边界复用。所选 Integration 并发评估；完整审计选择全部 Integration。排序后的发现不依赖该评估顺序。测试只经共享测试座位孵化 Concord：清除继承的 `CONCORD_` 配置、`LOCUS_API`、调用方 `LOCUS_PARENT` 链接与 agent 会话变量，并把 home 指到夹具，使测试不读取操作员 `concord.toml`、不写入其 Locus 缓冲、不嵌套其 span。

原生 Santi 关联同时观察 `SANTI_SOUL_ID` 与 `SANTI_STRAND_ID`。二者均为非空 ASCII 字母/数字或 `-_.` 坐标；组合 `soul:strand` 会话至多 512 字节。缺失或畸形分量，或同时存在另一有效 agent 会话，则无唯一关联。内部执行与庄园记录保留其会话形态。新的 GitHub 评论携带带版本的公开签名，含完整已声明 Host ID 与缩写会话。可选公开模型与运行时版本来自调用方当前动作声明。验收准备把该签名固定到精确正文；更旧计划保留其原始字节。这些调用方环境观察永非身份或权威。Grok Bot 关联观察 `GROK_BOT_IDENTITY` 为 agent `grok-bot`。其会话即该身份：1..=128 字节、以单空格连接的坐标词。它服从同一「恰好一个有效会话」规则，同样永非身份或权威。

### Space、cutover 与 relocate

一份解析后的数据家拥有一个 Space。其 `workspace` 身份、庄园、锁、执行座位与 Artifact 保持私有；用户仓库根不含 Concord 控制状态。数据家承载耐久源载荷，不是缓存。禁止手改或推断受管状态。普通打开只接受精确家布局与保留的稳定 Space 身份。缺失身份不是引导或修复许可。旧 Space 路径选择器拒绝。显式离线 cutover 与打开分离。安装不做迁移。交付与落地计划同时绑定稳定 Space 身份以及当前路径与证明。旧 schema 或外 Space 计划在提供方工作前拒绝。已准备计划不得靠编辑序列化路径在搬迁后继续使用。

显式空闲 Integration 重绑要求原检出不存在，以及同一提供方仓库的干净同步替换且无附属工作树。已准备意图绑定 Space 身份、完整旧注册与规范目标 path/common/HEAD。应用在锁下重检且只改 path/common；不移动文件，并保留 Integration 键与 Issue 历史。

源码级 `cutover` Cargo 示例是一次性离线维护工具，与已安装 CLI 分离。要求停止写入者并排空 Member；在暂存精确模型快照前冻结旧占有。激活即改名为 `home/workspace`；此后禁止 abort。散列校验清理只保留回执元数据，永不保留第二份原始控制档案。`PerishLab/concord#452` 拥有有界支持矩阵与恢复手册，`#453` 拥有实际 stable 消费。该工具不提供普通打开兼容。

Linux 同源文件系统上的源码示例 `relocate` 在离线 cutover 中保留既有 Member，与已排空 Member 的 `cutover` 及已安装 CLI 分离。`PerishLab/concord#466` 拥有其资格。要求停止写入者、精确原始控制与受支持的 Git/载荷元数据；禁止为满足 `cutover` 而排空未完成工作。目标占有保持隔离，直到整棵 Issue 树移动且自有 Git 回链一致。工作区激活前 `abort` 恢复旧权威；之后只支持前向恢复。不存在普通打开回退、提供方写入或自动停止写入者。完成只保留元数据，不保留原始控制。

`relocate` 资格边界：一份精确遗留 Space 与同一 Linux 文件系统上已存在的私有目标家；兼容 Keel 模型；Member `.git` 指针为规范绝对路径；已注册 Integration 保留其路径/分支；Member 分支、HEAD 与原始 index 不变。不涉及提供方凭据、提供方写入、源提交、Issue 退役或自动关闭写入者。Claim、Boundary 与变更引用留在被复制的精确模型庄园内；旧的已准备交付/落地计划必须丢弃，并在新 Space 身份与路径下重新准备。整棵 `.issues` 树以 rename 移动。脏/已暂存/未跟踪/被忽略文件、文件模式与 inode/mtime 关系在不重建的前提下存活。支持常规文件/目录与合格 Member 符号链接。相对链接必须留在被移动树内；在正常目标段之后的父级穿越拒绝。拒绝：指向旧 Issue/控制树的绝对链接、Artifact 链接、嵌套文件系统、Member 嵌套 Git 仓库/子模块、特殊文件、孤儿座位、显式 `core.worktree`、相对 Git 指针、活动 Git 锁。Artifact 内归档 Git 夹具目录保持为不透明常规数据：保留字节，不打开、执行或修复其 Git 元数据。超过一百万条目的载荷清单拒绝。Windows/macOS 与跨文件系统 Member 搬迁在此无资格。进程中断恢复有资格；突发主机/文件系统丢失无资格。其支持矩阵继续使用另行合格的排空工具。

准备与停写窗口：经 Guard/Boundary/Concord 交付并冻结精确源；以该源经正常身份/环境执行 `cargo build --locked -p concord-core --example relocate`；在两棵被移动树之外保留源/树、二进制摘要与正式目标 Concord 发布/封印证据。在隔离夹具中预演旧已安装 v0.63.0 → helper → 正式已安装 v0.64.0，覆盖脏 Member、Artifact 字节、abort、中断的激活/修复/发布、恢复后的 finish 与原生最终审计。盘点全部保留 Member、注册、Git HEAD/index/state 与不受支持载荷；记录新鲜事实，不推断空闲。先保留既有未知交付结果供原生对账。实际停止每一个写入者：所有 Concord 客户端、Member 编辑器/构建、Santi strand 以及触及这些路径的任意 Git 用户。空占用报告、锁不存在、旧 mtime 或空闲进程都不是证明。在核验完成前阻止其他会话打开任一布局。准备一份私有的当前配置替换，只移除退役 Space 选择器（`space` / `domain_space_root`），保留无关设置与显式身份。在以显式新输入核验已激活目标之前，已安装默认操作员与旧配置保持不变。`--stopped` 是操作员证明，不是检测器或关机命令。每次调用获取旧原生控制锁。这不抵御任意文件写入者，也不能代替实际停写。禁止从即将移动的 Member 内运行 helper；使用独立冻结可执行文件，工作目录在两棵载荷树之外。`helper`、`legacy`、`data` 均为操作员输入：合格绝对可执行文件、旧 Space、目标家。每条命令单独运行并在继续前检查退出码：

```sh
"$helper" stage "$legacy" "$data" --stopped
"$helper" activate "$legacy" "$data" --stopped
"$helper" finish "$legacy" "$data" --stopped
```

`stage` 冻结遗留占有，捕获控制/载荷与 Git 事实，并把目标占有隔离在 `data/state/relocate`；未完成目标不能正常打开。`activate` 把已暂存 `workspace` 改名就位，再改名 Issue 载荷树，修复精确自有 Git 回链，核验 content/index/head/branch，然后才发布目标占有。清理前，用正式 v0.64.0 与显式新配置/家做配置观察、Integration/Member 列表与完整审计。把稳定 Issue 键、修订、Claim、Boundary/变更记录、Member 分支/HEAD/index 与载荷指纹对照冻结清单。相关新故障拒绝；既有陈旧 Boundary 保持为观察，不授权改写其证明。确认原生 `git worktree list --porcelain` 点名新 Member 路径，且源 Integration 不变。此检查期间不恢复写入者。`finish` 在散列校验删除旧控制前核验已激活身份/模型、精确控制、未变载荷与已修复注册；只保留源/家/Space 完成回执，并移除原始 intent/ready 清单。对已完成 finish 的重试只核验回执/目标身份与模型以及旧路径缺失，不做载荷清理或提供方写入。成功 finish 后原子安装已准备配置，经原生管理器选择封印 stable 操作员与匹配 skill，核验默认入口，然后释放停写窗口。仅在所属任务恢复时刷新 Member 证明与交付计划。

`relocate` 恢复：`stage` 完成且 `data/workspace` 不存在时，`abort` 恢复原权威并只移除自有已暂存控制，Issue 载荷与 Git 元数据尚未移动。意图发布后 `stage` 被拒时，检查精确拒绝；仅当原始指纹仍一致时使用 `abort`；未知/已变文件仍被保留。在有效意图存在前中断：完整意图之前不允许源冻结；保留部分私有 journal 供调查，自动删除部分意图无资格。`data/workspace` 已存在时，永不 abort、永不把载荷移回或恢复旧占有；解决被点名的外部冲突后重跑 `activate`。Issue 树已移动且部分回链已修复时，重跑 `activate`；精确旧/新回链被接受，只运行未完成的自有修复；目标占有保持隔离。目标占有已发布且结果未知时，重跑 `activate`，核验每一条最终回链/载荷/控制，而不是重放修复。`finish` 在旧清理期间中断：重跑 `finish`；只移除未改变、已知、仍残留的旧控制；已变/未知材料拒绝。完成回执已存在时，重跑 `finish` 以核验完成并清偿中断的 journal 清理；不保留第二份原始控制档案。激活后不承诺反向迁移。禁止手改 Keel 行、Git 回链或序列化计划以逃脱拒绝。停止、保留证据，并在所属原生工作流下修复精确外部原因。

### 仓库与适配器

`crates/lib` 是协议内核，`crates/cli` 拥有语法与输出。依赖方向为 `cli -> lib`。禁止在干净 `main` Integration 检出中工作或提交。仓库不携带工作流、skill 源或发行说明。发行说明与 skill 世代在 Depot；二进制经 `concord skill` 消费自己的 skill 世代，从不消费浮动发行。Guard 钩子由 `plumb configuration install` 投影。`plumb.toml` 与 `ectropy.toml` 是本仓相对 Plumb 二进制所携带基线的声明；偏离由 `plumb doctor` 记为 noted。

`dispatch/forge/delivery/adaptor.rs` 是静态交付边界。唯一合格实现是 github.com 上的 GitHub：`forge/github` 拥有线查询、拉取解码、检查映射、平台身份与主机路由；`runtime/transport` 拥有有界进程执行。GitHub 只读观察默认零次额外 Concord 重试；`[github] retry` 与 `--github-retry` 仅为瞬时网络错误选择额外尝试。写入与变异保持单次。公共交付保留修订、验收、证明与保管编排。适配器的拉取事实保留既有公开报告序列化。分支观察复用同一 GitHub Issue/投影读取器。验收读取器共享 GitHub 请求门面；不暗示更广的 Issue/Project 改写。新平台在接纳庄园或计划数据前需要单独能力鉴定，以及命名空间化的稳定仓库/Issue/拉取身份。当前 GitHub 节点命名空间与遗留 v1 计划不能靠改 URL 改作他用。信封 v2 绑定适配器与仓库身份；v1 在当前校验下保留仅 GitHub 兼容。Codehull、Forgejo 与 Gitee 各自需要已核验的原生类型、关系、检查与精确合并/回读语义；不受支持的能力必须拒绝，Project 支持另行裁决。禁止添加动态插件框架，也禁止从此缝声称平台对等。

## Non-goals

不另存规划或工作账本，不做优先级同步、隐含承诺/结转、规划驱动关闭或编造证明。普通打开不做迁移、兼容或修复。不存储提供方凭据。不把占用、活动、Locus、会话或 Claim 重叠当作锁、授权或排除。不把 Auto 纳入 Concord 保管或 Member。不在干净 `main` 上工作。不手改 Keel、Git 回链或序列化计划。不为 cutover/relocate 自动停止写入者、做提供方写入或激活后反向迁移。不在此资格 Windows/macOS 或跨文件系统 Member 搬迁。不自动修复外来载荷。不添加动态插件框架，不从适配器缝声称平台对等。不把 `--help`、Cookbook、组织政策或 Depot Promise 复写入本章程。

## Authorities

- 决策、进展、验收与结案记入本仓 GitHub Issue / PR 时间线；组织政策见 [GOVERNANCE.md](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)；封域骨架见 [governance/bailiwick.md](https://github.com/PerishLab/.github/blob/main/governance/bailiwick.md)。
- 被判定源码拥有行为与架构。`crates/lib` 是协议内核，`crates/cli` 拥有语法与输出。静态交付边界在 `dispatch/forge/delivery/adaptor.rs`；`forge/github` 与 `runtime/transport` 分有线协议与有界进程执行。
- 仓库形状、发布与座位以根级 `plumb.toml` 为收敛入口；Ectropy 边界与授权同记其中及 `ectropy.toml`。运行时配置在 `concord.toml`。
- `--help` 拥有用法。`concord cookbook CODE` 拥有有界恢复（含 cutover/relocate）。错误、状态与审计输出拥有当前运行证据。Depot 产品 Skill 经 `concord skill` 消费，是耐久入口与 Promise。
- `PerishLab/concord#452` / `#453` 拥有 `cutover` 资格与消费；`#466` 拥有 Linux `relocate` 资格。Guard 权威、Wharf 原生门与 `PerishLab/.github` 人工审查权威由编译契约固定。

### Gaps

Codehull、Forgejo、Gitee 尚未完成原生类型、关系、检查与精确合并/回读鉴定。`relocate` 的 Windows/macOS 与跨文件系统矩阵未合格。视图分组/排序与 Type 可见性仍无受支持的可观察写入环。

## Verification

变更仓库形状前后运行 `plumb doctor .`。落地前运行 `cargo fmt --all --check`，`cargo clippy --locked --workspace --all-targets -- -D warnings`，`cargo check --locked --workspace --all-targets --release`，`cargo test --locked --workspace`，以及 `ectropy .`。`relocate` 每次调用后检查退出码，并以正式目标发行、冻结清单、`git worktree list --porcelain` 与完整审计对照身份、Claim、Boundary、分支/HEAD/index 与载荷指纹。相关新故障拒绝；既有陈旧 Boundary 保持观察。

## Exit

概念熵超出 [封域章程](https://github.com/PerishLab/.github/blob/main/governance/bailiwick.md#boundary-change) 预算时 **Split**。Issue 执行与 Project 规划若必须使用两套彼此独立的 Charter 与 Promise，拆为两域。同一概念出现两个主权方、或其边界反复锁步共变时 **Fuse**。交接时一并转移权威与可重复核验。宿主平台吸收 Issue 锚定执行，或过渡期满时 **Retire**。`cutover` / `relocate` 源码示例在其资格被已安装 CLI 或宿主吸收后退役；激活后不承诺反向迁移。
