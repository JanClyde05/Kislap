//! What another crate is given when it asks this one for the options of a test.
//!
//! Inside this crate the usual options of a test already look through every matrix, so no
//! test in there can tell whether `SimOptions::checked` still asks for it. Here the crate
//! is built as every other crate has it.

use kislap_sim::SimOptions;

#[test]
fn the_options_of_a_test_ask_for_every_matrix_to_be_looked_through() {
    // The usual options do not look: it costs as much again as the solving.
    let usual = SimOptions::default();
    assert!(!usual.checked);
    // What a test asks for does, and is the usual options in everything else.
    let checked = SimOptions::checked();
    assert!(checked.checked);
    assert_eq!(
        (checked.dt_max, checked.dt_min, checked.reltol, checked.vntol, checked.abstol, checked.max_newton),
        (usual.dt_max, usual.dt_min, usual.reltol, usual.vntol, usual.abstol, usual.max_newton)
    );
}
