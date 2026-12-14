use concord_core::{Error, Result};
use plumb::cookbook::{Cookbook, Entry};
use serde_json::json;

pub(crate) fn run(code: Option<&str>, json: bool) -> Result<()> {
    let book = book();
    let entries = match code {
        Some(code) => vec![book.get(code).ok_or_else(|| {
            Error::typed(
                "concord.cookbook.absent",
                format!("Cookbook entry does not exist: {code}"),
            )
        })?],
        None => book.entries().iter().collect(),
    };
    if json {
        return crate::dispatch::emit(json!({"cookbook": {"entries": entries}}), true);
    }
    for (index, entry) in entries.iter().enumerate() {
        if index > 0 && !super::blank() {
            return Ok(());
        }
        if !print(entry) {
            return Ok(());
        }
    }
    Ok(())
}

pub(crate) fn reference(code: &str) -> Option<String> {
    book()
        .get(code)
        .map(|entry| entry.code().text().to_string())
}

fn book() -> Cookbook {
    Cookbook::new([
        entry(
            "concord.space.identity",
            "The selected data home's Space identity is missing, malformed, redirected, changed, or different from a prepared plan.",
            "Stop local execution writes. Read concord config show and its home provenance. Preserve the complete workspace, retained identity, estate and payload; never mint an identity over existing state or edit a plan to make it match. For an intentionally different healthy Space, prepare a new plan only after resolving any unknown provider writes through their original exact context. For incomplete initialization or old layouts, use the reviewed offline cutover procedure, never ordinary bootstrap as repair.",
            (
                "Compare the exact resolved home, workspace identity and plan Space; inspect Git worktree registration and all payload before any recovery. A copied home is not permission for concurrent operation.",
                "One intended home has one exact readable Space and agrees with its payload; newly prepared plans bind that identity, and old or foreign plans still refuse.",
            ),
        ),
        entry(
            "concord.acceptance.target",
            "The Issue's managed `acceptance:` label and its current acceptance declaration disagree: a label is present with no declaration, a declaration is present with no label, or the label names another target. Every acceptance read refuses, and the refusal's details name the label, the declared target and the declaration comment.",
            "The declaration comment is the authority; the label only projects its target. A label with no declaration: run concord acceptance declare for that same target, which adopts the label (apply publishes the declaration and needs no relabel); to declare another target, first remove the label on GitHub. A declaration with no label: re-run concord acceptance apply with the plan that published it, which restores the label; without that plan, add the declared label on GitHub. A label naming another target: replace it on GitHub with the declared label, then change the target only through concord acceptance amend. Never edit or delete a declaration comment, and never treat a hand-applied label that disagrees with a declaration as the target.",
            (
                "Retain the refusal's details (label, declared target, declaration node) and read concord acceptance show after each repair; read the Issue's label events to learn who applied or removed the label.",
                "concord acceptance show reports one target that the label and the current declaration agree on, and the refused command passes its unchanged gates.",
            ),
        ),
        entry(
            "concord.audit.refused",
            "Agreement faults in the operation's required scope prevent mutation; full audit still reports independent faults. Activity and Claim overlap observations are not faults.",
            "Read concord audit and preserve the named payload. Only a declared missing Member can use member recover: read concord cookbook concord.member.cleanup and bind its exact Issue revision and retained head. Recovery refuses other faults in its required scope and cannot force release or erase files. Other relevant disagreements require diagnosis of their owning source or seat. Independent repository faults do not deny scoped work; never reset the estate, fabricate proof or hand-edit control data to pass audit.",
            (
                "Retain the complete fault list and exact Issue/Integration identities; distinguish missing registration from a changed branch, source or occupied path.",
                "Agreement is restored through the bounded owning operation and the original command passes its unchanged gates.",
            ),
        ),
        entry(
            "concord.member.cleanup",
            "Concord could not leave the Issue seat, remove the Member worktree, or settle Member removal. If cleanup started, the error reports the outcome of restoring the original clean checkout.",
            "If Windows denies removal because another process holds the directory, change to a directory outside the Issue seat in the shell that launched Concord and close editors or other processes holding files there. Read the exact Issue revision, retained branch and Boundary head (or unchanged base), and audit. If the original Member was restored, retry the original lifecycle command. After a confirmed merge, resume delivery with concord issue delivery land <Issue> --plan <prepared-file> using the same plan and authority. For standalone release of a landed Member, retry concord member release <Issue> --revision <revision> --apply. If the Member is missing, run concord member recover <Issue> --revision <revision> --head <retained-head> --apply before retrying. Recovery restores the declared original branch at an absent or empty derived path, refuses changed or unrelated payload and other audit faults in its required scope, and preserves estate, Claims, Boundary and references. Never delete the Member worktree by hand, reset the estate or hand-edit managed seats.",
            (
                "Preserve the error, exact source commit and merged facts. Inspect member list, issue show, Git branch heads, concord audit and any process holding the Issue seat. Unchanged completion retires its exact branch. Rollback recreates it only if still absent. Preserve and diagnose any newly occupied ref, nonempty path or changed branch.",
                "Audit agrees and the original normal lifecycle completes at its exact current revision; repeated recovery never removes payload or advances estate state.",
            ),
        ),
        entry(
            "concord.issue.automation",
            "The selected Auto Issue is automation-held and has no Concord Anchor or Member.",
            "Read its operation and state through Issue projections. Plumb owns follow, verification, recovery and closure. Diagnose the recorded blocker and rerun its owner; any business-source repair belongs to an ordinary typed Issue and its Member.",
            (
                "Read the exact Auto Issue, linked pull, stopped-step evidence and native blockers without attaching it.",
                "The owning automation resumes within its registered paths, or an ordinary Issue carries the required human repair.",
            ),
        ),
        entry(
            "concord.issue.close.indeterminate",
            "An explicitly requested Issue close did not yield a complete acknowledgement and independent lifecycle/acceptance confirmation. The Issue may already be closed; GitHub provides no atomic body/review condition for close.",
            "Retain the closure plan and refusal. Run concord issue close recover ISSUE --input PLAN to read current facts without writes. Observed closed or open establishes neither authorship nor permission to replay. Review the exact Issue, body review, declaration, closure, target and current lifecycle; resolve any changed or unknown acceptance through its owning flow. A further close requires a new explicit decision and fresh preparation; never blindly repeat apply, reopen, edit the body or replace a judgment to hide the outcome.",
            (
                "Retain the outcome, attempted flag, stage and cause code with the plan. Independent recovery reports current lifecycle, acceptance and whether the prepared basis still matches; provider failure remains unknown.",
                "Current facts and the remaining disposition are explicitly reviewed, or a fresh authorized action is independently confirmed against its own current basis.",
            ),
        ),
        entry(
            "concord.boundary.refused",
            "A Member Claim or Boundary proof does not authorize the observed committed delta.",
            "Inspect the Member's normalized Claim and committed diff. Narrow the change or explicitly revise the Claim, then create a fresh Boundary proof against the resulting HEAD.",
            (
                "Record the exact base, head, Claim digest, and paths named by the refusal.",
                "The fresh Boundary proof succeeds for the current Member HEAD and Claim.",
            ),
        ),
        entry(
            "concord.delivery.branches",
            "The delivering repository holds a local or origin branch outside its Issue branch set: `main`, `release/vX.Y.Z`, automation-held `auto/<number>` refs, the branches of live Members in that repository and their `land/` projections, and `<type>/<number>` of an open Issue of that type in that repository. An origin `land/<type>/<number>` from another estate is retained only with an exact same-repository open pull and matching open typed Issue.",
            "Inspect any existing pull before retiring its branch. Restore exact origin head, open same-repository pull and canonical Issue-reference agreement for a live foreign projection; retire only a verified obsolete branch, or give retained work an open typed Issue and canonical branch, then re-run the refused command. Concord never deletes these branches itself and inspects no other repository.",
            (
                "Read the refusal's branch list, with each branch's place and reason, and inspect `git log main..<branch>` before deleting anything.",
                "The repository holds only branches in the Issue branch set and delivery proceeds past the branch check.",
            ),
        ),
        entry(
            "concord.delivery.checks",
            "While land waited on the pull's checks, at least one check had already finished as failed, so land refused without marking or merging the pull.",
            "Read the named failed checks on the pull. Fix the source through its Issue, prove the updated Boundary and prepare again, or re-run a check that failed for reasons outside the source on GitHub, then re-run the same prepared land. Never merge with `--admin` or `--auto` around the policy.",
            (
                "Retain the refusal, which names each failed check and its link, and inspect `gh pr checks <pull>`.",
                "No check on the pull has failed and a re-run land merges and reads the merge back.",
            ),
        ),
        entry(
            "concord.delivery.landed",
            "After a squash merge, the fetched base head differs from the verified candidate in parent, tree or authority evidence. Native delivery also refuses lost or contradictory native proof.",
            "Do not blindly retry a completed merge. Compare the exact head and candidate under the selected authority, reverify what main actually holds, and land any repair as a new Issue-led change. Never fabricate a Guard proof for native delivery or force Member release past failed readback. Synchronize the integration checkout through the verified lifecycle.",
            (
                "Retain the refusal, which names the pull, head, candidate and kind, and inspect `git show <head>` against `git show <candidate>`.",
                "Main holds the exact authority-verified tree and evidence, and the integration checkout equals fetched main.",
            ),
        ),
        entry(
            "concord.delivery.review",
            "An explicit governance-manual authority lacks a current, correctly bound manual review, or its canonical manual-maintenance declaration changed.",
            "Only the registered PerishLab/.github repository qualifies. Manually review the exact Issue and source/base/tree under its canonical exception, then prepare with --authority governance-manual --review PATH. The strict JSON requires schema concord.manual-review/v1, verification manual, repository (R_kgDOUsHIOQ), issue (the stable Issue node), source (Member HEAD), target (exact fetched main commit), tree (Member HEAD tree), and reason (1..4096 bytes). Source and base must retain the manual declarations in AGENTS.md and GOVERNANCE.md and carry no Plumb governance. Review again after any bound input changes; land explicitly with the same authority and prepared plan. Prepared plans retain the review rather than rereading its original file. Other authorities reject --review. No arbitrary command or automatic-test claim is supported.",
            (
                "Preserve the refusal, exact Issue/repository nodes, committed policy and Git IDs. Read source/base and the complete diff manually; provide the actual review rationale. Inspect the plan and PR narrative for manual verification. Never copy a stale review, fabricate Guard evidence, use the Wharf exception, or use an empty review to bypass the refusal.",
                "A fresh explicit plan binds the reviewed current inputs, exact provider/candidate checks pass, and native merged-tree readback synchronizes main and releases the Member. Installed and Issue acceptance remain separate.",
            ),
        ),
        entry(
            "concord.delivery.native",
            "The explicit Wharf native gate failed, exceeded its budget, observed a changed tool world, or was used for a Plumb-governed source or base.",
            "Inspect the named failure in the exact clean Wharf Member. Fix the gate or source through its Issue, prove the updated Boundary, and explicitly prepare again. Do not change the fixed gate command, inherit provider credentials, or fall back from Plumb Guard.",
            (
                "Retain the gate refusal, exact source/base, Python identity and current Member Boundary.",
                "The fixed credential-free gate succeeds and a fresh native plan binds the current exact source and tool world.",
            ),
        ),
        entry(
            "concord.delivery.pending",
            "Land --no-wait returned an observed pending result on stdout with exit 3, or the default bounded wait refused after 30 minutes or repeated mergeability cycles.",
            "Retain the same plan and inspect the pull checks. Pending exit 3 is not an error or completed delivery; it keeps the Member and exact pull for resume. Re-run land with the same plan and --no-wait for another single pass, or omit the flag for the existing bounded wait. The caller owns cross-run timing and retry budgets; Concord stores none and schedules no background work. Every run fully revalidates candidate/base, proof, acceptance and custody. Changed facts require fresh preparation; unknown writes require observation, never blind replay. Failed checks refuse immediately rather than return pending. Never use --admin or --auto around policy.",
            (
                "Retain the plan, pending result or refusal, exact candidate and pull identity; inspect pull checks through runseal @github. Exit 0 means completed delivery, 3 means observed pending, 1 means refusal and 2 means syntax error.",
                "The pull's checks have settled and a re-run land merges and reads the merge back.",
            ),
        ),
        entry(
            "concord.issue.projection.provider",
            "The native GitHub provider request refused a read of the current Issue. Its structured outcome, HTTP status and request ID are reported without secrets or provider response bodies. Transient network read failures hint --github-retry and [github] retry.",
            "Read the current Issue with concord issue brief and independently inspect the exact pull and candidate before resuming. Transient network reads stay single-shot unless you opt into --github-retry or [github] retry. Post-plan land check, merge-state polling, and idempotent read-only remote Git operations (fetch and ls-remote) use two extra transient retries when retry is unset; --github-retry 0 or retry = 0 stays fail-fast. Deterministic errors, writes, and git push stay single-shot. Once readable unchanged facts are available, re-run the same prepared land: it revalidates the Issue, acceptance, candidate, base and gate authority. If any prepared fact changed, prepare again. Never bypass the refused read or replay a provider merge directly.",
            (
                "Retain the refusal, exact plan, pull and candidate. Do not infer a timeout, authentication failure or API outage from an unknown diagnostic.",
                "Current facts are readable and exact-plan revalidation succeeds; the native delivery reads back the merge before settling the Member.",
            ),
        ),
        entry(
            "concord.delivery.provider",
            "The native GitHub provider request could not complete or confirm a pull-request mutation. Transient network write failures direct the caller to the retained --plan; Concord never replays the write.",
            "Observe the retained --plan and the exact repository, head branch, and pull request on GitHub before any further write. Idempotent read-only remote Git fetch and ls-remote use two extra transient transport retries when retry is unset (--github-retry 0 or [github] retry = 0 stays fail-fast); git push and provider writes stay single-shot. If the mutation already happened, resume from that provider state; otherwise fix the Runseal profile token or provider state and re-run the prepared delivery. Never replay the failed write.",
            (
                "Retain the provider diagnostic (HTTP status and request ID) and inspect the exact pull-request coordinate and current head OID.",
                "GitHub reports the intended pull request at the prepared head and Concord can confirm it.",
            ),
        ),
        entry(
            "concord.estate.upgrade_required",
            "The local control database does not match the exact Issue-execution estate understood by this Concord binary.",
            "Stop Concord writes. Preserve valuable source changes through Git branches or pull requests, remove the old private Concord control state and legacy seats, then run `concord issue bootstrap` and reattach only work justified by an open GitHub Issue.",
            (
                "Inspect registered Git worktrees and committed heads before removing private control state; do not retain a compatibility archive.",
                "A fresh Issue estate opens and `concord audit` agrees.",
            ),
        ),
        entry(
            "concord.issue.needs",
            "The operated GitHub Issue carries one or more labels in the `needs:` namespace, such as `needs:revalidation`, so Concord refuses to start or deliver it.",
            "Resolve what each named label asks for on the Issue itself, then remove those labels on GitHub and re-run the refused command. Concord never applies or removes these labels; labels on a parent Issue and labels outside the `needs:` namespace do not count.",
            (
                "Read the labels named by the refusal and the Issue's history that explains why each was applied.",
                "The Issue carries no `needs:` label and the command proceeds past observation.",
            ),
        ),
    ])
    .expect("compiled Concord Cookbook must be valid")
}

fn entry(code: &str, trigger: &str, solution: &str, recovery: (&str, &str)) -> Entry {
    Entry::new(code, trigger, solution)
        .and_then(|entry| entry.observe(recovery.0))
        .and_then(|entry| entry.retire(recovery.1))
        .expect("compiled Concord Cookbook entry must be valid")
}

fn print(entry: &Entry) -> bool {
    let lines = [
        entry.code().text().to_string(),
        format!("  trigger: {}", entry.trigger()),
        format!("  solution: {}", entry.solution()),
        format!("  evidence: {}", entry.evidence().expect("entry evidence")),
        format!("  exit: {}", entry.exit().expect("entry exit")),
    ];
    lines.into_iter().all(super::line)
}

#[cfg(test)]
mod tests {
    use super::{book, reference};

    #[test]
    fn resolution() {
        let book = book();
        for entry in book.entries() {
            let code = entry.code().text();
            assert_eq!(reference(code).as_deref(), Some(code));
            assert!(entry.evidence().is_some());
            assert!(entry.exit().is_some());
        }
        assert!(reference("concord.error").is_none());
    }
}
