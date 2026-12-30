//! Sorted, deduplicated registry of every canonical `.it-*` CSS class.

use crate::catalog_classes_a::CLASSES_A;
use crate::catalog_classes_b::CLASSES_B;

const TOTAL_CLASSES: usize = CLASSES_A.len() + CLASSES_B.len();

const fn concat_classes() -> [&'static str; TOTAL_CLASSES] {
    let mut out = [""; TOTAL_CLASSES];
    let mut i = 0;
    while i < CLASSES_A.len() {
        out[i] = CLASSES_A[i];
        i += 1;
    }
    let mut j = 0;
    while j < CLASSES_B.len() {
        out[CLASSES_A.len() + j] = CLASSES_B[j];
        j += 1;
    }
    out
}

const COMBINED_CLASSES: [&str; TOTAL_CLASSES] = concat_classes();

/// Sorted, deduplicated registry of every canonical `.it-*` CSS class.
pub const DEFINED_IT_CLASSES: &[&str] = &COMBINED_CLASSES;
