# FDS Code Governance Policy

**Effective 2027.01.09**

## 1. Scope and purpose

This policy governs repository changes in FDS-led code projects. A
**change** may affect code, tests, configuration, build or release workflows,
documentation, or integration. Anyone may use a project under its license,
raise an issue, propose a design, submit a pull request, or review work.
Project-wide governance remains with FDS; family and component authority may
be delegated under the project's eligibility rules in `GOVERNANCE.md`.

This policy defines technical authority, escalation, appointments, and
succession. Each project's current assignments are recorded in
[GOVERNANCE.md](./GOVERNANCE.md); community moderation is governed separately by
the [Code of Conduct](./CODE_OF_CONDUCT.md).

## 2. Roles and ownership

| Role | Authority |
| --- | --- |
| **Project Maintainer** | Repository-wide policy, permissions, releases, security, licensing, and cross-family decisions |
| **Family Maintainer** | Senior technical authority for every component in a family |
| **Component Maintainer** | Delegated technical authority and first contact for one component |
| **Reviewer or Steward** | Review and guidance without final governance or merge authority |

The Project Maintainer appoints or removes Family Maintainers. A Family
Maintainer may act directly, approve or block merges, appoint or remove
Component Maintainers, publish public family rules, and delegate ordinary
merges. Component Maintainers follow those rules. Family rules may not conflict
with FDS or project-wide policy, the license, the Code of Conduct, security
rules, or required CI.
No maintainer may approve their own PR; every affected family must
approve a cross-family change. Questions escalate through Component, Family,
and Project Maintainers.

### Branch definitions

| Branch | Definition and authority |
| --- | --- |
| `master` | Canonical integration and release branch |
| Personal working branch | A Contributor's or Maintainer's branch; no naming rule; may target `theme/xxx` or `master` |
| `theme/xxx` | Integration branch opened only by the Project Maintainer for cross-family work or a Family Maintainer within their family; may nest to reflect the development hierarchy |

## 3. Pull request governance

This chapter is binding for PRs targeting `theme/xxx` or `master`.
[PR workflow](./governance/PR_WORKFLOW.md#pull-request-workflow) provides the
derived workflow and, where linked, incorporated engineering standards; the
[form specification](./governance/forms/README.md) controls record structure,
fields, and completion. This document controls conflicts concerning authority,
applicability, approval, merge eligibility, retention, and enforcement.
Neither subordinate document may create a role, merge gate, approval, or
policy exception.

### Applicability and required records

All PRs to `theme/xxx` or `master` require an Update Report and a QA review
record. Each QA review record uses exactly one review type: Live QA, or Trivial
Update direct approval when the entire PR qualifies under this chapter.

Personal-to-personal merges are outside this procedure. When the work is
later submitted to `theme/xxx` or `master`, all requirements here apply.
Using [GOVERNANCE.md](./GOVERNANCE.md) and this policy, the PR owner identifies
every scope, AI tier, reviewer, and approval. A Contributor may transfer work
to another Contributor's or Maintainer's personal branch; authorship remains,
but PR and record responsibility transfers.

### Change scope, branch history, and validation

- Follow the applicable AI tier and
  [code standards](./governance/PR_WORKFLOW.md#code-standards). Commit
  mechanical and semantic changes separately.
- A personal-branch PR should contain approximately ten Update Report units.
  Split independently valid changes; coupling introduced to avoid splitting is
  forbidden.
- Run every applicable check and update tests and documentation when contracts
  change. Record `N/A` with a reason only when a check cannot apply. A final
  theme state must pass full CI.
- Changes enter `theme/xxx` and `master` only through PRs. Direct commits block
  merge. Each PR identifies its scope, affected components, split rationale,
  and validation; a final theme PR also links staged PRs and their authors.
- A theme owner must review, understand, explain, modify, test, and debug every
  integrated change. Theme staging is not project acceptance.

### Update Report policy

The PR owner is responsible for the accuracy and judgment in every required or
voluntary report, must understand its covered work, and completes it by hand in
ink without AI assistance before giving it to the assigned reviewer. Ordinary
and nested-theme entries cover the smallest independent design decision; units
without one may be grouped.

A consolidated `theme/xxx`-to-`master` Update Report gives
an overview of all work in the theme, with one entry per general
idea or module. Explain each idea, why it was chosen, and how it was checked.
The form does not need a list of every PR or definition. Keep the required
PR links and author details in the final PR.

The required report for the permitted final `master`-to-theme sync retains the
integration-decision and risk model. The
[form specification](./governance/forms/README.md) defines units, grouping,
fields, notation, and completion.

For a Trivial Update, one report entry may cover the whole PR. State its
scope, why it qualifies, and how it was checked.

For test changes, explain their purpose and effect on coverage and validation.

### Independent review and QA review types

#### Review assignment

| PR target | Who reviews and conducts QA |
| --- | --- |
| `master` | Project Maintainer |
| `theme/xxx` | Responsible Component or Family Maintainer |
| Other | Follow the branch owner's rules; this procedure does not apply |

The reviewer must understand the work and must not be the PR author.
Except that authors of child PRs may review and approve a PR from a theme
branch, the reviewer must not have authored the reviewed work.

"Assigned reviewer" means the reviewer for this PR, not an appointment to
the formal Reviewer or Steward role.

With the assigned reviewer's consent, a Maintainer or project Contributor may
join as a co-reviewer to learn the QA process. A co-reviewer need not already
know the repository.

The assigned reviewer independently checks the whole PR, its validation,
and all submitted Update Reports. They lead the review and are responsible
for the QA record's accuracy and technical judgment. For a final
`theme/xxx`-to-`master` PR, the review must also establish all of the following:

1. **Record completeness:** the theme history contains no unaccounted-for
   direct commit, and every merge commit is traceable to its PR, required
   records, and author.
2. **Merge residuals:** every change introduced by human conflict resolution
   has been identified and reviewed.
3. **Integration seams:** interactions among staged changes have been reviewed,
   and the final theme state has passed full CI.

#### Live QA

The assigned reviewer prepares questions privately and leads QA on a
real-time meeting platform. Other affected maintainers may co-question within
their areas. The PR owner answers without AI assistance and does not complete
the record. The reviewer writes and signs it by hand in ink without AI
assistance. Questions are based on risk, may go beyond the report, and need
not match report entries one by one.

Each Live QA round uses a separate QA record containing both fixed pages and at
least one supplementary question sheet. The questioner selects exactly one
final decision:

1. **Approve:** the Live QA requirement is satisfied for the reviewed PR state.
   This does not waive any other merge condition.
2. **Further QA required:** merge remains blocked. The PR owner resolves the
   required changes or clarifications, and a later Live QA round uses a new
   record. This is the non-final rejection outcome.
3. **Do not approve; close PR:** the PR may not merge and must be closed by its
   owner or the responsible authority. A later proposal requires a new PR and
   new records.

#### Trivial Update direct approval

The assigned reviewer may use Trivial Update direct approval only when the
final PR state consists exclusively of one or more of the following (except for
the post-approval incremental delta rule below, mixed trivial and non-trivial
changes are ineligible, and uncertainty requires Live QA):

1. Typo or editorial fixes that do not change meaning, public or stable
   identifiers, interfaces, or observable behavior.
2. Test-only changes, including additions, edits, and deletions of test cases
   and local fixtures or helpers, that concern existing behavior and do not
   change production-compiled code or shared test infrastructure.
3. Corrections to non-normative documentation that do not change an API,
   behavior guarantee, or requirement.

Additionally, the PR must not alter program semantics, any public, internal, or
documented contract, production build behavior or configuration, dependencies
or dependency resolution, security properties or statements, release processes
or rules, governance rules or requirements, or CI configuration. It is also
unavailable for a final
`theme/xxx`-to-`master` PR, the permitted final `master`-to-theme sync, or work
subject to the final-theme review requirements above.

Trivial Update direct approval waives only the live session and supplementary
question sheets; it still requires an Update Report, independent review of the
entire diff (or, for a supplemental approval, the post-approval delta since the
latest approved state) and applicable validation, applicable CI,
affected-family approval, both completed and signed fixed QA record pages
(recording the basis for classification), and record retention.

Any change to the reviewed PR state after an approving Live QA or Trivial
Update record invalidates that approval, including adding, removing, replacing,
or rewriting commits, changing the target branch, or otherwise changing the
reviewed diff, subject to one narrow exception: if a PR that already holds an
approving Live QA or Trivial Update direct approval record (including one
previously extended by a supplemental Trivial Update approval) receives
follow-up edits on the same target branch and the entire post-approval delta
since the latest approved state is independently eligible for Trivial Update
direct approval (without conflict resolution or history rewrites affecting
reviewed semantics), all prior approving records remain valid and retained. In
that case, the PR owner submits a supplemental Update Report entry covering the
delta, reruns applicable validation and CI, and obtains a supplemental Trivial
Update direct approval record from the assigned reviewer. Any other
post-approval change, any change to a final `theme/xxx`-to-`master` PR, or any
uncertainty invalidates all prior approvals and requires updated Update Report
coverage, re-validation, and a new independent review and QA record.

### Record submission

The PR owner must submit each completed Update Report in the pull request
description or as a top-level PR comment before review, either as an attached
file or as a persistent link accessible to project maintainers. Supplemental or
replacement Update Reports must be posted in a new top-level comment rather
than editing or overwriting an earlier file or link, so superseded reports
remain traceable in the PR timeline.

For both Live QA and Trivial Update direct approval, the assigned reviewer must
submit each completed QA record through the pull request's review function,
either as an attached file or as a persistent link accessible to project
maintainers. A QA record must not be posted as an ordinary comment.

Any linked record must remain accessible to maintainers for the retention
period and must not be silently modified or replaced in place.

### Findings, approval, and merge

The PR owner must resolve every required finding and update any affected
report; reviewers verify the result. Review, CI, or Live QA repeats as directed,
and an unresolved finding blocks merge. Before merge, the responsible
authorities confirm required reports, CI, independent and cross-family
approval, and a completed QA record whose review type and outcome permit merge.

Any Project Maintainer may merge a final `theme/xxx`-to-`master` PR after all
requirements above are met, even if they authored it or a staged PR.

Theme branches accept only authorship-preserving merge commits from personal
or nested-theme PRs and one final PR-based merge commit from `master`; squash
merges are forbidden.

An issue may be closed after its fix passes the required review and checks and
is merged into a `theme/xxx` branch or `master`. Link the fixing PR and name
the branch when closing; closing an issue on a `theme/xxx` merge does not
imply final acceptance into `master`.

### Record retention

The PR owner keeps each original Update Report, and the assigned reviewer keeps
each original QA record, including superseded and further-QA records, for four
months after merge or closure. During the first three months, the Project
Maintainer may request delivery by providing the address and service; the
project shall pay all fees incurred by delivery. Otherwise delivery is
unnecessary.
Failure to retain or produce a requested original may cause it to be treated as
unverified or potentially false and referred for governance review.

## 4. Project, release, and RFC governance

Repository scope, reviewers, family and component ownership, and AI assignments
are recorded in [GOVERNANCE.md](./GOVERNANCE.md); items outside existing
families are grouped into a dedicated family there. Examples inherit the
ownership and AI declaration of the components they demonstrate.

Release scope, readiness, and timing are decided at the Wednesday and Sunday
coordination meetings under the
[FDS Administrator Rules](https://doc.fds.moe/policies/admin/). The Project
Maintainer records and carries out the release decision.

Each Family Maintainer defines their family RFC process. Family rules may be
stricter, but must preserve these requirements:

1. A patch-level update that changes only the final version component, such as
   `0.a.b` to `0.a.c`, must not break a stable API.
2. A major or breaking public API change must be proposed to the community and
   discussed at an internal meeting before approval.

### Policy amendments and commencement

Changes to this policy, or to its rules in linked documents, need explicit
approval from every Project Maintainer. Record the final text and each
approval in the PR.

After approval, publish the proposal, notify all Family Maintainers, and wait
seven days. A Family Maintainer's objection blocks adoption. After recording
its resolution or withdrawal, restart the seven days. If the proposal's
meaning changes, repeat approval and notice.

The new rules take effect 7 days after the PR is merged. Until then, keep
the old policy available and in use, and mark the new text as pending. Record
the notice, merge, and start times in UTC, and the merge commit, in the PR.
Publishing the same text when it takes effect does not restart the wait.
Existing review and FDS rules still apply.

## 5. AI declarations

FDS supports AI-assisted and AI-copilot development. The human responsible
for a change **must** understand and be able to explain every part of its
design and implementation, regardless of which tools helped produce it. They
must also be able to modify, test, and debug the work without asking an AI
system to reconstruct it for them.

For governed PRs, record AI-use declarations only in the Update Report's
AI-assistance fields. Do not add AI-use notices, AI-tool attribution, or AI
co-author declarations to commit subjects, bodies, or trailers. Commit messages
describe the actual change and its technical rationale, retaining accurate
human authorship, human co-author credit, and sign-off information.
This rule applies prospectively from its effective timestamp and does not
require rewriting already-published commit history.

FDS does not measure an AI-generated code percentage or use one to decide
merges. AI tiers describe the kind of help used. Reports, QA, review, and CI
assess the design and the responsible person's understanding.

### AI-tier scope

- **Technical and normative work** covers design, implementation, tests,
  configuration, and documents that set behavior, contracts, security
  requirements, or project rules. In such documents, requirements and rules
  count as design and load-bearing logic.
- **Non-normative reference material** is documentation, notes, or comments
  that explain or record existing information, or make editorial corrections,
  without changing those matters. It is not an authoritative specification or
  acceptance criterion.

These tiers apply to technical and normative work, including internal design
or specification drafts intended to guide implementation or acceptance.
Classify each change by its effect and authority, regardless of its location
or intended audience.

| Tier | Definition |
| --- | --- |
| **Forbidden** | Code design, proofs, program semantics, and novel implementation logic are human-authored. |
| **Author-Owned** | The human writes the structure and load-bearing logic; AI may assist with helpers and boilerplate. |
| **Human-Led** | AI may assist with drafts or completion; the human owns the design and committed work. |
| **Co-Authored** | AI may assist with design and implementation; the human must fully internalize the result. |

Each Family Maintainer chooses and updates the declarations for components in
their family; when scopes inside one component use different tiers, the more
specific declaration applies.

Non-normative reference material is exempt from AI-tier restrictions and
required AI-use disclosure for governed PRs. This exemption does not waive
human responsibility or the rules requiring Update Reports and QA records to be
completed without AI assistance.

## 6. Eligibility and succession

Each project records eligibility for Project Maintainer, Family Maintainer,
Component Maintainer, Reviewer or Steward, and Contributor in `GOVERNANCE.md`.
Eligibility may include project-specific partner organizations or restrict a
role to a narrower group; a project may declare the Reviewer or Steward role
unavailable. Eligibility does not itself confer authority: appointment follows
Chapter 2, and the Project Maintainer is appointed and succeeded under the
[FDS Charter](https://doc.fds.moe/policies/constitution/). Project eligibility
rules must comply with FDS policy.

A maintainer planning to resign or take leave must arrange a successor or
acting candidate for confirmation by the next higher authority. For an
unexpected vacancy, authority temporarily moves upward. Loss or expiration of
the membership required for a role suspends maintainer authority immediately;
every transition must be recorded in `GOVERNANCE.md` and repository permissions.
This applies the succession principle in the
[FDS Administrator Rules](https://doc.fds.moe/policies/admin/).
