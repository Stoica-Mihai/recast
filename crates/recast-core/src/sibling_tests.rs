use std::collections::HashSet;

use super::*;

/// A name that is taken ends the apply, so one that was left behind must not
/// be in the way of the next.
#[test]
fn no_two_names_are_the_same_within_an_apply_or_between_two() {
    let mut names = HashSet::new();
    for _ in 0..2 {
        let nonces = NonceGen::new();
        for sibling_type in [SiblingKind::Temp, SiblingKind::Backup, SiblingKind::Temp] {
            names.insert(sibling_temp_name(Path::new("src/a.rs"), sibling_type, &nonces));
        }
    }
    assert_eq!(names.len(), 6, "{names:?}");
}
