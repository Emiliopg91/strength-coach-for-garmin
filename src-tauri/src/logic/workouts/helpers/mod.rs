pub(in crate::logic::workouts) mod import;
// Nothing generates the notes yet besides the tests
#[cfg_attr(not(test), expect(dead_code))]
pub mod plates;
pub mod queries;
pub mod sync;
