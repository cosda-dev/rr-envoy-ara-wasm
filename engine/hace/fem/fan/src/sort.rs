use crate::types::Provider;

#[inline]
pub fn is_sorted_by_pfid(providers: &[Provider]) -> bool {
    if providers.len() < 2 {
        return true;
    }
    let mut i = 1usize;
    while i < providers.len() {
        if pfid_lt(&providers[i].pfid, &providers[i - 1].pfid) {
            return false;
        }
        i += 1;
    }
    true
}

pub fn stable_sort_by_pfid(providers: &mut [Provider]) {
    let len = providers.len();
    if len < 2 {
        return;
    }

    let mut i = 1usize;
    while i < len {
        let key = providers[i];
        let mut j = i;
        while j > 0 && pfid_lt(&key.pfid, &providers[j - 1].pfid) {
            providers[j] = providers[j - 1];
            j -= 1;
        }
        providers[j] = key;
        i += 1;
    }
}

#[inline]
fn pfid_lt(a: &[u8; 16], b: &[u8; 16]) -> bool {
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
