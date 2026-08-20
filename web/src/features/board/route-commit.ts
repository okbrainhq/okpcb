// Route/via commit orchestration (phase8 §7.3, §8). Bridges the pure draft
// planners with the frozen-envelope submit machine. The candidate-check request
// and the committed operation are built from the same `CopperCommitPlan`, so
// the exact candidate object is reused unchanged in both calls.

import { checkCandidates } from '../../api/mutations';
import type { CandidateCheckRequest, CandidateCheckResponse } from '../../api/wire';
import { freezeEnvelope, commitEnvelope } from '../../operations/submit';
import type { FrozenEnvelope, SubmitContext, SubmitOutcome } from '../../operations/submit';
import { newOpId } from '../../operations/op-id';
import { candidateCheckRequest } from './route-draft';
import type { CopperCommitPlan } from './route-draft';

export interface CopperCommitInput {
  readonly projectId: string;
  readonly author: string;
  readonly expectedRevision: number;
  readonly strictDrc: boolean;
  readonly plan: CopperCommitPlan;
}

/** Build the frozen commit envelope and its candidate-check request together. */
export function prepareCopperCommit(input: CopperCommitInput): {
  plan: CopperCommitPlan;
  envelope: FrozenEnvelope;
  checkRequest: CandidateCheckRequest;
} {
  const envelope = freezeEnvelope({
    opId: newOpId(),
    author: input.author,
    expectedRevision: input.expectedRevision,
    strictDrc: input.strictDrc,
    operations: [...input.plan.operations],
  });
  const checkRequest = candidateCheckRequest(
    input.plan.candidates,
    input.plan.ignoreObjects,
    input.strictDrc,
  );
  return { plan: input.plan, envelope, checkRequest };
}

/** Dry-run the plan's exact candidate object against the kernel. */
export function checkCopperPlan(
  projectId: string,
  checkRequest: CandidateCheckRequest,
): Promise<CandidateCheckResponse> {
  return checkCandidates(projectId, checkRequest);
}

/** Commit the plan's exact operation envelope (single /ops POST). */
export function commitCopperPlan(
  context: SubmitContext,
  envelope: FrozenEnvelope,
): Promise<SubmitOutcome> {
  return commitEnvelope(context, envelope);
}
