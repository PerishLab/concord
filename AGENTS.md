# Agents

Read the canonical [PerishLab delivery governance](https://github.com/PerishLab/.github/blob/main/GOVERNANCE.md)
at work start and again before delivery or Issue closure. That document owns
organization-wide Issue, pull-request and acceptance policy; this file keeps
repository-specific constraints without copying that policy.

Concord controls Issue execution and independently scoped native Project planning.
GitHub Issues own bounded work, dependencies and acceptance; GitHub Projects own
priority, cycle assignment and item order. One exact Keel estate is the authority for
Issue-anchored local execution state; Git worktrees and Artifact directories
remain external payload and must agree with that estate. GitHub Issues and PRs
own work narrative and delivery; Project descriptions and status updates own
planning decisions. Project operations never create a local planning ledger.

Six surfaces answer different questions. The organization-wide division of
authority in GOVERNANCE.md is the canonical list; this is its local view, naming
only the surfaces this repository has. The source says what Concord does,
`--help` says how to invoke it, the Concord skill says how to operate its
objects, `concord cookbook CODE` owns bounded recovery, errors, status and audit
output own current operational evidence, and this file records repository
constraints those surfaces cannot. Ask the owning surface instead of copying its
answer here.

## Authority

- Project observation selects an explicit organization Project by coordinate or
  canonical URL and runs before local estate opening. The external provider
  owns credentials. Field identity and native ownership distinguish Project
  values from attached Issue fields; display names establish neither. Bounded
  projections preserve cursors, unknown content and read-only Auto classification.
  A successful read grants no planning, Issue or local execution authority.
- Project survey reads a bounded provider-visible organization inventory and
  explicit Projects without opening the estate. Stable Issue identity deduplicates
  shared work while each Project retains its own values and native order.
  Incomplete inventory or membership cannot establish a complete missing set.
  Its narrow projection does not read attached Issue values or judge goal
  contribution. No current cycle, ambiguous scope and no eligible candidate
  remain distinct observations, never automatic import, rollover or authority.
- Project preparation binds current native facts without writes; applying a
  prepared intent requires fresh agreement, narrow mutations and independent
  readback. Native requested/confirmed planning updates retain rationale.
  Recovery observes current facts without replaying uncertain writes or
  claiming their authorship. Auto and unknown Issue types stay read-only;
  enabled native workflows refuse candidate maintenance. Existing view group
  and sort updates and Type visibility lack a supported observable write loop;
  refuse those requests and preserve existing view identity. Generic field
  removal requires complete empty-value evidence and protects cycle history.
  An acknowledged action mutation may receive three fresh confirmation observations,
  separated by 250 ms, without mutation replay. Provider errors remain immediate
  unknown outcomes; changed planning context refuses further writes.
  Prepared Project state acquisition discards partial observations and restarts
  from the root at most three times on recognized paging/metadata conflicts,
  separated by 250 ms. Other errors retain refusal; no mutation is replayed.
- Project planning writes qualified Project-owned priority and iteration fields.
- Local relation values are explicit TEXT/SINGLE_SELECT set or clear operations
  on exact Project-owned field and ordinary Issue item identities. Reserved
  lifecycle/planning names and canonical priority/status schemas refuse;
  arbitrary renamed business roles remain the entrusted operator's judgment.
  Never use this path to copy Phase or bypass dedicated planning semantics.
  Preparation retains old values; unknown writes recover read-only without
  replay, and another Project's values are not part of the mutation.
  Empty priority means unreviewed; empty iteration means unassigned. Native
  iteration IDs and completed history survive configuration updates. Calendar
  dates never prove elapsed work. Ordering requires both anchors in the selected
  cycle; these choices never alter Issue dependencies or acceptance authority.

- Project next consumes one unambiguous current native cycle in Asia/Shanghai
  calendar time and native item order. It reports priority without reranking,
  skips known blockers and needs labels, and abstains on missing/ambiguous
  planning scope. Required incomplete facts refuse. It opens no local estate;
  local execution observations remain available through Issue preflight and
  never become ownership or automatic exclusion. Next is a query, not a seat.

- Complete Project observation reads attached Issue fields in groups of at most
  four concurrent Issue read/confirmation pairs. Each pair retains its pages
  and exact identity/freshness check; item order and the final Project metadata
  check remain unchanged. A group finishes all its bounded reads before any
  error returns; no later group or background continuation starts on failure.

- Ordinary open replays exactly the current Issue-execution model. It never
  evolves, repairs, migrates, or falls back to an older managed shape.
- Explicit Issue closure is independent of the local estate. Preparation binds
  the exact Issue/body and current adopted declaration/closure; apply reuses
  the current acceptance evaluator before one GitHub completed-close request
  and independently confirms lifecycle and the same basis afterwards. Auto,
  unknown types and own needs labels refuse. No body, judgment, Phase, Project
  or Member writes occur. GitHub supplies no atomic body/review CAS: changed
  post-write facts remain indeterminate. Recovery only observes, claims no
  authorship and never retries, reopens or changes acceptance. A fresh action
  after recovery remains the operator's explicit decision.
- An Issue anchor retains only stable GitHub node identity, the minimum
  coordinate needed to observe it again, and a local execution revision. Forge
  prose, state, type, comments, and relationships remain GitHub truth.
- Git owns Member payload. Concord owns the Member seat and verifies source
  identity, branch, registered worktree, and derived path agreement. New
  Member, Claim, Boundary and pull-reference state relates directly to one
  Anchor and uses its stable node identity beneath the data home’s `workspace/issues`; Issue title and
  coordinate changes cannot move local payload.
- Auto Issues remain automation-held and read-only. Plumb owns their operation,
  branches, pull requests, verification and lifecycle. Concord observes their
  overlap with human Claims without acquiring custody or excluding work.
- A Claim is a normalized declaration used for coordination and one Member's
  Boundary proof. It is not ownership, a lease, or a global exclusion lock.
  Overlap between Members sharing one canonical repository is an observation,
  never a mutation or audit fault.
- A Boundary proves only that one committed Member delta stays inside that
  Member's Claim. Concord composes an exact Issue-led delivery plan from the
  live Issue, Member and Boundary, delegates repository proof and candidate
  construction to Plumb's released delivery kernel. The default PR adaptor
  uses Runseal's in-process client with the explicitly selected token. The
  default Issue projection, exact PR rollup and supported Project item
  mutations share that client. The remaining provider-command paths retain
  their own readback gates. Concord stores no provider credentials and keeps
  repository policy in the delivery kernel.
- By default land waits for the pull's checks without holding the Integration lock.
  One immediate Radicula file admission per stable Issue Anchor covers the whole
  invocation, including waits and reentry. Its original handle remains held until
  scoped release; persistent holder PID/plan diagnostics never grant admission.
  Diagnostics are atomically published separately so Windows contenders need not
  read the exclusively locked file. Lock files are never replaced or deleted.
  Contenders refuse before provider work. Other Issues retain independent admission.
  While any check is pending, before marking or after a merge GitHub refuses
  as pending, it returns from the locked flow, polls the checks with backoff
  for at most 30 minutes, then re-enters and revalidates the whole land.
  Checks still pending at the budget refuse as `concord.delivery.pending`
  naming them. Once any check has failed the wait refuses at once as
  `concord.delivery.checks`, naming each failed check and its link, without
  marking or merging; a rerun check is pending again, not failed. A merge
  refused with nothing pending names the failed checks.
  Explicit no-wait runs a complete validation pass and returns observed pending
  with exit 3 instead of polling CI. Pending preserves the Member and is no
  completion or acceptance proof. The caller owns cross-run timing and retry
  budgets; the same plan resumes through current proof, candidate/base,
  acceptance and custody validation. No timer replica or background job exists.
- A Guard proof is accepted only from the Plumb Concord was compiled against
  or the current Plumb stable named by its release seal; Plumb's exact
  producer and depot judgment is unchanged. A plan records the authority it
  was prepared under and refuses when that authority is no longer accepted,
  before every provider mutation. Once land reads its exact pull merged, the
  warrant judged at Confirm stands: settling that merge, in the same land or
  a rerun, never judges it again against the authorities current then.
  When stable is unreachable only the compiled authority remains, and the
  refusal names the unreachable authority. The stable location is fixed;
  tests inject authorities through the `Authorities` trait, never through
  runtime configuration.
- Wharf's native gate is a separate explicit authority, selected for both
  preparation and landing. It admits only the registered `PerishLab/wharf`
  repository node and never falls back from Guard. The released shared native
  kernel refuses a Plumb-governed source or base. Concord runs only the fixed
  selfcheck and unittest commands, with cleared inherited environment and a
  constructed tool PATH, and binds implementation, source/tree, base and
  Python/Git identity before each provider mutation. Native evidence names
  inputs rather than attesting a result, so a land executes the gate once,
  immediately before marking the pull (again only if it re-enters after a
  merge GitHub refused as pending), and confirms that identity without
  executing before every other mutation; no merge happens without that
  execution in the same land. This environment boundary
  is not a filesystem sandbox. Only the complete fixed unittest suite has a
  30-minute execution ceiling; selfcheck and tool observations retain five
  minutes. Every command retains the 1 MiB aggregate output ceiling. Timeout,
  excessive output and failed exit refuse, with attempted children killed and
  reaped on refusal; this does not promise process-group confinement. Budget
  policy remains compiled, not a runtime knob, and gate authority hashes the
  runner and gate implementation plus the resolved workspace dependency lock,
  so changed policy or dependency implementations invalidate old evidence.
  Native evidence and status names never claim
  Guard authority; exact provider readback and Member release remain required.
- Governance manual delivery is a distinct explicit authority restricted to the
  exact registered `PerishLab/.github` node. Strict review input binds stable
  repository/Issue identities, source/base/tree and a nonempty manual rationale.
  Source and base retain their committed canonical manual-maintenance declarations;
  Plumb-governed source or base refuses. The shared native kernel carries these
  review inputs, implementation and Git identity through candidate/squash evidence;
  this authority claims manual review, never automated test execution. Every
  provider step revalidates that evidence through the normal Issue, acceptance,
  candidate and custody flow. Other authorities reject review input. Missing
  configuration is no fallback, and no arbitrary validation command is accepted.
- Optional Locus facts and the private activity ledger are observations only.
  They never establish authorship, ownership, presence, authorization, or
  lifecycle state and never replace a command result.
- Enable CLI observations with `[locus] enabled = true` in `concord.toml`.
  To use HTTPS, set `endpoint` and the absolute writer `key_file` together.
  On Unix, `sender` may name a trusted absolute Locus executable.
  When the local transport fields are absent, `LOCUS_API`,
  `LOCUS_API_KEY_FILE` and `LOCUS_SENDER` supply them together.
  The default loopback API uses `state/locus` under the selected data home.
  HTTPS retains pending Concord events under `state/locus.https/concord`;
  retry them with `locus deliver --buffer <queue>`. Its trace is
  the single agent session it recognises. Every record of one invocation,
  traced function frames included, carries its `concord.command`; each frame
  keeps its own `locus.span`.
  Every GitHub command exchange through the shared transport records one
  `provider.call` (operation, calling site, duration and outcome, never its
  arguments or reply), and every wait the provider imposes on delivery records
  one `provider.wait`; these two are the measure of provider time, while
  `provider.projection` summarises one projection read over its calls.
- Issue briefs, relationship graphs and closure readiness are bounded live
  GitHub projections. They retain exact provider cursors and observation time,
  distinguish structural parentage from blocking, never cache lifecycle state,
  and report provider failure or truncation rather than treating it as absence.
- Occupancy records only successful writes, expires without asserting session
  death, and warns on intersecting Issue, Member, or normalized repository
  write surfaces. It is never a lock or an authorization source.

## Boundaries

- Admission derives its required scope internally from the current operation.
  Shared control custody, exact model and resource relations remain mandatory.
  Issue attachment checks control identity and uniqueness without external Git.
  Artifact operations check their Issue seat. Member and delivery operations
  check their exact Issue seat, Member and Integration; repository-wide changes
  check the affected Integration and its seats. Independent repository or sibling
  Member faults do not deny unrelated work. Full audit still reports all faults.
  Relevant source, branch, registration, path, revision and proof disagreement
  refuses; unreadable required facts remain unknown. No caller exemption exists.
- Auxiliary worktrees with independent paths and branches remain audit findings
  and scoped observations. An extra worktree sharing a required branch or
  overlapping managed or required payload paths refuses scoped admission.
  Concord preserves foreign payload and performs no automatic repair.
- Member cleanup restores the original clean branch/head if external removal or
  estate settlement fails. Exact `member recover` restores only a declared
  missing Member at its retained Boundary head or unchanged base, under the
  estate lock, with no other faults in its required scope and no overwritten payload.
  Recovery preserves revision and proof; normal lifecycle gates still own release.
  Unchanged completion retires only its exact topic head before estate settlement;
  rollback recreates a deleted branch only while that ref remains absent. A moved
  or newly occupied ref is preserved and reported as failed restoration.
- One resolved data home owns one Space. Keep its `workspace` identity, estate,
  locks, execution seats and Artifacts private; no Concord control state belongs
  in user repository roots. Data home contains durable source payload, not cache.
  Never edit or infer managed state by hand.
- Ordinary open accepts only the exact home layout and retained stable Space
  identity. Missing identity is not permission to bootstrap or repair. Old Space
  path selectors refuse; an explicit offline cutover is separate from opening.
- The source-only `cutover` Cargo example is a one-time offline maintenance tool,
  separate from the installed CLI. Require stopped writers and drained Members;
  freeze old possession before staging an exact-model snapshot. Activation is
  the rename into `home/workspace`; abort is forbidden afterwards. Hash-checked
  cleanup retains only receipt metadata, never a second raw control archive.
  Concord #452 owns the bounded support matrix and recovery runbook; #453 owns
  actual stable consumption. This tool supplies no normal-open compatibility.
- The distinct Linux-only source example `relocate` preserves existing Members
  during a same-filesystem offline cutover. Concord #466 owns its qualification
  and `crates/lib/tests/maintenance/RELOCATE.md` its recovery procedure. Require
  stopped writers, exact original controls and supported Git/payload metadata;
  never drain unfinished work to satisfy `cutover`. Keep target possession
  quarantined until the entire Issue tree moves and owned Git backlinks agree.
  Before workspace activation abort restores the old authority; afterwards only
  forward recovery is supported. No normal-open fallback, provider write or
  automatic writer stop exists. Completion keeps metadata, not raw controls.
- Delivery and landing plans bind the stable Space identity as well as current
  path and proof. Old-schema or foreign-Space plans refuse before provider work.
  Prepared plans never survive relocation by editing their serialized paths.
- Explicit idle Integration rebind requires the original checkout to be absent and
  a clean synchronized replacement of the same provider repository without auxiliary
  worktrees. Its prepared intent binds Space identity, full old registration and
  canonical target path/common/HEAD. Apply rechecks under locks and changes only
  path/common; it moves no files and preserves Integration keys and Issue history.
- Lock the Space, re-read the relevant revision, compare, and commit one Keel
  batch for every mutation.
- Keep protocol agreement separate from coordination and health observations.
  An observation may guide an operator but cannot authorize or block work.
- Every agreement-guarded step inspects current required facts under its own
  lock; an inspection is never reused across a lock boundary. Selected
  Integrations are assessed concurrently; complete audit selects all of them.
  Sorted findings do not depend on that order.
- Tests spawn Concord only through the shared test seat, which clears inherited
  `CONCORD_` configuration, `LOCUS_API`, the caller's `LOCUS_PARENT` link and
  agent session variables and points the home at the fixture, so no test reads
  the operator's `concord.toml`, writes its Locus buffer or nests under its span.
- Native Santi association observes both `SANTI_SOUL_ID` and `SANTI_STRAND_ID`.
  Each is a nonempty ASCII letter/digit or `-_.` coordinate; their combined
  `soul:strand` session is at most 512 bytes. Missing or malformed components,
  or another valid agent session alongside them, yield no unique association.
  Internal execution and estate records retain their session shape. New GitHub
  comments carry a versioned public signature with a full declared Host ID
  and abbreviated session. Optional public model and runtime version come
  from the caller's current-action declarations. Acceptance preparation fixes
  this signature to its exact body; older plans retain their original bytes.
  These caller-environment observations are never identity or authority.
- Grok Bot association observes `GROK_BOT_IDENTITY` as agent `grok-bot`. Its
  session is the identity: 1..=128 bytes of coordinate words joined by single
  spaces. It joins the same exactly-one-valid-session rule and is equally never
  identity or authority.

## Repository

- `crates/lib` is the protocol kernel; `crates/cli` owns grammar and output.
  Dependency direction is `cli -> lib`.
- Never work or commit in the clean `main` integration checkout.
- Run `plumb doctor .` before and after changing repository shape. Before
  landing, run `cargo fmt --all --check`,
  `cargo clippy --locked --workspace --all-targets -- -D warnings`,
  `cargo check --locked --workspace --all-targets --release`,
  `cargo test --locked --workspace`, and `ectropy .`.
- Plumb owns repository governance, release markers, Guard proof, the shared
  Cookbook model, and the provider-neutral delivery kernel; Concord owns its
  compiled recovery entries, Issue/Member orchestration, and the explicit
  provider adapter. Wharf builds, binds, and distributes each release. Read
  their current help and rules; do not restate a release workflow or changelog
  shape here.
- `plumb.toml` and `ectropy.toml` are this repository's own declarations,
  layered over the base Plumb carries in its binary. Where they depart from
  that base, `plumb doctor` says so as a noted finding.
- The repository carries no workflow, no skill source, and no release notes.
  Release notes and skill generations live on Depot; the binary consumes its
  own skill generation through `concord skill` and never a floating release.
  Guard hooks are projected by `plumb configuration install`.

## Delivery adaptors

`dispatch/forge/delivery/adaptor.rs` is the static delivery boundary. The one
qualified implementation is GitHub on github.com: `forge/github` owns wire
queries, pull decoding, checks mapping, platform identities and host routing;
`runtime/transport` owns bounded process execution. GitHub read-only
observations default to zero extra Concord retries; `[github] retry` and
`--github-retry` opt into extra attempts for transient network errors only.
Writes and mutations stay single-shot. Common delivery keeps
revision, acceptance, proof and custody orchestration. The adaptor's pull facts
retain the existing public report serialization. Branch observation reuses the
same GitHub Issue/projection readers. Acceptance readers share the GitHub request
facade; no broader Issue/Project rewrite is implied.

New platforms require separate capability qualification and namespaced stable
repository/Issue/pull identities before admitting estate or plan data. The current
GitHub node namespace and legacy v1 plans cannot be repurposed by changing URLs.
Envelope v2 binds the adaptor and repository identity; v1 retains GitHub-only
compatibility under current validation. Codehull, Forgejo and Gitee each need
verified native types, relationships, checks and exact merge/readback semantics;
unsupported capability must refuse, and Project support is independently judged.
Do not add a dynamic plugin framework or claim platform parity from this seam.
