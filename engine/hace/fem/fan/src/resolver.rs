use crate::score::score;
use crate::sort::is_sorted_by_pfid;
use crate::trace::compute_trace_hash;
use crate::types::{Policy, Provider, ResolutionResult, ResolveError, PFID};

pub fn resolve(providers: &[Provider], policy: &Policy) -> Option<ResolutionResult> {
    resolve_checked(providers, policy).ok()
}

pub fn resolve_checked(
    providers: &[Provider],
    policy: &Policy,
) -> Result<ResolutionResult, ResolveError> {
    if providers.is_empty() {
        return Err(ResolveError::EmptyProviders);
    }
    if !policy_valid(policy) {
        return Err(ResolveError::PolicyInvalid);
    }
    if !is_sorted_by_pfid(providers) {
        return Err(ResolveError::ProvidersNotSorted);
    }

    let mut best_idx: Option<usize> = None;
    let mut best_score: u128 = u128::MAX;

    let mut i = 0usize;
    while i < providers.len() {
        let p = &providers[i];
        if !p.active {
            i += 1;
            continue;
        }
        if p.latency > policy.max_latency || p.fee > policy.max_fee {
            i += 1;
            continue;
        }

        let s = score(p, policy);
        match best_idx {
            None => {
                best_idx = Some(i);
                best_score = s;
            }
            Some(j) => {
                let better = s < best_score
                    || (s == best_score && lex_lt(&p.pfid, &providers[j].pfid));
                if better {
                    best_idx = Some(i);
                    best_score = s;
                }
            }
        }

        i += 1;
    }

    let idx = best_idx.ok_or(ResolveError::NoCandidate)?;
    let selected = providers[idx].pfid;
    let trace_hash = compute_trace_hash(providers, idx, best_score);

    Ok(ResolutionResult {
        selected,
        score: best_score,
        trace_hash,
    })
}

#[inline]
fn lex_lt(a: &PFID, b: &PFID) -> bool {
    let mut i = 0usize;
    while i < 16 {
        if a[i] < b[i] {
            return true;
        }
        if a[i] > b[i] {
            return false;
        }
        i += 1;
    }
    false
}

#[inline]
fn policy_valid(policy: &Policy) -> bool {
    policy.max_latency > 0
        && policy.max_fee > 0
        && (policy.w_latency != 0 || policy.w_fee != 0 || policy.w_reliability != 0)
}
